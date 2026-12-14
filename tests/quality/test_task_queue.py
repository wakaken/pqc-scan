"""Task identifiers must survive YAML 1.1 parsing as exact task-directory strings."""
from pathlib import Path
import unittest
import tempfile
import os
try:
    import yaml
except ImportError:
    yaml = None

ROOT = Path(__file__).resolve().parents[2]

@unittest.skipIf(yaml is None, 'PyYAML is needed for the optional YAML 1.1 cross-check; Rust covers YAML 1.2')
class TaskQueueTests(unittest.TestCase):
    def load_tasks(self, root):
        tasks = {}
        self.assertFalse(list(root.glob('*.yaml')), 'task definitions must be nested')
        for directory in sorted(path for path in root.iterdir() if path.is_dir()):
            self.assertRegex(directory.name, r'^[0-9]{3}$')
            path = directory / 'task.yaml'
            if not path.exists() and directory.name in {'089', '090'}:
                entries = list(directory.iterdir())
                self.assertTrue(not directory.is_symlink()
                                and len(entries) == 1 and entries[0].name == 'evidence'
                                and entries[0].is_dir() and not entries[0].is_symlink(),
                                'historical directory must contain only a real evidence directory')
                continue
            self.assertTrue(path.is_file(), 'missing task definition')
            task = yaml.safe_load(path.read_text())
            identifier = task['id']
            self.assertIsInstance(identifier, str)
            self.assertEqual(identifier, directory.name)
            self.assertNotIn(identifier, tasks)
            tasks[identifier] = task
        for identifier, task in tasks.items():
            for dependency in task.get('depends_on', []):
                self.assertIsInstance(dependency, str)
                self.assertIn(dependency, tasks, identifier)
                self.assertNotEqual(identifier, dependency)
        return tasks

    def test_string_ids_directories_unique_dependencies_and_preserved_decisions(self):
        tasks = self.load_tasks(ROOT / 'tasks')
        self.assertTrue({f'{n:03}' for n in range(1, 63)} <= tasks.keys())
        self.assertEqual(tasks['014']['status'], 'cancelled')
        self.assertEqual(tasks['016']['status'], 'cancelled')
        self.assertEqual(tasks['023']['status'], 'done')
        for identifier in ['001', '037']:
            task = tasks[identifier]
            self.assertIn(task['status'], ['blocked', 'done'])
            if task['status'] == 'done':
                acceptance = task['final_acceptance']
                self.assertRegex(acceptance['source_head'], r'^[0-9a-f]{40}$')
                self.assertTrue(acceptance['ci'].startswith('https://github.com/wakaken/pqc-scan/actions/runs/'))
                self.assertEqual(acceptance['scope'], 'technical acceptance only; no publication or signing')
                self.assertEqual(len(set(acceptance['reviewers'])), 2)
                self.assertTrue(all(acceptance['reviewers']))

    def test_historical_boundary_preserves_validation(self):
        cases = [
            ('history', None), ('missing', 'missing task definition'),
            ('extra', 'historical directory must contain only'),
            ('numeric', 'not an instance of'), ('mismatch', "'092' != '091'"),
            ('dependency', "'089' not found"),
        ]
        for case, error in cases:
            with self.subTest(case=case), tempfile.TemporaryDirectory(prefix='pqc-task-discovery-') as tmp:
                root = Path(tmp)
                (root / '089/evidence').mkdir(parents=True)
                (root / '090/evidence').mkdir(parents=True)
                (root / '089/evidence/task.yaml').write_text('id: invalid nested history')
                (root / '091').mkdir()
                (root / '091/task.yaml').write_text("id: '091'\n")
                if case == 'missing': (root / '103/evidence').mkdir(parents=True)
                if case == 'extra': (root / '089/active.txt').write_text('active')
                if case == 'numeric': (root / '089/task.yaml').write_text('id: 89\n')
                if case == 'mismatch': (root / '091/task.yaml').write_text("id: '092'\n")
                if case == 'dependency': (root / '091/task.yaml').write_text("id: '091'\ndepends_on: ['089']\n")
                if error:
                    with self.assertRaisesRegex(AssertionError, error): self.load_tasks(root)
                else:
                    self.assertEqual(set(self.load_tasks(root)), {'091'})

    @unittest.skipUnless(os.name == 'posix', 'Unix symlink semantics required')
    def test_historical_links_are_not_ignored(self):
        for link in ['evidence', 'definition', 'directory']:
            with self.subTest(link=link), tempfile.TemporaryDirectory(prefix='pqc-task-discovery-') as tmp:
                root = Path(tmp) / 'tasks'
                root.mkdir()
                if link == 'directory':
                    archive = Path(tmp) / 'archive'
                    (archive / 'evidence').mkdir(parents=True)
                    (root / '089').symlink_to(archive, target_is_directory=True)
                else:
                    (root / '089').mkdir()
                if link == 'definition':
                    (root / '089/evidence').mkdir()
                    (root / '089/task.yaml').symlink_to('missing.yaml')
                elif link == 'evidence':
                    (root / '089/evidence').symlink_to(root, target_is_directory=True)
                with self.assertRaisesRegex(AssertionError, 'historical directory must contain only'):
                    self.load_tasks(root)

if __name__ == '__main__':
    unittest.main()
