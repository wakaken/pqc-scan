const { generateKeyPairSync, sign, verify, createPublicKey } = require('node:crypto');
function makePacket(data) {
  const pair = generateKeyPairSync('ml-dsa-65');
  return { publicSpki: pair.publicKey.export({ type: 'spki', format: 'der' }),
    signature: sign(null, data, pair.privateKey) };
}
function verifyPacket(data, received) {
  // Provision the public SPKI over an authenticated channel; no private key is transferred.
  const publicKey = createPublicKey({ key: received.publicSpki, type: 'spki', format: 'der' });
  return verify(null, data, publicKey, received.signature);
}
const data = Buffer.from('migration test');
if (!verifyPacket(data, makePacket(data))) throw new Error('verification failed');
console.log('crypto-after: signature verified with public-only verifier');
module.exports = { makePacket, verifyPacket };
