"""Create an unpublishable fixture from draft and already reviewed input records.

This does not verify claims. Synthetic source authority makes the package fail
the publication gate even though records are enabled for integration exercises.
"""
import argparse
import hashlib
import json
from pathlib import Path


def create(source, destination):
    source = source.resolve(strict=True)
    destination = destination.resolve()
    if destination == source or source in destination.parents:
        raise ValueError("fixture_must_not_replace_authored_knowledge")
    if destination.exists():
        raise ValueError("fixture_destination_already_exists")
    manifest = json.loads((source / "manifest.json").read_bytes())
    files = {}
    counts = {}
    for item in manifest["files"]:
        relative = Path(item["path"])
        if relative.is_absolute() or any(p in ("", ".", "..") for p in relative.parts):
            raise ValueError("invalid_candidate_relative_path")
        path = source / item["path"]
        if path.is_symlink() or source not in path.resolve(strict=True).parents or path.stat().st_size > 4 * 1024 * 1024:
            raise ValueError("invalid_candidate_file")
        data = path.read_bytes()
        if hashlib.sha256(data).hexdigest() != item["sha256"]:
            raise ValueError("candidate_manifest_hash_mismatch")
        if item["role"] == "curated":
            records = json.loads(data)
            for record in records:
                if record["verification"] not in ("draft", "verified"):
                    raise ValueError("fixture_must_not_enable_rejected_records")
                record["verification"] = "verified"
                record["reviewed_by"] = "synthetic-integration-fixture-NOT-production-review"
                record["reviewed_at"] = manifest["reference_date"]
                kind = record["body"]["kind"]
                counts[kind] = counts.get(kind, 0) + 1
                if kind == "source":
                    record["body"]["authority"] = "synthetic_fixture"
                    record["body"]["publication_status"] = "synthetic_test_only"
            data = (json.dumps(records, ensure_ascii=False, indent=2) + "\n").encode()
        item["sha256"] = hashlib.sha256(data).hexdigest()
        files[item["path"]] = data
    manifest["data_version"] = "0.0.0"
    destination.mkdir(parents=True)
    for name, data in files.items():
        path = destination / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(data)
    (destination / "manifest.json").write_text(json.dumps(manifest, indent=2) + "\n")
    (destination / "README.md").write_text(
        "# Synthetic candidate integration fixture\n\n"
        "NOT verified knowledge. All source authorities are synthetic_fixture.\n"
        "Publication must fail. Never install or distribute this fixture.\n"
    )
    return {"candidate_counts": counts, "production_admission": False,
            "purpose": "integration only; no scientific validity or independent review asserted"}


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("source", type=Path)
    parser.add_argument("destination", type=Path)
    args = parser.parse_args()
    print(json.dumps(create(args.source, args.destination), indent=2))
