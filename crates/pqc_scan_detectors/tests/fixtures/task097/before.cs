using System;
using System.Security.Cryptography;
using System.Text;

byte[] message = Encoding.UTF8.GetBytes("owned signature migration example");
using RSA signer = RSA.Create(3072);
byte[] signature = signer.SignData(message, HashAlgorithmName.SHA256, RSASignaturePadding.Pss);
byte[] publicKeyInfo = signer.ExportSubjectPublicKeyInfo();
using RSA verifier = RSA.Create();
verifier.ImportSubjectPublicKeyInfo(publicKeyInfo, out int bytesRead);
if (bytesRead != publicKeyInfo.Length) throw new CryptographicException("Trailing public-key data");
if (!verifier.VerifyData(message, signature, HashAlgorithmName.SHA256, RSASignaturePadding.Pss))
    throw new CryptographicException("Signature rejected");
Console.WriteLine("RSA-PSS sign/public-only verify: PASS");
