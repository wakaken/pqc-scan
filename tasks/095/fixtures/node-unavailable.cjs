const assert = require('node:assert/strict');
const { generateKeyPairSync, webcrypto } = require('node:crypto');
async function main() {
  assert.throws(() => generateKeyPairSync('ml-dsa-65'), { code: 'ERR_INVALID_ARG_VALUE' });
  await assert.rejects(webcrypto.subtle.generateKey({ name: 'ML-DSA-65' }, false, ['sign', 'verify']), { name: 'NotSupportedError' });
  console.log('PASS Node22 crypto / WebCrypto ML-DSA unavailable: ERR_INVALID_ARG_VALUE / NotSupportedError');
}
main().catch(() => { process.exitCode = 1; });
