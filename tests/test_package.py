"""The release package, `<name>-<tag>.plugin.tgz`, as plugin standard std4
section 3a writes it: what the archive may hold, the index and its
format, the archive's own rules, the reproducible writing, and the
package digest.

The packer is `tools/pack.py`. These tests read what it writes with the
standard library's own readers, never with the packer's code.

dist/ is built, never tracked. The laws run on a tree laid out as
`bin/build` lays it out, from the tracked data and a stand-in for the
component; the `Built` class reads the dist/ that `bin/build` wrote,
when there is one.

Run from the repository root, with the pinned tools of
tests/requirements.txt installed:

    python3 -I -m unittest discover -s tests
"""

import gzip
import hashlib
import json
import os
import re
import shutil
import subprocess
import sys
import tarfile
import tempfile
import unittest
import zlib
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT))

from tools import pack  # noqa: E402

PACKER = ROOT / "tools" / "pack.py"
INDEX = "tehas-package.sha256"
MANIFEST = "tehas-plugin.json"
TAG = "v0.0.0-test"
NAME = "github"
INDEX_LINE = re.compile(r"\A([0-9a-f]{64})  (\S(?:.*\S)?)\Z")
# The data bin/build copies into dist/, by its place in the package, and
# its tracked source. dist/HASHES is gone: the index replaces it.
DATA = {
    "dist/PROVENANCE": ROOT / "crates" / "PROVENANCE",
    "dist/routes.json": ROOT / "src" / "routes.json",
    "dist/operations.json": ROOT / "src" / "operations.json",
}
COMPONENT = "dist/wasm/adapter.wasm"
# A component's preamble: the magic, version 0x0d and layer 1.
PREAMBLE = b"\0asm\x0d\x00\x01\x00"
STAND_IN = PREAMBLE + b"stand-in"
# The world the component implements, the byte copy of the factory's, and
# the reader BUILD.md pins for reading a component's world back.
WORLD_WIT = ROOT / "wit" / "adapter.wit"
BUILD_MD = ROOT / "BUILD.md"
WASM_TOOLS = "1.264.0"


def world_imports(text: str) -> set[str]:
    """The interfaces the adapter world of `text` imports, by full name:
    the only imports a component of it may have."""
    package = re.search(r"^package ([a-z][a-z0-9-]*:[a-z][a-z0-9-]*)@(\S+);$", text, re.MULTILINE)
    if package is None:
        raise AssertionError("wit/adapter.wit: no package line")
    world = re.search(r"^world adapter \{\n(.*?)^\}", text, re.MULTILINE | re.DOTALL)
    if world is None:
        raise AssertionError("wit/adapter.wit: no adapter world")
    names = re.findall(r"^\s*import ([a-z][a-z0-9-]*);$", world.group(1), re.MULTILINE)
    return {f"{package.group(1)}/{name}@{package.group(2)}" for name in names}


def imports_outside_the_world(printed: str) -> list[str]:
    """Each import of a component's world, as `wasm-tools component wit`
    prints it, that the adapter world does not import: a wasi import
    among them."""
    allowed = world_imports(WORLD_WIT.read_text(encoding="utf-8"))
    found = re.findall(r"^\s*import ([^;]+);$", printed, re.MULTILINE)
    return [name for name in found if name not in allowed]


def members(archive: Path) -> list[tarfile.TarInfo]:
    with tarfile.open(archive, mode="r:gz") as tar:
        return tar.getmembers()


def entry_path(info: tarfile.TarInfo) -> str:
    """The entry's path, without the slash a directory entry may end in."""
    return info.name[:-1] if info.isdir() and info.name.endswith("/") else info.name


def contents(archive: Path) -> dict[str, bytes]:
    """Each regular file of the archive, by path, with its bytes."""
    found: dict[str, bytes] = {}
    with tarfile.open(archive, mode="r:gz") as tar:
        for info in tar.getmembers():
            if info.isfile():
                handle = tar.extractfile(info)
                assert handle is not None
                found[info.name] = handle.read()
    return found


def built_tree(base: Path) -> Path:
    """A tree laid out as bin/build lays it out: the manifest, the tracked
    data copied into dist/, and a stand-in for the component."""
    root = base / "tree"
    root.mkdir()
    shutil.copyfile(ROOT / MANIFEST, root / MANIFEST)
    for place, source in DATA.items():
        (root / place).parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(source, root / place)
    (root / COMPONENT).parent.mkdir(parents=True, exist_ok=True)
    (root / COMPONENT).write_bytes(STAND_IN)
    # The kit sources the manifest's kit row asks for, as the tree holds them.
    shutil.copytree(ROOT / "kit", root / "kit")
    return root


def fake_root(base: Path, manifest: dict[str, object]) -> Path:
    """A plugin tree with a manifest and a small dist/, for the packer's refusals."""
    root = base / "plugin"
    (root / "dist" / "wasm").mkdir(parents=True)
    (root / MANIFEST).write_text(json.dumps(manifest), encoding="utf-8")
    (root / "dist" / "routes.json").write_bytes(b"{}\n")
    (root / "dist" / "wasm" / "a.wasm").write_bytes(b"\0asm")
    return root


class Packed(unittest.TestCase):
    """A tree laid out as bin/build lays it out, packed once into a
    temporary directory."""

    tmp: tempfile.TemporaryDirectory[str]
    tree: Path
    archive: Path
    digest: str

    @classmethod
    def setUpClass(cls) -> None:
        cls.tmp = tempfile.TemporaryDirectory()
        cls.tree = built_tree(Path(cls.tmp.name))
        result = pack.pack(cls.tree, TAG, Path(cls.tmp.name))
        cls.archive = result.archive
        cls.digest = result.digest

    @classmethod
    def tearDownClass(cls) -> None:
        cls.tmp.cleanup()

    def test_the_archive_is_named_by_the_manifest_and_the_tag(self) -> None:
        self.assertEqual(self.archive.name, f"{NAME}-{TAG}.plugin.tgz")
        self.assertEqual(self.archive.parent, Path(self.tmp.name))

    # The archive's rules (3a, "The archive").

    def test_it_is_one_gzip_member(self) -> None:
        data = self.archive.read_bytes()
        self.assertEqual(data[:3], b"\x1f\x8b\x08", "not gzip with deflate")
        unpacker = zlib.decompressobj(wbits=31)
        unpacker.decompress(data)
        self.assertTrue(unpacker.eof, "the gzip member does not end")
        self.assertEqual(unpacker.unused_data, b"", "a second gzip member follows the first")

    def test_the_gzip_header_holds_no_name_and_time_zero(self) -> None:
        data = self.archive.read_bytes()
        self.assertEqual(data[3], 0, "the gzip header sets a flag: a name, a comment or an extra field")
        self.assertEqual(data[4:8], b"\0\0\0\0", "the gzip header's time is not 0")

    def test_it_is_a_posix_tar(self) -> None:
        raw = gzip.decompress(self.archive.read_bytes())
        self.assertGreaterEqual(len(raw), 1024)
        self.assertEqual(len(raw) % 512, 0, "the tar stream is not whole blocks")
        self.assertEqual(raw[257:263], b"ustar\0", "the first header is not ustar or pax")

    def test_every_entry_is_a_regular_file_or_a_directory(self) -> None:
        for info in members(self.archive):
            self.assertTrue(info.isfile() or info.isdir(), f"{info.name}: neither a regular file nor a directory")

    def test_every_path_is_relative_utf8_with_no_dot_segment(self) -> None:
        for info in members(self.archive):
            path = entry_path(info)
            path.encode("utf-8")
            self.assertFalse(path.startswith("/"), f"{path}: absolute")
            self.assertNotIn("\\", path, f"{path}: a backslash")
            for segment in path.split("/"):
                self.assertNotIn(segment, ("", ".", ".."), f"{path}: an empty, . or .. segment")

    def test_no_two_entries_share_a_path(self) -> None:
        paths = [entry_path(info) for info in members(self.archive)]
        self.assertEqual(len(paths), len(set(paths)), "two entries share a path")

    # Reproducible writing (3a, the builder SHOULD).

    def test_the_entries_are_sorted_by_path_as_bytes(self) -> None:
        paths = [entry_path(info).encode("utf-8") for info in members(self.archive)]
        self.assertEqual(paths, sorted(paths))

    def test_times_owners_and_groups_are_zero(self) -> None:
        for info in members(self.archive):
            self.assertEqual(info.mtime, 0, f"{info.name}: time")
            self.assertEqual((info.uid, info.gid), (0, 0), f"{info.name}: owner or group")
            self.assertEqual((info.uname, info.gname), ("", ""), f"{info.name}: owner or group name")

    def test_modes_are_0644_or_0755(self) -> None:
        for info in members(self.archive):
            wanted = {0o755} if info.isdir() else {0o644, 0o755}
            self.assertIn(info.mode, wanted, f"{info.name}: mode {info.mode:o}")

    # What it holds (3a, "What it holds").

    def test_the_root_holds_the_manifest_dist_and_the_index_alone(self) -> None:
        # The manifest names no skill files, so there is no skills/.
        tops = {entry_path(info).split("/")[0] for info in members(self.archive)}
        self.assertEqual(tops, {MANIFEST, "dist", INDEX})

    def test_dist_is_packed_whole(self) -> None:
        packed = {p: b for p, b in contents(self.archive).items() if p.startswith("dist/")}
        tree = {
            p.relative_to(self.tree).as_posix(): p.read_bytes()
            for p in (self.tree / "dist").rglob("*")
            if p.is_file()
        }
        # The kit travels from kit/ to its places under dist/kit/, which
        # is where the image build takes it.
        tree["dist/kit/kit.json"] = (self.tree / "kit" / "kit.json").read_bytes()
        tree["dist/kit/bin/gh"] = (self.tree / "kit" / "bin" / "gh").read_bytes()
        self.assertEqual(packed, tree)

    def test_dist_holds_the_mapping_the_operations_the_provenance_and_the_component(
        self,
    ) -> None:
        # routes.json and operations.json stay at their dist/ places in
        # the package, as the factory's check reads them; no dist/HASHES,
        # since the index holds every file.
        packed = {p: b for p, b in contents(self.archive).items() if p.startswith("dist/")}
        kit_places = {
            "dist/kit/kit.json": ROOT / "kit" / "kit.json",
            "dist/kit/bin/gh": ROOT / "kit" / "bin" / "gh",
        }
        self.assertEqual(set(packed), {*DATA, COMPONENT, *kit_places})
        for place, source in DATA.items():
            self.assertEqual(packed[place], source.read_bytes(), f"{place} is not its tracked source")
        for place, source in kit_places.items():
            self.assertEqual(packed[place], source.read_bytes(), f"{place} is not its tracked source")

    def test_the_manifest_is_the_commits_byte_for_byte(self) -> None:
        self.assertEqual(contents(self.archive)[MANIFEST], (ROOT / MANIFEST).read_bytes())

    # The index (3a, "The index").

    def test_the_index_is_sha256sum_rows_ending_with_a_newline(self) -> None:
        text = contents(self.archive)[INDEX].decode("utf-8")
        self.assertTrue(text.endswith("\n"), "the index does not end with a newline")
        lines = text[:-1].split("\n")
        for line in lines:
            self.assertRegex(line, INDEX_LINE, f"{line!r}: not 64 lower-case hex, two spaces, a path")

    def test_the_index_is_sorted_by_path_as_bytes_each_path_once(self) -> None:
        text = contents(self.archive)[INDEX].decode("utf-8")
        paths = [line.split("  ", 1)[1].encode("utf-8") for line in text.splitlines()]
        self.assertEqual(paths, sorted(paths), "the index is not sorted by path as bytes")
        self.assertEqual(len(paths), len(set(paths)), "the index names a path twice")

    def test_the_index_lists_every_other_file_and_nothing_else(self) -> None:
        files = contents(self.archive)
        rows = {}
        for line in files[INDEX].decode("utf-8").splitlines():
            digest, path = line.split("  ", 1)
            rows[path] = digest
        self.assertNotIn(INDEX, rows, "the index lists itself")
        self.assertEqual(set(rows), set(files) - {INDEX})
        for path, digest in rows.items():
            self.assertEqual(hashlib.sha256(files[path]).hexdigest(), digest, f"{path}: not its row's hash")

    # The digest, and the same digest twice.

    def test_the_digest_is_the_sha256_of_the_index(self) -> None:
        index = contents(self.archive)[INDEX]
        self.assertEqual(self.digest, hashlib.sha256(index).hexdigest())

    def test_two_packs_write_the_same_bytes_and_digest(self) -> None:
        # The second pack reads a copy of the tree at another place, with
        # other times and modes on its files: none of it reaches the archive.
        with tempfile.TemporaryDirectory() as other:
            copy = Path(other) / "tree"
            copy.mkdir()
            shutil.copy2(self.tree / MANIFEST, copy / MANIFEST)
            shutil.copytree(self.tree / "dist", copy / "dist")
            shutil.copytree(self.tree / "kit", copy / "kit")
            for path in [copy / MANIFEST, *(copy / "dist").rglob("*"), *(copy / "kit").rglob("*")]:
                os.utime(path, (1_234_567_890, 1_234_567_890))
                if path.is_file():
                    path.chmod(0o600)
            again = pack.pack(copy, TAG, Path(other))
            self.assertEqual(again.digest, self.digest)
            self.assertEqual(again.archive.read_bytes(), self.archive.read_bytes())

    def test_the_command_writes_the_archive_and_prints_the_digest(self) -> None:
        with tempfile.TemporaryDirectory() as out:
            done = subprocess.run(
                [sys.executable, "-I", str(PACKER), str(self.tree), TAG, out],
                capture_output=True,
                text=True,
                check=False,
            )
            self.assertEqual(done.returncode, 0, done.stderr)
            self.assertEqual(done.stdout, f"{self.digest}\n")
            written = Path(out) / f"{NAME}-{TAG}.plugin.tgz"
            self.assertEqual(written.read_bytes(), self.archive.read_bytes())


class Imports(unittest.TestCase):
    """The adapter plugin's rule: the component imports only the adapter
    world's interfaces, and no wasi. The reader of a printed world is
    held here on its own; the `Built` class runs it over the component."""

    def test_the_worlds_imports_are_read_from_its_text(self) -> None:
        text = (
            "package tehas:adapter@2.1.0;\n\ninterface a {}\n\n"
            "world other {\n  import b;\n}\n\n"
            "world adapter {\n  import a;\n  import c;\n  export site;\n}\n"
        )
        self.assertEqual(world_imports(text), {"tehas:adapter/a@2.1.0", "tehas:adapter/c@2.1.0"})

    def test_the_copy_of_the_world_names_imports(self) -> None:
        self.assertTrue(world_imports(WORLD_WIT.read_text(encoding="utf-8")), "wit/adapter.wit: the world imports nothing")

    def test_a_world_import_passes_and_a_wasi_import_does_not(self) -> None:
        printed = (
            "package root:component;\n\nworld root {\n"
            "  import tehas:adapter/outcome@3.1.0;\n"
            "  import tehas:adapter/http@3.1.0;\n"
            "  import wasi:io/streams@0.2.6;\n"
            "  import tehas:adapter/other@3.1.0;\n"
            "  import tehas:adapter/http@2.0.0;\n\n"
            "  export tehas:adapter/site@3.1.0;\n}\n"
        )
        self.assertEqual(
            imports_outside_the_world(printed),
            ["wasi:io/streams@0.2.6", "tehas:adapter/other@3.1.0", "tehas:adapter/http@2.0.0"],
        )


@unittest.skipUnless((ROOT / "dist").is_dir(), "no dist/: bin/build has not run here")
class Built(unittest.TestCase):
    """The dist/ bin/build wrote: the tracked data, the component, and
    nothing else; packed twice, the same bytes and digest."""

    def test_dist_holds_the_data_and_the_component_alone(self) -> None:
        present = {
            p.relative_to(ROOT).as_posix() for p in (ROOT / "dist").rglob("*") if p.is_file() or p.is_symlink()
        }
        self.assertEqual(present, {*DATA, COMPONENT})
        for place, source in DATA.items():
            self.assertEqual((ROOT / place).read_bytes(), source.read_bytes(), f"{place} is not its tracked source")

    def test_the_component_is_a_component(self) -> None:
        data = (ROOT / COMPONENT).read_bytes()
        self.assertEqual(data[: len(PREAMBLE)], PREAMBLE, f"{COMPONENT} is not a component")
        self.assertGreater(len(data), len(STAND_IN), f"{COMPONENT} is the stand-in")

    def test_the_component_imports_the_adapter_world_alone(self) -> None:
        # Read back with the pinned reader, when it is on PATH: the
        # package job installs it and runs this over the dist/ it wrote.
        tool = shutil.which("wasm-tools")
        if tool is None:
            self.skipTest("wasm-tools is not on PATH")
        assert tool is not None
        version = subprocess.run([tool, "--version"], capture_output=True, text=True, check=True).stdout.split()
        if version[1:2] != [WASM_TOOLS]:
            self.skipTest(f"wasm-tools is not the pinned {WASM_TOOLS}")
        printed = subprocess.run(
            [tool, "component", "wit", str(ROOT / COMPONENT)], capture_output=True, text=True, check=True
        ).stdout
        self.assertRegex(printed, r"(?m)^\s*import ", f"{COMPONENT} prints no import")
        self.assertEqual(imports_outside_the_world(printed), [], f"{COMPONENT} imports outside the adapter world")
        # BUILD.md, The recipe, says what the reader prints: the same names.
        said = BUILD_MD.read_text(encoding="utf-8")
        self.assertEqual(
            sorted(re.findall(r"`((?:import|export) tehas:[^`]+)`", said)),
            sorted(re.findall(r"^\s*((?:import|export) [^;]+);$", printed, re.MULTILINE)),
            "BUILD.md, step 4, does not name what the component imports and exports",
        )

    def test_two_packs_of_the_built_tree_agree(self) -> None:
        with tempfile.TemporaryDirectory() as one, tempfile.TemporaryDirectory() as two:
            first = pack.pack(ROOT, TAG, Path(one))
            second = pack.pack(ROOT, TAG, Path(two))
            self.assertEqual(first.digest, second.digest)
            self.assertEqual(first.archive.read_bytes(), second.archive.read_bytes())


class Skills(unittest.TestCase):
    """skills/ goes into the package when the manifest names skill files,
    and then only the files it names."""

    def test_named_skill_files_are_packed_and_others_are_not(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = fake_root(Path(tmp), {"name": "fake", "skills": ["skills/one/SKILL.md"]})
            (root / "skills" / "one").mkdir(parents=True)
            (root / "skills" / "one" / "SKILL.md").write_bytes(b"# one\n")
            (root / "skills" / "loose.md").write_bytes(b"# loose\n")
            result = pack.pack(root, TAG, Path(tmp))
            files = contents(result.archive)
            self.assertEqual(files["skills/one/SKILL.md"], b"# one\n")
            self.assertNotIn("skills/loose.md", files)

    def test_no_skills_named_means_no_skills_packed(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = fake_root(Path(tmp), {"name": "fake"})
            (root / "skills").mkdir()
            (root / "skills" / "loose.md").write_bytes(b"# loose\n")
            result = pack.pack(root, TAG, Path(tmp))
            tops = {entry_path(info).split("/")[0] for info in members(result.archive)}
            self.assertEqual(tops, {MANIFEST, "dist", INDEX})


class Kit(unittest.TestCase):
    """The container kit: when the manifest carries its kit fields the
    package also carries the kit at dist/kit/, whole and as the row
    holds it; a kit that breaks its rules is refused and nothing is
    written. A manifest with no kit changes nothing: a plugin with no
    forge command line ships no kit. The kit's test file and the test
    fixture are test files and never reach the package."""

    program: bytes = b"#!/bin/sh\n# the kit's gh\n"

    def kit_fields(self) -> dict[str, object]:
        return {"name": "fake", "adapter": {"kit_names": ["gh"], "kit_sha256": "0" * 64}}

    def kit_json(self, program_sha: str | None = None, extra: dict[str, object] | None = None) -> str:
        digest = program_sha if program_sha is not None else hashlib.sha256(self.program).hexdigest()
        doc: dict[str, object] = {
            "kit": 1,
            "programs": [{"name": "gh", "path": "dist/kit/bin/gh", "sha256": digest}],
            "tools": [
                {
                    "name": "gh-cli",
                    "url": "https://example.invalid/gh.tgz",
                    "sha256": "0" * 64,
                    "member": "gh_linux/bin/gh",
                }
            ],
            "git_user": "x-access-token",
            "env_prefixes": ["GH_"],
        }
        if extra is not None:
            doc.update(extra)
        return json.dumps(doc)

    def kit_root(
        self,
        base: Path,
        *,
        fields: dict[str, object] | None = None,
        kit_json: str | None = None,
        program: bytes | None = None,
        with_kit_files: bool = True,
    ) -> Path:
        """A plugin tree with the manifest and a small dist/, plus the kit
        sources as the repository holds them: kit/kit.json, kit/bin/gh
        and the kit's own test file."""
        root = fake_root(base, self.kit_fields() if fields is None else fields)
        if not with_kit_files:
            return root
        (root / "kit" / "bin").mkdir(parents=True)
        (root / "kit" / "kit.json").write_text(
            self.kit_json() if kit_json is None else kit_json, encoding="utf-8"
        )
        (root / "kit" / "bin" / "gh").write_bytes(self.program if program is None else program)
        (root / "kit" / "gh_test.sh").write_bytes(b"#!/bin/sh\n# a test file\n")
        return root

    def refused(self, root: Path, tag: str = TAG) -> None:
        out = root.parent / "out"
        out.mkdir(exist_ok=True)
        with self.assertRaises(pack.PackError):
            pack.pack(root, tag, out)
        self.assertEqual(list(out.iterdir()), [], "a refused pack left a file behind")

    def test_a_kit_packs_whole_at_dist_kit_with_the_manifest_fields(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = self.kit_root(Path(tmp))
            result = pack.pack(root, TAG, Path(tmp))
            files = contents(result.archive)
            self.assertEqual(files["dist/kit/kit.json"], (root / "kit" / "kit.json").read_bytes())
            self.assertEqual(files["dist/kit/bin/gh"], self.program)
            modes = {entry_path(info): info.mode for info in members(result.archive)}
            self.assertEqual(modes["dist/kit/bin/gh"], 0o755, "the program is not mode 755")
            self.assertEqual(modes["dist/kit/kit.json"], 0o644, "kit.json is not mode 644")
            rows = {
                line.split("  ", 1)[1]: line.split("  ", 1)[0]
                for line in files[INDEX].decode("utf-8").splitlines()
            }
            self.assertEqual(rows["dist/kit/kit.json"], hashlib.sha256(files["dist/kit/kit.json"]).hexdigest())
            self.assertEqual(rows["dist/kit/bin/gh"], hashlib.sha256(self.program).hexdigest())
            tops = {entry_path(info).split("/")[0] for info in members(result.archive)}
            self.assertEqual(tops, {MANIFEST, "dist", INDEX})

    def test_a_hash_mismatch_refuses(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = self.kit_root(Path(tmp), kit_json=self.kit_json("f" * 64))
            self.refused(root)

    def test_a_missing_program_refuses(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = self.kit_root(Path(tmp), program=b"")
            (root / "kit" / "bin" / "gh").unlink()
            self.refused(root)

    def test_a_missing_kit_json_refuses(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = self.kit_root(Path(tmp))
            (root / "kit" / "kit.json").unlink()
            self.refused(root)

    def test_an_unknown_kit_json_key_refuses(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = self.kit_root(Path(tmp), kit_json=self.kit_json(extra={"shells": ["/bin/sh"]}))
            self.refused(root)

    def test_an_oversize_kit_json_refuses(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = self.kit_root(Path(tmp), kit_json=self.kit_json(extra={"env_prefixes": ["GH_" * 8000]}))
            self.refused(root)

    def test_a_program_with_a_wrong_first_line_refuses(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            program = b"#!/usr/bin/python3\nprint('not a shell program')\n"
            root = self.kit_root(
                Path(tmp),
                kit_json=self.kit_json(hashlib.sha256(program).hexdigest()),
                program=program,
            )
            self.refused(root)

    def test_a_manifest_with_no_kit_packs_as_before_with_no_dist_kit(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = self.kit_root(Path(tmp), fields={"name": "fake"})
            result = pack.pack(root, TAG, Path(tmp))
            tops = {entry_path(info).split("/")[0] for info in members(result.archive)}
            self.assertEqual(tops, {MANIFEST, "dist", INDEX})
            self.assertNotIn("dist/kit/kit.json", contents(result.archive))

    def test_the_kit_test_file_and_the_fixture_never_appear_in_the_package(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = self.kit_root(Path(tmp))
            (root / "tests" / "fixtures").mkdir(parents=True)
            (root / "tests" / "fixtures" / "tehas-ask").write_bytes(b"#!/bin/sh\n# a fixture\n")
            result = pack.pack(root, TAG, Path(tmp))
            names = " ".join(entry_path(info) for info in members(result.archive))
            self.assertNotIn("gh_test.sh", names)
            self.assertNotIn("tehas-ask", names)

    def test_a_name_that_stands_twice_across_program_and_tool_refuses(self) -> None:
        # The factory's own words: one word names one thing across the
        # programs and the tools together, and the packer refuses before
        # an image build could, refusing too late.
        with tempfile.TemporaryDirectory() as tmp:
            doc = json.loads(self.kit_json())
            doc["tools"][0]["name"] = "gh"
            root = self.kit_root(Path(tmp), kit_json=json.dumps(doc))
            with self.assertRaises(pack.PackError) as got:
                pack.pack(root, TAG, Path(tmp))
            self.assertIn(
                "the kit names gh twice", str(got.exception), "the refusal says it as the factory does"
            )

    def test_a_tool_name_off_its_word_refuses(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            doc = json.loads(self.kit_json())
            doc["tools"][0]["name"] = "Gh cli"
            root = self.kit_root(Path(tmp), kit_json=json.dumps(doc))
            self.refused(root)

    def test_a_tool_hash_that_is_no_64_hex_digits_refuses(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            doc = json.loads(self.kit_json())
            doc["tools"][0]["sha256"] = "z" * 64
            root = self.kit_root(Path(tmp), kit_json=json.dumps(doc))
            self.refused(root)


class Refusals(unittest.TestCase):
    """The packer writes nothing a host would refuse: it stops instead."""

    def refused(self, root: Path, tag: str = TAG) -> None:
        out = root.parent / "out"
        out.mkdir(exist_ok=True)
        with self.assertRaises(pack.PackError):
            pack.pack(root, tag, out)
        self.assertEqual(list(out.iterdir()), [], "a refused pack left a file behind")

    def test_a_symbolic_link_in_dist_is_refused(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = fake_root(Path(tmp), {"name": "fake"})
            (root / "dist" / "link").symlink_to("routes.json")
            self.refused(root)

    def test_a_fifo_in_dist_is_refused(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = fake_root(Path(tmp), {"name": "fake"})
            os.mkfifo(root / "dist" / "pipe")
            self.refused(root)

    def test_a_backslash_in_a_name_is_refused(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = fake_root(Path(tmp), {"name": "fake"})
            (root / "dist" / "a\\b").write_bytes(b"x")
            self.refused(root)

    def test_a_name_that_is_not_utf8_is_refused(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = fake_root(Path(tmp), {"name": "fake"})
            with open(os.path.join(os.fsencode(root / "dist"), b"\xff.bin"), "wb") as handle:
                handle.write(b"x")
            self.refused(root)

    def test_a_missing_dist_is_refused(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = fake_root(Path(tmp), {"name": "fake"})
            shutil.rmtree(root / "dist")
            self.refused(root)

    def test_a_tag_that_is_not_one_file_name_word_is_refused(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = fake_root(Path(tmp), {"name": "fake"})
            for tag in ("", "../v1", "v1/x", ".v1"):
                self.refused(root, tag)

    def test_a_named_skill_that_is_a_link_is_refused(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = fake_root(Path(tmp), {"name": "fake", "skills": ["skills/a.md"]})
            (root / "skills").mkdir()
            (root / "skills" / "a.md").symlink_to(root / MANIFEST)
            self.refused(root)

    def test_a_named_skill_outside_skills_is_refused(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = fake_root(Path(tmp), {"name": "fake", "skills": ["dist/routes.json"]})
            self.refused(root)


if __name__ == "__main__":
    unittest.main()
