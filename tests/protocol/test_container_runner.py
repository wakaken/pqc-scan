"""Independent filesystem and real cgroup enforcement checks."""
import importlib.util
import io
import json
import os
from pathlib import Path
import subprocess
import tarfile
import tempfile
import unittest

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location('container_runner', HERE / 'container_runner.py')
runner = importlib.util.module_from_spec(spec)
spec.loader.exec_module(runner)


def archive(name, kind=None, data=b'public result'):
    stream = io.BytesIO()
    with tarfile.open(fileobj=stream, mode='w') as tar:
        entry = tarfile.TarInfo(name)
        if kind is not None:
            entry.type = kind
            entry.linkname = '/outside'
        else:
            entry.size = len(data)
        tar.addfile(entry, io.BytesIO(data) if kind is None else None)
    return stream.getvalue()


class HostBoundaryTests(unittest.TestCase):
    def test_snapshot_retains_bundled_knowledge_with_hashes_and_rejects_links(self):
        import hashlib
        with tempfile.TemporaryDirectory() as temp:
            base = Path(temp); root = base/'repository'; root.mkdir()
            subprocess.run(['git', 'init', '-q', str(root)], check=True)
            knowledge = root/'knowledge'; knowledge.mkdir()
            (knowledge/'manifest.json').write_text('{"files": []}\n')
            record = knowledge/'curated/record.json'; record.parent.mkdir()
            record.write_text('{"id": "public-knowledge-fixture"}\n')
            (root/'.env').write_text('SYNTHETIC_SECRET=must-not-copy')
            (knowledge/'.env').write_text('SYNTHETIC_SECRET=must-not-copy')
            bindings = runner.snapshot(root, base/'snapshot')
            self.assertEqual(set(bindings), {'knowledge/manifest.json', 'knowledge/curated/record.json'})
            for name, digest in bindings.items():
                self.assertEqual((base/'snapshot'/name).read_bytes(), (root/name).read_bytes())
                self.assertEqual(digest, hashlib.sha256((root/name).read_bytes()).hexdigest())
                self.assertEqual((base/'snapshot'/name).stat().st_mode & 0o222, 0)
            self.assertFalse((base/'snapshot/.env').exists())
            self.assertFalse((base/'snapshot/knowledge/.env').exists())
            record.unlink()
            record.symlink_to(root/'.env')
            with self.assertRaises(ValueError):
                runner.snapshot(root, base/'rejected')
            record.unlink()
            record.write_bytes(b'x' * (33*1024**2))
            with self.assertRaises(ValueError):
                runner.snapshot(root, base/'oversized')

    def test_snapshot_retains_only_frozen_task_inputs_and_rejects_links(self):
        with tempfile.TemporaryDirectory() as temp:
            base = Path(temp); root = base/'repository'; root.mkdir()
            subprocess.run(['git', 'init', '-q', str(root)], check=True)
            names = set(runner.FROZEN_SOURCE_FILES) | {'scripts/knowledge.py'} | {
                prefix+'case.json' for prefix in runner.FROZEN_SOURCE_DIRS}
            excluded = {'scripts/unrelated.py', 'tasks/076/evidence/unrelated/report.json',
                        'tasks/080/evidence/review1-reproduction/other.c',
                        'tasks/076/evidence/corpus/.env'}
            for name in names | excluded:
                source = root/name; source.parent.mkdir(parents=True, exist_ok=True)
                source.write_text('{}\n')
            bindings = runner.snapshot(root, base/'snapshot')
            self.assertEqual(set(bindings), names)
            for name in names:
                self.assertEqual((base/'snapshot'/name).read_bytes(), b'{}\n')
                self.assertEqual((base/'snapshot'/name).stat().st_mode & 0o222, 0)
            source = root/next(iter(names)); source.unlink()
            source.symlink_to(root/next(iter(excluded)))
            with self.assertRaises(ValueError):
                runner.snapshot(root, base/'linked')

    def test_retired_miri_cases_are_rejected_before_container_work(self):
        from unittest import mock
        with tempfile.TemporaryDirectory() as temp, mock.patch.object(
                runner.subprocess, 'run', side_effect=AssertionError('unexpected container work')):
            for case in ['coverage044-miri', 'miri044-followup', 'miri044-range', 'miri044-os-range']:
                with self.subTest(case=case), self.assertRaises(ValueError):
                    runner.execute('sha256:'+'0'*64, Path(temp)/case, case=case)
            self.assertEqual(list(Path(temp).iterdir()), [])

    def test_only_regular_bounded_relative_artifacts_are_extracted(self):
        with tempfile.TemporaryDirectory() as temp:
            out = Path(temp) / 'safe'
            runner.extract_artifacts(archive('./nested/result.json'), out, max_bytes=100)
            self.assertEqual((out / 'nested/result.json').read_bytes(), b'public result')
            for name, kind in [('../outside', None), ('/outside', None), ('C:/outside',None), ('..\\outside',None),
                               ('link', tarfile.SYMTYPE), ('hardlink', tarfile.LNKTYPE),
                               ('pipe', tarfile.FIFOTYPE)]:
                with self.subTest(name=name, kind=kind):
                    with self.assertRaises(ValueError):
                        runner.extract_artifacts(archive(name, kind), Path(temp) / 'rejected')
            with self.assertRaises(ValueError):
                runner.extract_artifacts(archive('large', data=b'x'*101), Path(temp)/'oversize', max_bytes=100)
            self.assertFalse((Path(temp)/'outside').exists())

    def test_artifact_total_is_checked_before_writing_and_export_is_bounded(self):
        with tempfile.TemporaryDirectory() as temp:
            stream = io.BytesIO()
            with tarfile.open(fileobj=stream, mode='w') as tar:
                for name in ['one','two']:
                    entry = tarfile.TarInfo(name); entry.size=60
                    tar.addfile(entry,io.BytesIO(b'x'*60))
            out = Path(temp)/'evidence'
            with self.assertRaises(ValueError):
                runner.extract_artifacts(stream.getvalue(),out,max_bytes=100)
            self.assertFalse((out/'one').exists())
        import sys
        with self.assertRaises(ValueError):
            runner.bounded_output([sys.executable,'-c',"print('x'*1000)"],limit=64)
        with self.assertRaises(subprocess.TimeoutExpired):
            runner.bounded_output([sys.executable,'-c','import time; time.sleep(5)'],timeout=.1)

    def test_snapshot_handles_unstaged_task_moves_without_copying_evidence(self):
        with tempfile.TemporaryDirectory() as temp:
            base = Path(temp); root = base/'repository'; root.mkdir()
            subprocess.run(['git', 'init', '-q', str(root)], check=True)
            tasks = root/'tasks'; tasks.mkdir()
            old = tasks/'001-original.yaml'; old.write_text('id: "001"\n')
            subprocess.run(['git', '-C', str(root), 'add', '.'], check=True)
            current = tasks/'001/task.yaml'; current.parent.mkdir()
            old.rename(current)
            evidence = current.parent/'evidence/run'; evidence.mkdir(parents=True)
            (evidence/'task.yaml').write_text('historical definition\n')
            (evidence/'large.json').write_bytes(b'x' * (33*1024**2))
            (tasks/'README.md').write_text('Task queue\n')
            bindings = runner.snapshot(root, base/'snapshot')
            self.assertEqual(set(bindings), {'tasks/001/task.yaml', 'tasks/README.md'})
            self.assertEqual((base/'snapshot/tasks/001/task.yaml').read_bytes(), current.read_bytes())
            self.assertFalse((base/'snapshot/tasks/001/evidence').exists())

    def test_snapshot_includes_exact_frozen_migration_shape_inputs_only(self):
        repository = HERE.parents[1]
        manifest_path = 'tasks/071/evidence/study-v2/manifest.json'
        manifest = json.loads((repository/manifest_path).read_text())
        expected = {manifest_path}
        for case in manifest['cases']:
            expected.update([case['input'], case['context']])
        self.assertEqual(len(expected), 49)
        with tempfile.TemporaryDirectory() as temp:
            base = Path(temp); root = base/'root'; root.mkdir()
            subprocess.run(['git', '-C', str(root), 'init', '-q'], check=True)
            for name in expected:
                target = root/name; target.parent.mkdir(parents=True, exist_ok=True)
                target.write_bytes((repository/name).read_bytes())
            for name in ['tasks/071/evidence/study-v2/private.key',
                         'tasks/071/evidence/study-v2/S01A/result.json',
                         'tasks/071/evidence/other-study/input.json']:
                target = root/name; target.parent.mkdir(parents=True, exist_ok=True)
                target.write_text('excluded historical output')
            bindings = runner.snapshot(root, base/'snapshot')
            self.assertEqual(set(bindings), expected)
            for name in expected:
                self.assertEqual((base/'snapshot'/name).read_bytes(), (repository/name).read_bytes())
                self.assertEqual((base/'snapshot'/name).stat().st_mode & 0o222, 0)

    def test_snapshot_skips_known_deletions_but_rejects_copy_time_disappearance(self):
        from unittest import mock
        with tempfile.TemporaryDirectory() as temp:
            base = Path(temp); root = base/'repository'; root.mkdir()
            subprocess.run(['git', 'init', '-q', str(root)], check=True)
            source = root/'crates/example'; source.mkdir(parents=True)
            removed = source/'removed.rs'; removed.write_text('// deleted\n')
            kept = source/'lib.rs'; kept.write_text('// current\n')
            subprocess.run(['git', '-C', str(root), 'add', '.'], check=True)
            removed.unlink()
            self.assertEqual(set(runner.snapshot(root, base/'snapshot')), {'crates/example/lib.rs'})
            original = runner.source_bytes
            def disappear(root, name, *args, **kwargs):
                if name == 'crates/example/lib.rs':
                    kept.unlink()
                return original(root, name, *args, **kwargs)
            with mock.patch.object(runner, 'source_bytes', side_effect=disappear):
                with self.assertRaises(ValueError):
                    runner.snapshot(root, base/'raced')

    def test_snapshot_excludes_host_metadata_and_rejects_parent_symlinks(self):
        with tempfile.TemporaryDirectory() as temp:
            base = Path(temp); root = base/'repository'; root.mkdir()
            subprocess.run(['git', 'init', '-q', str(root)], check=True)
            source = root/'crates/example/src'; source.mkdir(parents=True)
            (source/'lib.rs').write_text('// public fixture\n')
            metadata = root/'docs/quality/rules/RULE-QUALITY-METADATA.json'
            metadata.parent.mkdir(parents=True)
            metadata.write_text('{"source_files": [], "rules": []}\n')
            (root/'.env').write_text('SYNTHETIC_SECRET=must-not-copy')
            (root/'.git/config-canary').write_text('must-not-copy')
            subprocess.run(['git', '-C', str(root), 'add', 'crates'], check=True)
            snapshot = base/'snapshot'
            bindings = runner.snapshot(root, snapshot)
            self.assertEqual(set(bindings), {'crates/example/src/lib.rs',
                                             'docs/quality/rules/RULE-QUALITY-METADATA.json'})
            self.assertEqual((snapshot/metadata.relative_to(root)).read_bytes(),
                             metadata.read_bytes())
            self.assertFalse((snapshot/'.env').exists())
            self.assertFalse((snapshot/'.git').exists())
            source.rename(root/'original')
            source.symlink_to(root/'original', target_is_directory=True)
            with self.assertRaises(ValueError):
                runner.snapshot(root, base/'rejected')


@unittest.skipUnless(os.environ.get('PQC_RUN_CONTAINER_TESTS') == '1', 'explicit Docker resource tests')
class KernelBoundaryTests(unittest.TestCase):
    def image(self):
        return runner.image_id(Path(os.environ['PQC_PROTOCOL_IMAGE_FILE']))

    def exercise(self, case, **limits):
        with tempfile.TemporaryDirectory() as temp:
            evidence = os.environ.get('PQC_PROTOCOL_EVIDENCE_DIR')
            out = Path(evidence)/case if evidence else Path(temp)/'evidence'
            result = runner.execute(self.image(), out, case=case, **limits)
            self.assertEqual(result['exit'], 0)
            self.assertTrue(result['containerRemoved'])
            return json.loads((out/'checks.json').read_text()), result

    def test_source_root_environment_and_network_boundaries(self):
        os.environ['PQC_SYNTHETIC_SECRET'] = 'must-not-inherit'
        try:
            checks, result = self.exercise('boundary')
        finally:
            os.environ.pop('PQC_SYNTHETIC_SECRET')
        for key in ['sourceReadonly', 'rootReadonly', 'emptyEnvironment', 'loopbackWorks', 'externalNetworkDenied']:
            self.assertTrue(checks[key], key)
        self.assertEqual(result['container']['HostConfig']['NetworkMode'], 'none')

    def test_memory_is_bounded_across_child_processes(self):
        checks, _ = self.exercise('memory', memory=64*1024**2, scratch=16*1024**2)
        self.assertGreater(checks['oomKills'], 0)
        self.assertEqual(checks['memoryMax'], 64*1024**2)
        self.assertEqual(checks['swapMax'], 0)

    def test_aggregate_scratch_limit_spans_multiple_files(self):
        checks, _ = self.exercise('disk', memory=128*1024**2, scratch=16*1024**2)
        self.assertTrue(checks['aggregateDiskDenied'])
        self.assertGreater(checks['filesWritten'], 1)
        self.assertLessEqual(checks['scratchCapacity'], 16*1024**2)

    def test_pid_limit_applies_to_descendants(self):
        checks, _ = self.exercise('pids', memory=128*1024**2, scratch=16*1024**2, pids=16)
        self.assertTrue(checks['forkDenied'])
        self.assertLess(checks['children'], 16)

    def test_create_response_failure_removes_daemon_created_container(self):
        from unittest import mock
        original = runner.subprocess.check_output
        created = []
        def lose_create_response(command, *args, **kwargs):
            data = original(command, *args, **kwargs)
            if command[:2] == ['docker','create']:
                created.append(data.strip())
                raise subprocess.TimeoutExpired(command,kwargs.get('timeout',30))
            return data
        with tempfile.TemporaryDirectory() as temp:
            evidence = os.environ.get('PQC_PROTOCOL_EVIDENCE_DIR')
            out = Path(evidence)/'create-response' if evidence else Path(temp)/'evidence'
            try:
                with mock.patch.object(runner.subprocess,'check_output',side_effect=lose_create_response):
                    with self.assertRaises(subprocess.TimeoutExpired):
                        runner.execute(self.image(),out,case='boundary')
                self.assertEqual(len(created),1)
                record = json.loads((out/'HOST-RESULTS.json').read_text())
                self.assertTrue(record['containerRemoved'])
                check = subprocess.run(['docker','inspect',created[0]],capture_output=True)
                self.assertNotEqual(check.returncode,0)
            finally:
                # Also clean the deliberately failing old implementation during RED.
                for container in created:
                    subprocess.run(['docker','rm','-f',container],capture_output=True)

    def test_timeout_removes_the_entire_container(self):
        with tempfile.TemporaryDirectory() as temp:
            evidence = os.environ.get('PQC_PROTOCOL_EVIDENCE_DIR')
            out = Path(evidence)/'timeout' if evidence else Path(temp)/'evidence'
            with self.assertRaises(subprocess.TimeoutExpired):
                runner.execute(self.image(), out, case='timeout', timeout=1)
            record = json.loads((out/'HOST-RESULTS.json').read_text())
            self.assertTrue(record['containerRemoved'])
            self.assertNotEqual(record['exit'], 0)
            check = subprocess.run(['docker', 'inspect', record['containerId']], capture_output=True)
            self.assertNotEqual(check.returncode, 0)


if __name__ == '__main__':
    unittest.main()
