"""Authoring operations must preserve review status and immutable upstream intake."""
import importlib.util
import json
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch
from contextlib import redirect_stdout
import io
import subprocess

SPEC = importlib.util.spec_from_file_location("knowledge_authoring", Path(__file__).resolve().parents[1] / "scripts/knowledge.py")
KB = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(KB)
FIXTURE_SPEC = importlib.util.spec_from_file_location("candidate_fixture", Path(__file__).with_name("knowledge_candidate_fixture.py"))
FIXTURE = importlib.util.module_from_spec(FIXTURE_SPEC)
FIXTURE_SPEC.loader.exec_module(FIXTURE)


class KnowledgeAuthoringTests(unittest.TestCase):
    def test_candidate_integration_fixture_retains_synthetic_authority_and_cannot_modify_source(self):
        source = Path(__file__).resolve().parents[1] / "knowledge"
        before = {p: p.read_bytes() for p in source.rglob("*") if p.is_file()}
        with tempfile.TemporaryDirectory() as directory:
            destination = Path(directory) / "fixture"
            result = FIXTURE.create(source, destination)
            self.assertFalse(result["production_admission"])
            records = [r for p in (destination/"curated").rglob("*.yml") for r in json.loads(p.read_text())]
            self.assertTrue(all(r["body"]["authority"] == "synthetic_fixture" for r in records if r["body"]["kind"] == "source"))
            self.assertTrue(all(r["reviewed_by"] == "synthetic-integration-fixture-NOT-production-review" for r in records))
            with self.assertRaises(ValueError): FIXTURE.create(source, destination)
            with self.assertRaises(ValueError): FIXTURE.create(source, source / "cannot-create")
        self.assertEqual(before, {p: p.read_bytes() for p in source.rglob("*") if p.is_file()})

    def prepare(self, root):
        (root / "curated").mkdir()
        (root / "curated/record.yml").write_text('[{"verification":"draft"}]\n')
        (root / "manifest.json").write_text(json.dumps({"data_version":"0.6.0", "upstream":{"data_path":"upstream/data.json","schema_path":"upstream/schema.json"},"files":[]}))

    def test_refresh_changes_hashes_without_granting_admission(self):
        with tempfile.TemporaryDirectory() as directory:
            root=Path(directory);self.prepare(root)
            result=KB.refresh(root)
            self.assertFalse(result["verification_promotion"])
            manifest=json.loads((root/"manifest.json").read_text())
            self.assertEqual(manifest["files"][0]["sha256"],KB.digest((root/"curated/record.yml").read_bytes()))
            self.assertEqual(json.loads((root/"curated/record.yml").read_text())[0]["verification"],"draft")
            once=(root/"manifest.json").read_bytes();KB.refresh(root)
            self.assertEqual(once,(root/"manifest.json").read_bytes())

    def test_linked_inputs_and_duplicate_manifest_keys_are_rejected(self):
        with tempfile.TemporaryDirectory() as directory:
            root=Path(directory);self.prepare(root)
            (root/"curated/link.yml").symlink_to(root/"manifest.json")
            with self.assertRaises(KB.KnowledgeError):KB.refresh(root)
            (root/"manifest.json").write_text('{"files":[],"files":[]}')
            with self.assertRaises(KB.KnowledgeError):KB.read_object(root/"manifest.json")

    def test_pin_rejects_mutable_refs_and_never_rewrites_an_existing_snapshot(self):
        with tempfile.TemporaryDirectory() as directory:
            root=Path(directory)
            with self.assertRaises(KB.KnowledgeError):KB.pin(root,"master")
            commit="a"*40;(root/"upstream/cyclonedx"/commit).mkdir(parents=True)
            with self.assertRaises(KB.KnowledgeError):KB.pin(root,commit)

    def test_explicit_validator_refreshes_derived_digest_without_promoting_records(self):
        with tempfile.TemporaryDirectory() as directory:
            root=Path(directory);self.prepare(root)
            binary=root/"pqc-test-validator";binary.touch()
            # The fixture executable is outside the authored package.
            package=root/"package";package.mkdir();self.prepare(package)
            digest="a"*64
            replies=[subprocess.CompletedProcess([],0,stdout=json.dumps({"generated_default_rules":{"compiled_sha256":digest}})),subprocess.CompletedProcess([],0)]
            output=io.StringIO()
            with patch.object(KB.subprocess,"run",side_effect=replies) as run,redirect_stdout(output):
                self.assertEqual(KB.main(["refresh-manifest",str(package),"--binary",str(binary)]),0)
            self.assertEqual(run.call_count,2)
            self.assertEqual(run.call_args_list[0].args[0][1:3],["kb","info"])
            self.assertEqual(run.call_args_list[1].args[0][1:3],["kb","validate"])
            self.assertEqual(json.loads((package/"manifest.json").read_text())["generated_rules"],digest)
            self.assertEqual(json.loads((package/"curated/record.yml").read_text())[0]["verification"],"draft")
            self.assertFalse(json.loads(output.getvalue())["verification_promotion"])

    def test_diff_distinguishes_added_removed_and_changed_files(self):
        with tempfile.TemporaryDirectory() as directory:
            root=Path(directory);a=root/"a";b=root/"b";a.mkdir();b.mkdir()
            for p,rows in [(a,[{"path":"old","sha256":"a"},{"path":"same","sha256":"a"}]),(b,[{"path":"new","sha256":"b"},{"path":"same","sha256":"b"}])]:
                (p/"manifest.json").write_text(json.dumps({"data_version":"0.6.0","files":rows}))
            result=KB.compare(a,b)
            self.assertEqual(result["added"],["new"]);self.assertEqual(result["removed"],["old"]);self.assertEqual(result["changed"],["same"])


if __name__ == "__main__":
    unittest.main()
