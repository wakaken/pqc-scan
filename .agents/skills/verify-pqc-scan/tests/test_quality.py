import importlib.util
import json
import tempfile
import unittest
from collections import defaultdict
from pathlib import Path
from unittest.mock import patch

SCRIPT = Path(__file__).resolve().parents[1] / "scripts/quality.py"
spec = importlib.util.spec_from_file_location("quality", SCRIPT)
quality = importlib.util.module_from_spec(spec)
spec.loader.exec_module(quality)


def packages(reverse=False):
    return [
        {
            "name": "pqc_scan_" + name,
            "dependencies": [
                {"name": "pqc_scan_" + other, "kind": None} for other in deps
            ],
        }
        for name, deps in [
            ("core", ["helper"] if reverse else []),
            ("helper", ["report"]),
            ("report", ["core"]),
            ("cli", ["report"]),
        ]
    ]


class QualityTests(unittest.TestCase):
    def test_declared_direction_and_indirect_cycle(self):
        self.assertEqual(quality.dependencies(packages())[1], [])
        graph, errors = quality.dependencies(packages(True))
        self.assertIn("pqc_scan_core depends on pqc_scan_report", errors)
        self.assertTrue(any("cycle" in e.lower() for e in errors))
        self.assertEqual(graph["pqc_scan_core"], ["pqc_scan_helper"])
        with self.assertRaises(ValueError):
            quality.dependencies([])

    def test_cycle_members_exclude_neighbor(self):
        outgoing = defaultdict(set, {0: {1}, 1: {2}, 2: {0, 3}})
        incoming = defaultdict(set, {1: {0}, 2: {1}, 0: {2}, 3: {2}})
        self.assertEqual(
            quality.cycles(range(4), outgoing, incoming), {0: 0, 1: 0, 2: 0}
        )

    def test_product_and_internal_models_are_distinct(self):
        self.assertEqual(
            quality.category("crates/core/src/migration/uses/mod.rs"), "product"
        )
        self.assertEqual(
            quality.category("crates/core/src/migration/attribution.rs"), "test"
        )
        self.assertEqual(
            quality.category("crates/core/src/migration/scenarios/change.rs"), "test"
        )
        self.assertEqual(
            quality.category("crates/core/src/probe_transport.rs"), "optional"
        )
        self.assertEqual(quality.category("crates/report/src/test_scope.rs"), "product")
        self.assertEqual(quality.category("crates/report/src/view.js"), "browser")

    def test_missing_representative_test_is_a_violation(self):
        _, errors = quality.model([])
        self.assertTrue(any(e.startswith("missing product test") for e in errors))

    def test_comparison_rejects_corrupt_or_incompatible_evidence(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            prior = root / "path.csv"
            prior.write_text("unit,sha256,branches\ncore,a,2\n")
            report = dict(
                violations=[],
                method="same",
                versions={},
                files=1,
                dependencies={},
                model={},
                path_sha256=quality.sha(prior.read_bytes()),
            )
            (root / "metrics.json").write_text(json.dumps(report))
            delta = quality.compare(
                root, report, {"core": {"sha256": "b", "branches": 1}}
            )
            self.assertEqual(delta["files"][0]["branches"], -1)
            indirect = quality.compare(
                root, report, {"core": {"sha256": "a", "branches": 2, "fan_in": 1}}
            )
            self.assertEqual(indirect["files"][0]["change"], "metrics_only")
            self.assertEqual(indirect["files"][0]["fan_in"], 1)
            with self.assertRaises(ValueError):
                quality.compare(root, dict(report, method="different"), {})
            prior.write_text("unit,sha256,branches\ncore,b,2\n")
            with self.assertRaises(ValueError):
                quality.compare(root, report, {})

    def test_empty_and_broken_model_fail_measurement(self):
        with tempfile.TemporaryDirectory(dir=Path.cwd()) as tmp:
            root = Path(tmp)
            for stem in ("scenarios", "decision-tables", "domain-rules"):
                (root / (stem + ".md")).write_text("")
            with self.assertRaises(ValueError):
                quality.model([], root)

    def test_measurement_failure_never_overwrites_a_run(self):
        with tempfile.TemporaryDirectory() as tmp:
            with (
                patch("sys.argv", [str(SCRIPT), tmp]),
                self.assertRaises(FileExistsError),
            ):
                quality.main()

    def test_exit_codes_and_empty_edges(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            for status in (0, 1):
                folder = root / str(status)
                with (
                    patch("sys.argv", [str(SCRIPT), str(folder)]),
                    patch.object(
                        quality,
                        "cmd",
                        return_value=json.dumps({"packages": packages(bool(status))}),
                    ),
                    patch.object(
                        quality,
                        "sources",
                        return_value=(
                            {"p.rs": {"crate": "core"}},
                            [
                                dict(
                                    path="p.rs",
                                    crate="core",
                                    module="m",
                                    name="f",
                                    keys=set(),
                                    calls=set(),
                                    lines=1,
                                    depth=0,
                                    branches=0,
                                )
                            ],
                        ),
                    ),
                    patch.object(quality, "model", return_value=({}, [])),
                    patch.object(
                        quality.importlib.metadata, "version", return_value="test"
                    ),
                ):
                    self.assertEqual(quality.cli(), status)
                    self.assertEqual(
                        (folder / "edges.csv").read_text(), "caller,callee\n"
                    )
            with patch.object(quality, "main", side_effect=RecursionError):
                self.assertEqual(quality.cli(), 2)

    def test_test_helper_without_attribute_does_not_satisfy_link(self):
        helper = dict(
            path="crates/pqc_scan_core/tests/migration_uses.rs",
            name="regression_ambiguous_key_does_not_imply_shared_key",
            kind="test",
            rust_test=False,
        )
        message = "missing product test " + helper["name"]
        self.assertIn(message, quality.model([helper])[1])
        self.assertNotIn(message, quality.model([dict(helper, rust_test=True)])[1])

    def test_source_rejects_links_and_large_files(self):
        with tempfile.TemporaryDirectory(dir=Path.cwd()) as tmp:
            source = Path(tmp) / "unit.rs"
            source.write_bytes(b"fn f() {}")
            link = Path(tmp) / "link.rs"
            link.symlink_to(source)
            with self.assertRaises(ValueError):
                quality.read_source(link)
            with source.open("wb") as stream:
                stream.truncate(16 * 1024 * 1024 + 1)
            with self.assertRaises(ValueError):
                quality.read_source(source)
