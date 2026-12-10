"""True source-built cryptography48/OpenSSL3.0 negative environment only."""
import cryptography, runpy
from pathlib import Path
from cryptography.exceptions import UnsupportedAlgorithm
from cryptography.hazmat.backends.openssl.backend import backend
from cryptography.hazmat.primitives.asymmetric.mldsa import MLDSA65PrivateKey
assert cryptography.__version__ == '48.0.0'
assert backend.openssl_version_text().startswith('OpenSSL 3.0.')
assert not backend.mldsa_supported()
try:
    MLDSA65PrivateKey.generate()
except UnsupportedAlgorithm:
    print('actual OpenSSL3.0 backend: UnsupportedAlgorithm (not invalid encoding)')
else:
    raise AssertionError('unsupported backend generated ML-DSA')
try:
    runpy.run_path(str(Path(__file__).with_name('after.py')))
except SystemExit as e:
    assert str(e) == 'ML-DSA-65 is unavailable in this cryptography backend'
    print('displayed After: unsupported backend rejected before signing; no positive counted')
else:
    raise AssertionError('displayed After did not reject unsupported backend')
