'use strict';

const required = ['preflight', 'rust-default', 'rust-all-features', 'python-checks', 'scan'];

function verify(event, needs) {
  if (!['pull_request', 'workflow_dispatch', 'push'].includes(event)) {
    throw new Error(`Unexpected quality event: ${event}`);
  }
  if (!needs || Object.keys(needs).sort().join(',') !== [...required].sort().join(',')) {
    throw new Error('Missing or unexpected required quality job');
  }
  for (const name of required) {
    const expected = (event === 'push' && name !== 'scan') ||
      (event === 'pull_request' && name === 'scan') ? 'skipped' : 'success';
    if (needs[name]?.result !== expected) {
      throw new Error(`${name}: expected ${expected}, received ${needs[name]?.result}`);
    }
  }
}

if (require.main === module) {
  try {
    verify(process.env.GITHUB_EVENT_NAME, JSON.parse(process.env.NEEDS_JSON));
    console.log('All required jobs passed; only event-excluded jobs were skipped. Performance and protocols remain held.');
  } catch (error) {
    console.error(error.message);
    process.exitCode = 1;
  }
}

module.exports = { verify };
