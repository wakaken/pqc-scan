import json
import tempfile
import sys
import unittest
from pathlib import Path
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "scripts"))
import architecture
import quality

sys.path.pop(0)


class ArchitectureTests(unittest.TestCase):
    def test_forbidden_indirect_edge_including_optional_build_but_not_dev(self):
        graph = {
            "cli": ["core"],
            "core": ["rules"],
            "report": ["core"],
            "detectors": [],
            "rules": [],
            "knowledge": [],
        }
        packages = [
            dict(
                name="pqc_scan_" + name,
                dependencies=[dict(name="pqc_scan_" + dep, kind=None) for dep in deps],
            )
            for name, deps in graph.items()
        ]
        edge = dict(name="pqc_scan_detectors", kind="dev", optional=True)
        packages[4]["dependencies"].append(edge)
        self.assertFalse(quality.dependencies(packages)[1])
        edge["kind"] = "build"
        errors = quality.dependencies(packages)[1]
        for source in ["core", "report"]:
            self.assertIn(f"pqc_scan_{source} depends on pqc_scan_detectors", errors)
        packages[-1]["dependencies"].append(edge)
        self.assertIn(
            "pqc_scan_knowledge depends on pqc_scan_detectors",
            quality.dependencies(packages)[1],
        )

    def test_metrics_include_stability_direction_and_absent_denominators(self):
        components = [
            {
                "path": f"crates/{name}/src/lib.rs",
                "traits": traits,
                "concrete": concrete,
            }
            for name, traits, concrete in [
                ("a", 1, 1),
                ("b", 0, 1),
                ("c", 0, 0),
                ("d", 0, 0),
            ]
        ]
        rows = architecture.crate_distances(
            {"a": ["b"], "b": ["c"], "c": [], "d": []}, components
        )
        self.assertEqual(rows["a"]["D"], 0.5)
        self.assertEqual(rows["b"]["I"], 0.5)
        self.assertEqual(rows["c"]["I"], 0)
        self.assertIsNone(rows["c"]["D"])
        self.assertIsNone(rows["d"]["I"])
        rows = architecture.crate_distances(
            {"a": ["b"], "b": ["c", "d"], "c": ["a"], "d": ["a"]}, components
        )
        self.assertEqual(rows["a"]["less_stable_dependencies"], ["b"])
        with self.assertRaises(ValueError):
            architecture.crate_distances({"a": []}, components)

    def test_graph_ignores_ownership_edges_and_detects_real_cycles(self):
        graph = "\n".join(
            [
                '"pqc_scan_core" -> "a" [label="uses"]',
                '"a" -> "b" [label="uses"]',
                '"b" -> "a" [label="uses"]',
                '"a" -> "pqc_scan_core" [label="owns"]',
            ]
        )
        self.assertEqual(architecture.module_cycles(graph), {"a": "a", "b": "a"})
        with self.assertRaises(ValueError):
            architecture.module_cycles("digraph {}")

    def test_missing_complexity_file_fails_closed(self):
        with (
            patch.object(architecture, "run", return_value=""),
            self.assertRaises(ValueError),
        ):
            list(architecture.complexity({"one.js": {"language": "javascript"}}))

    def test_shared_name_tracks_degree_and_locality(self):
        rows = [
            dict(path="a.rs", crate="a"),
            dict(path="a.rs", crate="a"),
            dict(path="b.rs", crate="b"),
        ]
        self.assertEqual(
            list(quality.shared_names({"key": {0, 2, 1}, "single": {0}}, rows)),
            [dict(key_digest="key", functions=3, files=2, crates=2, ids="0 1 2")],
        )

    def test_domain_io_and_test_adapter_are_distinct(self):
        try:
            import tree_sitter as ts
            import tree_sitter_rust
        except ImportError:
            self.skipTest("optional quality parser unavailable")
        parser = ts.Parser(ts.Language(tree_sitter_rust.language()))
        path = "crates/pqc_scan_core/src/domain/x.rs"
        for src in [
            b"use std::{fs as dir, path::Path};",
            b"use std::{collections::{BTreeMap, BTreeSet}, fs::File};",
            b"fn load(){std::fs::read(p);}",
            b"use std::net::TcpStream;",
        ]:
            with self.assertRaises(quality.BoundaryError):
                quality.parse(path, src, parser)
            quality.parse(
                "crates/pqc_scan_core/src/pipeline/filesystem.rs", src, parser
            )
        quality.parse(
            path,
            b'#[cfg(test)] mod tests { use std::fs; } fn name(){let s="std::fs";}',
            parser,
        )

    def test_mixed_evidence_fails(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            (root / "inventory").mkdir()
            path = root / "inventory/path.csv"
            path.write_text("other source")
            (root / "architecture.json").write_text(
                json.dumps({"hashes": {"inventory/path.csv": quality.sha(b"source")}})
            )
            with self.assertRaisesRegex(ValueError, "evidence mismatch"):
                architecture.verify_baseline(root)

    def test_cache_is_outside_source_by_default(self):
        with (
            patch.dict(architecture.os.environ, {}, clear=True),
            patch.object(architecture.subprocess, "check_output") as call,
        ):
            architecture.run("cargo")
            self.assertEqual(
                call.call_args.kwargs["env"]["CARGO_TARGET_DIR"],
                str(Path.cwd() / "target/architecture-check"),
            )

    def test_equal_spans_are_measured_without_assigning_ambiguous_ids(self):
        span = dict(path="a.js", start=1, end=1)
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            (root / "functions.csv").write_text(
                "id,kind,path,start,lines\n1,browser,a.js,1,1\n2,browser,a.js,1,1\n"
            )
            rows = [
                dict(span, scope="function", cyclomatic=c, cognitive=0) for c in (1, 3)
            ]
            matched = list(architecture.matched_functions(root, rows))
            self.assertTrue(
                all(r["cyclomatic"] is None and r["matches"] == 2 for r in matched)
            )
            self.assertEqual(architecture.covered_metrics(matched, rows), rows)
            with self.assertRaises(ValueError):
                architecture.covered_metrics(matched, rows[:1])
