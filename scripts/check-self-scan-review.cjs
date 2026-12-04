'use strict';

const fs = require('node:fs');

function requireReviewed(audit) {
  if (audit?.schemaVersion !== 1 ||
      !['rawResults', 'expectedResults', 'retainedResults'].every(key =>
        Number.isSafeInteger(audit[key]) && audit[key] >= 0) ||
      audit.rawResults !== audit.expectedResults + audit.retainedResults ||
      !Array.isArray(audit.sourceChecks)) {
    throw new Error('Invalid self-scan review evidence; no reviewed result is asserted.');
  }
  if (audit.retainedResults !== 0) {
    throw new Error(`Self-scan has ${audit.retainedResults} unreviewed results. Review the uploaded SARIF and source before changing expectations.`);
  }
  if (audit.sourceChecks.some(check => check?.status !== 'verified')) {
    throw new Error('Self-scan expectation sources changed or are unavailable; source review is required.');
  }
}

module.exports = { requireReviewed };

if (require.main === module) {
  try {
    if (process.argv.length !== 3) throw new Error('Usage: node scripts/check-self-scan-review.cjs AUDIT.json');
    requireReviewed(JSON.parse(fs.readFileSync(process.argv[2], 'utf8')));
    console.log('All self-scan references were reviewed against their exact source and result identities.');
  } catch (error) {
    console.error(error.message);
    process.exitCode = 1;
  }
}
