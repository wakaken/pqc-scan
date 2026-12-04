"""Independent public-encoding oracles from FIPS 203/204/205, not Rust tables.

FIPS 203 section 8 table 3; FIPS 204 section 4 table 2;
FIPS 205 section 11 table 2. Lengths exclude ASN.1 and protocol wrappers.
https://doi.org/10.6028/NIST.FIPS.203
https://doi.org/10.6028/NIST.FIPS.204
https://doi.org/10.6028/NIST.FIPS.205
These checks do not certify implementations, deployment or overall KB accuracy.
"""
import copy
import hashlib
import json
from pathlib import Path
import unittest

ROOT = Path(__file__).resolve().parents[1]


def load_records():
    manifest = json.loads((ROOT / 'knowledge/manifest.json').read_text())
    return [record for entry in manifest['files'] if entry['role'] == 'curated'
            for record in json.loads((ROOT / 'knowledge' / entry['path']).read_text())]


def encoding_oracle():
    expected = {}
    for parameter, length in [('512', 800), ('768', 1184), ('1024', 1568)]:
        expected['ml-kem-' + parameter] = (length, None, 'key_establishment')
    for parameter, public, signature in [('44', 1312, 2420), ('65', 1952, 3309),
                                         ('87', 2592, 4627)]:
        expected['ml-dsa-' + parameter] = (public, signature, 'signature')
    for hash_name in ['sha2', 'shake']:
        for parameter, public, signature in [('128s', 32, 7856), ('128f', 32, 17088),
                                             ('192s', 48, 16224), ('192f', 48, 35664),
                                             ('256s', 64, 29792), ('256f', 64, 49856)]:
            expected['slh-dsa-' + hash_name + '-' + parameter] = (public, signature, 'signature')
    return expected


def check_oracle(records):
    errors = []
    for algorithm, (public, signature, purpose) in encoding_oracle().items():
        for property_name, value_type, value in [('public_key_bytes', 'integer', public),
                                                ('signature_bytes', 'integer', signature),
                                                ('purpose', 'text', purpose)]:
            claims = [r for r in records if r['verification'] == 'verified'
                      and r['body'].get('kind') == 'assessment'
                      and r['body'].get('subject_ref') == 'alg:' + algorithm
                      and r['body'].get('property') == property_name]
            if value is None:
                if claims:
                    errors.append((algorithm, property_name, 'KEM is not a signature scheme'))
            elif not claims or any(r['body']['value'] != {'type': value_type, 'value': value}
                                   or r['body']['when'] for r in claims):
                errors.append((algorithm, property_name, value))
    return errors


class KnowledgeSemanticOracles(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.records = load_records()

    def test_public_encodings_and_roles_match_nist_tables(self):
        self.assertEqual(check_oracle(self.records), [])

    def test_oracle_detects_a_structurally_valid_wrong_length(self):
        records = copy.deepcopy(self.records)
        claim = next(r for r in records if r['id'] == 'claim:ml-kem-512-public-key-bytes')
        claim['body']['value']['value'] = 801
        self.assertIn(('ml-kem-512', 'public_key_bytes', 800), check_oracle(records))

    def test_oracle_detects_a_kem_signature_role_mixup(self):
        records = copy.deepcopy(self.records)
        claim = next(r for r in records if r['id'] == 'claim:ml-kem-512-purpose')
        claim['body']['value']['value'] = 'signature'
        self.assertIn(('ml-kem-512', 'purpose', 'key_establishment'), check_oracle(records))

    def test_final_status_does_not_predate_publication(self):
        subjects = {'alg:' + name for name in encoding_oracle()}
        claims = [r for r in self.records if r['verification'] == 'verified'
                  and r['body']['kind'] == 'assessment'
                  and r['body']['subject_ref'] in subjects
                  and r['body']['property'] == 'standardization'
                  and r['body']['value'] == {'type': 'text', 'value': 'nist_final'}]
        self.assertEqual({r['body']['subject_ref'] for r in claims}, subjects)
        for claim in claims:
            with self.subTest(claim=claim['id']):
                self.assertIsNotNone(claim['valid_from'])
                self.assertGreaterEqual(claim['valid_from'], '2024-08-13')

    def test_quantum_exposure_keeps_independent_sha1_collision_concern(self):
        # Shor quant-ph/9508027v2; Grover quant-ph/9605043v3;
        # RFC 6194 section 4. These are scoped attack classifications.
        expected = {'rsa': 'vulnerable', 'ecdsa': 'vulnerable', 'dsa': 'vulnerable',
                    'aes-128': 'generic_search', 'sha-1': 'generic_search'}
        for algorithm, exposure in expected.items():
            claims = [r for r in self.records if r['verification'] == 'verified'
                      and r['body']['kind'] == 'assessment'
                      and r['body']['subject_ref'] == 'alg:' + algorithm
                      and r['body']['property'] == 'quantum']
            with self.subTest(algorithm=algorithm):
                self.assertTrue(claims)
                self.assertTrue(all(r['body']['value'] == {'type': 'text', 'value': exposure}
                                    for r in claims))
        concerns = [r for r in self.records if r['verification'] == 'verified'
                    and r['body']['kind'] == 'assessment'
                    and r['body']['subject_ref'] == 'alg:sha-1'
                    and r['body']['property'] == 'classical_concerns']
        self.assertTrue(any('weak_collision_resistance' in r['body']['value']['value']
                            for r in concerns))

    def test_dsa_standard_restriction_is_separate_from_scientific_weakness(self):
        # FIPS 186-5 section 4 permits verification of pre-existing signatures.
        restriction = 'nist_fips186_5_dsa_preexisting_verification_only'
        notes = [r for r in self.records if r['verification'] == 'verified'
                 and r['body']['kind'] == 'assessment'
                 and r['body']['subject_ref'] == 'alg:dsa'
                 and r['body']['property'] == 'standards_restrictions'
                 and restriction in r['body']['value']['value']]
        self.assertTrue(notes)
        for note in notes:
            self.assertIn('src:reference-f186-5', [e['source_ref'] for e in note['evidence']])
        self.assertFalse(any(r['verification'] == 'verified'
                             and r['body']['kind'] == 'assessment'
                             and r['body']['property'] == 'classical_concerns'
                             and restriction in r['body']['value']['value']
                             for r in self.records))

    def test_primary_encoding_sources_bind_retained_original_bytes(self):
        sources = {r['id']: r for r in self.records if r['body']['kind'] == 'source'}
        for source_id, name in [('src:fips203-2024', 'S203'),
                                ('src:fips204-2024', 'S204'),
                                ('src:reference-s205', 'S205')]:
            if name == 'S205':
                matches = [r for r in sources.values()
                           if r['body']['uri'].endswith('/NIST.FIPS.205.pdf')]
                self.assertEqual(len(matches), 1)
                source = matches[0]
            else:
                source = sources[source_id]
            raw = (ROOT / 'tasks/088/evidence/primary-sources' / (name + '.curl.pdf')).read_bytes()
            self.assertEqual(hashlib.sha256(raw).hexdigest(), source['body']['sha256'])
            self.assertEqual(source['body']['authority'], 'primary')
            self.assertEqual(source['body']['publication_status'], 'final')


if __name__ == '__main__':
    unittest.main()
