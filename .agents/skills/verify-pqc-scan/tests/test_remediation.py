"""Fixture admission must fail before any scanner command runs."""
import hashlib
import json
from pathlib import Path
import sys
import tempfile
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / 'scripts'))
from verify_remediation import checked_fixtures


class FixtureBoundaries(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory(prefix='pqc-verify-fixture-')
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name)
        (self.root / 'positive').mkdir()
        (self.root / 'positive/app.rs').write_text('owned static data')
        self.origins = {'positive/app.rs': {'origin': 'historical provenance only',
                         'sha256': hashlib.sha256(b'owned static data').hexdigest()}}
        self.save()

    def save(self):
        (self.root / 'origins.json').write_text(json.dumps(self.origins))

    def test_exact_set_is_accepted_without_historical_origin_dependency(self):
        self.assertEqual(checked_fixtures(self.root), self.origins)

    def test_unlisted_input_is_rejected(self):
        (self.root / 'positive/extra.rs').write_text('unadmitted')
        with self.assertRaisesRegex(RuntimeError, 'file set'):
            checked_fixtures(self.root)

    def test_changed_bytes_are_rejected(self):
        (self.root / 'positive/app.rs').write_text('changed')
        with self.assertRaisesRegex(RuntimeError, 'hash'):
            checked_fixtures(self.root)

    def test_parent_path_is_rejected(self):
        self.origins['../outside.rs'] = self.origins['positive/app.rs']
        self.save()
        with self.assertRaisesRegex(RuntimeError, 'Unsafe'):
            checked_fixtures(self.root)

    @unittest.skipUnless(sys.platform != 'win32', 'Unix link semantics')
    def test_file_and_directory_links_are_rejected(self):
        for directory in [False, True]:
            with self.subTest(directory=directory):
                link = self.root / 'positive/link'
                link.symlink_to(self.root if directory else self.root / 'positive/app.rs', target_is_directory=directory)
                try:
                    with self.assertRaisesRegex(RuntimeError, 'symlinks'):
                        checked_fixtures(self.root)
                finally:
                    link.unlink()
