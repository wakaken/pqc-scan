'use strict';

const assert = require('node:assert/strict');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const { spawnSync } = require('node:child_process');
const { test } = require('node:test');
const { prepareCodeScanning } = require('../../shell/prepare-code-scanning.cjs');
const { requireReviewed } = require('../../scripts/check-self-scan-review.cjs');

test('current product expectation sources are reviewed before long CI validation', t => {
  const repository = path.resolve(__dirname, '../..');
  const base = fs.mkdtempSync(path.join(os.tmpdir(), 'pqc-policy-source-'));
  t.after(() => fs.rmSync(base, { recursive: true, force: true }));
  const bundle = path.join(base, 'bundle');
  const prepared = spawnSync('python3', ['scripts/prepare-self-scan.py', '--root', repository,
    '--out-dir', bundle], { cwd: repository, encoding: 'utf8' });
  assert.equal(prepared.status, 0, prepared.stderr);
  const policy = JSON.parse(fs.readFileSync(path.join(bundle, 'expectations.json'), 'utf8'));
  assert.ok(policy.files.length > 0, 'Product review policy must not disappear');
  const input = { version: '2.1.0', runs: [{ tool: { driver: { name: 'pqc-scan' } }, results: [] }] };
  const root = path.join(bundle, 'input');
  const { audit } = prepareCodeScanning(input, policy, root);
  assert.deepEqual(audit.sourceChecks.filter(row => row.status !== 'verified'), [],
    'Changed product sources require review; never blindly regenerate expectations');
  requireReviewed(audit);

  // Even unrelated body edits invalidate the whole reviewed source binding.
  const changed = path.join(root, policy.files[0].path);
  fs.chmodSync(changed, 0o600);
  fs.appendFileSync(changed, '\nUNREVIEWED_SOURCE_CHANGE\n');
  assert.throws(() => requireReviewed(prepareCodeScanning(input, policy, root).audit), /sources changed/);
});

test('unreviewed results and incomplete or inconsistent review evidence fail the gate', () => {
  const reviewed = { schemaVersion: 1, rawResults: 2, expectedResults: 2,
    retainedResults: 0, sourceChecks: [{ status: 'verified' }] };
  assert.doesNotThrow(() => requireReviewed(reviewed));
  for (const audit of [null, {}, { ...reviewed, rawResults: 3 },
    { ...reviewed, retainedResults: -1 }, { ...reviewed, rawResults: NaN },
    { ...reviewed, sourceChecks: null }]) {
    assert.throws(() => requireReviewed(audit), /Invalid self-scan review evidence/);
  }
  assert.throws(() => requireReviewed({ ...reviewed, expectedResults: 1, retainedResults: 1 }), /1 unreviewed results/);
  for (const status of ['changed', 'unavailable', undefined]) {
    assert.throws(() => requireReviewed({ ...reviewed, sourceChecks: [{ status }] }), /sources changed/);
  }
});

test('review CLI exits unsuccessfully for unknown results while retaining evidence bytes', t => {
  const base = fs.mkdtempSync(path.join(os.tmpdir(), 'pqc-review-gate-'));
  t.after(() => fs.rmSync(base, { recursive: true, force: true }));
  const file = path.join(base, 'audit.json');
  const original = JSON.stringify({ schemaVersion: 1, rawResults: 1,
    expectedResults: 0, retainedResults: 1, sourceChecks: [] });
  fs.writeFileSync(file, original);
  const result = spawnSync(process.execPath, [path.resolve(__dirname, '../../scripts/check-self-scan-review.cjs'), file], { encoding: 'utf8' });
  assert.equal(result.status, 1);
  assert.match(result.stderr, /1 unreviewed results/);
  assert.equal(fs.readFileSync(file, 'utf8'), original);
});
