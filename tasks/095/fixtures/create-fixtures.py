"""Author-owned fixture generation; never reads scanned inputs or KB commands."""
from pathlib import Path
p=Path(__file__).parent
for flavor,provider in [('Jca','SUN'),('Bc','BC')]:
 for stage,alg,sigalg in [('Before','RSA','SHA256withRSA'),('After','ML-DSA-65','ML-DSA-65')]:
  name=stage+flavor
  bc='import org.bouncycastle.jce.provider.BouncyCastleProvider;\n' if flavor=='Bc' else ''
  setup='    Security.addProvider(new BouncyCastleProvider());\n' if flavor=='Bc' else ''
  rsa='    generator.initialize(2048);\n' if stage=='Before' else ''
  kp='BC' if flavor=='Bc' else ('SunRsaSign' if stage=='Before' else 'SUN')
  (p/(name+'.java')).write_text(f'''import java.security.*;
import java.security.spec.X509EncodedKeySpec;
import java.nio.charset.StandardCharsets;
{bc}public class {name} {{
  public record Packet(byte[] publicSpki, byte[] signature) {{}}
  public static Packet sign(byte[] data) throws Exception {{
{setup}    var generator = KeyPairGenerator.getInstance("{alg}", "{kp}");
{rsa}    var pair = generator.generateKeyPair();
    var signer = java.security.Signature.getInstance("{sigalg}", "{kp}");
    signer.initSign(pair.getPrivate());
    signer.update(data);
    return new Packet(pair.getPublic().getEncoded(), signer.sign());
  }}
  public static boolean verify(byte[] data, Packet received) throws Exception {{
{setup}    // Transfer public SPKI and signature to the verifier over an authenticated channel.
    var publicKey = KeyFactory.getInstance("{alg}", "{kp}")
        .generatePublic(new X509EncodedKeySpec(received.publicSpki()));
    var verifier = java.security.Signature.getInstance("{sigalg}", "{kp}");
    verifier.initVerify(publicKey);
    verifier.update(data);
    return verifier.verify(received.signature());
  }}
  public static void main(String[] args) throws Exception {{
    byte[] data = "migration test".getBytes(StandardCharsets.UTF_8);
    Packet received = sign(data); // Fresh keys; never reuse an RSA private key for ML-DSA.
    if (!verify(data, received)) throw new IllegalStateException("verification failed");
    System.out.println("{name}: signature verified with public-only verifier");
  }}
}}
''')
for flavor in ['Jca','Bc']:
 name='After'+flavor
 provider='SUN' if flavor=='Jca' else 'BC'
 (p/('Test'+flavor+'.java')).write_text(f'''import java.security.*;
import java.nio.charset.StandardCharsets;
public class Test{flavor} {{
  static void check(boolean ok, String label) {{
    if (!ok) throw new AssertionError(label);
    System.out.println("PASS " + label);
  }}
  public static void main(String[] args) throws Exception {{
    Before{flavor}.main(args);
    {name}.main(args);
    byte[] data = "migration test".getBytes(StandardCharsets.UTF_8);
    var packet = {name}.sign(data);
    check(!{name}.verify("altered".getBytes(StandardCharsets.UTF_8), packet), "message tamper");
    byte[] changed = packet.signature().clone(); changed[0] ^= 1;
    check(!{name}.verify(data, new {name}.Packet(packet.publicSpki(), changed)), "signature tamper");
    var other = {name}.sign(data);
    check(!{name}.verify(data, new {name}.Packet(other.publicSpki(), packet.signature())), "wrong public key");
    try {{
      Signature.getInstance("ML-DSA-65", "Missing095");
      throw new AssertionError("missing provider accepted");
    }} catch (NoSuchProviderException expected) {{ check(true, "missing provider rejected"); }}
    try {{
      Signature.getInstance("ML-DSA-65", "SunRsaSign");
      throw new AssertionError("wrong provider accepted");
    }} catch (NoSuchAlgorithmException expected) {{ check(true, "wrong provider rejected"); }}
    var rsa = KeyPairGenerator.getInstance("RSA"); rsa.initialize(2048);
    try {{
      Signature.getInstance("ML-DSA-65", "{provider}").initSign(rsa.generateKeyPair().getPrivate());
      throw new AssertionError("RSA private key accepted");
    }} catch (InvalidKeyException expected) {{ check(true, "RSA private key reuse rejected"); }}
  }}
}}
''')
for ts in [False,True]:
 ext='ts' if ts else 'cjs'
 imp="import { generateKeyPairSync, sign, verify, createPublicKey } from 'node:crypto';" if ts else "const { generateKeyPairSync, sign, verify, createPublicKey } = require('node:crypto');"
 types="type Packet = { publicSpki: Buffer; signature: Buffer };\n" if ts else ''
 typ=': Buffer' if ts else ''
 packet=': Packet' if ts else ''
 exp='export ' if ts else ''
 for stage,alg,digest in [('before','rsa',"'sha256'"),('after','ml-dsa-65','null')]:
  options=", { modulusLength: 2048 }" if stage=='before' else ''
  code=f'''{imp}
{types}{exp}function makePacket(data{typ}){packet} {{
  const pair = generateKeyPairSync('{alg}'{options});
  return {{ publicSpki: pair.publicKey.export({{ type: 'spki', format: 'der' }}),
    signature: sign({digest}, data, pair.privateKey) }};
}}
{exp}function verifyPacket(data{typ}, received{packet}) {{
  // Provision the public SPKI over an authenticated channel; no private key is transferred.
  const publicKey = createPublicKey({{ key: received.publicSpki, type: 'spki', format: 'der' }});
  return verify({digest}, data, publicKey, received.signature);
}}
const data = Buffer.from('migration test');
if (!verifyPacket(data, makePacket(data))) throw new Error('verification failed');
console.log('crypto-{stage}: signature verified with public-only verifier');
'''
  if not ts: code+='module.exports = { makePacket, verifyPacket };\n'
  if stage=='before':
   code=code.replace("generateKeyPairSync, sign, verify, createPublicKey", "generateKeyPairSync, createSign, verify, createPublicKey")
   code=code.replace("signature: sign('sha256', data, pair.privateKey)", "signature: createSign('RSA-SHA256').update(data).sign(pair.privateKey)")
  (p/f'crypto-{stage}.{ext}').write_text(code)
 # WebCrypto full type-checked guard, not an assertion/cast.
 imp="import { webcrypto } from 'node:crypto';" if ts else "const { webcrypto } = require('node:crypto');"
 types="type Packet = { publicSpki: ArrayBuffer; signature: ArrayBuffer };\n" if ts else ''
 guard='''function isKeyPair(value%s)%s {
  if (typeof value !== 'object' || value === null ||
      !('privateKey' in value) || !('publicKey' in value)) return false;
  const signing = value.privateKey;
  const verifying = value.publicKey;
  return typeof signing === 'object' && signing !== null &&
    'type' in signing && signing.type === 'private' &&
    typeof verifying === 'object' && verifying !== null &&
    'type' in verifying && verifying.type === 'public';
}
''' % (': unknown' if ts else '', ': value is webcrypto.CryptoKeyPair' if ts else '')
 for stage in ['before','after']:
  generate="{ name: 'RSASSA-PKCS1-v1_5', modulusLength: 2048, publicExponent: new Uint8Array([1, 0, 1]), hash: 'SHA-256' }" if stage=='before' else "{ name: 'ML-DSA-65' }"
  alg="'RSASSA-PKCS1-v1_5'" if stage=='before' else "'ML-DSA-65'"
  importalg="{ name: 'RSASSA-PKCS1-v1_5', hash: 'SHA-256' }" if stage=='before' else "{ name: 'ML-DSA-65' }"
  code=f'''{imp}
{types}{'export ' if ts else ''}{guard}{exp}async function makePacket(data{': Uint8Array<ArrayBuffer>' if ts else ''}){': Promise<Packet>' if ts else ''} {{
  const pair{': unknown' if ts else ''} = await webcrypto.subtle.generateKey({generate}, false, ['sign', 'verify']);
  if (!isKeyPair(pair)) throw new Error('key pair unavailable');
  return {{ publicSpki: await webcrypto.subtle.exportKey('spki', pair.publicKey),
    signature: await webcrypto.subtle.sign({alg}, pair.privateKey, data) }};
}}
{exp}async function verifyPacket(data{': Uint8Array<ArrayBuffer>' if ts else ''}, received{packet}) {{
  // Provision the public SPKI over an authenticated channel; no private key is transferred.
  const publicKey = await webcrypto.subtle.importKey('spki', received.publicSpki,
    {importalg}, false, ['verify']);
  return webcrypto.subtle.verify({alg}, publicKey, received.signature, data);
}}
async function main() {{
  const data = new TextEncoder().encode('migration test');
  if (!await verifyPacket(data, await makePacket(data))) throw new Error('verification failed');
  console.log('webcrypto-{stage}: signature verified with public-only verifier');
}}
main().catch(() => {{ process.exitCode = 1; }});
'''
  if not ts: code+='module.exports = { makePacket, verifyPacket, isKeyPair };\n'
  (p/f'webcrypto-{stage}.{ext}').write_text((p/f'crypto-before.{ext}').read_text() if stage=='before' else code)
(p/'test-node.cjs').write_text('''const assert = require('node:assert/strict');
const { generateKeyPairSync, sign } = require('node:crypto');
async function main() {
  const kind = process.argv[2]; const ext = process.argv[3];
  require(`./${kind}-before.${ext}`);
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
''')
(p/'typing-negative.ts').write_text("""import { webcrypto } from 'node:crypto';
async function test() {
  const pair = await webcrypto.subtle.generateKey({ name: 'ML-DSA-65' }, false, ['sign', 'verify']);
  await webcrypto.subtle.sign('ML-DSA-65', pair.privateKey, new Uint8Array());
}
void test;
""")
