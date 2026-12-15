import sys
import unittest
from pathlib import Path
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "scripts"))
import js_spans

sys.path.pop(0)


class SpanTests(unittest.TestCase):
    def setUp(self):
        try:
            import tree_sitter as ts
            import tree_sitter_javascript
        except ImportError:
            self.skipTest("optional JavaScript parser unavailable")
        self.parser = ts.Parser(ts.Language(tree_sitter_javascript.language()))
        self.source = b"const a = x=>x?x:1, b=x=>x;"
        self.functions = [dict(start=1, end=1) for _ in range(2)]
        self.raw = [
            dict(start=1, end=1, scope="function", cyclomatic=c, cognitive=g)
            for c, g in ((1, 0), (2, 1))
        ]

    def test_resolves_siblings_by_span_even_if_metrics_arrive_reversed(self):
        measured = [
            dict(self.raw[0], start=2, end=3),
            dict(self.raw[1], start=1, end=2),
        ]
        with patch.object(
            js_spans.architecture, "complexity_batch", return_value=measured
        ):
            js_spans.resolve(self.source, self.parser, self.functions, self.raw)
        self.assertEqual([f["cyclomatic"] for f in self.functions], [2, 1])

    def test_nested_arrows(self):
        _, original, new = js_spans.separate(self.parser, b"const f = a=>b=>a+b;")
        self.assertEqual(len(original), 2)
        self.assertNotEqual(js_spans.span(new[0]), js_spans.span(new[1]))

    def test_changed_metrics_or_missing_spaces_do_not_publish(self):
        second = dict(self.raw[0], start=2, end=3)
        for measured in [[second], [second, dict(self.raw[0], start=1, end=2)]]:
            with (
                patch.object(
                    js_spans.architecture, "complexity_batch", return_value=measured
                ),
                self.assertRaises(ValueError),
            ):
                js_spans.resolve(self.source, self.parser, self.functions, self.raw)
        self.assertNotIn("cyclomatic", self.functions[0])

    def test_different_input_or_parser_scope_is_rejected(self):
        with self.assertRaisesRegex(ValueError, "unsupported language"):
            js_spans.checked_javascript("file.rs", "ignored")
        with (
            patch.object(js_spans.quality, "read_source", return_value=b"changed"),
            self.assertRaisesRegex(ValueError, "different source"),
        ):
            js_spans.checked_javascript("file.js", "different")
        with self.assertRaisesRegex(ValueError, "inventory count mismatch"):
            js_spans.ambiguous_paths(
                [dict(matches=2)], dict(measured_functions=1, ambiguous_function_ids=0)
            )
