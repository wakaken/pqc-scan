using System;
using System.Security.Cryptography;
using System.Text;

if (!MLDsa.IsSupported)
    throw new PlatformNotSupportedException("ML-DSA is unavailable on this platform/backend");

byte[] message = Encoding.UTF8.GetBytes("owned signature migration example");
using MLDsa signer = MLDsa.GenerateKey(MLDsaAlgorithm.MLDsa65);
// Provision this new public key through an authenticated channel in production.
// This in-memory transfer is only a standalone reference example.
// These .NET 10 SPKI APIs are experimental (SYSLIB5006).
#pragma warning disable SYSLIB5006
byte[] publicKeyInfo = signer.ExportSubjectPublicKeyInfo();
using MLDsa verifier = MLDsa.ImportSubjectPublicKeyInfo(publicKeyInfo);
#pragma warning restore SYSLIB5006
byte[] signature = signer.SignData(message);
if (!verifier.VerifyData(message, signature))
    throw new CryptographicException("Signature rejected");

// Dedicated negative controls; never print key or signature material.
byte[] changed = (byte[])message.Clone();
changed[0] ^= 1;
if (verifier.VerifyData(changed, signature)) throw new Exception("Tampering accepted");
using MLDsa other = MLDsa.GenerateKey(MLDsaAlgorithm.MLDsa65);
if (other.VerifyData(message, signature)) throw new Exception("Wrong key accepted");
byte[] brokenSignature = (byte[])signature.Clone();
brokenSignature[0] ^= 1;
if (verifier.VerifyData(message, brokenSignature)) throw new Exception("Bad signature accepted");
if (verifier.VerifyData(message, signature[..^1])) throw new Exception("Truncated signature accepted");
try { verifier.SignData(message); throw new Exception("Public-only key signed"); }
catch (CryptographicException) { }
try
{
#pragma warning disable SYSLIB5006
    using MLDsa invalid = MLDsa.ImportSubjectPublicKeyInfo(new byte[] { 0x30, 0x00 });
#pragma warning restore SYSLIB5006
    throw new Exception("Invalid encoding accepted");
}
catch (CryptographicException) { }
Console.WriteLine("ML-DSA-65 keygen/sign/public-only verify: PASS; tamper/wrong-key/bad-signature/public-only-sign/invalid-encoding rejection: PASS");
