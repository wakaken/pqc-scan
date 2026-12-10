import { webcrypto } from 'node:crypto';
type Packet = { publicSpki: ArrayBuffer; signature: ArrayBuffer };
export function isKeyPair(value: unknown): value is webcrypto.CryptoKeyPair {
  if (typeof value !== 'object' || value === null ||
      !('privateKey' in value) || !('publicKey' in value)) return false;
  const signing = value.privateKey;
  const verifying = value.publicKey;
  return typeof signing === 'object' && signing !== null &&
    'type' in signing && signing.type === 'private' &&
    typeof verifying === 'object' && verifying !== null &&
    'type' in verifying && verifying.type === 'public';
}
export async function makePacket(data: Uint8Array<ArrayBuffer>): Promise<Packet> {
  const pair: unknown = await webcrypto.subtle.generateKey({name:'RSA-PSS',modulusLength:2048,publicExponent:new Uint8Array([1,0,1]),hash:'SHA-256'}, false, ['sign', 'verify']);
  if (!isKeyPair(pair)) throw new Error('key pair unavailable');
  return { publicSpki: await webcrypto.subtle.exportKey('spki', pair.publicKey),
    signature: await webcrypto.subtle.sign({name:'RSA-PSS',saltLength:32}, pair.privateKey, data) };
}
export async function verifyPacket(data: Uint8Array<ArrayBuffer>, received: Packet) {
  // Provision the public SPKI over an authenticated channel; no private key is transferred.
  const publicKey = await webcrypto.subtle.importKey('spki', received.publicSpki,
    {name:'RSA-PSS',hash:'SHA-256'}, false, ['verify']);
  return webcrypto.subtle.verify({name:'RSA-PSS',saltLength:32}, publicKey, received.signature, data);
}
async function main() {
  const data = new TextEncoder().encode('migration test');
  if (!await verifyPacket(data, await makePacket(data))) throw new Error('verification failed');
  console.log('webcrypto-before: signature verified with public-only verifier');
}
main().catch(() => { process.exitCode = 1; });
