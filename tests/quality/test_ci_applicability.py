"""The actual CI applicability input must remain bound to its reviewed sources."""
import copy
import json
from pathlib import Path
import re
import shutil
import tempfile
import unittest

import report

ROOT = Path(__file__).resolve().parents[2]
CURRENT = 'tests/quality/applicability-domain-20261215/assessment.json'
PREVIOUS_V061 = 'tests/quality/applicability-v061-release-20261210/assessment.json'
PREVIOUS_V06 = 'tests/quality/applicability-v06-release-20261204/assessment.json'
PREVIOUS_V05 = 'tests/quality/applicability-v05-user-docs-20261128/assessment.json'
PREVIOUS_README = 'tests/quality/applicability-v040-readme-20261123/assessment.json'
PREVIOUS_ILLUSTRATED = 'tests/quality/applicability-v040-guide-20261123/assessment.json'
PREVIOUS_V040 = 'tests/quality/applicability-v040-release-20261123/assessment.json'
PREVIOUS_V030 = 'tests/quality/applicability-v030-publication-20261117/assessment.json'
PREVIOUS_PUBLICATION = 'tests/quality/applicability-v030-docs-20261117/assessment.json'
PREVIOUS_GUIDES = 'tests/quality/applicability-054-f054-20261117/assessment.json'
PREVIOUS = 'tests/quality/applicability-document-relocation-20261114/assessment.json'
HISTORICAL = 'tests/quality/applicability-044-develop-integration/assessment.json'
CANDIDATES = {
    'public-p12-CERT_ECDSA_SIGNATURE',
    'public-p12-CERT_P12_CONTAINER',
    'public-p12-CERT_RSA_3072',
    'public-p12-CERT_RSA_SIGNATURE',
    'public-pfx-CERT_ECDSA_SIGNATURE',
    'public-pfx-CERT_P12_CONTAINER',
    'public-pfx-CERT_RSA_3072',
    'public-pfx-CERT_RSA_SIGNATURE',
    'v2-a1',
    'v2-a2',
    'v2-audit4',
    'v2-audit5',
    'v2-audit6',
    'v2-audit7',
    'x113',
    'x114',
    'x115',
    'x116',
    'x117',
    'x118',
    'x119',
    'x120',
    'x121',
    'x127',
    'x128',
    'x153',
    'x154',
    'x155',
    'x156',
}


def ci_assessment():
    paths = re.findall(r'--applicability\s+(\S+)', (ROOT/'.github/workflows/pqc-scan.yml').read_text())
    if len(paths) != 1:
        raise AssertionError('CI must select one explicit applicability assessment')
    return paths[0]


def scoped(repo, selected):
    directory = repo/'tests/quality/expanded-v2'
    data = json.loads((directory/'corpus.json').read_text())
    truth = json.loads((directory/'truth.json').read_text())
    return report.supported_scope(repo/selected, repo, directory, data, truth, [],
                                  {f['path']: f['inputFormat'] for f in data['files']},
                                  {rule: 'reviewed' for rules in data['families'].values() for rule in rules})


class CIApplicabilityTests(unittest.TestCase):
    def test_workflow_uses_current_complete_review_for_v06_retirement(self):
        selected = ci_assessment()
        self.assertEqual(selected, CURRENT)
        result = scoped(ROOT, selected)
        self.assertEqual(result['status'], 'Verified')
        self.assertTrue(result['postObservation'])
        self.assertEqual({u['id'] for u in result['excludedUnits']}, CANDIDATES)
        current = json.loads((ROOT/selected).read_text())
        bindings = (ROOT/selected).with_name('SOURCE-BINDINGS.json')
        self.assertEqual(current['contractBindings'], json.loads(bindings.read_text()))
        old = json.loads((ROOT/HISTORICAL).read_text())
        for key in ['corpusSha256', 'truthSha256', 'scope']:
            self.assertEqual(current[key], old[key])
        current_decisions = {u['id']: u['status'] for u in current['dispositions']}
        old_decisions = {u['id']: u['status'] for u in old['dispositions']}
        self.assertTrue(old_decisions.items() <= current_decisions.items())
        self.assertEqual(len(current_decisions), 29)
        with self.assertRaisesRegex(ValueError, 'binding changed'):
            scoped(ROOT, PREVIOUS_V05)
        with self.assertRaisesRegex(ValueError, 'binding changed'):
            scoped(ROOT, PREVIOUS_V06)
        with self.assertRaisesRegex(ValueError, 'binding changed'):
            scoped(ROOT, PREVIOUS_V061)

    def test_previous_readme_review_is_not_relabelled_current_after_language_expansion(self):
        with self.assertRaisesRegex(ValueError, 'binding changed'):
            scoped(ROOT, PREVIOUS_README)

    def test_previous_branch_reviews_remain_rejected_after_integration(self):
        for previous in ['tests/quality/applicability-docs-readability-20261124/assessment.json',
                         'tests/quality/applicability-v05-language-20261125/assessment.json']:
            with self.subTest(previous=previous):
                with self.assertRaisesRegex(ValueError, 'binding changed'):
                    scoped(ROOT, previous)

    def test_previous_v05_integration_review_remains_rejected_after_final_candidate(self):
        for previous in ['tests/quality/applicability-v05-integration-20261125/assessment.json',
                         'tests/quality/applicability-v05-final-20261127-bc20507d/assessment.json']:
            with self.subTest(previous=previous):
                with self.assertRaisesRegex(ValueError, 'binding changed'):
                    scoped(ROOT, previous)

    def test_historical_binding_remains_rejected_against_current_document(self):
        with self.assertRaisesRegex(ValueError, 'binding changed'):
            scoped(ROOT, HISTORICAL)

    def test_previous_ci_binding_remains_rejected_after_guide_correction(self):
        # Keep dated source guards strict; never rewrite the old reviewed hash.
        with self.assertRaisesRegex(ValueError, 'binding changed'):
            scoped(ROOT, PREVIOUS)

    def test_previous_f054_binding_is_not_relabelled_current_after_documentation_update(self):
        with self.assertRaisesRegex(ValueError, 'binding changed'):
            scoped(ROOT, PREVIOUS_GUIDES)

    def test_prepublication_binding_cannot_be_relabelled_current(self):
        with self.assertRaisesRegex(ValueError, 'binding changed'):
            scoped(ROOT, PREVIOUS_PUBLICATION)

    def test_previous_v030_publication_binding_is_not_relabelled_current(self):
        with self.assertRaisesRegex(ValueError, 'binding changed'):
            scoped(ROOT, PREVIOUS_V030)

    def test_previous_v040_binding_is_not_relabelled_current_after_count_correction(self):
        with self.assertRaisesRegex(ValueError, 'binding changed'):
            scoped(ROOT, PREVIOUS_V040)

    def test_previous_illustrated_guide_binding_is_not_relabelled_after_relocation(self):
        with self.assertRaisesRegex(ValueError, 'binding changed'):
            scoped(ROOT, PREVIOUS_ILLUSTRATED)

    def test_actual_ci_input_rejects_source_and_review_corruption(self):
        selected = ci_assessment()
        original = json.loads((ROOT/selected).read_text())
        contract_probes = {
            'contract': 'docs/user/COVERAGE.md',
            'paired_contract': 'docs/user/COVERAGE.ja.md',
            'technical_contract': 'docs/architecture/STATIC-ANALYSIS.md',
            'selection_policy': 'crates/pqc_scan_core/src/file_selection.rs',
            'walker': 'crates/pqc_scan_core/src/walker.rs',
            'detector_set': 'crates/pqc_scan_detectors/src/lib.rs',
            'certificate_parser': 'crates/pqc_scan_detectors/src/certificate_detector.rs',
        }
        mutations = [*contract_probes, 'protocol', 'corpus', 'truth', 'review_bytes',
                     'missing_review', 'same_identity', 'unresolved', 'decision', 'review_binding']
        for mutation in mutations:
            with self.subTest(mutation=mutation), tempfile.TemporaryDirectory() as temp:
                repo = Path(temp).resolve()
                folder = repo/Path(selected).parent
                shutil.copytree((ROOT/selected).parent, folder)
                directory = repo/'tests/quality/expanded-v2'; directory.mkdir(parents=True)
                for name in ['corpus.json', 'truth.json']:
                    shutil.copyfile(ROOT/'tests/quality/expanded-v2'/name, directory/name)
                for name in original['contractBindings']:
                    target = repo/name; target.parent.mkdir(parents=True, exist_ok=True)
                    shutil.copyfile(ROOT/name, target)
                manifest = copy.deepcopy(original)
                review_name = list(manifest['reviewSources'])[1]
                review_path = folder/review_name
                review = json.loads(review_path.read_text())
                if mutation in contract_probes:
                    name = contract_probes[mutation]
                    with (repo/name).open('a') as stream: stream.write('\nchanged\n')
                if mutation == 'protocol': (folder/'PROTOCOL.md').write_text('changed')
                if mutation in ['corpus', 'truth']:
                    target = directory/f'{mutation}.json'
                    changed = json.loads(target.read_text()); changed['binding_probe'] = True
                    target.write_text(json.dumps(changed))
                if mutation == 'review_bytes': review['timestampUtc'] = '2099-01-01T00:00:00Z'
                if mutation == 'missing_review': del manifest['reviewSources'][review_name]
                if mutation == 'same_identity':
                    review['reviewer'] = json.loads((folder/list(manifest['reviewSources'])[0]).read_text())['reviewer']
                if mutation == 'unresolved': review['unresolved'] = ['Scope conflict']
                if mutation == 'decision': review['dispositions'][0]['status'] = 'retained'
                if mutation == 'review_binding': review['contractBindings']['docs/user/COVERAGE.md'] = '0'*64
                if mutation in ['review_bytes', 'same_identity', 'unresolved', 'decision', 'review_binding']:
                    review_path.write_text(json.dumps(review))
                    if mutation != 'review_bytes': manifest['reviewSources'][review_name] = report.bytes_digest(review_path)
                (repo/selected).write_text(json.dumps(manifest))
                with self.assertRaises(ValueError):
                    scoped(repo, selected)
