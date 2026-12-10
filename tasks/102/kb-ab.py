"""RG26: fixed owned fixture execution, then offline same-binary KB-only controls.

Never execute strings selected from a KB. The sole executable fixture is frozen
in kb-ab-plan.json before independent review. Production sources are read-only.
"""
from pathlib import Path
import copy, datetime, hashlib, json, os, subprocess, sys
R = Path(__file__).resolve().parents[2]
E = R / 'tasks/102/evidence/20261208-integrated-01'
F = E / 'kb-ab-fixture'
BINARY = R / 'target/task101-binaries/final5-default-build'
sys.path.insert(0, str(R / 'scripts'))
import evidence_identity

def sha(p): return hashlib.sha256(Path(p).read_bytes()).hexdigest()
def rawsha(b): return hashlib.sha256(b).hexdigest()
def load(p): return json.loads(Path(p).read_text())
def save(p, v):
    with Path(p).open('x') as f:
        json.dump(v, f, ensure_ascii=False, indent=2); f.write('\n')
def now(): return datetime.datetime.now(datetime.timezone.utc).isoformat()
def hashes(root):
    return {str(p.relative_to(root)): sha(p) for p in sorted(root.rglob('*')) if p.is_file()}
def guard():
    expected = load(E / 'kb-ab-plan.json')['binarySha256']
    assert sha(BINARY) == expected
    s = evidence_identity.source_identity(R)
    assert s['snapshot'] == '0bf94e8ed6efb96e8524d7b3f0a9f98034a826500f2ed4cef2b8247a4a811106', s
    return s

def fixture():
    plan = load(E / 'kb-ab-plan.json')
    review = load(E / 'kb-ab-preexecution-review.json')
    assert review['approved'] and review['planSha256'] == sha(E / 'kb-ab-plan.json')
    for n, v in plan['fixture'].items(): assert sha(F / n) == v['sha256']
    before = guard(); start = now()
    result = subprocess.run(plan['command'], input=plan['stdin'], text=True, capture_output=True, timeout=plan['timeout'])
    passed = result.returncode == 0 and all(s in result.stdout for s in plan['expected'])
    receipt = dict(kind='owned-fixed-fixture-execution', planSha256=sha(E / 'kb-ab-plan.json'),
                   independentPreexecutionReviewSha256=sha(E / 'kb-ab-preexecution-review.json'),
                   command=plan['command'], stdin=plan['stdin'], cwd=str(R), timeout=plan['timeout'],
                   startedAt=start, finishedAt=now(), exit=result.returncode, stdout=result.stdout,
                   stderr=result.stderr, fixtureHashes=hashes(F), sourceBefore=before,
                   sourceAfter=guard(), expected=plan['expected'], passed=passed)
    save(E / 'kb-ab-fixture-execution.json', receipt)
    assert passed, result.stderr
    print('Owned fixed fixture PASS', flush=True)

def recipe_digest(msg):
    b = msg['body']; f = b['fields']
    vals = [b['action_id']] + [f[k] for k in ['remediation.kind', 'example.language', 'example.before', 'example.after']]
    for prefix in ['remediation.capability.', 'remediation.migration.']:
        for k in sorted(k for k in f if k.startswith(prefix)): vals.extend([k, f[k]])
    return rawsha(json.dumps(vals, ensure_ascii=False, separators=(',', ':')).encode())

def prepare():
    assert load(E / 'kb-ab-fixture-execution.json')['passed']
    before = guard()
    manifest = load(R / 'knowledge/manifest.json')
    originals = {e['path']: (R / 'knowledge' / e['path']).read_bytes() for e in manifest['files']}
    assert all(rawsha(originals[e['path']]) == e['sha256'] for e in manifest['files'])
    a = E / 'kb-ab-a'; b = E / 'kb-ab-b'; rejected = E / 'kb-ab-stale'
    for root in [a, b, rejected]: root.mkdir()
    for name, raw in originals.items():
        p = a / name; p.parent.mkdir(parents=True, exist_ok=True); p.write_bytes(raw)
    (a / 'manifest.json').write_bytes((R / 'knowledge/manifest.json').read_bytes())
    parsed = {name: json.loads(raw) for name, raw in originals.items() if name.startswith('curated/')}
    rows = {r['id']: r for values in parsed.values() for r in values}
    oldcap = rows['cap:guidance-node259-ml-dsa-65-sign']
    cap = copy.deepcopy(oldcap); cap['id'] = 'cap:kb-ab-node-crypto-sign'
    cap['reviewed_by'] = '/root/acceptance_audit (isolated KB-only control; not production knowledge)'
    cap['reviewed_at'] = '2026-12-08'
    cap['body']['when'].append({'operator': 'equal', 'field': 'deployment.review', 'value': 'confirmed'})
    parsed['curated/capabilities/reference-java-node.yml'].append(cap)
    receipt = copy.deepcopy(rows['src:task095-execution-node-crypto-js'])
    receipt.update(id='src:kb-ab-node-crypto-js-execution', reviewed_by=cap['reviewed_by'], reviewed_at='2026-12-08')
    receipt['body'].update(publisher='pqc-scan owned fixed KB-only update fixture',
                           edition='tasks/102/evidence/20261208-integrated-01/kb-ab-fixture-execution.json',
                           retrieved_at='2026-12-08', sha256=sha(E / 'kb-ab-fixture-execution.json'),
                           uri='https://github.com/wakaken/pqc-scan#local-execution-receipt-sha256-' + sha(E / 'kb-ab-fixture-execution.json'))
    parsed['curated/sources/reference-java-node.yml'].append(receipt)
    for locale in ['en', 'ja']:
        msg = rows['action:reference-node-crypto-js-' + locale]; fields = msg['body']['fields']
        assert fields['example.before'] == (F / 'crypto-before.cjs').read_text()
        assert '// KB-only update control: provision a newly generated public key before use.\n' + fields['example.after'] == (F / 'crypto-after.cjs').read_text()
        fields['example.after'] = (F / 'crypto-after.cjs').read_text()
        fields['remediation.cautions'] += (' KB-only update control: confirm public-key provisioning.' if locale == 'en' else ' KB更新の検証用です。公開鍵の配備を確認してください。')
        fields['remediation.capability.sign'] = cap['id']
        msg['body']['steps'][1] = fields['remediation.cautions']
        msg['reviewed_by'] = cap['reviewed_by']; msg['reviewed_at'] = '2026-12-08'
        msg['evidence'] = [e for e in msg['evidence'] if not e['scope'].startswith('remediation.execution.v1:')]
        msg['evidence'].append(dict(source_ref=receipt['id'], locator=receipt['body']['edition'], scope='remediation.execution.v1:' + recipe_digest(msg)))
    changed = ['curated/capabilities/reference-java-node.yml', 'curated/sources/reference-java-node.yml', 'curated/messages/reference-java-node.yml']
    def package(root, is_stale):
        content = dict(originals)
        p = copy.deepcopy(parsed)
        if is_stale:
            for msg in p['curated/messages/reference-java-node.yml']:
                if msg['id'] in ['action:reference-node-crypto-js-en', 'action:reference-node-crypto-js-ja']:
                    msg['body']['fields']['example.after'] += '// Stale digest control; must not be selected.\n'
        for n in changed: content[n] = (json.dumps(p[n], ensure_ascii=False, indent=2) + '\n').encode()
        m = copy.deepcopy(manifest)
        for e in m['files']: e['sha256'] = rawsha(content[e['path']])
        for name, raw in content.items():
            q = root / name; q.parent.mkdir(parents=True, exist_ok=True); q.write_bytes(raw)
        (root / 'manifest.json').write_text(json.dumps(m, ensure_ascii=False, indent=2) + '\n')
    package(b, False); package(rejected, True)
    inputs = E / 'kb-ab-input'; inputs.mkdir()
    origin = R / 'tasks/101/evidence/20261208-guidance-01/focused-inputs/java-node/crypto-js'
    for p in origin.iterdir():
        assert p.is_file() and not p.is_symlink(); (inputs / p.name).write_bytes(p.read_bytes())
    save(E / 'kb-ab-package-plan.json', dict(sourceBefore=before, sourceAfter=guard(),
         changedFiles=changed, expectedNewRecords=[cap['id'], receipt['id']],
         fixtureReceiptSha256=sha(E / 'kb-ab-fixture-execution.json'),
         a=hashes(a), b=hashes(b), stale=hashes(rejected), input=hashes(inputs),
         inputOrigins={p.name:dict(path=str(p.relative_to(R)), sha256=sha(p)) for p in origin.iterdir()},
         recipeDigests={locale:recipe_digest(rows['action:reference-node-crypto-js-' + locale]) for locale in ['en','ja']},
         scope='Isolated validation/control packages only; pending independent admission before CLI drive.'))
    print('Prepared copied packages and binding; not driven', flush=True)

def drive():
    review = load(E / 'kb-ab-admission.json')
    assert review['approved'] and review['packagePlanSha256'] == sha(E / 'kb-ab-package-plan.json')
    bind = load(E / 'kb-ab-package-plan.json'); before = guard(); executions = []
    inputs = E / 'kb-ab-input'; rules = hashes(R / 'rules'); original_kb = hashes(R / 'knowledge')
    env = dict(os.environ, XDG_CACHE_HOME=str(R / 'target/task102-kb-ab-cache'))
    def run(args, name):
        start = now(); bh = sha(BINARY)
        p = subprocess.run([str(BINARY)] + [str(x) for x in args], cwd=R, env=env, text=True, capture_output=True, timeout=180)
        executions.append(dict(name=name, command=[str(BINARY)] + [str(x) for x in args], cwd=str(R),
                               environment={'XDG_CACHE_HOME': env['XDG_CACHE_HOME']}, startedAt=start,
                               finishedAt=now(), binaryBefore=bh, binaryAfter=sha(BINARY), exit=p.returncode,
                               stdout=p.stdout, stderr=p.stderr))
        save(E / ('kb-ab-command-' + name + '.json'), executions[-1])
        assert p.returncode == 0 and sha(BINARY) == bh, p.stderr
        return p
    for edition in ['a', 'b', 'stale']:
        kb = E / ('kb-ab-' + edition)
        assert hashes(kb) == bind[edition]
        run(['kb', 'validate', kb, '--publishable'], 'validate-' + edition)
        for locale in ['en', 'ja']:
            out = E / ('kb-ab-report-' + edition + '-' + locale)
            run(['scan', inputs, '--kb-dir', kb, '--rules-dir', R/'rules', '--format', 'all', '--inventory-json', '--repository-scope', 'owned-kb-ab', '--threads', '1', '--lang', locale, '--out-dir', out], 'scan-' + edition + '-' + locale)
    diff = json.loads(run(['kb', 'diff', E/'kb-ab-a', E/'kb-ab-b'], 'diff-a-b').stdout)
    def report(edition, locale='en', filename='report.json'):
        return load(E / ('kb-ab-report-' + edition + '-' + locale) / filename)
    def actions(v): return [a for f in v['findings'] for a in f.get('recommended_actions', []) if a['action_id']=='reference.node-crypto-js']
    a = report('a'); b = report('b'); stale = report('stale')
    aa = actions(a); bb = actions(b); cc = actions(stale)
    assert aa and bb and all(x['remediation']['applicability']=='conditional' for x in aa+bb)
    assert all(x['code_examples'][0]['after']==(F/'crypto-after.cjs').read_text() for x in bb)
    assert all(x['code_examples'][0]['after']!=(F/'crypto-after.cjs').read_text() for x in aa)
    assert all('KB-only update control: confirm public-key provisioning.' in x['remediation']['cautions'] for x in bb)
    assert len(bb[0]['remediation']['unresolved_conditions']) == len(aa[0]['remediation']['unresolved_conditions'])+1
    assert not any(x.get('code_examples') for x in cc), cc
    def finding_facts(v):
        v = copy.deepcopy(v); v.pop('generated_at', None)
        for f in v['findings']:
            for act in f.get('recommended_actions', []):
                if act['action_id']=='reference.node-crypto-js':
                    act.clear(); act['action_id']='reference.node-crypto-js'
        return v
    assert finding_facts(a) == finding_facts(b)
    def native(v):
        ids={o['id']:o['occurrence_key'] for o in v['observations']}
        def visit(x):
            if isinstance(x,str):return ids.get(x,x)
            if isinstance(x,list):return [visit(i) for i in x]
            if isinstance(x,dict):return {k:visit(i) for k,i in x.items()}
            return x
        v=visit(v);v['run'].pop('id');v['run'].pop('generated_at');return v
    assert native(report('a', filename='scan.inventory.v1.json'))==native(report('b',filename='scan.inventory.v1.json'))==native(report('stale',filename='scan.inventory.v1.json'))
    for n in ['cbom.json','dependency-sbom.json']:
        assert report('a',filename=n)==report('b',filename=n)==report('stale',filename=n)
    for edition in ['a','b','stale']:
        en=report(edition);ja=report(edition,'ja');en.pop('generated_at');ja.pop('generated_at');assert en==ja
    for edition in ['a','b']:
        for locale in ['en','ja']:
            p=E/('kb-ab-report-'+edition+'-'+locale)
            html=(p/'report.html').read_text();md=(p/'report.md').read_text()
            if edition=='b':
                assert 'KB-only update control: provision a newly generated public key before use.' in html+md
                assert ('KB更新の検証用です。公開鍵の配備を確認してください。' if locale=='ja' else 'KB-only update control: confirm public-key provisioning.') in html+md
            assert 'cap:kb-ab-' not in html+md and 'src:kb-ab-' not in html+md
    for edition in ['a','b','stale']:
        sarif=report(edition, filename='report.sarif')
        assert not any('fixes' in result for run in sarif['runs'] for result in run['results'])
    for act in bb:
        assert any(source['sha256']==sha(E/'kb-ab-fixture-execution.json') for source in act['remediation']['sources'])
    for n in ['action:reference-node-crypto-js-en','action:reference-node-crypto-js-ja']:
        assert n in diff['directly_affected_records']
    assert hashes(inputs)==bind['input'] and hashes(R/'rules')==rules and hashes(R/'knowledge')==original_kb
    after=guard();assert evidence_identity.same_source(before,after)
    save(E/'kb-ab-result.json',dict(status='PASS',scope='RG26 actual normal-production-binary KB-only A/B and stale-receipt rejection. Test-only copied KB; not published knowledge or deployed support.',sourceBefore=before,sourceAfter=after,binarySha256=sha(BINARY),helperSha256=sha(Path(__file__)),packagePlanSha256=sha(E/'kb-ab-package-plan.json'),admissionSha256=sha(E/'kb-ab-admission.json'),inputHashes=bind['input'],ruleHashes=rules,productionKnowledgeHashes=original_kb,commands=[x['name'] for x in executions],assertions=['after-code and localized caution updated only through KB','added unknown target condition retained, applicability conditional','unchanged complete finding/asset/detection/risk/source/assurance facts and IDs/order after excluding intended guidance','native all facts and references unchanged except run/time/observation identity','CBOM and dependency SBOM exact unchanged','ENJA machine data exact except time; localized human copy and after-code verified','new receipt/manifest/diff provenance bound; stale digest suppresses replacement code','input/rules/production KB/source/binary remain byte/identity stable'],diff=diff,outputHashes={edition+'-'+locale:hashes(E/('kb-ab-report-'+edition+'-'+locale)) for edition in ['a','b','stale'] for locale in ['en','ja']}))
    print('Same production binary KB-only A/B PASS', flush=True)

if __name__ == '__main__':
    {'fixture':fixture,'prepare':prepare,'drive':drive}[sys.argv[1]]()
