#!/usr/bin/env python3
# Copyright 2026 Jani Tarvainen
# SPDX-License-Identifier: Apache-2.0
"""Runs the laws of scripts/collect_changelog.py with this repository's own.

They stand beside the script, since both files are the same in every tehas
repository that has them.
"""
import subprocess
import sys
import unittest
from pathlib import Path

LAWS = Path(__file__).resolve().parent.parent / "scripts" / "collect_changelog_test.py"


class Collector(unittest.TestCase):
    def test_its_own_laws_hold(self) -> None:
        ran = subprocess.run([sys.executable, "-I", str(LAWS)], capture_output=True, text=True, check=False)
        self.assertEqual(ran.returncode, 0, ran.stderr)
        self.assertIn("OK", ran.stderr)


if __name__ == "__main__":
    unittest.main()
