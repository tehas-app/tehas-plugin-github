"""The staging of tools/host_check.py, the check that loads this plugin's
route table through the real tehas host (its cargo step runs elsewhere:
it fetches the factory and builds the host).

The staging puts the plugin's three files and the host test module in a
clone of the factory, and mounts the module once in the host; staging a
second time changes nothing but the files. A clone at another commit
than the pinned one stops the check.
"""

import importlib.util
import shutil
import subprocess
import tempfile
import unittest
from pathlib import Path
from types import ModuleType

ROOT = Path(__file__).resolve().parent.parent


def tool() -> ModuleType:
    spec = importlib.util.spec_from_file_location("host_check", ROOT / "tools" / "host_check.py")
    assert spec is not None and spec.loader is not None
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


class Staging(unittest.TestCase):
    def setUp(self) -> None:
        self.hc = tool()
        self.factory = Path(tempfile.mkdtemp(prefix="host-check-"))
        self.addCleanup(shutil.rmtree, self.factory, True)
        host = self.factory / self.hc.HOST
        host.parent.mkdir(parents=True)
        (self.factory / self.hc.MODULE).parent.mkdir(parents=True)
        host.write_text("mod table_tests;\n", encoding="utf-8")

    def test_the_files_and_the_module_stand_in_the_clone(self) -> None:
        self.hc.stage(self.factory, ROOT)
        for name, source in self.hc.FILES.items():
            self.assertEqual(
                (self.factory / self.hc.STAGED / name).read_bytes(),
                (ROOT / source).read_bytes(),
            )
        module = (self.factory / self.hc.MODULE).read_text(encoding="utf-8")
        self.assertIn("Table::load(ROUTES, Some(OPERATIONS)", module)
        self.assertIn("credential_call", module)
        for name in self.hc.FILES:
            self.assertIn(f'include_bytes!("../../tests/plugin-host-check/{name}")', module)

    def test_the_module_is_mounted_once(self) -> None:
        self.hc.stage(self.factory, ROOT)
        self.hc.stage(self.factory, ROOT)
        host = (self.factory / self.hc.HOST).read_text(encoding="utf-8")
        self.assertEqual(host.count("mod plugin_host_check;"), 1)
        self.assertTrue(host.startswith("mod table_tests;\n"))

    def test_a_clone_at_another_commit_stops_the_check(self) -> None:
        subprocess.run(["git", "init", "-q", str(self.factory)], check=True)
        subprocess.run(
            [
                "git",
                "-C",
                str(self.factory),
                "-c",
                "user.name=t",
                "-c",
                "user.email=t@t",
                "commit",
                "-q",
                "--allow-empty",
                "-m",
                "t",
            ],
            check=True,
        )
        with self.assertRaises(ValueError):
            self.hc.held(self.factory)


if __name__ == "__main__":
    unittest.main()
