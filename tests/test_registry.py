"""The route table and the served reads are what src/registry makes.

src/routes.json and the SERVED_READS block of src/adapter_export.rs are
written by tools/registry.py from one file per route and one per method
in src/registry/; this holds them to it, so a hand edit of either fails
here and names the command that writes them.
"""

import subprocess
import sys
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent


class Registry(unittest.TestCase):
    def test_the_table_and_the_served_reads_are_the_specs(self) -> None:
        run = subprocess.run(
            [sys.executable, "-I", str(ROOT / "tools" / "registry.py"), "check"],
            capture_output=True,
            text=True,
            check=False,
        )
        self.assertEqual(run.returncode, 0, run.stdout + run.stderr)


if __name__ == "__main__":
    unittest.main()
