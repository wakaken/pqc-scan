from cryptography.exceptions import InvalidSignature, UnsupportedAlgorithm
from cryptography.hazmat.primitives.asymmetric.mldsa import (
    MLDSA65PrivateKey, MLDSA65PublicKey,
)

message = b"owned signature migration example"
try:
    private_key = MLDSA65PrivateKey.generate()
except UnsupportedAlgorithm:
    raise SystemExit("ML-DSA-65 is unavailable in this cryptography backend")

# Provision this new public key through an authenticated channel in production.
# This in-memory transfer is only a standalone reference example.
public_bytes = private_key.public_key().public_bytes_raw()
verifier = MLDSA65PublicKey.from_public_bytes(public_bytes)
signature = private_key.sign(message)
try:
    verifier.verify(signature, message)
except InvalidSignature:
    raise SystemExit("Signature rejected")
