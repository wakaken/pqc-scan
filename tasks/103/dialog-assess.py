#!/usr/bin/env python3
"""Bind current native dialog observations and final-source verification."""
import hashlib
import json
import re
import shutil
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / '.agents/skills/verify-pqc-scan/scripts'))
sys.path.insert(0, str(ROOT / 'scripts'))
from verify_occurrence_html import verify_html
from evidence_identity import source_identity

OUT = ROOT / 'tasks/103/evidence/dialog-01'
OLD = ROOT / 'tasks/103/evidence/header-01/reports'
MODEL = ROOT / 'tasks/103/evidence/selective-compat-01/reports'
sha = lambda path: hashlib.sha256(path.read_bytes()).hexdigest()
load = lambda name: json.loads((OUT / name).read_text())
squash = lambda text: re.sub(r'>\s+<', '><', text).strip()


def browser():
    manifest = load('reports-manifest.json')
    for name, digest in manifest['artifacts'].items():
        assert sha(OUT / name) == digest
    result = {'status': 'passed', 'producer_sha256': manifest['producer_sha256'], 'locales': {}}
    for locale in ('en', 'ja'):
        page = OUT / 'reports' / locale / 'report.html'
        current, old = page.read_text(), (OLD / locale / 'report.html').read_text()
        model = json.loads((MODEL / locale / 'report.json').read_text())
        static = verify_html(current, model)
        start, end = '<section class="results"', '<dialog class="rule-dialog"'
        assert current.split(start)[1].split(end)[0] == old.split(start)[1].split(end)[0]
        scripts = re.findall(r'<script(?:\s[^>]*)?>(.*?)</script>', current, re.S)
        previous = re.findall(r'<script(?:\s[^>]*)?>(.*?)</script>', old, re.S)
        assert len(scripts) == len(previous) == 2
        modified = 0
        for new_script, old_script in zip(scripts, previous):
            if 'backdropPointer' in new_script:
                modified += 1
                left, right = '  if (dialog) {', '  function openRule(link)'
                assert new_script.split(left)[0] == old_script.split(left)[0]
                assert new_script.split(right)[1] == old_script.split(right)[1]
            else:
                assert new_script == old_script
        assert modified == 1
        sections = lambda text: re.findall(r'<section class="rule-explanation"[^>]*>(.*?)</section>', text.split('<template data-rule-explanations>')[1].split('</template>')[0], re.S)
        actual, before = sections(current), sections(old)
        assert len(actual) == len(before) == 34
        for new_section, old_section in zip(actual, before):
            assert '<h3>' not in new_section and '<a ' not in new_section
            assert squash(new_section) == squash(old_section.split('<h3>')[0])
        for name in ('cbom.json', 'dependency-sbom.json'):
            assert (OUT / 'reports' / locale / name).read_bytes() == (OLD / locale / name).read_bytes()
        guide = (OUT / 'reports' / locale / 'report.rules.html').read_text()
        old_guide = (OLD / locale / 'report.rules.html').read_text()
        without_scripts = lambda text: squash(re.sub(r'<script(?:\s[^>]*)?>.*?</script>', '', text, flags=re.S))
        assert without_scripts(guide) == without_scripts(old_guide)
        result['locales'][locale] = {'page_sha256': sha(page), 'static_references': static,
            'explanations_without_footer': len(actual), 'main_result_markup_byte_equal': True,
            'controller_unchanged_outside_dialog_block': True, 'standalone_content_preserved': True}
    steps = load('interactions.json')['steps']
    expected = {'opened-individual', 'header-whitespace-click', 'body-click', 'inner-edge-padding-click',
                'selection-drag-inside-to-outside', 'drag-outside-to-inside', 'outside-closes',
                'Tab', 'Shift+Tab', 'Escape', 'Close', 'all-open', 'all-scroll', 'all-Tab', 'all-outside-closes'}
    closing = {'outside-closes', 'Escape', 'Close', 'all-outside-closes'}
    for locale in ('en', 'ja'):
        local = [row for row in steps if row['locale'] == locale]
        assert len(local) == len(expected)
        observations = {row['stage']: row for row in local}
        assert observations.keys() == expected
        for name, row in observations.items():
            state = row['state']
            assert state['open'] == (name not in closing)
            assert state['links'] == state['footerHeadings'] == 0
            assert state['card20'] and not state['card21']
            if name in ('outside-closes', 'Escape'):
                assert state['focusRule'] == 'rule-20'
            if name == 'Close':
                assert state['focusRule'] == 'rule-21'
            if name in ('Tab', 'Shift+Tab', 'all-Tab'):
                assert state['focusClose']
        assert observations['all-scroll']['state']['scrollTop'] > observations['all-open']['state']['scrollTop']
    views = load('views.json')
    assert len(views) == 8 and {(v['lang'], v['theme'], v['width']) for v in views} == {(l, t, w) for l in ('en', 'ja') for t in ('light', 'dark') for w in (1280, 390)}
    for row in views:
        assert row['width'] == row['scrollWidth'] and row['height'] == 900 and row['open']
        assert row['h3'] == row['links'] == 0 and len(row['metadata']) == 4
        assert not row['afterOutside']['open'] and row['afterOutside']['focusRule'] == 'rule-20'
    nojs = load('nojs.json')
    assert len(nojs) == 2 and {row['locale'] for row in nojs} == {'en', 'ja'}
    for row in nojs:
        assert all(p['visible'] for p in row['before']['panels'])
        assert 'report.rules.html' in row['guide']['url'] and '#rule-20' in row['guide']['backlink']
        assert row['returned']['url'].endswith('#rule-20')
    assert load('stopped-port-observation.json')['own_port_closed']
    offline = [row for row in load('loaded-offline.json')['steps'] if 'method' in row]
    assert len(offline) == 6 and {(r['locale'], r['method']) for r in offline} == {(l, m) for l in ('en', 'ja') for m in ('outside', 'Escape', 'Close')}
    for row in offline:
        assert row['before']['open'] and not row['after']['open'] and row['after']['focusRule'] == 'rule-20'
    restored = load('restored-services.json')['services']
    assert {row['port'] for row in restored} == {62230, 62228, 62225, 62224}
    for row in restored:
        assert row['status'] == 200 and row['page_sha256'] == sha(Path(row['root']) / 'ja/report.html')
    events = [json.loads(line) for line in (OUT / 'server.log').read_text().splitlines() if line.startswith('{')]
    for event in events:
        assert event['sha256'] == manifest['artifacts']['reports/' + event['route'].removeprefix('/nojs').lstrip('/')]
    assert any('Chrome/' in event['ua'] for event in events)
    result.update(actual_browser_user_agents=sorted({e['ua'] for e in events if 'Chrome/' in e['ua']}),
                  actual_interaction_stages=len(steps), layout_views=8, no_script_round_trips=2,
                  loaded_close_checks=6, selection_evidence='Native drag screenshots; read-only CUA selection API unavailable. No replacement API or synthetic browser event used.',
                  reuse='Only dialog-local JS block differs; all other controller code, complete reference/copy markup and inputs are exact. Prior native clipboard/copy/reference/privacy evidence remains scoped historical support; no fresh OS clipboard grant is claimed.',
                  files={p.name: sha(p) for p in OUT.iterdir() if p.suffix in ('.json', '.jpg') and p.name not in ('browser-index.json', 'final-index.json', 'documentation-final.json')})
    return result


def final():
    current = None
    rows = []
    for name in ('workspace-final-01', 'all-workspace-final-01', 'clippy-final-01', 'all-clippy-final-01', 'restore-normal-final-01', 'node-final-01', 'helper-final-01', 'fmt-final-01'):
        receipt = load(name + '.json')
        assert receipt['exit_code'] == 0 and receipt['source_unchanged']
        if current is None:
            current = source_identity(ROOT, receipt['source_after']['scopes'])
        assert current == receipt['source_before'] == receipt['source_after']
        assert receipt['log_sha256'] == sha(OUT / (name + '.log'))
        counts = [tuple(map(int, values)) for values in re.findall(r'^test result: ok\. (\d+) passed; (\d+) failed; (\d+) ignored;', (OUT / (name + '.log')).read_text(), re.M)]
        rows.append({'name': name, 'argv': receipt['argv'], 'configuration': receipt['configuration'], 'exit_code': 0, 'receipt_sha256': sha(OUT / (name + '.json')), 'rust_totals': [sum(c[i] for c in counts) for i in range(3)] if counts else None})
    producer = load('reports-manifest.json')['producer_sha256']
    assert sha(ROOT / 'target/task095-clarity-builds/default/debug/pqc-scan') == producer
    retained = sum(p.stat().st_size for p in (ROOT / 'tasks/103/evidence').rglob('*') if p.is_file())
    retained += sum(p.stat().st_size for n in ('ek5bjh1k', 'm0nvktk9', 't3vwcz7_', 'x6oq1643') for p in (ROOT / 'target/verification' / ('remediation-' + n)).rglob('*') if p.is_file())
    free = shutil.disk_usage(ROOT).free
    assert retained < 170 * 1024**2 and free >= 5 * 1024**3
    return {'status': 'passed', 'source': current, 'checks': rows, 'producer_sha256': producer,
            'browser_index_sha256': sha(OUT / 'browser-index.json'), 'final_dialog_image_sha256': sha(OUT / 'final-dialog-loaded.jpg'),
            'retained_bytes': retained, 'budget_mib': 170, 'free_bytes': free, 'release': 'HOLD'}


if __name__ == '__main__':
    mode = sys.argv[1] if len(sys.argv) == 2 else '--browser'
    assert mode in ('--browser', '--final')
    path = OUT / ('browser-index.json' if mode == '--browser' else 'final-index.json')
    assert not path.exists(), 'Refuse evidence overwrite'
    result = browser() if mode == '--browser' else final()
    path.write_text(json.dumps(result, indent=2) + '\n')
    print(mode, 'passed')
