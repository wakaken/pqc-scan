"""Frozen unittest entry point for the owned complete signature assertions."""
from pathlib import Path
import runpy
import unittest

class SignatureMigration(unittest.TestCase):
    def test_complete_reference_and_rejection_controls(self):
        runpy.run_path(str(Path(__file__).with_name('check.py')))

if __name__ == '__main__':
    unittest.main()
