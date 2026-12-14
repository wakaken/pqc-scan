#!/usr/bin/env python3
"""Bind saved real-browser observations to canonical report/reference bytes."""
import hashlib
import json
import re
import socket
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / '.agents/skills/verify-pqc-scan/scripts'))
from verify_occurrence_html import References, verify_html

BASE = ROOT / 'tasks/103/evidence'
OUT = BASE / 'selective-browser'


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def load(name):
    return json.loads((OUT / (name + '.json')).read_text())


def assess():
    result = {'status': 'passed', 'scope': 'Saved actual CUA browser observations plus separate static byte/reference checks', 'locales': {}}
    journeys = load('discovery')
    assert len(journeys) == 42
    for locale in ('en', 'ja'):
        folder = BASE / 'selective-compat-01/reports' / locale
        html = (folder / 'report.html').read_text()
        report = json.loads((folder / 'report.json').read_text())
        static = verify_html(html, report)
        parser = References()
        parser.feed(html)
        actual = [row for row in journeys if row['locale'] == locale]
        assert len(actual) == len({row['action'] for row in actual}) == 21
        for row in actual:
            assert row['visible'] and not row['fullOpen']
            match = [e for e in parser.examples if (e['action'], e['before'], e['after']) == (row['action'], row['before'], row['after'])]
            assert match and row['hunks'] == [text for kind, text in match[0]['events'] if kind == 'hunk']
        prior = (BASE / 'followup-compat-v6/reports' / locale / 'report.html').read_text()
        assets = {}
        for tag in ('style', 'script'):
            new = re.findall(r'<' + tag + r'(?:\s[^>]*)?>(.*?)</' + tag + '>', html, re.S)
            old = re.findall(r'<' + tag + r'(?:\s[^>]*)?>(.*?)</' + tag + '>', prior, re.S)
            assert new == old, tag + ' changed; historical copy evidence no longer applies'
            assets[tag] = [hashlib.sha256(text.encode()).hexdigest() for text in new]
        assert 'class="occ-match"' not in html and 'class="migration-plan"' not in html and 'class="plan-navigation"' not in html
        result['locales'][locale] = {'page_sha256': sha(folder / 'report.html'), 'static': static, 'real_browser_distinct_actions': 21, 'full_text_and_hunks_match': True, 'unchanged_inline_assets_from_v6': assets}
    views = load('views')
    assert len(views) == 8
    for row in views:
        assert row['clientWidth'] == row['scrollWidth'] == row['targetCssWidth']
        assert row['removedElements'] == 0 and row['innerHeight'] == 900
        assert 'org.bouncycastle' in ''.join(row['source']) and '1.78.1' in ''.join(row['source'])
    result['exact_css_viewports'] = {'widths': [1280, 390], 'height': 900, 'locales': ['en', 'ja'], 'themes': ['light', 'dark'], 'horizontal_overflow': False, 'requested_widths': [1408, 429], 'note': 'Initial 1280/390 requests yielded1163/354CSS; views-initial is historical, not exact390 proof. Corrected requests verified by DOM clientWidth.'}
    assert len(load('public-sources')) == 8
    private = load('private-sources')
    assert len(private) == 6 and all(not r['canary'] and r['overviewVisible'] for r in private)
    for row in private:
        text = '\n'.join(row['source'])
        assert '[masked-' in text
        assert any(s in text for s in ('1.78.1', '4.0.0', '48.0.0'))
    nojs = load('nojs')
    assert not nojs['canary'] and nojs['tabsVisible'] == nojs['globalPlanVisible'] == 0
    assert len(nojs['panels']) == 3 and all(row['visible'] for row in nojs['panels'])
    resources = load('resources')
    assert resources['positive']['width'] == resources['positive']['height'] == 1
    assert resources['restricted']['width'] == resources['restricted']['height'] == 0 and not resources['restricted']['canary']
    controls = [json.loads(line) for line in (OUT / 'controls.log').read_text().splitlines() if line.startswith('{')]
    assert sum(row['event'] == 'trap-request' for row in controls) == 1
    for row in controls:
        if row['event'] == 'report':
            locale = row['path'].split('/')[2]
            assert row['original_sha256'] == sha(BASE / 'selective-private-01/reports' / locale / 'report.html')
    offline = load('loaded-offline')
    steps = {row['stage']: row for row in offline['steps']}
    assert steps['english-dark-filter']['lang'] == 'en' and steps['english-dark-filter']['theme'] == 'dark'
    assert not steps['public-source']['hasCanary'] and '4.0.0' in steps['public-source']['text']
    assert steps['keyboard']['panelVisible'] and steps['keyboard']['selected'] == steps['keyboard']['focus'] == 'finding-2-tab-technical'
    assert not steps['modal-closed']['dialogVisible'] and steps['modal-closed']['focusTag'] == 'A'
    ports = {}
    for port in (62224, 62225, 62226, 62227):
        with socket.socket() as sock:
            sock.settimeout(0.3)
            ports[str(port)] = sock.connect_ex(('127.0.0.1', port)) == 0
    assert ports == {'62224': True, '62225': True, '62226': False, '62227': False}
    result.update(ports=ports, actual_user_agents=sorted({row['ua'] for row in controls}), private_visits=6, public_visits=8, loaded_after_owned_server_stop=True,
                  control_scope='CSP cross-origin loopback trap and script-src none on bound private final HTML; not a global network/JS setting or a fresh OS clipboard check',
                  historical_reuse='Task101 native clipboard/manualLF and Task103v6copy observations remain their original artifacts. Unchanged exact inline JS/CSS, exact reference texts, current browser discovery and current Node tests support reuse for untouched copy behavior only; no new OS clipboard pass claimed.',
                  private_manifest_sha256=sha(BASE / 'selective-private-01/manifest.json'),
                  files={p.name: sha(p) for p in sorted(OUT.iterdir()) if p.suffix in ('.json', '.jpg', '.png') and p.name != 'index.json'})
    return result


if __name__ == '__main__':
    output = OUT / 'index.json'
    assert not output.exists(), 'Refuse historical overwrite'
    result = assess()
    output.write_text(json.dumps(result, indent=2) + '\n')
    print('Canonical browser/reference binding passed')
