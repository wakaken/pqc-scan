"""Fixed compiler-version/API negative controls, distinct from support bounds."""
import importlib.util
from pathlib import Path
spec=importlib.util.spec_from_file_location('owned_runner',Path(__file__).with_name('run-fixtures.py'));runner=importlib.util.module_from_spec(spec);spec.loader.exec_module(runner)
runner.run('go-compiler-version-control',runner.GO,'set -eu\nexport GOTOOLCHAIN=local GOPROXY=off GOSUMDB=off GOCACHE=/tmp/gocache\ngo version\nmkdir /tmp/example\ncd /tmp/example\nprintf "module versioncontrol\\n\\ngo 1.25.0\\n" > go.mod\ngo test ./...\n',1,'go.mod requires go >= 1.25.0')
runner.run('go-no-public-curveid-control',runner.GO,'set -eu\nexport GOTOOLCHAIN=local GOPROXY=off GOSUMDB=off GOCACHE=/tmp/gocache\nprintf \'package main\\nimport "crypto/tls"\\nfunc main(){_ = tls.ConnectionState{}.CurveID}\\n\' > /tmp/probe.go\ngo build -o /tmp/probe /tmp/probe.go\n',1,'has no field or method CurveID')
runner.run('rust-compiler-version-control',runner.RUST,'set -eu\nexport CARGO_NET_OFFLINE=true CARGO_BUILD_JOBS=2 CARGO_TARGET_DIR=/tmp/target\ncp -R /fixtures/rustls /tmp/fixture\ncd /tmp/fixture\nsed -i \'/edition =/a rust-version = "1.94"\' Cargo.toml\ncargo test --locked --offline\n',101,'requires rustc 1.94')
