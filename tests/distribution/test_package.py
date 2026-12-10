import importlib.util
import io
import gzip
import argparse
import json
from unittest.mock import patch
import pathlib
import tempfile
import unittest
import tarfile

SCRIPT = pathlib.Path(__file__).resolve().parents[2] / 'scripts/package-release.py'

class PackageTests(unittest.TestCase):
    def setUp(self):
        # These transport fixtures have no repository/build; Git identity and
        # drift controls have dedicated real-Git tests in tests/ci/.
        mocked = patch.object(self.mod, 'source_identity', return_value={
            'kind': 'fixture-git-source-identity', 'snapshot': 'fixture'})
        mocked.start()
        self.addCleanup(mocked.stop)

    @classmethod
    def setUpClass(cls):
        spec = importlib.util.spec_from_file_location('package_release', SCRIPT)
        cls.mod = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(cls.mod)

    def knowledge_fixture(self, root):
        # Archive transport fixture. Rust validation is stubbed in these unit
        # cases; this is not independent admission of synthetic knowledge.
        assets = {'curated/fixture.yml': b'[]\n', 'schemas/record.schema.json': b'{}\n',
                  'upstream/defs.json': b'{}\n', 'upstream/defs.schema.json': b'{}\n',
                  'upstream/LICENSE': b'Synthetic upstream license\n'}
        roles = ['curated', 'schema', 'license', 'upstream_data', 'upstream_schema']
        declarations = []
        for name, role in zip(sorted(assets), roles):
            path = root/'knowledge'/name; path.parent.mkdir(parents=True, exist_ok=True)
            path.write_bytes(assets[name])
            declarations.append({'path': name, 'role': role, 'sha256': self.mod.digest(assets[name])})
        manifest = {'schema_version': 1, 'data_version': '0.6.0', 'assessment_catalog_version': '2.0.0',
                    'reference_date': '2026-12-02', 'files': declarations, 'upstream': {'commit': 'a'*40}}
        raw = (json.dumps(manifest, sort_keys=True, indent=2)+'\n').encode()
        (root/'knowledge/manifest.json').write_bytes(raw)
        import hashlib
        h = hashlib.sha256()
        for value in [b'pqc-scan-knowledge-v1', raw] + [v for item in declarations for v in [item['path'].encode(), item['sha256'].encode()]]:
            h.update(len(value).to_bytes(8, 'big')); h.update(value)
        return {'schema_version': 1, 'data_version': '0.6.0', 'assessment_catalog_version': '2.0.0',
                'sha256': h.hexdigest(), 'publication_admission': 'verified'}

    def test_knowledge_capture_rejects_unadmitted_mismatched_or_changed_bytes(self):
        with tempfile.TemporaryDirectory() as directory:
            root = pathlib.Path(directory)
            expected = self.knowledge_fixture(root)
            binary = root/'binary'
            for wrong in [dict(expected, publication_admission='incomplete'), dict(expected, sha256='0'*64), dict(expected, assessment_catalog_version='9.0.0')]:
                with patch.object(self.mod, 'run', return_value=json.dumps(wrong)), self.assertRaises(ValueError):
                    self.mod.knowledge_files(root, binary)
            with patch.object(self.mod, 'run', side_effect=[json.dumps(expected), json.dumps(dict(expected, sha256='0'*64))]), self.assertRaises(ValueError):
                self.mod.knowledge_files(root, binary)
            with patch.object(self.mod, 'run', return_value=json.dumps(expected)) as run:
                entries, info = self.mod.knowledge_files(root, binary)
                self.assertEqual(info['sha256'], expected['sha256'])
                self.assertEqual(info['files'], len(entries))
                self.assertEqual(run.call_args_list[0].args[1:], (str(binary), 'kb', 'validate', str(root/'knowledge'), '--publishable'))
                self.assertEqual(run.call_args_list[1].args[1:], (str(binary), 'kb', 'info'))
            (root/'knowledge/curated/fixture.yml').write_text('changed')
            with self.assertRaises(ValueError): self.mod.knowledge_files(root, binary)

    def test_installed_scan_requires_all_reviewed_rules_and_clean_negative_control(self):
        ids = ['TLS_RSA_KEY_EXCHANGE', 'TLS_RSA_CIPHER_SUITE', 'TS_TLS_RSA_CIPHER_LITERAL']
        def report():
            return {'summary': {'scanned_files': 2}, 'findings': [
                {'rule_id': rule, 'location': {'file': 'example.py', 'line': 1}}
                for rule in ids]}
        self.mod.validate_installed_scan(report())
        for mutation in ['missing', 'duplicate', 'extra', 'negative', 'line', 'unread']:
            value = report()
            if mutation == 'missing': value['findings'].pop()
            elif mutation == 'duplicate': value['findings'].append(value['findings'][0])
            elif mutation == 'extra': value['findings'][0]['rule_id'] = 'UNREVIEWED'
            elif mutation == 'negative': value['findings'][0]['location']['file'] = 'plain.py'
            elif mutation == 'line': value['findings'][0]['location']['line'] = 2
            else: value['summary']['scanned_files'] = 1
            with self.subTest(mutation=mutation), self.assertRaises(ValueError):
                self.mod.validate_installed_scan(value)

    def test_installed_surface_rejects_missing_and_extra_protocols(self):
        top = "Commands:\n  scan  Scan\n  probe  Probe\n  help  Help\n"
        both = "Commands:\n  tls  TLS\n  ssh  SSH\n  help  Help\n"
        all_commands = both + "  ssh-kex  KEX\n"
        self.mod.validate_command_surface('static', "Commands:\n  scan  Scan\n", '')
        self.mod.validate_command_surface('network', top, all_commands)
        for variant, main, sub in [('network', top, both),
                                   ('network', top, both + "  other  Other\n"),
                                   ('static', top, both),
                                   ('network', 'Commands:\n  scan  Scan\n', all_commands)]:
            with self.subTest(variant=variant, sub=sub), self.assertRaises(ValueError):
                self.mod.validate_command_surface(variant, main, sub)
        # Historic labels remain readable, but cannot be used to prepare new packages.
        self.mod.validate_command_surface('combined-probes', top, both, allow_legacy=True)
        self.mod.validate_command_surface('all-probes', top, all_commands, allow_legacy=True)
        for legacy in ['combined-probes', 'all-probes']:
            with self.subTest(legacy=legacy), self.assertRaises(ValueError):
                self.mod.validate_command_surface(legacy, top, all_commands)

    def test_preparation_cli_exposes_two_names_and_rejects_removed_selectors(self):
        import contextlib
        for name in ['combined-probes', 'all-probes', 'unknown']:
            with self.subTest(name=name), patch('sys.argv', ['package-release', '--variant', name]), contextlib.redirect_stderr(io.StringIO()):
                with self.assertRaises(SystemExit) as failure:
                    self.mod.main()
                self.assertEqual(failure.exception.code, 2)
        with patch('sys.argv', ['package-release', '--help']), contextlib.redirect_stdout(io.StringIO()) as output:
            with self.assertRaises(SystemExit) as result:
                self.mod.main()
        self.assertEqual(result.exception.code, 0)
        self.assertIn('{static,network}', output.getvalue())
        self.assertNotIn('combined-probes', output.getvalue())
        self.assertNotIn('all-probes', output.getvalue())

    def test_network_binds_features_metadata_and_dependency_notices(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = pathlib.Path(tmp)
            required = ['LICENSE', 'SECURITY.md', 'SECURITY.ja.md', 'README.md', 'README.ja.md', 'docs/user/COVERAGE.md', 'docs/user/COVERAGE.ja.md', 'docs/user/DISTRIBUTION.md',
                        'docs/user/DISTRIBUTION.ja.md', 'docs/user/PROBING.md',
                        'docs/user/PROBING.ja.md', 'docs/user/SCANNING.md', 'docs/user/SCANNING.ja.md', 'docs/user/REPORTS.md', 'docs/user/REPORTS.ja.md', 'docs/user/SAVED-EVIDENCE.md', 'docs/user/SAVED-EVIDENCE.ja.md', 'docs/user/KNOWLEDGE.md', 'docs/user/KNOWLEDGE.ja.md', 'docs/releases/v0.2.0.md', 'docs/releases/v0.2.0.ja.md', 'Cargo.lock', 'rust-toolchain.toml',
                        'third_party/notices/manifest.json', 'third_party/notices/README.md', 'schemas/migration-context-v1.schema.json', 'schemas/assessment-v2.schema.json', 'schemas/migration-assessment-v2.schema.json', 'schemas/knowledge-v1.schema.json', 'schemas/knowledge-v2.schema.json', 'schemas/remediation-v1.schema.json', 'schemas/remediation-v2.schema.json', 'docs/images/v0.4/web-01-folders-en.jpg', 'docs/images/v0.4/CAPTURES.json']
            for name in required:
                path = root/name
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_text('fixture')
            (root/'rules/default').mkdir(parents=True)
            binary = root/'binary'
            binary.write_bytes(bytes.fromhex('cffaedfe0c000001') + b'fixture')
            dependency = root/'dependency'
            dependency.mkdir()
            (dependency/'LICENSE').write_text('Synthetic dependency license fixture')
            packages = [dict(id='cli', name='pqc_scan_cli', version='0.1.0', source=None,
                             license='MIT', manifest_path=str(root/'Cargo.toml')),
                        dict(id='negotiation', name='negotiation', version='1.0.0', source='fixture',
                             license='MIT', manifest_path=str(dependency/'Cargo.toml'))]
            nodes = [dict(id='cli', deps=[dict(pkg='negotiation', dep_kinds=[dict(kind=None)])]),
                     dict(id='negotiation', deps=[])]
            knowledge_info = self.knowledge_fixture(root)
            calls = []
            def run(directory, *args):
                calls.append(args)
                if args[1:2] == ('kb',): return json.dumps(knowledge_info)
                if args[:2] == ('cargo', 'metadata'):
                    return json.dumps(dict(packages=packages, resolve=dict(nodes=nodes)))
                return 'fixture'
            with patch.object(self.mod, 'run', side_effect=run), patch.object(self.mod.subprocess, 'check_output', return_value=b''):
                self.mod.prepare(argparse.Namespace(source_root=root, binary=binary,
                    target='aarch64-apple-darwin', variant='network', out_dir=root/'output'))
            metadata, = [c for c in calls if c[:2] == ('cargo', 'metadata')]
            self.assertEqual(metadata[metadata.index('--features') + 1],
                             'pqc_scan_cli/probe-tls,pqc_scan_cli/probe-ssh,pqc_scan_cli/probe-ssh-kex')
            archive, = (root/'output').glob('*.tar.gz')
            self.mod.verify_archive(archive)
            with tarfile.open(archive, 'r:gz') as tar:
                names = tar.getnames()
                self.assertTrue(any(n.endswith('/docs/releases/v0.2.0.md') for n in names))
                self.assertTrue(any(n.endswith('/docs/releases/v0.2.0.ja.md') for n in names))
                for guide in ['SCANNING.md', 'SCANNING.ja.md', 'REPORTS.md', 'REPORTS.ja.md', 'SAVED-EVIDENCE.md', 'SAVED-EVIDENCE.ja.md', 'KNOWLEDGE.md', 'KNOWLEDGE.ja.md']:
                    self.assertTrue(any(n.endswith('/docs/user/'+guide) for n in names), guide)
                    member = next(n for n in names if n.endswith('/docs/user/'+guide))
                    self.assertEqual(tar.extractfile(member).read(), b'fixture')
                schema = '/schemas/migration-context-v1.schema.json'
                self.assertTrue(any(n.endswith(schema) for n in names))
                self.assertEqual(tar.extractfile(next(n for n in names if n.endswith(schema))).read(), b'fixture')
                for schema in ['assessment-v2.schema.json', 'migration-assessment-v2.schema.json', 'knowledge-v1.schema.json', 'knowledge-v2.schema.json', 'remediation-v1.schema.json', 'remediation-v2.schema.json']:
                    self.assertEqual(tar.extractfile(next(n for n in names if n.endswith('/schemas/'+schema))).read(), b'fixture')
                for asset in ['web-01-folders-en.jpg', 'CAPTURES.json']:
                    suffix = '/docs/images/v0.4/' + asset
                    self.assertTrue(any(n.endswith(suffix) for n in names), asset)
                    self.assertEqual(tar.extractfile(next(n for n in names if n.endswith(suffix))).read(), b'fixture')
                prefix = archive.name.removesuffix('.tar.gz')
                provenance = json.load(tar.extractfile(prefix+'/PROVENANCE.json'))
                notices = json.load(tar.extractfile(prefix+'/DEPENDENCY-LICENSES.json'))
            self.assertEqual(provenance['variant'], 'network')
            self.assertEqual(provenance['features'], ['probe-tls', 'probe-ssh', 'probe-ssh-kex'])
            self.assertEqual(provenance['knowledge']['sha256'], knowledge_info['sha256'])
            self.assertEqual(provenance['knowledge']['publication_admission'], 'verified')
            with tarfile.open(archive, 'r:gz') as tar:
                for asset in ['manifest.json', 'upstream/LICENSE', 'curated/fixture.yml']:
                    self.assertEqual(tar.extractfile(prefix+'/knowledge/'+asset).read(), (root/'knowledge'/asset).read_bytes())
            self.assertIn('negotiation', [p['name'] for p in notices['packages']])
            self.assertTrue(all(p['notices'] for p in notices['packages']))

    def test_prepared_public_guides_include_linked_documents_and_reject_broken_links(self):
        required = [
            'LICENSE', 'SECURITY.md', 'SECURITY.ja.md', 'README.md', 'README.ja.md',
            'docs/user/DISTRIBUTION.md', 'docs/user/DISTRIBUTION.ja.md',
            'docs/user/PROBING.md', 'docs/user/PROBING.ja.md',
            'docs/user/SCANNING.md', 'docs/user/SCANNING.ja.md',
            'docs/user/COVERAGE.md', 'docs/user/COVERAGE.ja.md',
            'docs/user/REPORTS.md', 'docs/user/REPORTS.ja.md',
            'docs/user/SAVED-EVIDENCE.md', 'docs/user/SAVED-EVIDENCE.ja.md', 'docs/user/KNOWLEDGE.md', 'docs/user/KNOWLEDGE.ja.md',
            'schemas/migration-context-v1.schema.json', 'schemas/assessment-v2.schema.json', 'schemas/migration-assessment-v2.schema.json', 'schemas/knowledge-v1.schema.json', 'schemas/knowledge-v2.schema.json', 'schemas/remediation-v1.schema.json', 'schemas/remediation-v2.schema.json', 'docs/images/v0.4/CAPTURES.json',
            'Cargo.lock', 'rust-toolchain.toml', 'third_party/notices/manifest.json',
            'third_party/notices/README.md',
        ]
        with tempfile.TemporaryDirectory() as tmp:
            root = pathlib.Path(tmp)
            for name in required:
                path = root/name
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_text('fixture')
            (root/'README.md').write_text('[Scan](docs/user/SCANNING.md) [Knowledge](docs/user/KNOWLEDGE.md)')
            (root/'README.ja.md').write_text('[Security](SECURITY.ja.md) [Knowledge](docs/user/KNOWLEDGE.ja.md)')
            guide = root/'docs/user/SCANNING.md'
            guide.write_text('[Coverage](COVERAGE.md#source-limits) [Home](../../README.md) '
                             '[Online](https://example.invalid/remote) [Here](#local)')
            (root/'rules/default').mkdir(parents=True)
            binary = root/'binary'
            binary.write_bytes(bytes.fromhex('cffaedfe0c000001') + b'fixture')
            metadata = {'packages': [{'id': 'cli', 'name': 'pqc_scan_cli', 'version': '0.1.0',
                         'source': None, 'license': 'MIT', 'manifest_path': str(root/'Cargo.toml')}],
                        'resolve': {'nodes': [{'id': 'cli', 'deps': []}]}}
            knowledge_info = self.knowledge_fixture(root)
            def run(directory, *args):
                if args[1:2] == ('kb',): return json.dumps(knowledge_info)
                return json.dumps(metadata) if args[:2] == ('cargo', 'metadata') else 'fixture'
            def prepare(folder):
                self.mod.prepare(argparse.Namespace(source_root=root, binary=binary,
                    target='aarch64-apple-darwin', variant='static', out_dir=root/folder))
            with patch.object(self.mod, 'run', side_effect=run), patch.object(self.mod.subprocess, 'check_output', return_value=b''):
                prepare('valid')
                archive, = (root/'valid').glob('*.tar.gz')
                with tarfile.open(archive) as tar:
                    prefix = archive.name.removesuffix('.tar.gz')
                    for name in ['README.md', 'README.ja.md', 'SECURITY.ja.md',
                                 'docs/user/COVERAGE.md', 'docs/user/COVERAGE.ja.md', 'docs/user/KNOWLEDGE.md', 'docs/user/KNOWLEDGE.ja.md']:
                        self.assertIn(prefix+'/'+name, tar.getnames(), name)
                        self.assertEqual(tar.extractfile(prefix+'/'+name).read(), (root/name).read_bytes())
                for index, link in enumerate(['missing.md', '../../../outside.md',
                                               'missing%20guide.md', 'missing.png']):
                    guide.write_text('![Required document]('+link+')')
                    with self.subTest(link=link), self.assertRaisesRegex(ValueError, 'documentation link'):
                        prepare('broken'+str(index))

    def test_repeatable_and_tamper_detection(self):
        entries = {'bin/pqc-scan': (b'binary', 0o755), 'rules/test.yml': (b'id: test', 0o644)}
        with tempfile.TemporaryDirectory() as tmp:
            a, b = pathlib.Path(tmp)/'a.tar.gz', pathlib.Path(tmp)/'b.tar.gz'
            self.mod.write_archive(a, 'bundle', entries)
            self.mod.write_archive(b, 'bundle', entries)
            self.assertEqual(a.read_bytes(), b.read_bytes())
            self.mod.verify_archive(a)
            with tarfile.open(a, 'r:gz') as archive:
                values = {m.name: (archive.extractfile(m).read(), m.mode) for m in archive.getmembers()}
            values['bundle/bin/pqc-scan'] = (b'tampered', 0o755)
            self.mod.write_archive(b, '', values, manifest=False)
            with self.assertRaises(ValueError):
                self.mod.verify_archive(b)

    def test_unsafe_archive_names_rejected(self):
        with tempfile.TemporaryDirectory() as tmp:
            for name in ('../secret', '/secret', 'safe/../../secret', 'x\nother', 'a//b', 'a/./b', '.'):
                with self.assertRaises(ValueError):
                    self.mod.write_archive(pathlib.Path(tmp)/'x.tar.gz', 'bundle', {name: (b'x', 0o644)})

    def test_streaming_limits_and_unsupported_metadata(self):
        with tempfile.TemporaryDirectory() as tmp:
            path = pathlib.Path(tmp)/'bad.tar.gz'
            with gzip.open(path, 'wb') as compressed:
                with tarfile.open(fileobj=compressed, mode='w', format=tarfile.PAX_FORMAT) as archive:
                    info = tarfile.TarInfo('x' * 2000)
                    archive.addfile(info, io.BytesIO())
            with self.assertRaisesRegex(ValueError, 'unsupported archive format'):
                self.mod.verify_archive(path)
            self.mod.write_archive(path, 'bundle', {'x': (b'x' * 2048, 0o644)})
            with patch.object(self.mod, 'MAX_MEMBERS', 1):
                with self.assertRaisesRegex(ValueError, 'member count'):
                    self.mod.verify_archive(path)
            with patch.object(self.mod, 'MAX_DECODED_BYTES', 1024):
                with self.assertRaisesRegex(ValueError, 'resource limit'):
                    self.mod.verify_archive(path)

    def test_duplicate_and_nonregular_members(self):
        with tempfile.TemporaryDirectory() as tmp:
            for mode in ['duplicate', 'symlink']:
                path = pathlib.Path(tmp)/'bad.tar.gz'
                with tarfile.open(path, 'w:gz', format=tarfile.USTAR_FORMAT) as archive:
                    info = tarfile.TarInfo('bundle/x')
                    archive.addfile(info, io.BytesIO())
                    if mode == 'symlink':
                        info = tarfile.TarInfo('bundle/link')
                        info.type = tarfile.SYMTYPE
                        info.linkname = '/outside'
                    archive.addfile(info, io.BytesIO())
                with self.assertRaises(ValueError):
                    self.mod.verify_archive(path)

    def test_license_copy_rejects_escape_and_ignores_nonlicenses(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = pathlib.Path(tmp)/'crate'
            root.mkdir()
            (root/'LICENSE').write_text('license')
            (root/'.env').write_text('secret')
            outside = pathlib.Path(tmp)/'outside'
            outside.write_text('secret')
            (root/'NOTICE').symlink_to(outside)
            with self.assertRaises(ValueError):
                self.mod.license_files(root)
            (root/'NOTICE').unlink()
            self.assertEqual([p.name for p in self.mod.license_files(root)], ['LICENSE'])

if __name__ == '__main__':
    unittest.main()
