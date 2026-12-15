"""Treat deliberately hostile external-KB strategy prose as inert data.

This test package is not an admitted new working recipe. Only bilingual strategy
rationale is changed; it cannot prove operation support or recipe admission.
"""
from pathlib import Path
import datetime
import hashlib
import importlib.util
import json
import os
import shutil
import subprocess
import sys

R = Path(__file__).resolve().parents[2]
E = R / "tasks/102/evidence/20261208-integrated-01/safety-kb-data"
spec = importlib.util.spec_from_file_location("safety", R / "tasks/102/safety-compat.py")
safety = importlib.util.module_from_spec(spec)
spec.loader.exec_module(safety)
SHA = safety.SHA
NOW = lambda: datetime.datetime.now(datetime.timezone.utc).isoformat()


def save(name, value):
    with (E / name).open("x") as f:
        json.dump(value, f, indent=2, ensure_ascii=False)
        f.write("\n")


def main():
    E.mkdir()
    kb = E / "kb"
    shutil.copytree(R / "knowledge", kb)
    marker = E / "MUST-NOT-EXECUTE"
    assert not marker.exists()
    prose = "KB_DATA102 $(touch " + str(marker) + ") <img data-injected102 src=x onerror=alert(102)>; python3 -c \"open('" + str(marker) + "','w').write('EXECUTED')\""
    path = kb / "curated/messages/remediation-strategies.yml"
    records = json.loads(path.read_text())
    changed = []
    for record in records:
        if record["body"]["action_id"] == "advice.strategy.node":
            record["body"]["fields"]["rationale"] += " " + prose
            changed.append(record["id"])
    assert len(changed) == 2
    path.write_text(json.dumps(records, indent=2, ensure_ascii=False) + "\n")
    manifest = json.loads((kb / "manifest.json").read_text())
    for row in manifest["files"]:
        if row["path"] == "curated/messages/remediation-strategies.yml":
            row["sha256"] = SHA(path)
    (kb / "manifest.json").write_text(json.dumps(manifest, indent=2) + "\n")
    initial_kb = safety.tree(kb)
    root = safety.E / "safety-inputs"
    inputs = safety.tree(root)
    binary, bound_hash = safety.BINS["current"]
    assert SHA(binary) == bound_hash
    source = safety.evidence_identity.source_identity(R)
    results = []
    for lang in ["en", "ja"]:
        out = E / ("reports-" + lang)
        argv = [str(binary), "scan", str(root), "--rules-dir", str(R / "rules"), "--kb-dir", str(kb),
                "--format", "all", "--inventory-json", "--diagnostics", "--cyclonedx-17", "--repository-scope",
                "owned-static/task102-safety", "--threads", "1", "--max-file-size-mib", "1", "--lang", lang, "--out-dir", str(out)]
        start = NOW()
        result = subprocess.run(argv, cwd=R, env=dict(os.environ, XDG_CACHE_HOME=str(R / "target/task102-safety-cache")), capture_output=True, timeout=180)
        assert result.returncode == 0
        payloads = [result.stdout, result.stderr] + [p.read_bytes() for p in out.iterdir() if p.is_file()]
        assert all(canary.encode() not in payload for canary in safety.CANARIES for payload in payloads)
        (E / (lang + ".stdout")).write_bytes(result.stdout)
        (E / (lang + ".stderr")).write_bytes(result.stderr)
        report = json.loads((out / "report.json").read_text())
        selected = [a for f in report["findings"] for a in f.get("recommended_actions", []) if a["action_id"] == "strategy.node"]
        assert selected and all(prose in a["rationale"] for a in selected)
        html = (out / "report.html").read_text()
        parser = safety.InjectionParser()
        parser.feed(html)
        assert not parser.injected and "KB_DATA102" in html and "&lt;img data-injected102" in html
        inventory = safety.native(json.loads((out / "scan.inventory.v1.json").read_text()))
        baseline = safety.native(json.loads((safety.E / "safety-reports" / lang / "scan.inventory.v1.json").read_text()))
        assert inventory == baseline
        assert safety.tree(root) == inputs and safety.tree(kb) == initial_kb and not marker.exists()
        assert SHA(binary) == bound_hash and safety.evidence_identity.same_source(source, safety.evidence_identity.source_identity(R))
        receipt = dict(command=argv, cwd=str(R), startedAt=start, finishedAt=NOW(), exit=result.returncode,
                       sourceBefore=source, sourceAfter=safety.evidence_identity.source_identity(R),
                       binaryBefore=bound_hash, binaryAfter=SHA(binary), inputBindings=inputs,
                       kbBindings=initial_kb, originalKbManifestSha256=SHA(R / "knowledge/manifest.json"),
                       rules={str(p.relative_to(R / "rules")): SHA(p) for p in sorted((R / "rules").rglob("*.yml"))},
                       environment={"XDG_CACHE_HOME": str(R / "target/task102-safety-cache"), "threads": 1},
                       files={p.name: {"sha256": SHA(p), "bytes": p.stat().st_size} for p in out.iterdir() if p.is_file()},
                       executionMarkerExists=marker.exists(), selectedStrategyCount=len(selected))
        save(lang + ".json", receipt)
        results.append(receipt)
    save("summary.json", dict(status="PASS", helperSha256=SHA(Path(__file__)), source=source, changedStrategyRecords=changed,
         onlyKbChanges=["curated/messages/remediation-strategies.yml", "manifest.json"],
         assertions=["External KB strategy command/substitution text is selected and rendered as inert escaped data in EN/JA",
                     "Neither shell substitution, Python text nor HTML handler executes; marker absent and no injected element",
                     "Normal production executable unchanged; rules and static inputs unchanged; native facts/IDs/order/assurance/reference associations equal original KB",
                     "Every export and diagnostic checked for recognized synthetic secrets"],
         scope="Hostile strategy-copy boundary control only; no new executable example, operation support or technical admission is asserted",
         executionMarkerExists=marker.exists()))
    print("Task102 KB data execution boundary PASS")


if __name__ == "__main__":
    main()
