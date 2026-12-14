using System.Security.Cryptography;
using RSA first = RSA.Create(2048);
first.SignData(new byte[] {1}, HashAlgorithmName.SHA256, RSASignaturePadding.Pss);
using RSA later = RSA.Create(2048);
later.SignData(new byte[] {2}, HashAlgorithmName.SHA256, RSASignaturePadding.Pss);
