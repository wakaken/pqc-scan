'use strict';

const assert = require('node:assert/strict');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const { execFileSync, spawnSync } = require('node:child_process');
const { test } = require('node:test');
const { classify, examples } = require('../../scripts/ci-change-plan.cjs');
const { check } = require('../../scripts/ci-docs.cjs');
const { verify } = require('../../scripts/ci-quality-gate.cjs');

function temporary(t) {
  const root = fs.mkdtempSync(path.join(os.tmpdir(), 'pqc-docs-ci-'));
  t.after(() => fs.rmSync(root, { recursive: true, force: true }));
  return root;
}

test('only explicit prose paths select documentation checks; mixed/unknown/empty changes stay full', () => {
  const docs = ['README.md', 'README.ja.md', 'AGENTS.md', 'SECURITY.md',
    'docs/user/guide.md', 'prompts/review.md', '.agents/skills/example/SKILL.md', 'tasks/README.md'];
  assert.equal(classify('pull_request', docs), 'docs');
  for (const file of ['Cargo.lock', 'crates/app.rs', 'rules/default/a.yml', '.github/workflows/a.yml',
    'docs/schema.json', 'docs/run.py', 'scripts/tool.cjs', 'tasks/001/task.yaml',
    'docs/../run.md', 'docs\\run.md', 'other.md']) {
    assert.equal(classify('pull_request', [...docs, file]), 'full', file);
  }
  assert.equal(classify('pull_request', []), 'full');
  assert.equal(classify('workflow_dispatch', docs), 'full');
  assert.equal(classify('push', docs), 'push');
  assert.throws(() => classify('unknown', docs));
});

test('fenced examples are distinguished from prose and non-executable diagrams', () => {
  assert.deepEqual(examples('# prose\n```mermaid\ngraph LR; A-->B\n```\n'), []);
  assert.equal(examples('```sh\ncargo test\n```\n').length, 1);
  assert.notDeepEqual(examples('```sh\ncargo test\n```'), examples('```sh\ncargo build\n```'));
  for (const [before, after] of [
    ['> ```sh\n> cargo test\n> ```', '> ```sh\n> cargo build\n> ```'],
    ['    ```sh\n    cargo test\n    ```', '    ```sh\n    cargo build\n    ```'],
    ['- ```sh\n  cargo test\n  ```', '- ```sh\n  cargo build\n  ```'],
  ]) assert.notDeepEqual(examples(before), examples(after));
  assert.throws(() => examples('```sh\ncargo test'));
});

test('required gate rejects missing classification and every failed or unexpectedly skipped job', () => {
  for (const [event, mode] of [['pull_request', 'docs'], ['pull_request', 'full'],
    ['push', 'push'], ['workflow_dispatch', 'full']]) {
    const needs = {
      changes: { result: 'success', outputs: { mode } },
      docs: { result: mode === 'docs' ? 'success' : 'skipped' },
      scan: { result: event === 'pull_request' ? 'skipped' : 'success' },
      ...Object.fromEntries(['preflight', 'rust-default', 'rust-all-features', 'python-checks']
        .map(name => [name, { result: mode === 'full' ? 'success' : 'skipped' }])),
    };
    assert.doesNotThrow(() => verify(event, needs));
    for (const name of Object.keys(needs)) {
      for (const result of ['failure', 'cancelled', 'success', 'skipped', undefined]) {
        if (result !== needs[name].result) {
          assert.throws(() => verify(event, { ...needs, [name]: { ...needs[name], result } }), `${mode}: ${name} ${result}`);
        }
      }
      const missing = { ...needs }; delete missing[name];
      assert.throws(() => verify(event, missing));
    }
    for (const invalid of [undefined, '', 'invalid', ...(event === 'pull_request' ? ['push'] : ['docs'])]) {
      assert.throws(() => verify(event, { ...needs, changes: { result: 'success', outputs: { mode: invalid } } }));
    }
  }
});

test('document checks detect broken local links, invalid UTF-8, fences, conflicts and symlinks', t => {
  const root = temporary(t);
  fs.writeFileSync(path.join(root, 'target.md'), '# Target\n');
  const file = path.join(root, 'README.md');
  fs.writeFileSync(file, '# Guide\n\n[local](target.md#target)\n[external](https://example.com/x)\n```sh\necho "[example](missing)"\n```\n');
  assert.equal(check(root, ['README.md', 'deleted.md']), 1);
  for (const text of ['[broken](missing.md)\n', '```sh\necho hi\n', '<<<<<<< HEAD\n']) {
    fs.writeFileSync(file, text);
    assert.throws(() => check(root, ['README.md']));
  }
  fs.writeFileSync(file, Buffer.from([0xff]));
  assert.throws(() => check(root, ['README.md']));
  fs.unlinkSync(file);
  fs.symlinkSync('missing.md', file);
  assert.throws(() => check(root, ['README.md']), /regular document/);
});

test('real Git classification handles deleted/renamed inputs and fails closed without valid revisions', t => {
  const root = temporary(t);
  const git = (...args) => execFileSync('git', args, { cwd: root, encoding: 'utf8' }).trim();
  git('init', '-q');
  git('config', 'user.name', 'CI test'); git('config', 'user.email', 'ci@example.invalid');
  fs.writeFileSync(path.join(root, 'app.rs'), 'source\n');
  git('add', '.'); git('commit', '-qm', 'base');
  const base = git('rev-parse', 'HEAD');
  fs.writeFileSync(path.join(root, 'README.md'), '# Guide\n');
  git('add', '.'); git('commit', '-qm', 'docs');
  const head = git('rev-parse', 'HEAD');
  const event = path.join(root, 'event.json'), output = path.join(root, 'output.txt');
  const env = { ...process.env, GITHUB_EVENT_NAME: 'pull_request', GITHUB_EVENT_PATH: event, GITHUB_OUTPUT: output };
  const script = path.resolve(__dirname, '../../scripts/ci-change-plan.cjs');
  function run(currentBase, currentHead) {
    fs.writeFileSync(event, JSON.stringify({ pull_request: { base: { sha: currentBase }, head: { sha: currentHead } } }));
    return spawnSync(process.execPath, [script], { cwd: root, env, encoding: 'utf8' });
  }
  assert.equal(run(base, head).status, 0);
  assert.match(fs.readFileSync(output, 'utf8'), /mode=docs/);
  fs.appendFileSync(path.join(root, 'README.md'), '\n```sh\ncargo test\n```\n');
  git('add', 'README.md'); git('commit', '-qm', 'executable example');
  assert.equal(JSON.parse(run(head, git('rev-parse', 'HEAD')).stdout).mode, 'full');
  for (const nested of ['> ```sh\n> cargo build\n> ```\n', '    ```sh\n    cargo build\n    ```\n']) {
    const previous = git('rev-parse', 'HEAD');
    fs.appendFileSync(path.join(root, 'README.md'), '\n' + nested);
    git('add', 'README.md'); git('commit', '-qm', 'nested executable example');
    assert.equal(JSON.parse(run(previous, git('rev-parse', 'HEAD')).stdout).mode, 'full');
  }
  git('mv', 'app.rs', 'renamed.md'); git('commit', '-qm', 'rename source');
  const renamed = run(head, git('rev-parse', 'HEAD'));
  assert.equal(renamed.status, 0, renamed.stderr);
  assert.equal(JSON.parse(renamed.stdout).mode, 'full');
  assert.equal(run('bad', head).status, 1);
  assert.equal(run('a'.repeat(40), head).status, 1);
});
