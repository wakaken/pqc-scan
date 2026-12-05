#!/usr/bin/env bash
set -euo pipefail

# Run these controls before expensive checks; ListedOnly is never a suite pass.
python3 -B scripts/quality-with-performance-held.py --repo . \
  --out-dir target/ci-evidence/preflight/inventory --list-only
python3 -I -B tests/ci/test_quality_performance_hold.py
python3 -I -B tests/ci/test_evidence_identity.py
python3 -B -m unittest discover -s tests/quality -p test_evidence.py -v
python3 -B -m unittest discover -s tests/quality -p test_ci053.py -v
python3 -B -m unittest discover -s tests/quality -p test_temporal_ci_artifacts.py -v
python3 -B tests/quality/report.py \
  --evidence-catalog docs/quality/EVIDENCE-CATALOG.json \
  --out-dir target/ci-evidence/preflight/catalog
node --test tests/ci/*.test.cjs
