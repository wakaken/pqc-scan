"""A known-incompatible FIPS TLS mode is a rejection, never an upgrade recipe."""
import importlib.util
from pathlib import Path
spec=importlib.util.spec_from_file_location('owned_runner',Path(__file__).with_name('run-fixtures.py'));runner=importlib.util.module_from_spec(spec);spec.loader.exec_module(runner)
runner.run('go-fips-on-control-v2',runner.GO,'set -eu\nexport GOTOOLCHAIN=local GOPROXY=off GOSUMDB=off GOCACHE=/tmp/gocache\ncd /fixtures/go\ngo test -c -o /tmp/after.test ./after\nsha256sum /tmp/after.test\nset +e\nGODEBUG=fips140=on /tmp/after.test -test.run "^TestConnections/hybrid-only$" -test.v\nresult=$?\nsha256sum /tmp/after.test\nexit "$result"\n',1,expected_output='no supported elliptic curves for ECDHE')
