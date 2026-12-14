"""Positive and mutation controls for the static diff/copy verifier."""
import html
import importlib.util
from pathlib import Path
import unittest

path = Path(__file__).resolve().parents[1] / 'scripts/verify_occurrence_html.py'
spec = importlib.util.spec_from_file_location('occurrence_html', path)
module = importlib.util.module_from_spec(spec)
spec.loader.exec_module(module)


def fixture():
    before, after = 'a\nb\n', 'a\nx\nb\n'
    report = {'findings': [{'recommended_actions': [{'action_id': 'reference.test', 'code_examples': [{'before': before, 'after': after}]}]}]}
    text = '<details data-finding-id="f">' + '<button data-occ-tab="x"></button>' * 3
    text += '<div class="reference-example" data-reference-action="reference.test"><div class="diff-hunk">@@ -1,2 +1,3 @@</div>'
    for old, new, sign, code in [('1', '1', ' ', 'a'), ('', '2', '+', 'x'), ('2', '3', ' ', 'b')]:
        text += f'<div class="diff-row diff-context"><span class="diff-number">{old}</span><span class="diff-number">{new}</span><span class="diff-sign">{sign}</span><code>{code}</code></div>'
    text += f'<pre data-reference-before><code>{html.escape(before)}</code></pre><pre data-reference-after><code>{html.escape(after)}</code></pre></div></details>'
    return text, report


class HtmlContracts(unittest.TestCase):
    def test_rust_line_boundaries_preserve_unicode_and_lone_cr(self):
        self.assertEqual(module.rust_lines('a\r\nb\rc\u2028d\n'), ['a', 'b\rc\u2028d'])
        self.assertEqual(module.rust_lines('a\r'), ['a\r'])
        self.assertEqual(module.rust_lines(''), [])
        text, report = fixture()
        for marker in ['\u2028', '\u2029', '\r', '\x85']:
            altered = text.replace('>a</code>', '>a'+marker+'z</code>').replace('>a\nb\n</code>', '>a'+marker+'z\nb\n</code>').replace('>a\nx\nb\n</code>', '>a'+marker+'z\nx\nb\n</code>')
            changed_report = {'findings': [{'recommended_actions': [{'action_id': 'reference.test', 'code_examples': [{'before': 'a'+marker+'z\nb\n', 'after': 'a'+marker+'z\nx\nb\n'}]}]}]}
            module.verify_html(altered, changed_report)

    def test_exact_pair_and_changes_pass(self):
        text, report = fixture()
        result = module.verify_html(text, report)
        self.assertEqual(result, {'occurrences': 1, 'reference_pairs': 1, 'changed_pairs': 1})

    def test_lost_terminal_lf_fails(self):
        text, report = fixture()
        with self.assertRaises(AssertionError):
            module.verify_html(text.replace('x\nb\n</code>', 'x\nb</code>'), report)

    def test_wrong_coordinate_fails(self):
        text, report = fixture()
        with self.assertRaises(AssertionError):
            module.verify_html(text.replace('diff-number">3</span>', 'diff-number">4</span>'), report)

    def test_removed_whole_diff_fails(self):
        text, report = fixture()
        a = text.index('<div class="diff-hunk">')
        b = text.index('<pre data-reference-before>')
        with self.assertRaises(AssertionError):
            module.verify_html(text[:a]+text[b:], report)

    def test_wrong_hunk_header_and_wrong_action_fail(self):
        text, report = fixture()
        for wrong in [text.replace('@@ -1,2 +1,3 @@', '@@ -1,1 +1,3 @@'),
                      text.replace('data-reference-action="reference.test"', 'data-reference-action="reference.wrong"')]:
            with self.assertRaises(AssertionError):
                module.verify_html(wrong, report)

    def test_omitted_changed_row_fails(self):
        text, report = fixture()
        start = text.index('<div class="diff-row', text.index('<div class="diff-row')+1)
        end = text.index('</div>', start)+len('</div>')
        with self.assertRaises(AssertionError):
            module.verify_html(text[:start]+text[end:], report)
