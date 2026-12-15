"""The displayed TLS1.2 suite reference requires the explicit tls12 feature."""
import importlib.util
from pathlib import Path
spec=importlib.util.spec_from_file_location('owned_runner',Path(__file__).with_name('run-fixtures.py'));runner=importlib.util.module_from_spec(spec);spec.loader.exec_module(runner)
runner.run('rust-no-tls12-control',runner.RUST,'set -eu\nexport CARGO_NET_OFFLINE=true CARGO_BUILD_JOBS=2 CARGO_TARGET_DIR=/tmp/target CARGO_INCREMENTAL=0\ncp -R /fixtures/rustls /tmp/fixture\ncd /tmp/fixture\nsed -i \'s/"std", "tls12"/"std"/\' Cargo.toml\ncargo test --locked --offline --no-run\n',101,'cannot find value `TLS_ECDHE_RSA_WITH_AES_128_GCM_SHA256`')
