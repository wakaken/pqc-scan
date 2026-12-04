#!/usr/bin/env python3
"""Explicit KB authoring operations; never promote assertions or update at scan time."""

import argparse
import hashlib
import json
from pathlib import Path
import re
import subprocess
import urllib.request


class KnowledgeError(Exception):
    """A bounded authoring error, with no fetched payload in its message."""


def digest(data):
    return hashlib.sha256(data).hexdigest()


def read_object(path):
    def unique(pairs):
        value = {}
        for key, item in pairs:
            if key in value:
                raise KnowledgeError("duplicate_json_key")
            value[key] = item
        return value

    if path.is_symlink() or not path.is_file() or path.stat().st_size > 4 * 1024 * 1024:
        raise KnowledgeError("invalid_authoring_file")
    return json.loads(path.read_text(encoding="utf-8"), object_pairs_hook=unique)


def dump(path, value):
    if path.is_symlink():
        raise KnowledgeError("linked_authoring_destination")
    path.write_text(json.dumps(value, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")


def refresh(root):
    root = root.resolve(strict=True)
    path = root / "manifest.json"
    manifest = read_object(path)
    files = []
    upstream = manifest["upstream"]
    for item in sorted(root.rglob("*")):
        if item.is_symlink():
            raise KnowledgeError("linked_authoring_input")
        if not item.is_file() or item == path:
            continue
        relative = item.relative_to(root).as_posix()
        parts = item.relative_to(root).parts
        if len(parts) >= 4 and parts[:2] == ("upstream", "cyclonedx") and parts[2] != upstream.get("commit"):
            if re.fullmatch("[0-9a-f]{40}", parts[2]):
                continue  # Retained acquisition, not the manifest-selected runtime snapshot.
            raise KnowledgeError("invalid_upstream_snapshot_directory")
        if relative == upstream["data_path"]:
            role = "upstream_data"
        elif relative == upstream["schema_path"]:
            role = "upstream_schema"
        elif relative.startswith("curated/") and item.suffix in (".yml", ".yaml"):
            role = "curated"
        elif relative.startswith("schemas/") and item.suffix == ".json":
            role = "schema"
        elif relative.startswith("upstream/") and item.name in ("LICENSE", "NOTICE"):
            role = "license"
        elif item.name == "README.md":
            continue
        else:
            raise KnowledgeError("unclassified_authoring_file")
        if item.stat().st_size > 4 * 1024 * 1024:
            raise KnowledgeError("authoring_file_limit")
        files.append({"path": relative, "sha256": digest(item.read_bytes()), "role": role})
    manifest["files"] = files
    dump(path, manifest)
    return {"files": len(files), "verification_promotion": False}


def pin(root, commit):
    if not re.fullmatch("[0-9a-f]{40}", commit):
        raise KnowledgeError("exact_upstream_commit_required")
    root = root.resolve(strict=True)
    relative = Path("upstream/cyclonedx") / commit
    destination = root / relative
    # New immutable intake only; an existing acquisition is never overwritten.
    if destination.exists():
        raise KnowledgeError("upstream_snapshot_already_present")
    payloads = []
    for path in ("schema/cryptography-defs.json", "schema/cryptography-defs.schema.json", "LICENSE"):
        url = f"https://raw.githubusercontent.com/CycloneDX/specification/{commit}/{path}"
        request = urllib.request.Request(url, headers={"User-Agent": "pqc-scan-knowledge-authoring/0.6"})
        with urllib.request.urlopen(request, timeout=30) as response:
            data = response.read(4 * 1024 * 1024 + 1)
        if len(data) > 4 * 1024 * 1024:
            raise KnowledgeError("upstream_file_limit")
        if path.endswith(".json"):
            json.loads(data)
        payloads.append((Path(path).name, url, data))
    destination.mkdir(parents=True, exist_ok=False)
    for name, _, data in payloads:
        (destination / name).write_bytes(data)
    return {
        "commit": commit,
        "files": [{"path": str(relative / name), "uri": url, "sha256": digest(data)} for name, url, data in payloads],
        "selected": False,
        "verification_promotion": False,
    }


def compare(before, after):
    a = read_object(before / "manifest.json")
    b = read_object(after / "manifest.json")
    old = {f["path"]: f["sha256"] for f in a["files"]}
    new = {f["path"]: f["sha256"] for f in b["files"]}
    return {
        "before_data_version": a["data_version"],
        "after_data_version": b["data_version"],
        "before_assessment_catalog_version": a.get("assessment_catalog_version"),
        "after_assessment_catalog_version": b.get("assessment_catalog_version"),
        "added": sorted(new.keys() - old.keys()),
        "removed": sorted(old.keys() - new.keys()),
        "changed": sorted(p for p in old.keys() & new.keys() if old[p] != new[p]),
        "scope": "declared file diff; not semantic approval or source verification",
    }


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(dest="command", required=True)
    update = commands.add_parser("refresh-manifest")
    update.add_argument("root", type=Path)
    update.add_argument("--binary", type=Path, help="Run this explicit local pqc-scan validator after refreshing")
    intake = commands.add_parser("pin-cyclonedx")
    intake.add_argument("root", type=Path)
    intake.add_argument("--commit", required=True)
    diff = commands.add_parser("diff")
    diff.add_argument("before", type=Path)
    diff.add_argument("after", type=Path)
    args = parser.parse_args(argv)
    try:
        if args.command == "refresh-manifest":
            result = refresh(args.root)
            if args.binary:
                binary = str(args.binary.resolve(strict=True))
                root = args.root.resolve(strict=True)
                info = json.loads(subprocess.run([binary, "kb", "info", "--kb-dir", str(root)], check=True, capture_output=True, text=True).stdout)
                compiled = info["generated_default_rules"]["compiled_sha256"]
                if compiled is not None:
                    manifest = read_object(root / "manifest.json")
                    manifest["generated_rules"] = compiled
                    dump(root / "manifest.json", manifest)
                subprocess.run([binary, "kb", "validate", str(root)], check=True, stdout=subprocess.DEVNULL)
                result["structural_validation"] = "passed"
                result["generated_rules_digest_refreshed"] = compiled is not None
        elif args.command == "pin-cyclonedx":
            result = pin(args.root, args.commit)
        else:
            result = compare(args.before, args.after)
        print(json.dumps(result, indent=2))
        return 0
    except (KnowledgeError, OSError, ValueError, KeyError, subprocess.CalledProcessError):
        parser.exit(1, "knowledge_authoring_failed; inspect the local inputs and retained source receipts\n")


if __name__ == "__main__":
    main()
