'use strict';

const required = ['changes', 'docs', 'preflight', 'rust-default', 'rust-all-features', 'python-checks', 'scan'];

function verify(event, needs) {
  if (!['pull_request', 'workflow_dispatch', 'push'].includes(event)) {
    throw new Error(`Unexpected quality event: ${event}`);
  }
  if (!needs || Object.keys(needs).sort().join(',') !== [...required].sort().join(',')) {
    throw new Error('Missing or unexpected required quality job');
  }
  const mode = needs.changes?.outputs?.mode;
  if (!({ pull_request: ['docs', 'full'], workflow_dispatch: ['full'], push: ['push'] })[event].includes(mode)) {
    throw new Error('Missing, invalid or event-inconsistent change classification');
  }
  for (const name of required) {
    const runs = name === 'changes' || (name === 'docs' ? mode === 'docs' :
      name === 'scan' ? event !== 'pull_request' : mode === 'full');
    const expected = runs ? 'success' : 'skipped';
    if (needs[name]?.result !== expected) {
      throw new Error(`${name}: expected ${expected}, received ${needs[name]?.result}`);
    }
  }
  return mode;
}

if (require.main === module) {
  try {
    const mode = verify(process.env.GITHUB_EVENT_NAME, JSON.parse(process.env.NEEDS_JSON));
    console.log(`Required checks passed for ${mode}; only classified/event-excluded jobs were skipped. Performance and protocols remain held.`);
  } catch (error) {
    console.error(error.message);
    process.exitCode = 1;
  }
}

module.exports = { verify };
