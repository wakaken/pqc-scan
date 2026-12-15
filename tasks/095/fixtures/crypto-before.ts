import { generateKeyPairSync, createSign, verify, createPublicKey } from 'node:crypto';
type Packet = { publicSpki: Buffer; signature: Buffer };
export function makePacket(data: Buffer): Packet {
  const pair = generateKeyPairSync('rsa', { modulusLength: 2048 });
  return { publicSpki: pair.publicKey.export({ type: 'spki', format: 'der' }),
    signature: createSign('RSA-SHA256').update(data).sign(pair.privateKey) };
}
export function verifyPacket(data: Buffer, received: Packet) {
  // Provision the public SPKI over an authenticated channel; no private key is transferred.
  const publicKey = createPublicKey({ key: received.publicSpki, type: 'spki', format: 'der' });
  return verify('sha256', data, publicKey, received.signature);
}
const data = Buffer.from('migration test');
if (!verifyPacket(data, makePacket(data))) throw new Error('verification failed');
console.log('crypto-before: signature verified with public-only verifier');
