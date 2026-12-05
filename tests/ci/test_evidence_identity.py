"""Compact identities/references preserve drift detection without source inventories."""
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
from unittest import mock

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / 'scripts'))
sys.path.insert(0, str(Path(__file__).parent))
from evidence_identity import source_identity, same_source, reference, resolve, PRODUCT


class CompactEvidenceTests(unittest.TestCase):
    def git(self, root, *args):
        return subprocess.check_output(['git', *args], cwd=root, stderr=subprocess.DEVNULL)

    def initialize(self, root):
        self.git(root, 'init', '-q')
        self.git(root, 'config', 'user.name', 'Identity test')
        self.git(root, 'config', 'user.email', 'identity@example.invalid')
        self.git(root, 'add', '.')
        self.git(root, 'commit', '-qm', 'fixture')

    def test_product_identity_detects_each_embedded_renderer_asset_change(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            assets = [root / f'crates/pqc_scan_report/src/compact.{extension}' for extension in ('js', 'css')]
            for asset in assets:
                asset.parent.mkdir(parents=True, exist_ok=True)
                asset.write_bytes(b'original renderer asset')
            self.initialize(root)
            before = source_identity(root, PRODUCT)
            for asset in assets:
                asset.write_bytes(b'changed renderer asset')
                self.assertFalse(same_source(before, source_identity(root, PRODUCT)))
                asset.write_bytes(b'original renderer asset')
                self.assertTrue(same_source(before, source_identity(root, PRODUCT)))

    def test_clean_sources_use_git_objects_and_dirty_identity_survives_commit(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            (root/'src').mkdir()
            (root/'src/a.py').write_text('VALUE = 1\n')
            self.initialize(root)
            with mock.patch('evidence_identity.subprocess.check_output', wraps=subprocess.check_output) as calls:
                before = source_identity(root, ('src',))
            self.assertFalse(any('hash-object' in call.args[0] for call in calls.call_args_list))
            self.assertNotIn('files', before)
            self.assertFalse(before['dirty'])
            (root/'src/a.py').write_text('VALUE = 2\n')
            (root/'src/new.py').write_text('VALUE = 3\n')
            dirty = source_identity(root, ('src',))
            self.assertFalse(same_source(before, dirty))
            self.assertTrue(dirty['dirty'])
            (root/'src/new.py').write_text('VALUE = 4\n')
            self.assertFalse(same_source(dirty, source_identity(root, ('src',))))
            (root/'src/new.py').write_text('VALUE = 3\n')
            self.git(root, 'add', '.')
            self.git(root, 'commit', '-qm', 'changed')
            self.assertTrue(same_source(dirty, source_identity(root, ('src',))))
            self.git(root, 'update-index', '--assume-unchanged', 'src/a.py')
            with self.assertRaises(ValueError):
                source_identity(root, ('src',))

    def test_source_modes_deletions_and_ignored_python_modules_are_detected(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            (root/'src').mkdir()
            (root/'src/a.py').write_text('VALUE = 1\n')
            (root/'.gitignore').write_text('hidden.py\n')
            self.initialize(root)
            before = source_identity(root, ('src',), ('.py',))
            (root/'src/hidden.py').write_text('VALUE = 2\n')
            self.assertFalse(same_source(before, source_identity(root, ('src',), ('.py',))))
            (root/'src/hidden.py').unlink()
            (root/'src/a.py').unlink()
            self.assertFalse(same_source(before, source_identity(root, ('src',), ('.py',))))

    def test_ignored_rust_and_clean_tracked_symlinks_cannot_hide_source_changes(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            (root/'crates').mkdir()
            (root/'crates/lib.rs').write_text('const VALUE: u8 = 1;\n')
            (root/'.gitignore').write_text('generated.rs\n')
            self.initialize(root)
            (root/'crates/generated.rs').write_text('const GENERATED: u8 = 1;\n')
            before = source_identity(root, ('crates',))
            (root/'crates/generated.rs').write_text('const GENERATED: u8 = 2;\n')
            self.assertFalse(same_source(before, source_identity(root, ('crates',))))
            (root/'crates/link.rs').symlink_to('lib.rs')
            self.git(root, 'add', 'crates/link.rs')
            self.git(root, 'commit', '-qm', 'symlink')
            with self.assertRaisesRegex(ValueError, 'symlink'):
                source_identity(root, ('crates',))

    def test_bound_json_reference_and_legacy_inline_records(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            value = {'sourceIdentity': {'snapshot': 'receipt'}, 'binarySha256': 'b' * 64}
            (root/'environment.json').write_text(json.dumps(value))
            ref = reference(root/'environment.json', root)
            self.assertEqual(resolve(ref, root), value)
            self.assertIs(resolve(value, root), value)
            (root/'environment.json').write_text('{}')
            with self.assertRaises(ValueError):
                resolve(ref, root)
            for name in ['../outside.json', '/outside.json', 'a/../../outside.json']:
                with self.assertRaises(ValueError):
                    resolve(dict(ref, **{'$ref': name}), root)
            (root/'link.json').symlink_to('environment.json')
            with self.assertRaises(OSError):
                resolve(dict(ref, **{'$ref': 'link.json'}), root)

    def test_git_content_transforms_are_rejected_before_oid_reuse(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            (root/'crates').mkdir()
            (root/'crates/lib.rs').write_text('const VALUE: &str = "aaa";\n')
            self.initialize(root)
            for attribute in ('filter=example', 'text=auto', 'eol=lf', 'ident', 'working-tree-encoding=UTF-8'):
                (root/'.gitattributes').write_text('crates/*.rs ' + attribute + '\n')
                with self.subTest(attribute=attribute), self.assertRaisesRegex(ValueError, 'transform'):
                    source_identity(root, ('crates',))
            (root/'.gitattributes').unlink()
            self.git(root, 'config', 'core.autocrlf', 'input')
            with self.assertRaisesRegex(ValueError, 'line-ending'):
                source_identity(root, ('crates',))

    def test_source_directory_symlinks_are_rejected_even_when_file_stats_match(self):
        with tempfile.TemporaryDirectory() as temporary:
            base = Path(temporary)
            root = base/'repo'
            (root/'src').mkdir(parents=True)
            (root/'src/a.rs').write_text('const VALUE: u8 = 1;\n')
            self.initialize(root)
            (root/'src').rename(base/'moved')
            (root/'src').symlink_to(base/'moved', target_is_directory=True)
            with self.assertRaisesRegex(ValueError, 'Symlink'):
                source_identity(root, ('src',))

    def test_weak_git_stat_options_cannot_hide_same_size_source_edits(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            (root/'src').mkdir()
            source = root/'src/a.rs'
            source.write_text('const VALUE: u8 = 1;\n')
            os.utime(source, (1600000000, 1600000000))
            self.initialize(root)
            self.git(root, 'config', 'core.trustctime', 'false')
            self.git(root, 'config', 'core.checkStat', 'minimal')
            before = source_identity(root, ('src',))
            source.write_text('const VALUE: u8 = 2;\n')
            os.utime(source, (1600000000, 1600000000))
            self.assertFalse(same_source(before, source_identity(root, ('src',))))

    def test_compact_hold_policy_rejects_source_drift_before_import(self):
        # Reuse the legacy fixture without changing the archived policy format.
        from test_quality_performance_hold import CandidateControls
        controls = CandidateControls()
        with tempfile.TemporaryDirectory() as temporary:
            base = Path(temporary)
            root, policy, observer = controls.fixture(base)
            self.initialize(root)
            data = json.loads(policy.read_text())
            data.pop('sourcePins')
            data.update(schemaVersion=3, sourceIdentity=source_identity(root, data['sourceRoots'], ('.py',)),
                        identityToolSha256=hashlib.sha256((ROOT/'scripts/evidence_identity.py').read_bytes()).hexdigest())
            policy.write_text(json.dumps(data))
            result, _ = controls.invoke(base, root, policy, '--list-only')
            self.assertEqual(result.returncode, 0, result.stderr)
            observer.write_text('raise AssertionError("unreviewed import")\n')
            result, _ = controls.invoke(base, root, policy)
            self.assertNotEqual(result.returncode, 0)
            self.assertIn('source snapshot changed', result.stderr)

    def test_only_untracked_bytecode_cache_is_excluded(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            (root/'src').mkdir()
            source = root/'src/data.pyc'
            source.write_bytes(b'data1')
            self.initialize(root)
            before = source_identity(root, ('src',))
            source.write_bytes(b'data2')
            self.assertFalse(same_source(before, source_identity(root, ('src',))))
            source.write_bytes(b'data1')
            (root/'src/__pycache__').mkdir()
            (root/'src/__pycache__/generated.pyc').write_bytes(b'cache')
            self.assertTrue(same_source(before, source_identity(root, ('src',))))

    def test_new_summary_reference_and_source_identity_are_verified_by_report_reader(self):
        sys.path.insert(0, str(ROOT/'tests/quality'))
        import report
        from test_report import EvidenceTests, save
        fixture = EvidenceTests()
        fixture.setUp()
        self.addCleanup(fixture.doCleanups)
        self.initialize(fixture.repo)
        environment = dict(fixture.summary['environment'])
        for key in ('runtimeSourceBindings', 'runtimeSourceDigest', 'harnessBindings', 'harnessDigest'):
            environment.pop(key, None)
        environment.update(sourceIdentity=source_identity(fixture.repo),
                           harnessIdentity=source_identity(fixture.repo, ('tests/quality', 'benchmark', 'scripts')))
        save(fixture.baseline/'environment.json', environment)
        fixture.summary['environment'] = reference(fixture.baseline/'environment.json', fixture.baseline)
        save(fixture.baseline/'summary.json', fixture.summary)
        result = fixture.build()
        self.assertEqual(result['storageVersion'], 2)
        self.assertNotIn('environment', result)
        # Neither rehashing the environment nor changing the source can make an
        # old source receipt applicable to different implementation bytes.
        (fixture.repo/'Cargo.lock').write_text('changed source')
        with self.assertRaises(ValueError):
            fixture.build()
        (fixture.baseline/'environment.json').write_text('{}')
        with self.assertRaises(ValueError):
            fixture.build()

    def test_study_outputs_reference_one_environment_without_running_measurements(self):
        sys.path.insert(0, str(ROOT/'tests/quality'))
        from task050 import study
        from run import write_json
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            environment = {'sourceIdentity': {'kind': 'git-source-identity', 'version': 1, 'scopes': ['src'], 'suffixes': None, 'fileCount': 1, 'snapshot': 'a'*64, 'revision': 'old'}, 'binarySha256': 'b'*64, 'clockUtc': 'fixture date'}
            rows = []
            for scale in ('small', 'medium', 'large'):
                for threads in (1, 2):
                    for i in range(4):
                        rows.append(dict(name=f'{scale}-{threads}-{i}', scale=scale, threads=threads, index=i,
                            input={'files': 1, 'bytes': 10, 'sha256': 'a'*64}, wallSeconds=1, cpuSeconds=None,
                            peakRssBytes=None, exitCode=0, timedOut=False, scannedFiles=1, inputVerifiedAfter=True,
                            throughput={'filesPerSecond': 1, 'bytesPerSecond': 10},
                            outputs={name: {'semantic': 's', 'order': 'o'} for name in study.FORMATS},
                            facts={'findingIds': {'multisetDigest': 'f'}, 'assetIds': {'multisetDigest': 'a'},
                                   'occurrenceKeys': {'multisetDigest': 'k'}, 'runId': 'run', 'observationIds': {'ids': []}}))
            study.summarize(root, environment, rows, [])
            resources = json.loads((root/'resources.json').read_text())
            self.assertEqual(resolve(resources['environment'], root), environment)
            for group in resources['groups']:
                self.assertEqual(group['environment'], resources['environment'])
            self.assertNotIn('sourceIdentity', json.dumps(resources))
            self.assertEqual(resources['storageVersion'], 2)
            with self.assertRaises(ValueError):
                study.comparison(resources['groups'][0], resources['groups'][0])
            # Historical studies can be self-contained inline records without
            # a separately retained environment.json. They remain comparable.
            from task050.compare import compare_runs
            resources['environment'] = environment
            for group in resources['groups']:
                group['environment'] = environment
            write_json(root/'resources.json', resources)
            write_json(root/'samples.json', rows)
            (root/'environment.json').unlink()
            history = root/'history.json'
            write_json(history, {'environment': environment, 'benchmarks': {'small': {
                'input': rows[0]['input'], 'warmDistribution': {
                    'wallSeconds': {'max': 1}, 'peakRssBytes': {'max': None}}}}})
            compare_runs([root], root/'comparison', history)
            comparison = json.loads((root/'comparison/resources.json').read_text())
            self.assertNotIn('data', comparison['runs'][0])
            self.assertEqual(comparison['storageVersion'], 2)

    def test_oss_source_inventory_is_referenced_and_receipt_tampering_is_rejected(self):
        sys.path.insert(0, str(ROOT/'tests/quality'))
        import oss
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            source = {'sourceBindings': {'source.rs': 'a'*64}}
            receipt = root/'build.json'
            receipt.write_text(json.dumps({'source': source}))
            binding = {'path': str(receipt), 'sha256': hashlib.sha256(receipt.read_bytes()).hexdigest()}
            scanner = {'buildReceipt': binding, 'productSource': {'$ref': 'buildReceipt', 'pointer': '/source'}}
            self.assertEqual(oss.product_source(scanner), source)
            self.assertEqual(oss.product_source({'productSource': source}), source)
            self.assertNotIn('sourceBindings', json.dumps(scanner))
            receipt.write_text('{"source":{}}')
            with self.assertRaises(ValueError):
                oss.product_source(scanner)

    def test_comparison_accepts_same_source_across_commits_but_rejects_drift(self):
        sys.path.insert(0, str(ROOT/'tests/quality'))
        from task050.study import comparison
        identity = dict(kind='git-source-identity', version=1, scopes=['src'], suffixes=None,
                        fileCount=1, snapshot='a'*64, revision='old')
        before = dict(environment={'sourceIdentity': identity}, input={'files': 1},
                      configuration={'threads': 1}, warmMax={'wallSeconds': 1, 'peakRssBytes': 1})
        after = dict(before, environment={'sourceIdentity': dict(identity, revision='new')})
        self.assertTrue(comparison(before, after)['comparable'])
        after['environment']['sourceIdentity']['snapshot'] = 'b'*64
        self.assertFalse(comparison(before, after)['comparable'])


if __name__ == '__main__':
    unittest.main()
