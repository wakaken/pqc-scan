#!/usr/bin/env python3
"""Bind the final header presentation, observations and automated checks."""
import hashlib
import html
import json
import re
import shutil
import socket
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / '.agents/skills/verify-pqc-scan/scripts'))
sys.path.insert(0, str(ROOT / 'scripts'))
from verify_occurrence_html import verify_html
from evidence_identity import source_identity

OUT = ROOT / 'tasks/103/evidence/header-01'
OLD = ROOT / 'tasks/103/evidence/selective-compat-01/reports'
sha = lambda path: hashlib.sha256(path.read_bytes()).hexdigest()
load = lambda name: json.loads((OUT / name).read_text())
RISK_JA = {'quantum-vulnerable': '量子計算によるリスクあり',
           'quantum-uncertain': '要確認（実装や設定の確認が必要）',
           'quantum-safe': 'PQC方式の参照あり（対応完了の保証ではありません）',
           'non-quantum-risk': '量子計算とは別のセキュリティ上の注意点'}


def browser():
    manifest = load('reports-manifest.json')
    for name, digest in manifest['artifacts'].items():
        assert sha(OUT / name) == digest
    result = {'status': 'passed', 'manifest_sha256': sha(OUT / 'reports-manifest.json'), 'locales': {}}
    for locale in ('en', 'ja'):
        page = OUT / 'reports' / locale / 'report.html'
        current = page.read_text()
        old = (OLD / locale / 'report.html').read_text()
        report = json.loads((OLD / locale / 'report.json').read_text())
        static = verify_html(current, report)
        active = current.split('<template data-report-translation')[0]
        headers = [part.split('</summary>')[0] for part in active.split('class="rule-card"')[1:]]
        assert len(headers) == 33
        for header in headers:
            assert header.count('data-rule-help=') == 1
            assert header.index('rule-header-link') < header.index('class="sev ')
            assert re.search(r'data-rule-help="(\d+)" href="report.rules.html\?lang=' + locale + r'#rule-\1"', header)
        overviews = re.findall(r'data-occ-panel="overview".*?(?=data-occ-panel="guidance")', active, re.S)
        assert len(overviews) == 86 and all('判断の目安' not in text and 'Risk:' not in text for text in overviews)
        original_risks = {finding['finding_id']: finding['risk'] for finding in report['findings']}
        technical = re.findall(r'<section id="scan-match-([^"]+)" tabindex="-1"><h4>.*?</h4><p>.*?</p><p>(.*?)</p>', active, re.S)
        assert len(technical) == len(original_risks) and {identity for identity, _ in technical} == original_risks.keys()
        for identity, text in technical:
            risk = original_risks[identity]
            assert html.unescape(text) == ('Risk: ' + risk if locale == 'en' else '判断の目安: ' + RISK_JA[risk])
        scripts = re.findall(r'<script(?:\s[^>]*)?>(.*?)</script>', current, re.S)
        assert scripts == re.findall(r'<script(?:\s[^>]*)?>(.*?)</script>', old, re.S)
        for name in ('cbom.json', 'dependency-sbom.json'):
            assert (OUT / 'reports' / locale / name).read_bytes() == (OLD / locale / name).read_bytes()
        guide = (OUT / 'reports' / locale / 'report.rules.html').read_text()
        old_guide = (OLD / locale / 'report.rules.html').read_text()
        assert re.sub(r'<style>.*?</style>', '', guide, flags=re.S) == re.sub(r'<style>.*?</style>', '', old_guide, flags=re.S)
        interactions = load('header-interactions-' + locale + '.json')
        assert len(interactions) == 4 and {(r['id'], r['method']) for r in interactions} == {(i, m) for i in ('rule-20', 'rule-21') for m in ('click', 'Enter')}
        for row in interactions:
            assert row['open']['dialog'] and row['open']['card'] == row['before'] == row['closed']['card']
            assert not row['closed']['dialog'] and row['closed']['focusId'] == row['id']
        placement = load('risk-placement-' + locale + '.json')
        expected_risk = 'Risk: quantum-uncertain' if locale == 'en' else '判断の目安: 要確認'
        assert placement['technicalVisible'] and expected_risk in placement['technical']
        assert not re.search(r'判断の目安|Risk:', placement['overview'])
        result['locales'][locale] = {'page_sha256': sha(page), 'static_references': static, 'header_links': len(headers), 'original_risks_in_technical': len(technical), 'script_sha256': [hashlib.sha256(text.encode()).hexdigest() for text in scripts], 'actual_header_interactions': 4}
    views = load('views.json')
    assert len(views) == 8 and {(r['locale'], r['theme'], r['width']) for r in views} == {(l, t, w) for l in ('en', 'ja') for t in ('light', 'dark') for w in (1280, 390)}
    for row in views:
        assert row['width'] == row['scrollWidth'] == row['requestedWidth'] and row['height'] == 900
        assert row['adjacent'] and row['link']['right'] <= row['severity']['x'] and not row['bodyDuplicate']
    controls = load('view-controls.json')['views']
    assert {(r['lang'], r['theme'], r['width']) for r in controls} == {(r['locale'], r['theme'], r['width']) for r in views}
    for row in load('nojs.json'):
        assert row['before']['closed'] and row['before']['tabsVisible'] == 0 and all(p['visible'] for p in row['before']['panels'])
        assert 'report.rules.html' in row['after']['url'] and row['after']['target']
    assert load('stopped-port-state.json') == {'62228': False, '62225': True, '62224': True}
    offline = load('loaded-offline.json')['steps']
    assert len(offline) == 6
    for row in offline:
        if 'opened' in row:
            assert row['opened']['dialog'] and row['opened']['card'] == row['before'] == row['closed']['card']
            assert not row['closed']['dialog'] and row['closed']['focus'] == row['id']
    events = [json.loads(line) for line in (OUT / 'server.log').read_text().splitlines() if line.startswith('{')]
    for event in events:
        assert event['sha256'] == manifest['artifacts']['reports/' + event['route'].removeprefix('/nojs').lstrip('/')]
    with socket.socket() as sock:
        assert sock.connect_ex(('127.0.0.1', 62228)) == 0
    result.update(actual_user_agents=sorted({event['ua'] for event in events}), view_count=8, no_script_native_journeys=2, loaded_after_owned_server_stop=True,
                  reuse='Unchanged exact JS, references, standalone guide content (except header CSS), privacy/native/export implementation. Prior accepted copy/privacy/reference-case evidence is scoped historical support, not a fresh OS clipboard or native-ID measurement.',
                  files={p.name: sha(p) for p in OUT.iterdir() if p.suffix in ('.json', '.jpg') and p.name not in ('browser-index.json', 'final-index.json', 'documentation-final.json')})
    return result


def final():
    toggles = load('summary-toggle.json')
    assert len(toggles) == 2 and {row['locale'] for row in toggles} == {'en', 'ja'}
    for row in toggles:
        assert row['before'] != row['afterTitleClick'] and row['before'] == row['afterSummaryEnter']
    names = ['workspace-final-01', 'all-workspace-final-01', 'clippy-final-01',
             'all-clippy-final-01', 'restore-normal-final-01', 'node-final-01', 'helper-final-01', 'fmt-final-01']
    rows = []
    current = None
    for name in names:
        receipt = load(name + '.json')
        assert receipt['exit_code'] == 0 and receipt['source_unchanged']
        if current is None:
            current = source_identity(ROOT, receipt['source_after']['scopes'])
        assert current == receipt['source_before'] == receipt['source_after']
        assert receipt['log_sha256'] == sha(OUT / (name + '.log'))
        text = (OUT / (name + '.log')).read_text()
        counts = [tuple(map(int, values)) for values in re.findall(r'^test result: ok\. (\d+) passed; (\d+) failed; (\d+) ignored;', text, re.M)]
        rows.append({'name': name, 'receipt_sha256': sha(OUT / (name + '.json')), 'argv': receipt['argv'], 'configuration': receipt['configuration'], 'exit_code': 0, 'rust_totals': [sum(c[i] for c in counts) for i in range(3)] if counts else None})
    assert sha(ROOT / 'target/task095-clarity-builds/default/debug/pqc-scan') == load('reports-manifest.json')['producer_sha256']
    retained = sum(p.stat().st_size for p in (ROOT / 'tasks/103/evidence').rglob('*') if p.is_file())
    retained += sum(p.stat().st_size for n in ('ek5bjh1k', 'm0nvktk9', 't3vwcz7_', 'x6oq1643') for p in (ROOT / 'target/verification' / ('remediation-' + n)).rglob('*') if p.is_file())
    free = shutil.disk_usage(ROOT).free
    assert retained < 170 * 1024**2 and free >= 5 * 1024**3
    return {'status': 'passed', 'source': current, 'checks': rows, 'producer_sha256': load('reports-manifest.json')['producer_sha256'], 'browser_index_sha256': sha(OUT / 'browser-index.json'), 'summary_toggle_sha256': sha(OUT / 'summary-toggle.json'), 'final_right_panel_sha256': sha(OUT / 'final-right-panel.jpg'), 'retained_bytes': retained, 'budget_mib': 170, 'free_bytes': free, 'release': 'HOLD'}


if __name__ == '__main__':
    mode = sys.argv[1] if len(sys.argv) == 2 else '--browser'
    assert mode in ('--browser', '--final')
    output = OUT / ('browser-index.json' if mode == '--browser' else 'final-index.json')
    assert not output.exists(), 'Refuse evidence overwrite'
    result = browser() if mode == '--browser' else final()
    output.write_text(json.dumps(result, indent=2) + '\n')
    print(mode, 'passed')
