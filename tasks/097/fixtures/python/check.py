"""Execute only the two fixed owned files and check observable failure behavior."""
from pathlib import Path
import json, runpy, sys
import cryptography
from cryptography.exceptions import InvalidSignature
from cryptography.hazmat.backends.openssl.backend import backend
from cryptography.hazmat.primitives.asymmetric.mldsa import MLDSA65PrivateKey, MLDSA65PublicKey

assert sys.version_info[:3] == (3, 12, 12)
assert cryptography.__version__ == "48.0.0"
assert backend.openssl_version_text().startswith("OpenSSL 4.0.0 ")
base = Path(__file__).parent
runpy.run_path(str(base / "before.py"))
v = runpy.run_path(str(base / "after.py"))
assert isinstance(v['verifier'], MLDSA65PublicKey)
assert not hasattr(v['verifier'], 'sign')
assert len(v['public_bytes']) == 1952
checks = []
for name, key, signature, message in [
    ('tampered-message', v['verifier'], v['signature'], v['message'] + b'!'),
    ('tampered-signature', v['verifier'], bytes([v['signature'][0] ^ 1]) + v['signature'][1:], v['message']),
    ('wrong-key', MLDSA65PrivateKey.generate().public_key(), v['signature'], v['message']),
    ('truncated-signature', v['verifier'], v['signature'][:-1], v['message']),
]:
    try:
        key.verify(signature, message)
    except InvalidSignature:
        checks.append(name)
    else:
        raise AssertionError(name + ' accepted')
try:
    MLDSA65PublicKey.from_public_bytes(v['public_bytes'][:-1])
except ValueError:
    checks.append('invalid-public-encoding')
else:
    raise AssertionError('invalid public encoding accepted')
print(json.dumps({'before': 'RSA-PSS sign/verify passed', 'after': 'ML-DSA-65 generation/sign/public-only verify passed', 'rejections': checks, 'python': sys.version.split()[0], 'cryptography': cryptography.__version__, 'backend': backend.openssl_version_text()}))
