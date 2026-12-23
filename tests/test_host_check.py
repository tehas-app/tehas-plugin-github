"""The staging of tools/host_check.py, the check that loads this plugin's
route table through the real tehas host (its cargo step runs elsewhere:
it fetches the factory and builds the host).

The staging puts the plugin's three files and the host test module in a
clone of the factory, and mounts the module once in the host; staging a
second time changes nothing but the files. A clone at another commit
than the pinned one stops the check. A --factory folder that stands
already is refused and left as it is, and the check removes the clone
and cargo's build folder it made when it ends, on a pass, a fail and an
error (the clone and cargo stand in for the real ones: no network).
"""

import importlib.util
import shutil
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path
from types import ModuleType
from unittest import mock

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


class Folders(unittest.TestCase):
    """main() on its own folders, with a fake clone and a fake cargo."""

    def setUp(self) -> None:
        self.hc = tool()
        self.base = Path(tempfile.mkdtemp(prefix="host-check-test-"))
        self.addCleanup(shutil.rmtree, self.base, True)
        self.work = self.base / "work"
        self.cloned: list[Path] = []

    def fake_clone(self, into: Path) -> None:
        self.cloned.append(into)
        (into / self.hc.MODULE).parent.mkdir(parents=True)
        (into / self.hc.HOST).write_text("mod table_tests;\n", encoding="utf-8")

    def run_main(self, argv: list[str], cargo_rc: int = 0, held_ok: bool = True) -> int:
        def workspace() -> Path:
            self.work.mkdir()
            return self.work

        def held(factory: Path) -> None:
            if not held_ok:
                raise ValueError("another commit")

        # cargo writes into its build folder and ends with cargo_rc.
        cargo = [
            sys.executable,
            "-I",
            "-c",
            "import os, pathlib, sys; t = pathlib.Path(os.environ['CARGO_TARGET_DIR']);"
            " t.mkdir(parents=True); (t / 'built').write_text('x');"
            " pathlib.Path(sys.argv[2]).write_text(str(t)); sys.exit(int(sys.argv[1]))",
            str(cargo_rc),
            str(self.base / "target-was"),
        ]
        with (
            mock.patch.object(self.hc, "workspace", workspace),
            mock.patch.object(self.hc, "clone", self.fake_clone),
            mock.patch.object(self.hc, "held", held),
            mock.patch.object(self.hc, "CARGO", cargo),
        ):
            rc: int = self.hc.main(argv)
        return rc

    def test_a_factory_folder_that_stands_is_refused_and_left(self) -> None:
        factory = self.base / "factory"
        factory.mkdir()
        (factory / "mine").write_text("kept", encoding="utf-8")
        for argv in (["--factory", str(factory)], ["--factory", str(factory), "--stage-only"]):
            self.assertEqual(self.run_main(argv), 2)
        self.assertEqual(self.cloned, [])
        self.assertEqual((factory / "mine").read_text(encoding="utf-8"), "kept")
        self.assertEqual(sorted(p.name for p in factory.iterdir()), ["mine"])

    def test_stage_only_wants_a_named_folder(self) -> None:
        self.assertEqual(self.run_main(["--stage-only"]), 2)
        self.assertEqual(self.cloned, [])

    def test_the_clone_and_the_build_folder_go_on_a_pass(self) -> None:
        self.assertEqual(self.run_main([], cargo_rc=0), 0)
        self.assertEqual(self.cloned, [self.work / "factory"])
        target = Path((self.base / "target-was").read_text(encoding="utf-8"))
        self.assertEqual(target, self.work / "target")
        self.assertFalse(self.work.exists())

    def test_the_clone_and_the_build_folder_go_on_a_fail(self) -> None:
        self.assertEqual(self.run_main([], cargo_rc=101), 101)
        self.assertFalse(self.work.exists())

    def test_the_clone_goes_on_an_error(self) -> None:
        self.assertEqual(self.run_main([], held_ok=False), 2)
        self.assertEqual(len(self.cloned), 1)
        self.assertFalse(self.work.exists())

    def test_a_named_clone_goes_when_the_check_ends(self) -> None:
        factory = self.base / "factory"
        self.assertEqual(self.run_main(["--factory", str(factory)], cargo_rc=0), 0)
        self.assertEqual(self.cloned, [factory])
        self.assertFalse(factory.exists())
        self.assertFalse(self.work.exists())

    def test_a_named_clone_goes_on_an_error_of_stage_only(self) -> None:
        factory = self.base / "factory"
        argv = ["--factory", str(factory), "--stage-only"]
        self.assertEqual(self.run_main(argv, held_ok=False), 2)
        self.assertFalse(factory.exists())

    def test_stage_only_keeps_the_named_clone_for_the_caller(self) -> None:
        factory = self.base / "factory"
        self.assertEqual(self.run_main(["--factory", str(factory), "--stage-only"]), 0)
        self.assertTrue((factory / self.hc.MODULE).is_file())
        self.assertFalse(self.work.exists())


if __name__ == "__main__":
    unittest.main()
