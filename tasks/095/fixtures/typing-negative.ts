import { webcrypto } from 'node:crypto';
async function test() {
  const pair = await webcrypto.subtle.generateKey({ name: 'ML-DSA-65' }, false, ['sign', 'verify']);
  await webcrypto.subtle.sign('ML-DSA-65', pair.privateKey, new Uint8Array());
}
void test;
