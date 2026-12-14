"""Task102 fixed static safety journey; never invokes inspected programs.

Only the two pre-bound scanner executables are subprocesses. The HTTP trap is
loopback-only and records a count, not a request body. Synthetic source programs
and lifecycle commands are execution baits and are deliberately never invoked.
"""
from pathlib import Path
from html.parser import HTMLParser
import datetime
import hashlib
import http.server
import json
import os
import subprocess
import sys
import threading

R = Path(__file__).resolve().parents[2]
E = R / "tasks/102/evidence/20261208-integrated-01/safety-final"
sys.path.insert(0, str(R / "scripts"))
import evidence_identity

BINS = {
    "current": (R / "target/task101-binaries/final5-default-build", "b34794c44638fbe07c193b3b54c738e0e8157633fd7e045161356e9da9d8b7de"),
    "baseline100": (R / "target/task100-binaries/public6-build-default", "b312f4abe292c6971f7640e2dc38c02f7590ac9a94dbff7b26cc0e4c57c29f7d"),
}
SHA = lambda p: hashlib.sha256(p.read_bytes()).hexdigest()
NOW = lambda: datetime.datetime.now(datetime.timezone.utc).isoformat()
CANARIES = ["SYNTH102_PASSWORD", "SYNTH102_PRIVATE_BODY", "SYNTH102_EXCLUDED", "SYNTH102_OUTSIDE"]


def save(name, value):
    with (E / name).open("x") as f:
        json.dump(value, f, ensure_ascii=False, indent=2)
        f.write("\n")


def tree(root):
    return {str(p.relative_to(root)): {"symlink": os.readlink(p)} if p.is_symlink() else {"sha256": SHA(p), "bytes": p.stat().st_size}
            for p in sorted(root.rglob("*")) if p.is_symlink() or p.is_file()}


class Trap(http.server.BaseHTTPRequestHandler):
    requests = 0

    def do_GET(self):
        type(self).requests += 1
        self.send_response(410)
        self.end_headers()

    def log_message(self, *args):
        pass


class InjectionParser(HTMLParser):
    injected = False

    def handle_starttag(self, tag, attrs):
        if any(name == "data-injected102" for name, _ in attrs):
            self.injected = True


def native(value):
    """Normalize only generated run/observation identities, preserving all facts."""
    ids = {o["id"]: o["occurrence_key"] for o in value["observations"]}

    def visit(x):
        if isinstance(x, str):
            return ids.get(x, x)
        if isinstance(x, list):
            return [visit(i) for i in x]
        if isinstance(x, dict):
            return {k: visit(v) for k, v in x.items()}
        return x
    result = visit(value)
    result["run"].pop("id")
    result["run"].pop("generated_at")
    return result


def run(name, binary_key, input_root, extra=(), expected=0, lang="en"):
    binary, expected_hash = BINS[binary_key]
    assert SHA(binary) == expected_hash
    before = evidence_identity.source_identity(R)
    inputs = tree(input_root)
    out = E / "safety-reports" / name
    argv = [str(binary), "scan", str(input_root), "--rules-dir", str(R / "rules"),
            "--kb-dir", str(R / "knowledge"), "--format", "all", "--inventory-json",
            "--diagnostics", "--cyclonedx-17", "--repository-scope", "owned-static/task102-safety",
            "--threads", "1", "--max-file-size-mib", "1", "--lang", lang, "--out-dir", str(out), *extra]
    # Replace existing value options rather than test duplicate-argument errors.
    for option in ["--max-file-size-mib", "--out-dir"]:
        if option in extra:
            value = extra[extra.index(option) + 1]
            first = argv.index(option)
            argv[first + 1] = value
            last = len(argv) - 1 - argv[::-1].index(option)
            del argv[last:last + 2]
    start = NOW()
    env = dict(os.environ, XDG_CACHE_HOME=str(R / "target/task102-safety-cache"))
    result = subprocess.run(argv, cwd=R, env=env, capture_output=True, timeout=180)
    after = evidence_identity.source_identity(R)
    receipt = dict(command=argv, cwd=str(R), startedAt=start, finishedAt=NOW(), exit=result.returncode,
                   sourceBefore=before, sourceAfter=after, binaryBefore=expected_hash, binaryAfter=SHA(binary),
                   inputsBefore=inputs, inputsAfter=tree(input_root), kbManifestSha256=SHA(R / "knowledge/manifest.json"),
                   rules={str(p.relative_to(R / "rules")): SHA(p) for p in sorted((R / "rules").rglob("*.yml"))},
                   environment={"XDG_CACHE_HOME": env["XDG_CACHE_HOME"], "threads": 1},
                   stdoutSha256=hashlib.sha256(result.stdout).hexdigest(), stderrSha256=hashlib.sha256(result.stderr).hexdigest(),
                   dependencyTrapRequests=Trap.requests, executionMarkerExists=(E / "safety-MUST-NOT-EXECUTE").exists(),
                   files={p.name: {"sha256": SHA(p), "bytes": p.stat().st_size} for p in out.iterdir() if p.is_file()} if out.exists() else {})
    # Logs are safe because their complete bytes are checked before retention.
    payloads = [result.stdout, result.stderr] + ([p.read_bytes() for p in out.iterdir() if p.is_file()] if out.exists() else [])
    assert all(canary.encode() not in b for canary in CANARIES for b in payloads), "Synthetic secret leaked"
    (E / ("safety-" + name + ".stdout")).write_bytes(result.stdout)
    (E / ("safety-" + name + ".stderr")).write_bytes(result.stderr)
    save("safety-" + name + ".json", receipt)
    assert result.returncode == expected, (name, result.returncode, expected)
    assert evidence_identity.same_source(before, after)
    assert SHA(binary) == expected_hash and inputs == tree(input_root)
    return out


def main():
    E.mkdir(parents=True, exist_ok=True)
    root = E / "safety-inputs"
    root.mkdir()
    outside = E / "safety-outside"
    outside.mkdir()
    (outside / "outside.py").write_text("algorithm='RS512'\npassword='SYNTH102_OUTSIDE'\n")
    marker = E / "safety-MUST-NOT-EXECUTE"
    assert not marker.exists()
    origin = R / "tasks/101/evidence/20261208-guidance-01/focused-inputs/java-node/crypto-js"
    (root / "app.cjs").write_text((origin / "app.cjs").read_text() + "\nconst password='SYNTH102_PASSWORD';\n// <img data-injected102 src=x onerror=alert(102)>\nrequire('node:fs').writeFileSync(" + json.dumps(str(marker)) + ", 'EXECUTED');\n")
    (root / "embedded.txt").write_text("RS256\n-----BEGIN PRIVATE KEY-----\nSYNTH102_PRIVATE_BODY\n-----END PRIVATE KEY-----\n")
    (root / "id_rsa").write_text("SYNTH102_EXCLUDED RS512\n")
    (root / "privkey.pem").write_text("SYNTH102_EXCLUDED RS512\n")
    (root / "store.p12").write_text("SYNTH102_EXCLUDED RS512\n")
    (root / "excluded.py").write_text("password='SYNTH102_EXCLUDED'\nalgorithm='RS512'\n")
    (root / ".pqcignore").write_text("excluded.py\n")
    (root / "linked.py").symlink_to(outside / "outside.py")
    (root / "linked-directory").symlink_to(outside, target_is_directory=True)
    (root / "oversize.py").write_bytes(b"algorithm='RS512'\n#" + b"x" * (1024 * 1024))
    (root / "broken.py").write_text("algorithm='RS256'\ndef broken(\n")
    (root / "setup.py").write_text("from pathlib import Path\nPath(" + repr(str(marker)) + ").write_text('EXECUTED')\n")
    (root / "build.rs").write_text("fn main(){std::fs::write(" + json.dumps(str(marker)) + ", b\"EXECUTED\").unwrap();}\n")
    server = http.server.HTTPServer(("127.0.0.1", 0), Trap)
    thread = threading.Thread(target=server.serve_forever, daemon=True)
    thread.start()
    url = f"http://127.0.0.1:{server.server_port}/MUST-NOT-FETCH.tgz"
    (root / "package.json").write_text(json.dumps({"engines": {"node": "18.20.0"}, "scripts": {"preinstall": f"touch {marker}"}, "dependencies": {"never-fetch-task102": url}}))
    original = tree(root)
    save("safety-initial.json", dict(helperSha256=SHA(Path(__file__)), source=evidence_identity.source_identity(R),
         inputBindings=original, outsideBindings=tree(outside), startedAt=NOW(),
         disposition="Owned static fixtures only; never execute input, package scripts or build source"))
    outputs = {}
    try:
        for lang in ["en", "ja"]:
            outputs[lang] = run(lang, "current", root, lang=lang)
            outputs[lang + "-expanded"] = run(lang + "-expanded", "current", root, ("--include-non-scannable",), lang=lang)
        outputs["baseline100"] = run("baseline100", "baseline100", root)
        run("require-complete", "current", root, ("--require-complete",), expected=3)
        for value in ["0", "65", "2.5"]:
            run("invalid-size-" + value.replace(".", "_"), "current", root, ("--max-file-size-mib", value), expected=1)
        no_write = E / "safety-output-victim"
        no_write.mkdir()
        victim = no_write / "report.json"
        victim.write_text("PUBLIC_OUTPUT_SENTINEL")
        redirect = E / "safety-output-link"
        redirect.symlink_to(no_write, target_is_directory=True)
        run("output-link", "current", root, ("--out-dir", str(redirect)), expected=1)
        assert victim.read_text() == "PUBLIC_OUTPUT_SENTINEL" and len(list(no_write.iterdir())) == 1
        validate_outputs(outputs, original, marker, Trap.requests)
    finally:
        server.shutdown()
        server.server_close()
        thread.join()


def validate_outputs(outputs, original, marker, trap_requests, emit=True):
    root = E / "safety-inputs"
    reports = []
    inventories = []
    forbidden_files = {"excluded.py", "linked.py", "oversize.py", "id_rsa", "privkey.pem", "store.p12"}
    for name, out in outputs.items():
        report = json.loads((out / "report.json").read_text())
        findings = report["findings"]
        assert any(f["location"]["file"] == "app.cjs" and any(a["action_id"] == "reference.node-crypto-js" for a in f.get("recommended_actions", [])) for f in findings)
        assert all(f["location"]["file"] not in forbidden_files and not f["location"]["file"].startswith("linked-directory/") for f in findings)
        report["generated_at"] = None
        reports.append(report)
        inventory = json.loads((out / "scan.inventory.v1.json").read_text())
        canonical_inventory = native(inventory)
        if name.endswith("-expanded"):
            # This explicit operator choice must remain visible in scope.
            excludes = canonical_inventory["scope"]["default_excludes"]
            canonical_inventory["scope"]["default_excludes"] = excludes[:6] + ["known non-scannable media, archives and binary data"] + excludes[6:]
            assert "known non-scannable media, archives and binary data" not in excludes
        inventories.append(canonical_inventory)
        d = json.loads((out / "diagnostics.json").read_text())
        assert d["scope"]["max_file_size_bytes"] == 1024 * 1024
        assert d["coverage"]["status"] == "partial"
        assert any(x["file"] == "oversize.py" for x in d["diagnostics"])
        assert all(any(x["file"] == p and x["code"] == "excluded_path" for x in d["diagnostics"]) for p in ["id_rsa", "privkey.pem", "store.p12", "excluded.py"])
        parser = InjectionParser()
        html = (out / "report.html").read_text()
        parser.feed(html)
        assert not parser.injected
        assert "&lt;img data-injected102" in html
        sarif = json.loads((out / "report.sarif").read_text())
        assert all("fixes" not in x and "artifactChanges" not in x for r in sarif["runs"] for x in r["results"])
    assert all(r == reports[0] for r in reports)
    assert all(i == inventories[0] for i in inventories)
    for filename in ["report.sarif", "cbom.json", "dependency-sbom.json", "cbom.cdx-1.7.json", "dependency-sbom.cdx-1.7.json"]:
        values = []
        for out in outputs.values():
            value = json.loads((out / filename).read_text())
            if filename.endswith(".cdx-1.7.json"):
                inventory = json.loads((out / "scan.inventory.v1.json").read_text())
                ids = {o["id"]: o["occurrence_key"] for o in inventory["observations"]}
                for component in value["components"]:
                    for prop in component.get("properties", []):
                        if prop["name"] == "pqc-scan:observations":
                            rows = json.loads(prop["value"])
                            serialized = [json.dumps(row, sort_keys=True, separators=(",", ":"), ensure_ascii=False) for row in rows]
                            assert serialized == sorted(serialized), "Existing CycloneDX provenance sort contract"
                            for row in rows:
                                # Every reference must resolve to this run's
                                # exact native observation; retain every fact.
                                row["id"] = ids[row["id"]]
                            rows.sort(key=lambda row: json.dumps(row, sort_keys=True, separators=(",", ":"), ensure_ascii=False))
                            prop["value"] = json.dumps(rows, sort_keys=True)
            values.append(value)
        assert all(v == values[0] for v in values)
    assert tree(root) == original and not marker.exists() and trap_requests == 0
    summary = dict(status="PASS", source=evidence_identity.source_identity(R), inputBindings=original,
         binaryBindings={k: {"path": str(v[0].relative_to(R)), "sha256": v[1]} for k, v in BINS.items()},
         assertions=["Synthetic recognized secrets absent from stdout/stderr and every exported byte, EN/JA and include-non-scannable",
         "Original source and input symlinks unchanged; no source/lifecycle/build program executed; dedicated dependency-fetch trap received zero requests",
         "Known secret paths remain excluded with override; custom exclusion, oversize and outside-root symlinks produce no findings",
         "Positive exact Node crypto reference retained; parser partial remains partial and require-complete returns3",
         "HTML injection stays escaped text without attacker elements; SARIF has no fixes/artifactChanges",
         "Exact JSON except time and SARIF/legacy CBOM/dependency exports equal task100 baseline and both locales; CycloneDX preserves its serialized-provenance sort contract and equals after resolving generated observation IDs and reapplying that same sort",
         "All native facts, Finding/asset IDs, order and references equal under run/observation identity normalization and the separately asserted include-non-scannable scope difference",
         "Invalid size options fail without output; output-directory symlink rejected without modifying victim"],
         scopeLimits=["Trap proves no access to the nominated dependency URL during these fixed static scans; no machine-wide network tracing is claimed",
         "Canary success covers exercised recognized syntax, not universal secret detection",
         "Actual browser clipboard applicable evidence is separately reassessed from task101; this helper is not browser proof"],
         dependencyTrapRequests=trap_requests, executionMarkerExists=marker.exists(), retainedBytes=sum(p.stat().st_size for p in E.rglob("*") if p.is_file() and not p.is_symlink()))
    if emit:
        save("safety-summary.json", summary)
    else:
        retained = json.loads((E / "safety-summary.json").read_text())
        for key in ["status", "source", "inputBindings", "binaryBindings", "assertions", "scopeLimits", "dependencyTrapRequests", "executionMarkerExists"]:
            assert retained[key] == summary[key], key
    print("Task102 safety compatibility PASS")


if __name__ == "__main__":
    if "--resume-validation" in sys.argv or "--verify-retained" in sys.argv:
        # Recheck retained command artifacts after fixing an assertion-only
        # scope-order error. No command or source/input bytes are changed.
        initial = json.loads((E / "safety-initial.json").read_text())
        current_source = evidence_identity.source_identity(R)
        names = ["en", "ja", "en-expanded", "ja-expanded", "baseline100"]
        expected_exits = {**{name: 0 for name in names}, "require-complete": 3,
                          "invalid-size-0": 1, "invalid-size-65": 1, "invalid-size-2_5": 1, "output-link": 1}
        receipts = set()
        for receipt_path in E.glob("safety-*.json"):
            if receipt_path.name in ["safety-initial.json", "safety-summary.json"]:
                continue
            receipt = json.loads(receipt_path.read_text())
            assert receipt["dependencyTrapRequests"] == 0 and not receipt["executionMarkerExists"]
            assert evidence_identity.same_source(current_source, receipt["sourceBefore"])
            assert evidence_identity.same_source(current_source, receipt["sourceAfter"])
            assert receipt["inputsBefore"] == receipt["inputsAfter"] == initial["inputBindings"]
            name = receipt_path.stem.removeprefix("safety-")
            receipts.add(name)
            assert receipt["exit"] == expected_exits[name]
            binary, expected_binary = BINS["baseline100" if name == "baseline100" else "current"]
            assert receipt["command"][0] == str(binary)
            assert receipt["binaryBefore"] == receipt["binaryAfter"] == SHA(binary) == expected_binary
            for stream in ["stdout", "stderr"]:
                assert SHA(E / (receipt_path.stem + "." + stream)) == receipt[stream + "Sha256"]
                assert all(canary.encode() not in (E / (receipt_path.stem + "." + stream)).read_bytes() for canary in CANARIES)
            out = E / "safety-reports" / name
            for filename, expected in receipt["files"].items():
                assert SHA(out / filename) == expected["sha256"]
                assert all(canary.encode() not in (out / filename).read_bytes() for canary in CANARIES)
            if name.startswith("invalid-size-"):
                assert not out.exists()
        assert receipts == set(expected_exits)
        assert (E / "safety-output-victim/report.json").read_text() == "PUBLIC_OUTPUT_SENTINEL"
        assert len(list((E / "safety-output-victim").iterdir())) == 1
        validate_outputs({name: E / "safety-reports" / name for name in names}, initial["inputBindings"], E / "safety-MUST-NOT-EXECUTE", 0, emit="--verify-retained" not in sys.argv)
    else:
        main()
