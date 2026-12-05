'use strict';

const assert = require('node:assert/strict');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const { spawnSync } = require('node:child_process');
const { test } = require('node:test');
const vm = require('node:vm');
const { verify } = require('../../scripts/ci-quality-gate.cjs');
const root = path.resolve(__dirname, '../..');

function yaml(relative) {
  const result = spawnSync('python3', ['-c',
    'import json,sys,yaml; print(json.dumps(yaml.load(open(sys.argv[1]), Loader=yaml.BaseLoader)))',
    path.join(root, relative)], { encoding: 'utf8' });
  assert.equal(result.status, 0, result.stderr);
  return JSON.parse(result.stdout);
}

const workflow = yaml('.github/workflows/pqc-scan.yml');
const setup = yaml('.github/actions/quality-setup/action.yml');
const stages = ['preflight', 'rust-default', 'rust-all-features', 'python-checks', 'scan'];
const required = ['changes', 'docs', ...stages];

function expression(value, github, needs = { changes: { outputs: { mode: 'full' } } }) {
  return vm.runInNewContext(value.replace(/^\$\{\{\s*|\s*\}\}$/g, ''), {
    github, needs, always: () => true,
    format: (template, value) => template.replace('{0}', value),
  });
}

function context(event, branch = 'feature', pr = 17, run = 123) {
  return { event_name: event, ref: `refs/heads/${branch}`, workflow: 'pqc-scan',
    event: { pull_request: { number: pr } }, run_id: run };
}

test('actual triggers preserve main/develop scanning and all PR quality coverage', () => {
  assert.deepEqual(workflow.on.push.branches, ['main', 'develop']);
  assert.equal(workflow.on.pull_request, '');
  assert.equal(workflow.on.push['paths-ignore'], undefined);
  assert.ok(Object.hasOwn(workflow.on, 'workflow_dispatch'));
  assert.ok(!Object.hasOwn(workflow.on, 'schedule'));
  assert.ok(!fs.existsSync(path.join(root, '.github/workflows/release-quality.yml')));
  for (const event of ['pull_request', 'workflow_dispatch', 'push']) {
    for (const branch of ['main', 'develop', 'feature']) {
      const github = context(event, branch);
      assert.equal(expression(workflow.jobs.preflight.if, github), event !== 'push');
      assert.equal(expression(workflow.jobs.scan.if, github),
        event === 'workflow_dispatch' || (event === 'push' && branch !== 'feature'));
      assert.equal(expression(workflow.jobs.protocols.if, github), false);
      assert.equal(expression(workflow.jobs.baseline.if, github), false);
      assert.equal(expression(workflow.jobs.quality.if, github), true);
    }
  }
});

test('gate rejects every required failure, cancellation, omission and unexpected skip', () => {
  for (const event of ['pull_request', 'workflow_dispatch', 'push']) {
    const needs = Object.fromEntries(required.map(name => [name, { result:
      (event === 'push' && name !== 'scan') || (event === 'pull_request' && name === 'scan')
        ? 'skipped' : 'success' }]));
    needs.changes = { result: 'success', outputs: { mode: event === 'push' ? 'push' : 'full' } };
    needs.docs = { result: 'skipped' };
    assert.doesNotThrow(() => verify(event, needs));
    for (const name of required) {
      for (const result of ['failure', 'cancelled', 'skipped', 'success', undefined]) {
        if (result === needs[name].result) continue;
        assert.throws(() => verify(event, { ...needs, [name]: { ...needs[name], result } }));
      }
      const missing = { ...needs }; delete missing[name];
      assert.throws(() => verify(event, missing));
    }
    assert.throws(() => verify(event, { ...needs, extra: { result: 'success' } }));
  }
  assert.throws(() => verify('unknown', {}));
  const invalid = spawnSync(process.execPath, ['scripts/ci-quality-gate.cjs'], {
    cwd: root, env: { ...process.env, GITHUB_EVENT_NAME: 'pull_request', NEEDS_JSON: '{bad' },
  });
  assert.equal(invalid.status, 1);
});

test('actual dependency graph runs shared checks once and gates every required stage', () => {
  assert.deepEqual([...workflow.jobs.quality.needs].sort(), [...required].sort());
  const steps = workflow.jobs.quality.steps;
  const gate = steps.find(s => s.run?.includes('node scripts/ci-quality-gate.cjs'));
  assert.equal(gate.env.NEEDS_JSON, '${{ toJSON(needs) }}');
  assert.equal(gate.if, undefined);
  assert.equal(gate['continue-on-error'], undefined);
  for (const name of stages.filter(n => !['preflight', 'scan'].includes(n))) {
    assert.equal(workflow.jobs[name].needs, 'preflight');
    assert.equal(workflow.jobs[name].if, undefined);
  }
  assert.equal(workflow.jobs.preflight.needs, 'changes');
  assert.equal(expression(workflow.jobs.preflight.if, context('pull_request'), { changes: { outputs: { mode: 'docs' } } }), false);
  assert.equal(expression(workflow.jobs.docs.if, context('pull_request'), { changes: { outputs: { mode: 'docs' } } }), true);
  assert.equal(workflow.jobs.changes.outputs.mode, '${{ steps.plan.outputs.mode }}');
  const commands = stages.map(name => workflow.jobs[name]).flatMap(j => j.steps || [])
    .map(s => s.run || '').join('\n');
  for (const command of ['node --test shell/', 'benchmark/temporal_reassessment/ci.py',
    "'-B', 'scripts/quality-with-performance-held.py'", 'unittest discover -s tests/distribution']) {
    assert.equal(commands.split(command).length - 1, 1, command);
  }
  assert.match(workflow.jobs['rust-default'].steps.find(s => s.name === 'Run tests').run,
    /cargo test --workspace --locked /);
  assert.match(workflow.jobs['rust-all-features'].steps.find(s => s.name === 'Run tests').run,
    /cargo test --workspace --locked --all-features/);
  assert.match(workflow.jobs.preflight.steps.map(s => s.run).join('\n'), /cargo build --workspace --locked/);
  assert.notEqual(workflow.jobs.preflight.env.CARGO_TARGET_DIR, workflow.jobs['rust-default'].env.CARGO_TARGET_DIR);
  assert.notEqual(workflow.jobs['rust-all-features'].env.CARGO_TARGET_DIR, workflow.jobs['rust-default'].env.CARGO_TARGET_DIR);
});

test('self-scan uploads actionable results before enforcing review and always retains evidence', () => {
  const steps = workflow.jobs.scan.steps;
  const upload = steps.findIndex(s => s.name === 'Upload SARIF');
  const gate = steps.findIndex(s => s.run?.includes('node scripts/check-self-scan-review.cjs'));
  const evidence = steps.findIndex(s => s.name === 'Preserve full self-scan evidence');
  assert.ok(upload >= 0 && gate > upload && evidence > gate);
  assert.equal(steps[gate].if, undefined);
  assert.equal(steps[gate]['continue-on-error'], undefined);
  assert.equal(steps[evidence].if, 'always()');
  for (const filename of ['report.sarif', 'code-scanning.sarif', 'code-scanning-audit.json']) {
    assert.ok(steps[evidence].with.path.includes(filename));
  }
});

test('cancellation groups isolate each PR and never displace protected/manual evidence', () => {
  const concurrency = workflow.concurrency;
  function group(github) {
    return concurrency.group.replace(/\$\{\{.*?\}\}/g, value => String(expression(value, github)));
  }
  const pr = context('pull_request');
  assert.equal(expression(concurrency['cancel-in-progress'], pr), true);
  assert.equal(group(pr), group(context('pull_request', 'feature', 17, 124)));
  assert.notEqual(group(pr), group(context('pull_request', 'feature', 18, 124)));
  for (const event of ['push', 'workflow_dispatch']) {
    for (const branch of ['main', 'develop']) {
      assert.equal(expression(concurrency['cancel-in-progress'], context(event, branch)), false);
      assert.notEqual(group(context(event, branch)), group(context(event, branch, 17, 124)));
    }
  }
});

test('cache only retains dependencies and required stages retain partial evidence', () => {
  const cache = setup.runs.steps.find(s => s.uses.startsWith('actions/cache@'));
  assert.ok(!cache.with.path.includes('target'));
  assert.equal(cache.with['restore-keys'], undefined);
  for (const key of ['runner.os', 'runner.arch', '1.93.1', 'x86_64-unknown-linux-gnu',
    'inputs.configuration', 'dev-incremental0-flags0', 'Cargo.lock', 'rust-toolchain.toml']) {
    assert.ok(cache.with.key.includes(key), key);
  }
  for (const name of stages.filter(n => n !== 'scan')) {
    const upload = workflow.jobs[name].steps.find(s => s.uses?.startsWith('actions/upload-artifact@'));
    assert.equal(upload.if, 'always()');
    assert.equal(upload.with['retention-days'], '30');
    assert.ok(upload.with.path.includes('target/ci-evidence/'));
  }
});

test('a failing Cargo check survives log capture and fails the stage', t => {
  assert.equal(workflow.defaults.run.shell, 'bash');
  const temporary = fs.mkdtempSync(path.join(os.tmpdir(), 'pqc-ci-pipeline-'));
  t.after(() => fs.rmSync(temporary, { recursive: true, force: true }));
  fs.mkdirSync(path.join(temporary, 'target/ci-evidence'), { recursive: true });
  fs.writeFileSync(path.join(temporary, 'cargo'), '#!/bin/sh\necho synthetic-check-failure\nexit 7\n', { mode: 0o700 });
  for (const name of ['rust-default', 'rust-all-features']) {
    const job = workflow.jobs[name];
    assert.equal(job['continue-on-error'], undefined);
    for (const step of job.steps.filter(s => s.run?.includes(' | tee '))) {
      assert.equal(step.shell || job.defaults?.run?.shell || workflow.defaults.run.shell, 'bash');
      assert.equal(step['continue-on-error'], undefined);
      const result = spawnSync('bash', ['--noprofile', '--norc', '-eo', 'pipefail', '-c', step.run], {
        cwd: temporary, env: { ...process.env, PATH: `${temporary}:${process.env.PATH}` }, encoding: 'utf8',
      });
      assert.equal(result.status, 7, result.stderr);
      assert.match(result.stdout, /synthetic-check-failure/);
    }
  }
});


test('self-scan drives the single release build and verifies binary identity', () => {
  const commands = workflow.jobs.scan.steps.map(s => s.run || '').join('\n');
  assert.equal((commands.match(/cargo build/g) || []).length, 1);
  assert.ok(!commands.includes('cargo run'));
  assert.match(commands, /cargo build --package pqc_scan_cli --bin pqc-scan --release --locked/);
  assert.match(commands, /\.\/target\/release\/pqc-scan\s+scan/);
  assert.match(commands, /sha256sum --check \.\/pqc-report\/scanner.sha256/);
  const evidence = workflow.jobs.scan.steps.find(s => s.name === 'Preserve full self-scan evidence');
  assert.ok(evidence.with.path.includes('scanner.sha256'));
});
