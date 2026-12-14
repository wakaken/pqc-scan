#!/usr/bin/env python3
"""Static reference completeness/coordinate checks, separate from browser proof."""
from collections import Counter
from html.parser import HTMLParser
import re

VOID = {'area', 'base', 'br', 'col', 'embed', 'hr', 'img', 'input', 'link', 'meta', 'param', 'source', 'track', 'wbr'}


def rust_lines(text):
    """Rust str::lines: LF or CRLF only, excluding a final empty component."""
    chunks = text.split('\n')
    for i in range(len(chunks)-1):
        if chunks[i].endswith('\r'):
            chunks[i] = chunks[i][:-1]
    if chunks[-1] == '':
        chunks.pop()
    return chunks


class References(HTMLParser):
    def __init__(self):
        super().__init__(convert_charrefs=True)
        self.template = 0
        self.stack = []
        self.examples = []
        self.current = None
        self.row = None
        self.capture = None
        self.occurrences = self.tabs = 0

    def handle_starttag(self, tag, attrs):
        attrs = dict(attrs)
        if tag == 'template':
            self.template += 1
        if self.template or tag in VOID:
            return
        self.stack.append((tag, attrs))
        depth = len(self.stack)
        if 'data-finding-id' in attrs:
            self.occurrences += 1
        if 'data-occ-tab' in attrs:
            self.tabs += 1
        if attrs.get('class') == 'reference-example':
            self.current = {'before': None, 'after': None, 'events': [], 'states': [],
                            'depth': depth, 'action': attrs.get('data-reference-action')}
            self.examples.append(self.current)
        if self.current is None:
            return
        classes = attrs.get('class', '').split()
        if 'diff-row' in classes:
            self.row = {'old': '', 'new': '', 'sign': '', 'code': '', 'depth': depth, 'numbers': 0}
        kind = ('before' if 'data-reference-before' in attrs else
                'after' if 'data-reference-after' in attrs else
                'hunk' if 'diff-hunk' in classes else
                'state' if 'diff-state' in classes else
                'number' if 'diff-number' in classes else
                'sign' if 'diff-sign' in classes else
                'code' if tag == 'code' and self.row is not None else None)
        if kind:
            assert self.capture is None, 'Unexpected nested capture'
            self.capture = [kind, depth, '']

    def handle_endtag(self, tag):
        if self.template:
            if tag == 'template':
                self.template -= 1
            return
        depth = len(self.stack)
        if self.capture and self.capture[1] == depth:
            kind, _, text = self.capture
            if kind in ('before', 'after'):
                assert self.current[kind] is None, 'Duplicated full code side'
                self.current[kind] = text
            elif kind == 'state':
                self.current['states'].append(text)
            elif kind == 'hunk':
                self.current['events'].append(('hunk', text))
            elif kind == 'number':
                self.row['old' if self.row['numbers'] == 0 else 'new'] = text
                self.row['numbers'] += 1
            else:
                self.row[kind] = text
            self.capture = None
        if self.row and self.row['depth'] == depth:
            assert self.row['numbers'] == 2, 'Missing coordinate column'
            self.current['events'].append(('row', self.row))
            self.row = None
        if self.current and self.current['depth'] == depth:
            self.current = None
        assert self.stack and self.stack[-1][0] == tag, 'Malformed reference/report nesting'
        self.stack.pop()

    def handle_data(self, data):
        if self.capture and not self.template:
            self.capture[2] += data

    def handle_startendtag(self, tag, attrs):
        pass


def verify_html(text, report):
    parser = References()
    parser.feed(text)
    expected = Counter((a['action_id'], e['before'], e['after'])
                       for f in report['findings'] for a in f.get('recommended_actions', [])
                       for e in a.get('code_examples', []))
    pairs = Counter((e['action'], e['before'], e['after']) for e in parser.examples)
    assert set(pairs) == set(expected), 'Complete reference/action associations differ'
    assert all(count <= expected[pair] for pair, count in pairs.items()), 'Duplicated reference pair'
    # Exact same actions may be shared at group level; no invented multiplicity.
    assert parser.tabs == parser.occurrences * 3, 'Occurrence tab cardinality'
    changed = 0
    for e in parser.examples:
        a, b = rust_lines(e['before']), rust_lines(e['after'])
        if not e['events']:
            assert e['states'], 'Reference comparison has no diff or explicit state'
            if e['before'] == e['after']:
                assert any('identical' in s or '同一' in s for s in e['states'])
            elif not e['before'] or not e['after']:
                assert any('unavailable' in s or '片側' in s for s in e['states'])
            elif len(e['before'].encode()) > 131072 or len(e['after'].encode()) > 131072 or len(a) > 512 or len(b) > 512:
                assert any('size limit' in s or 'サイズ上限' in s for s in e['states'])
            else:
                assert a == b and any('Line endings' in s or '改行' in s for s in e['states']), 'Changed pair is missing its diff'
            continue
        changed += 1
        reconstructed = []
        old_cursor = new_cursor = 0
        hunk = None
        used = [0, 0]
        for kind, value in e['events']:
            if kind == 'hunk':
                if hunk:
                    assert used == [hunk[1], hunk[3]], 'Hunk counts do not match rows'
                match = re.fullmatch(r'@@ -(\d+),(\d+) \+(\d+),(\d+) @@', value)
                assert match, 'Malformed unified coordinates'
                hunk = list(map(int, match.groups()))
                old, old_count, new, new_count = hunk
                old_start = old - 1 if old_count else old
                new_start = new - 1 if new_count else new
                assert old_start >= old_cursor and new_start >= new_cursor, 'Overlapping hunks'
                gap = a[old_cursor:old_start]
                assert gap == b[new_cursor:new_start], 'Omitted changed block'
                reconstructed.extend(gap)
                old_cursor, new_cursor = old_start, new_start
                used = [0, 0]
            else:
                assert hunk, 'Row outside a hunk'
                old, new, sign, line = (value[k] for k in ('old', 'new', 'sign', 'code'))
                assert (bool(old), bool(new)) == {'-': (True, False), '+': (False, True), ' ': (True, True)}[sign]
                if old:
                    assert int(old) == old_cursor + 1 and old_cursor < len(a) and a[old_cursor] == line, 'Old coordinate/text mismatch'
                    old_cursor += 1
                    used[0] += 1
                if new:
                    assert int(new) == new_cursor + 1 and new_cursor < len(b) and b[new_cursor] == line, 'New coordinate/text mismatch'
                    new_cursor += 1
                    used[1] += 1
                    reconstructed.append(line)
        assert hunk and used == [hunk[1], hunk[3]], 'Final hunk count mismatch'
        assert a[old_cursor:] == b[new_cursor:], 'Trailing changed block omitted'
        reconstructed.extend(a[old_cursor:])
        assert reconstructed == b, 'Diff does not reconstruct the complete after reference'
    return {'occurrences': parser.occurrences, 'reference_pairs': sum(pairs.values()), 'changed_pairs': changed}
