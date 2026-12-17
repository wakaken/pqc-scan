//! Input-local relationships. Evidence is positional, never a source excerpt.
mod document;
mod snippets;
pub use document::{Document, JSON_LIMIT};
use serde::{Deserialize, Serialize};
pub use snippets::{public_literal, public_module_literal};
use std::collections::{BTreeMap, BTreeSet};

// Keep extraction and saved-document validation on one closed vocabulary.
// These are source spellings, not deployment or capability claims.
macro_rules! graph_apis {
    ($($library:literal => [$($api:literal),+ $(,)?]),+ $(,)?) => {
        pub fn api_library(api: &str) -> Option<&'static str> {
            match api {
                $($($api)|+ => Some($library),)+
                _ => None,
            }
        }

        fn valid_library(label: &str) -> bool {
            matches!(label, $($library)|+)
        }

        #[test]
        fn registered_apis_have_valid_library_nodes() {
            $($(assert_eq!(api_library($api), Some($library));)+
            assert!(valid_library($library));)+
            assert!(!valid_library("unregistered"));
        }
    };
}

graph_apis! {
    "node:crypto" => [
        "crypto.createCipheriv",
        "crypto.createDecipheriv",
        "crypto.randomBytes",
        "crypto.sign",
        "crypto.verify",
        "crypto.scrypt",
        "crypto.scryptSync",
        "crypto.createHash",
        "crypto.createHmac",
        "crypto.createSign",
        "crypto.createVerify",
        "crypto.generateKeyPair",
        "crypto.generateKeyPairSync",
        "crypto.pbkdf2",
        "crypto.pbkdf2Sync",
    ],
    "Web Crypto" => [
        "crypto.getRandomValues",
    ],
    "crypto/aes" => [
        "aes.NewCipher",
    ],
    "crypto/cipher" => [
        "cipher.NewGCM",
    ],
    "crypto/x509" => [
        "x509.ParseCertificate",
        "x509.CreateCertificate",
        "x509.ParsePKCS8PrivateKey",
    ],
    "crypto/hmac" => [
        "hmac.New",
    ],
    "crypto/rsa" => [
        "rsa.GenerateKey",
        "rsa.EncryptOAEP",
        "rsa.DecryptOAEP",
        "rsa.SignPKCS1v15",
        "rsa.VerifyPKCS1v15",
        "rsa.SignPSS",
        "rsa.VerifyPSS",
    ],
    "crypto/ecdsa" => [
        "ecdsa.GenerateKey",
        "ecdsa.Sign",
        "ecdsa.Verify",
        "ecdsa.SignASN1",
        "ecdsa.VerifyASN1",
    ],
    "crypto/md5" => [
        "md5.New",
        "md5.Sum",
    ],
    "crypto/sha1" => [
        "sha1.New",
        "sha1.Sum",
    ],
    "Crypto.Cipher.AES" => [
        "AES.new",
    ],
    "Crypto.PublicKey.RSA" => [
        "RSA.generate",
        "RSA.import_key",
    ],
    "cryptography.hazmat.primitives.asymmetric.rsa" => [
        "rsa.generate_private_key",
    ],
    "cryptography.hazmat.primitives.asymmetric.ec" => [
        "ec.generate_private_key",
    ],
    "hmac (Python)" => [
        "hmac.new",
        "hmac.digest",
    ],
    "OpenSSL (Ruby)" => [
        "OpenSSL::Cipher.new",
        "OpenSSL::PKey::RSA.new",
        "OpenSSL::PKey::RSA.generate",
        "OpenSSL::PKey::EC.new",
        "OpenSSL::PKey::EC.generate",
        "OpenSSL::PKey.read",
        "OpenSSL::X509::Certificate.new",
        "OpenSSL::Random.random_bytes",
        "OpenSSL::HMAC.hexdigest",
        "OpenSSL::KDF.hkdf",
        "OpenSSL::KDF.pbkdf2_hmac",
        "OpenSSL::Digest.digest",
        "OpenSSL::Digest.hexdigest",
        "OpenSSL::Digest::SHA1.digest",
        "OpenSSL::Digest::SHA1.hexdigest",
        "OpenSSL::Digest::SHA1.new",
        "OpenSSL::Digest::SHA256.digest",
        "OpenSSL::Digest::SHA256.new",
        "OpenSSL::Digest::SHA384.digest",
        "OpenSSL::Digest::SHA384.new",
        "OpenSSL::Digest::SHA512.digest",
        "OpenSSL::Digest::SHA512.new",
        "OpenSSL::Digest::MD5.digest",
        "OpenSSL::Digest::MD5.hexdigest",
        "OpenSSL::Digest::MD5.new",
        "OpenSSL::Digest.new",
        "OpenSSL::HMAC.digest",
        "OpenSSL::Digest::SHA256.hexdigest",
        "OpenSSL::Digest::SHA384.hexdigest",
        "OpenSSL::Digest::SHA512.hexdigest",
    ],
    "System.Security.Cryptography" => [
        "RandomNumberGenerator.Create",
        "RandomNumberGenerator.Fill",
        "MD5.Create",
        "MD5.HashData",
        "SHA1.Create",
        "SHA1.HashData",
        "ECDiffieHellman.Create",
        "TripleDES.Create",
        "DES.Create",
        "Rfc2898DeriveBytes.Pbkdf2",
        "SHA256.Create",
        "SHA384.Create",
        "SHA512.Create",
        "SHA256.HashData",
        "SHA384.HashData",
        "SHA512.HashData",
        "RSA.Create",
        "ECDsa.Create",
        "Aes.Create",
        "RandomNumberGenerator.GetBytes",
        "RSA.SignData",
        "RSA.VerifyData",
    ],
    "sha2" => [
        "Sha256::new",
        "Sha384::new",
        "Sha512::new",
        "Sha256::digest",
        "Sha384::digest",
        "Sha512::digest",
    ],
    "OpenSSL" => [
        "EVP_PKEY_CTX_new",
        "EVP_PKEY_sign_init",
        "EVP_PKEY_verify_init",
        "EVP_PKEY_encrypt",
        "EVP_PKEY_decrypt",
        "EVP_PKEY_derive",
        "EVP_DigestUpdate",
        "EVP_DigestFinal_ex",
        "EVP_DigestFinal",
        "EVP_Digest",
        "EVP_DigestInit",
        "EVP_DigestSignUpdate",
        "EVP_DigestSignFinal",
        "EVP_DigestVerifyUpdate",
        "EVP_DigestVerifyFinal",
        "EVP_EncryptUpdate",
        "EVP_EncryptFinal_ex",
        "EVP_EncryptFinal",
        "EVP_DecryptUpdate",
        "EVP_DecryptFinal_ex",
        "EVP_DecryptFinal",
        "EVP_CipherInit_ex",
        "EVP_CipherUpdate",
        "EVP_CipherFinal_ex",
        "EVP_Cipher",
        "EVP_EncryptInit",
        "EVP_DecryptInit",
        "EVP_CipherInit",
        "EVP_EncryptInit_ex2",
        "EVP_DecryptInit_ex2",
        "EVP_CipherInit_ex2",
        "EVP_DigestInit_ex2",
        "EVP_md5",
        "EVP_aes_128_cbc",
        "EVP_aes_192_cbc",
        "EVP_aes_256_cbc",
        "EVP_aes_128_gcm",
        "EVP_aes_192_gcm",
        "EVP_aes_256_gcm",
        "EVP_aes_128_ctr",
        "EVP_aes_192_ctr",
        "EVP_aes_256_ctr",
        "RAND_bytes",
        "SHA1",
        "SHA224",
        "SHA256",
        "SHA384",
        "SHA512",
        "SHA1_Init",
        "SHA224_Init",
        "SHA256_Init",
        "SHA384_Init",
        "SHA512_Init",
        "SHA1_Update",
        "SHA224_Update",
        "SHA256_Update",
        "SHA384_Update",
        "SHA512_Update",
        "SHA1_Final",
        "SHA224_Final",
        "SHA256_Final",
        "SHA384_Final",
        "SHA512_Final",
        "HMAC",
        "HMAC_Init_ex",
        "HMAC_Update",
        "HMAC_Final",
        "RSA_generate_key_ex",
        "RSA_sign",
        "RSA_verify",
        "RSA_public_encrypt",
        "RSA_private_decrypt",
        "EVP_sha1",
        "EVP_sha224",
        "EVP_sha256",
        "EVP_sha384",
        "EVP_sha512",
        "EVP_DigestInit_ex",
        "EVP_EncryptInit_ex",
        "EVP_DecryptInit_ex",
        "EVP_MD_fetch",
        "EVP_CIPHER_fetch",
        "PKCS5_PBKDF2_HMAC",
        "EVP_PKEY_CTX_new_from_name",
        "EVP_PKEY_generate",
        "EVP_PKEY_sign",
        "EVP_PKEY_verify",
        "EVP_DigestSign",
        "EVP_DigestVerify",
        "EVP_DigestSignInit_ex",
        "EVP_DigestVerifyInit_ex",
        "EVP_DigestSignInit",
        "EVP_DigestVerifyInit",
        "EVP_PKEY_CTX_new_id",
        "EVP_PKEY_keygen_init",
        "EVP_PKEY_keygen",
    ],
    "hashlib" => [
        "hashlib.new",
        "hashlib.md5",
        "hashlib.sha1",
        "hashlib.sha224",
        "hashlib.sha256",
        "hashlib.sha384",
        "hashlib.sha512",
    ],
    "crypto/sha256" => [
        "sha256.New",
        "sha256.Sum256",
    ],
    "crypto/sha512" => [
        "sha512.New",
        "sha512.Sum512",
        "sha512.New384",
        "sha512.Sum384",
    ],
    "github.com/cloudflare/circl/internal/sha3" => [
        "sha3.NewShake128",
        "sha3.NewShake256",
    ],
    "crypto/ed25519" => [
        "ed25519.Sign",
        "ed25519.Verify",
        "ed25519.GenerateKey",
        "ed25519.NewKeyFromSeed",
    ],
    "graviola" => [
        "Sha256Context::new",
    ],
    "OpenSSL (PHP)" => [
        "openssl_encrypt",
        "openssl_decrypt",
        "openssl_digest",
        "openssl_pkey_new",
        "openssl_pkey_get_private",
        "openssl_pkey_get_public",
        "openssl_pkey_export",
        "openssl_random_pseudo_bytes",
        "openssl_x509_read",
        "openssl_public_encrypt",
        "openssl_private_decrypt",
        "openssl_sign",
        "openssl_verify",
    ],
    "PHP hash" => [
        "hash",
        "hash_file",
        "hash_init",
        "hash_update",
        "hash_final",
        "hash_hmac",
    ],
    "PHP sodium" => [
        "sodium_crypto_sign_detached",
        "sodium_crypto_sign_verify_detached",
    ],
    "org.apache.sshd.common.util.security" => [
        "SecurityUtils.getSignature",
        "SecurityUtils.getMessageDigest",
        "SecurityUtils.getEDDSASigner",
    ],
    "crypto.subtle" => [
        "crypto.subtle.sign",
        "crypto.subtle.verify",
        "crypto.subtle.digest",
        "crypto.subtle.encrypt",
        "crypto.subtle.decrypt",
        "crypto.subtle.generateKey",
        "crypto.subtle.deriveBits",
        "crypto.subtle.deriveKey",
        "crypto.subtle.importKey",
        "crypto.subtle.exportKey",
        "crypto.subtle.wrapKey",
        "crypto.subtle.unwrapKey",
    ],
    "jsonwebtoken" => [
        "jwt.sign",
        "jwt.verify",
    ],
    "jsonwebtoken (Rust)" => [
        "Header::new",
        "Validation::new",
    ],
    "java.security" => [
        "Signature.getInstance",
        "KeyFactory.getInstance",
        "KeyPairGenerator.getInstance",
        "MessageDigest.getInstance",
        "SecureRandom.getInstance",
        "KeyStore.getInstance",
        "AlgorithmParameters.getInstance",
    ],
    "javax.crypto" => [
        "Cipher.getInstance",
        "SecretKeyFactory.getInstance",
        "KeyAgreement.getInstance",
        "KeyGenerator.getInstance",
        "Mac.getInstance",
    ],
    "java.security.cert" => [
        "CertificateFactory.getInstance",
        "CertPathBuilder.getInstance",
        "CertPathValidator.getInstance",
        "CertStore.getInstance",
    ],
    "jwt (Python)" => [
        "jwt.encode",
        "jwt.decode",
    ],
    "jwt (Ruby)" => [
        "JWT.encode",
        "JWT.decode",
    ],
}

/// Public JCA selector spellings. Never copy an arbitrary provider or argument.
pub fn java_selector(value: &str) -> bool {
    matches!(
        value,
        "SHA256withRSA"
            | "SHA384withRSA"
            | "SHA512withRSA"
            | "RSASSA-PSS"
            | "SHA256withECDSA"
            | "SHA384withECDSA"
            | "SHA512withECDSA"
            | "Ed25519"
            | "Ed448"
            | "RSA"
            | "EC"
            | "DSA"
            | "DH"
            | "ECDH"
            | "X25519"
            | "X448"
            | "XDH"
            | "EdDSA"
            | "AES"
            | "AESWrap_128"
            | "AESWrap_192"
            | "AESWrap_256"
            | "OAEP"
            | "AES/CBC/PKCS7Padding"
            | "AES/GCM/NoPadding"
            | "AES/CBC/PKCS5Padding"
            | "AES/ECB/NoPadding"
            | "RSA/ECB/PKCS1Padding"
            | "RSA/ECB/OAEPWithSHA-256AndMGF1Padding"
            | "SHA-1"
            | "SHA-256"
            | "SHA-384"
            | "SHA-512"
            | "SHA3-256"
            | "SHA3-512"
            | "HmacSHA256"
            | "HmacSHA384"
            | "HmacSHA512"
            | "PBKDF2WithHmacSHA256"
            | "PBKDF2WithHmacSHA512"
            | "ChaCha20-Poly1305"
    )
}

/// Scheme names admitted in both extracted and saved graphs.
pub fn valid_scheme_label(label: &str) -> bool {
    label.len() <= 64 && (crate::identity::safe_token(label) || java_selector(label))
}

/// Fixed public scheme names eligible for a location-only review hint.
pub fn review_scheme(label: &str) -> bool {
    matches!(
        label,
        "RSA"
            | "RSA-PSS"
            | "RSASSA-PSS"
            | "RSA-OAEP"
            | "RSA-OAEP-256"
            | "RSA-OAEP-384"
            | "RSA-OAEP-512"
            | "RS256"
            | "RS384"
            | "RS512"
            | "PS256"
            | "PS384"
            | "PS512"
            | "EC"
            | "ECDH"
            | "ECDSA"
            | "Ed25519"
            | "EdDSA"
            | "ES256"
            | "ES384"
            | "ES512"
            | "X25519"
    )
}

pub const MAX_ITEMS: usize = 10_000;
pub const MAX_DEPTH: usize = 32;

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Site {
    pub path: String,
    pub line: usize,
    pub column: usize,
    pub byte_start: Option<usize>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    Function,
    Setting,
    Scheme,
    Api,
    Library,
    Use,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Point {
    pub kind: Kind,
    pub label: String,
    pub site: Option<Site>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Relation {
    Calls,
    Reads,
    Specifies,
    Imports,
    Declared,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Edge {
    pub from: usize,
    pub to: usize,
    pub kind: Relation,
    pub evidence: Vec<Site>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Reason {
    Dynamic,
    Ambiguous,
    Unsupported,
    Limit,
    Unavailable,
    Unbound,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Stop {
    pub site: Option<Site>,
    pub reason: Reason,
}

#[derive(Default, Debug, PartialEq, Eq)]
pub struct Graph {
    pub points: Vec<Point>,
    pub edges: BTreeSet<Edge>,
    pub stops: BTreeSet<Stop>,
    pub truncated: bool,
}

#[derive(Default)]
pub struct Builder {
    graph: Graph,
    ids: BTreeMap<Point, usize>,
}

impl Builder {
    fn id(&mut self, point: Point) -> usize {
        *self.ids.entry(point.clone()).or_insert_with(|| {
            let id = self.graph.points.len();
            self.graph.points.push(point);
            id
        })
    }
    pub fn connect(&mut self, from: Point, to: Point, kind: Relation, evidence: Vec<Site>) {
        let additional = usize::from(!self.ids.contains_key(&from))
            + usize::from(from != to && !self.ids.contains_key(&to));
        if self.graph.edges.len() >= MAX_ITEMS || self.ids.len() + additional > MAX_ITEMS {
            self.stop(evidence.first().cloned(), Reason::Limit);
            return;
        }
        if evidence.is_empty() {
            self.stop(from.site, Reason::Unavailable);
            return;
        }
        let from = self.id(from);
        let to = self.id(to);
        self.graph.edges.insert(Edge {
            from,
            to,
            kind,
            evidence,
        });
    }
    /// Preserve the spelling and location without asserting a resolved call.
    /// Never publish a candidate if its stop would be dropped at the cap.
    pub fn candidate_call(&mut self, owner: Point, api: Point, site: Site) {
        if self.graph.stops.len() >= MAX_ITEMS {
            self.graph.truncated = true;
            return;
        }
        self.stop(Some(site.clone()), Reason::Dynamic);
        self.connect(owner, api, Relation::Calls, vec![site]);
    }

    pub fn stop(&mut self, site: Option<Site>, reason: Reason) {
        if reason == Reason::Limit || self.graph.stops.len() >= MAX_ITEMS {
            self.graph.truncated = true
        }
        if self.graph.stops.len() < MAX_ITEMS {
            self.graph.stops.insert(Stop { site, reason });
        }
    }
    pub fn finish(self) -> Graph {
        self.graph
    }
}

#[derive(Default, Debug)]
pub struct Traversal {
    /// Paths contain input-local point indices in visit order.
    pub paths: Vec<Vec<usize>>,
    pub cycles: BTreeSet<usize>,
    pub limited: bool,
}

impl Graph {
    pub fn specifications(&self, name: &str) -> BTreeSet<&Site> {
        self.edges
            .iter()
            .filter(|e| e.kind == Relation::Specifies && self.points[e.to].label == name)
            .filter_map(|e| e.evidence.first())
            .collect()
    }

    pub fn trace(&self, start: usize, reverse: bool) -> Option<Traversal> {
        self.points.get(start)?;
        let mut links: BTreeMap<usize, BTreeSet<usize>> = BTreeMap::new();
        for e in &self.edges {
            if e.kind == Relation::Calls
                && self.points.get(e.to).is_some_and(|p| p.kind == Kind::Api)
                && e.evidence.first().is_some_and(|site| {
                    matches!(
                        site.path.rsplit('.').next(),
                        Some(
                            "php"
                                | "phtml"
                                | "c"
                                | "C"
                                | "cc"
                                | "cpp"
                                | "cxx"
                                | "h"
                                | "hh"
                                | "hpp"
                                | "hxx"
                        )
                    ) && self.stops.contains(&Stop {
                        site: Some(site.clone()),
                        reason: Reason::Dynamic,
                    })
                })
            {
                continue;
            }
            let (a, b) = if reverse {
                (e.to, e.from)
            } else {
                (e.from, e.to)
            };
            links.entry(a).or_default().insert(b);
        }
        let mut result = Traversal::default();
        let mut pending = vec![vec![start]];
        let mut budget = MAX_ITEMS;
        while let Some(path) = pending.pop() {
            let here = path[path.len() - 1];
            let Some(next) = links.get(&here) else {
                result.paths.push(path);
                continue;
            };
            if path.len() > MAX_DEPTH || budget == 0 {
                result.limited = true;
                result.paths.push(path);
                continue;
            }
            for &id in next.iter().rev() {
                if budget == 0 {
                    result.limited = true;
                    break;
                }
                budget -= 1;
                let mut extension = path.clone();
                extension.push(id);
                if path.contains(&id) {
                    result.cycles.insert(id);
                    result.paths.push(extension);
                } else {
                    pending.push(extension);
                }
            }
        }
        Some(result)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn site(i: usize) -> Site {
        Site {
            path: "a.ts".into(),
            line: i + 1,
            column: 1,
            byte_start: None,
        }
    }
    fn point(i: usize) -> Point {
        Point {
            kind: Kind::Function,
            label: format!("f{i}"),
            site: Some(site(i)),
        }
    }
    #[test]
    fn traversal_reports_cutoff_only_when_a_step_is_missing() {
        for length in [31, 32, 33] {
            let mut b = Builder::default();
            for i in 0..length {
                b.connect(point(i), point(i + 1), Relation::Calls, vec![site(i)])
            }
            let g = b.finish();
            for (start, reverse) in [(0, false), (length, true)] {
                let t = g.trace(start, reverse).unwrap();
                assert_eq!(t.limited, length > 32);
                assert_eq!(t.paths[0].len(), length.min(32) + 1);
            }
        }
    }
    #[test]
    fn cap_never_creates_dangling_edges() {
        let mut b = Builder::default();
        for i in 0..MAX_ITEMS {
            b.connect(point(i), point(0), Relation::Calls, vec![site(i)])
        }
        assert!(!b.graph.truncated);
        b.connect(
            point(MAX_ITEMS),
            point(0),
            Relation::Calls,
            vec![site(MAX_ITEMS)],
        );
        let g = b.finish();
        assert!(g.truncated);
        assert_eq!((g.points.len(), g.edges.len()), (MAX_ITEMS, MAX_ITEMS));
    }
}
