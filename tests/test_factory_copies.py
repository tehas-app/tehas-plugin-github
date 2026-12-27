"""The files copied from the factory, held to the factory's bytes.

`wit/` and `crates/` hold copies whose owner is the factory (BUILD.md,
The recipe). `crates/factory.sha256` lists the sha256 of each, and here
every copy matches its row: a changed file, one added and one missing
are each refused. The list says that a copy did not move by itself, not
that it is the factory's: that is `tools/host_check.py`, which compares
the copies with the commit `crates/PROVENANCE` names, by the function
the last class here drives on a factory made of the copies.

Run from the repository root, with the pinned tools of
tests/requirements.txt installed:

    python3 -I -m unittest discover -s tests
"""

import re
import shutil
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT))

from tools import factory_copies as fc  # noqa: E402

TOOL = Path("tools") / "factory_copies.py"
COMMIT = "0123456789" * 4


def copy_of_the_copies(base: Path) -> Path:
    """A tree with this repository's copies, their list, the rows that
    name their source, and the tool."""
    root = base / "plugin"
    for folder in ("wit", "crates", "schema"):
        shutil.copytree(ROOT / folder, root / folder)
    (root / "tools").mkdir()
    shutil.copyfile(ROOT / TOOL, root / TOOL)
    return root


class Fixture(unittest.TestCase):
    def setUp(self) -> None:
        self.base = Path(tempfile.mkdtemp(prefix="factory-copies-"))
        self.addCleanup(shutil.rmtree, self.base, True)
        self.root = copy_of_the_copies(self.base)


class TheList(Fixture):
    def test_every_copy_is_the_one_listed(self) -> None:
        self.assertEqual(fc.unlisted(ROOT), [])

    def test_the_list_is_as_the_tool_writes_it(self) -> None:
        self.assertEqual((ROOT / fc.SUMS).read_text(encoding="utf-8"), fc.listing(ROOT))

    def test_the_list_holds_the_world_the_ports_and_the_sum(self) -> None:
        # Named here by hand, so that a walk that misses a folder does not
        # shorten the list and the check of it together.
        names = {line.split("  ", 1)[1] for line in (ROOT / fc.SUMS).read_text(encoding="utf-8").splitlines()}
        world = {f"wit/{name}.wit" for name in ("adapter", "blobs", "credential", "http", "log")}
        self.assertEqual({n for n in names if n.startswith("wit/")}, world)
        self.assertEqual({n for n in names if n.startswith("crates/tehas-core/")}, {"crates/tehas-core/src/sum.rs"})
        ports = {
            p.relative_to(ROOT).as_posix() for p in (ROOT / "crates" / "tehas-ports").rglob("*") if p.is_file()
        }
        self.assertIn("crates/tehas-ports/Cargo.toml", ports)
        self.assertEqual({n for n in names if n.startswith("crates/tehas-ports/")}, ports)
        self.assertEqual(len(names), len(world) + 1 + len(ports))

    def test_the_glue_is_there_and_not_listed(self) -> None:
        listed = (ROOT / fc.SUMS).read_text(encoding="utf-8")
        for name in fc.GLUE:
            self.assertTrue((ROOT / name).is_file(), f"{name}: named as glue, and not there")
            self.assertNotIn(f"  {name}\n", listed)

    def test_a_changed_copy_is_refused(self) -> None:
        for name in ("wit/adapter.wit", "crates/tehas-ports/src/fake/world.rs", "crates/tehas-core/src/sum.rs"):
            with self.subTest(name):
                path = self.root / name
                was = path.read_bytes()
                path.write_bytes(was + b"// one comment more\n")
                self.assertEqual(fc.unlisted(self.root), [f"{name}: changed"])
                path.write_bytes(was)
                self.assertEqual(fc.unlisted(self.root), [])

    def test_a_file_added_is_refused(self) -> None:
        for name in ("wit/more.wit", "crates/tehas-ports/build.rs", "crates/tehas-core/src/more.rs", "crates/more/lib.rs"):
            with self.subTest(name):
                path = self.root / name
                path.parent.mkdir(exist_ok=True)
                path.write_bytes(b"\n")
                self.assertEqual(fc.unlisted(self.root), [f"{name}: not listed"])
                path.unlink()

    def test_a_copy_that_is_missing_or_a_link_is_refused(self) -> None:
        name = "crates/tehas-ports/src/runs.rs"
        path = self.root / name
        path.unlink()
        self.assertEqual(fc.unlisted(self.root), [f"{name}: missing"])
        path.symlink_to(ROOT / name)
        self.assertEqual(fc.unlisted(self.root), [f"{name}: a link, not a copy"])

    def test_a_folder_that_is_a_link_is_refused(self) -> None:
        for name in ("wit", "crates/tehas-ports/src"):
            with self.subTest(name):
                shutil.move(self.root / name, self.base / "elsewhere")
                (self.root / name).symlink_to(self.base / "elsewhere")
                self.assertIn(f"{name}: a link, not a copy", fc.unlisted(self.root))
                (self.root / name).unlink()
                shutil.move(self.base / "elsewhere", self.root / name)

    def test_the_command_writes_nothing_where_a_link_stands(self) -> None:
        outside = self.base / "outside"
        outside.write_bytes(b"mine\n")
        for name in (fc.SUMS, "wit/log.wit"):
            with self.subTest(name):
                path = self.root / name
                was = path.read_bytes()
                listed = (self.root / fc.SUMS).read_bytes()
                path.unlink()
                path.symlink_to(outside)
                ran = subprocess.run([sys.executable, "-I", str(self.root / TOOL)], capture_output=True, text=True)
                self.assertEqual(ran.returncode, 2)
                self.assertIn(f"{name}: a link", ran.stderr)
                self.assertEqual(outside.read_bytes(), b"mine\n")
                path.unlink()
                path.write_bytes(was)
                self.assertEqual((self.root / fc.SUMS).read_bytes(), listed)

    def test_the_one_command_writes_the_list(self) -> None:
        (self.root / "wit" / "log.wit").write_bytes(b"package tehas:adapter@9.9.9;\n")
        self.assertNotEqual(fc.unlisted(self.root), [])
        subprocess.run([sys.executable, "-I", str(self.root / TOOL)], check=True, capture_output=True)
        self.assertEqual(fc.unlisted(self.root), [])

    def test_build_md_names_the_command(self) -> None:
        text = (ROOT / "BUILD.md").read_text(encoding="utf-8")
        self.assertTrue(f"python3 -I {TOOL.as_posix()}\n" in text, f"BUILD.md does not name {TOOL}")


class TheCommit(Fixture):
    """The one revision, read from crates/PROVENANCE."""

    def rows(self, ports: str, core: str) -> None:
        path = self.root / fc.PROVENANCE
        text = path.read_text(encoding="utf-8")
        text = re.sub(r"(?m)^tehas-ports\.rev = .*$", f"tehas-ports.rev = {ports}", text)
        path.write_text(re.sub(r"(?m)^tehas-core\.rev = .*$", f"tehas-core.rev = {core}", text), encoding="utf-8")

    def test_it_is_the_one_both_rows_name(self) -> None:
        self.assertRegex(fc.commit(ROOT), r"\A[0-9a-f]{40}\Z")
        self.rows(COMMIT, COMMIT)
        self.assertEqual(fc.commit(self.root), COMMIT)

    def test_two_revisions_or_a_short_one_are_refused(self) -> None:
        for ports, core in ((COMMIT, fc.commit(ROOT)), (COMMIT[:12], COMMIT[:12]), ("", "")):
            with self.subTest(ports=ports, core=core):
                self.rows(ports, core)
                with self.assertRaises(ValueError):
                    fc.commit(self.root)

    def test_no_other_tool_names_a_revision_of_the_factory(self) -> None:
        text = (ROOT / "tools" / "host_check.py").read_text(encoding="utf-8")
        self.assertIsNone(re.search(r"\b[0-9a-f]{40}\b", text), "tools/host_check.py names a commit of its own")


class TheFactory(Fixture):
    """The copies against a factory's tree: here one made of the copies,
    with the files beside them that are not copied."""

    def setUp(self) -> None:
        super().setUp()
        self.factory = self.base / "factory"
        api = self.factory / "api" / "adapter"
        shutil.copytree(self.root / "wit", api)
        (api / "shapes-3.1.0.txt").write_bytes(b"a drift list\n")
        shutil.copyfile(self.root / fc.SCHEMA, self.factory / "api" / "plugin-manifest.schema.json")
        ports = self.factory / "console" / "ports"
        shutil.copytree(self.root / "crates" / "tehas-ports", ports)
        (ports / "tests").mkdir()
        (ports / "tests" / "laws.rs").write_bytes(b"// not copied\n")
        core = self.factory / "console" / "core"
        shutil.copytree(self.root / "crates" / "tehas-core", core)
        (core / "src" / "lib.rs").write_bytes(b"// the factory's own header\n")

    def test_the_factorys_own_bytes_pass(self) -> None:
        self.assertEqual(fc.apart(self.root, self.factory), [])

    def test_a_copy_that_differs_is_named_even_with_its_sum_made_again(self) -> None:
        # What the list alone does not see: a copy edited here, or taken
        # from another commit than the one named, and listed afresh.
        for name in ("wit/adapter.wit", "crates/tehas-ports/src/code_host.rs", "crates/tehas-core/src/sum.rs", fc.SCHEMA):
            with self.subTest(name):
                path = self.root / name
                was = path.read_bytes()
                path.write_bytes(was + b"\n")
                (self.root / fc.SUMS).write_text(fc.listing(self.root), encoding="utf-8")
                self.assertEqual(fc.unlisted(self.root), [])
                self.assertEqual(fc.apart(self.root, self.factory), [f"{name}: not the factory's bytes"])
                path.write_bytes(was)

    def test_a_file_the_factory_has_and_no_copy_holds_is_named(self) -> None:
        (self.factory / "console" / "ports" / "src" / "newer.rs").write_bytes(b"\n")
        (self.factory / "api" / "adapter" / "newer.wit").write_bytes(b"\n")
        self.assertEqual(
            fc.apart(self.root, self.factory),
            ["crates/tehas-ports/src/newer.rs: not copied", "wit/newer.wit: not copied"],
        )

    def test_a_link_in_the_plugins_tree_is_named(self) -> None:
        # Each link leads to the factory's own bytes, which are equal.
        for name, there in (
            ("wit/log.wit", "api/adapter/log.wit"),
            ("wit", "api/adapter"),
            ("crates/tehas-ports/src", "console/ports/src"),
            (fc.SCHEMA, "api/plugin-manifest.schema.json"),
        ):
            with self.subTest(name):
                shutil.move(self.root / name, self.base / "aside")
                (self.root / name).symlink_to(self.factory / there)
                self.assertIn(f"{name}: a link, not a copy", fc.apart(self.root, self.factory))
                (self.root / name).unlink()
                shutil.move(self.base / "aside", self.root / name)
                self.assertEqual(fc.apart(self.root, self.factory), [])

    def test_a_link_in_the_factorys_tree_is_named(self) -> None:
        for name in ("api/adapter/log.wit", "api/adapter", "console/ports/src", "console/ports/src/fake", "console"):
            with self.subTest(name):
                shutil.move(self.factory / name, self.base / "aside")
                (self.factory / name).symlink_to(self.base / "aside")
                self.assertIn(f"the factory's {name}: a link", fc.apart(self.root, self.factory))
                (self.factory / name).unlink()
                shutil.move(self.base / "aside", self.factory / name)

    def test_a_copy_the_factory_does_not_have_is_named(self) -> None:
        (self.factory / "console" / "ports" / "src" / "runs.rs").unlink()
        self.assertEqual(
            fc.apart(self.root, self.factory), ["crates/tehas-ports/src/runs.rs: the factory has no such file"]
        )


if __name__ == "__main__":
    unittest.main()
