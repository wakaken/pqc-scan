const assert = require('node:assert/strict');
const { generateKeyPairSync, sign } = require('node:crypto');
async function main() {
  const kind = process.argv[2]; const ext = process.argv[3];
  const before = require(`./${kind}-before.${ext}`);
  const beforeData = new TextEncoder().encode('source signature test');
  const beforePacket = await before.makePacket(Buffer.from(beforeData));
  assert.equal(await before.verifyPacket(beforeData, beforePacket), true);
  assert.equal(await before.verifyPacket(new TextEncoder().encode('altered'), beforePacket), false);
  console.log('PASS original API sign / verify / tamper');
  const { makePacket, verifyPacket, isKeyPair } = require(`./${kind}-after.${ext}`);
  const data = new TextEncoder().encode('migration test');
  const packet = await makePacket(Buffer.from(data));
  assert.equal(await verifyPacket(data, packet), true);
  assert.equal(await verifyPacket(new TextEncoder().encode('altered'), packet), false);
  const changed = new Uint8Array(packet.signature).slice(); changed[0] ^= 1;
  assert.equal(await verifyPacket(data, { ...packet, signature: kind === 'crypto' ? Buffer.from(changed) : changed.buffer }), false);
  const other = await makePacket(Buffer.from(data));
  assert.equal(await verifyPacket(data, { ...packet, publicSpki: other.publicSpki }), false);
  console.log('PASS public transfer / original / message tamper / signature tamper / wrong key');
  if (kind === 'crypto') {
    const pair = generateKeyPairSync('ml-dsa-65');
    assert.throws(() => sign('sha256', data, pair.privateKey), { code: 'ERR_OSSL_INVALID_DIGEST' });
    console.log('PASS wrong digest rejected');
  } else {
    for (const value of [null, false, {}, { privateKey: { type: 'public' }, publicKey: { type: 'private' } }]) assert.equal(isKeyPair(value), false);
    console.log('PASS checked key-pair guard rejects invalid shape');
  }
}
main().catch(e => { console.error(e.name, e.code || '', e.message); process.exitCode = 1; });
