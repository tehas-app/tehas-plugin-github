"""The image install laws: the factory's own installer, vendored whole
at tests/factory/kit-install (its hash and reason in the provenance
file), run over the kit exactly as our packer ships it. The run is
driven the way tehas-app/tehas-factory test/kit_install_test.sh drives
it: a PATH of the case's own, so what answers to command -v is what the
case placed, curl a stand-in handing out the archive the case made, and
rm a standing in that only records its calls, guarding the host's own
/usr/bin while making the attempt to leave it a law of its own.
KIT_ROOT and KIT_BIN are the seams the installer names (tehas-app/tehas-plugin-github#125).

Run from the repository root, with the pinned tools of
tests/requirements.txt installed:

    python3 -I -m unittest discover -s tests
"""

import hashlib
import json
import os
import shutil
import subprocess
import sys
import tarfile
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT))

from tools import pack  # noqa: E402

INSTALLER = ROOT / "tests" / "factory" / "kit-install"
MANIFEST = "tehas-plugin.json"
TAG = "v0.0.0-test"
MEMBER = "gh_2.107.0_linux_amd64/bin/gh"
PROGRAM = b"#!/bin/sh\n# the kit's gh\nexit 0\n"
TOOL_BIN = b"#!/bin/sh\n# the tool's gh\nexit 0\n"
# The commands the installer may answer to: the case's jail, as the
# factory's test jails its run.
TOOLS = [
    "cat", "chmod", "cp", "cut", "grep", "gzip", "head", "install", "ln",
    "mkdir", "mktemp", "rm", "sha256sum", "sh", "sort", "tar", "uniq", "jq",
]
CURL_STUB = """#!/bin/sh
prev=""
for a in "$@"; do
  [ "$prev" = -o ] && cp "$TEHAS_TOOL" "$a"
  prev=$a
done
"""
RM_STUB = """#!/bin/sh
printf '%s\\n' "$@" >> "$RM_LOG"
"""


def sha(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


class KitInstall(unittest.TestCase):
    """The packed kit, installed by the factory's installer: its places,
    its modes, and the refusals that leave no half kit."""

    def setUp(self) -> None:
        self.tmp = tempfile.TemporaryDirectory()
        self.base = Path(self.tmp.name)
        self.jail = self.base / "usrbin"
        self.stub = self.base / "stub"
        self.jail.mkdir()
        self.stub.mkdir()
        for name in TOOLS:
            found = shutil.which(name)
            self.assertIsNotNone(found, f"the host carries no {name} to jail")
            assert found is not None
            os.symlink(found, self.jail / name)
        (self.stub / "curl").write_text(CURL_STUB, encoding="utf-8")
        (self.stub / "rm").write_text(RM_STUB, encoding="utf-8")
        for stub in (self.stub / "curl", self.stub / "rm"):
            stub.chmod(0o755)

    def tearDown(self) -> None:
        self.tmp.cleanup()

    def tool_archive(self, member_is_link: bool = False) -> Path:
        src = self.base / "src" / "gh_2.107.0_linux_amd64" / "bin"
        src.mkdir(parents=True, exist_ok=True)
        tool = src / "gh"
        if member_is_link:
            (src / "README").write_bytes(b"an arm no kit names\n")
            tool.symlink_to("../README")
        else:
            tool.write_bytes(TOOL_BIN)
        archive = self.base / "tool.tgz"
        with tarfile.open(archive, "w:gz") as tar:
            tar.add(self.base / "src" / "gh_2.107.0_linux_amd64", arcname="gh_2.107.0_linux_amd64")
        return archive

    def kit_doc(self, *, tool_name: str = "gh-cli", tool_sha: str | None = None,
                program_sha: str | None = None, member: str = MEMBER) -> str:
        return json.dumps({
            "kit": 1,
            "programs": [{"name": "gh", "path": "dist/kit/bin/gh",
                          "sha256": program_sha if program_sha is not None else sha(PROGRAM)}],
            "tools": [{"name": tool_name, "url": "https://tool.invalid/gh.tgz",
                       "sha256": tool_sha if tool_sha is not None else self._tool_sha,
                       "member": member}],
            "git_user": "x-access-token",
            "env_prefixes": ["GH_"],
        })

    def kit_folder(self, **fields: object) -> Path:
        """A kit folder as the image build finds it unpacked, laid out by
        the case, as the factory's own test lays one out: the refusals
        below never pass the packer, the image build must still stop."""
        member_is_link = bool(fields.pop("member_is_link", False))
        archive = self.tool_archive(member_is_link=member_is_link)
        self._tool_sha = sha(archive.read_bytes())
        self.tool_for_installer = archive
        kit_dir = self.base / "kit"
        (kit_dir / "bin").mkdir(parents=True)
        (kit_dir / "kit.json").write_text(self.kit_doc(**fields), encoding="utf-8")  # type: ignore[arg-type]
        (kit_dir / "bin" / "gh").write_bytes(PROGRAM)
        return kit_dir

    def packed_kit(self) -> Path:
        """The kit as the package carries it: a tree packed by our own
        packer, the dist/kit taken back out of the archive."""
        archive = self.tool_archive(member_is_link=False)
        self._tool_sha = sha(archive.read_bytes())
        self.tool_for_installer = archive
        doc = self.kit_doc()
        root = self.base / "plugin"
        (root / "dist" / "wasm").mkdir(parents=True)
        (root / MANIFEST).write_text(
            json.dumps({"name": "github", "adapter": {"kit_names": ["gh", "gh-cli"],
                                                       "kit_sha256": "0" * 64}}),
            encoding="utf-8",
        )
        (root / "dist" / "routes.json").write_bytes(b"{}\n")
        (root / "dist" / "wasm" / "a.wasm").write_bytes(b"\0asm")
        (root / "kit" / "bin").mkdir(parents=True)
        (root / "kit" / "kit.json").write_text(doc, encoding="utf-8")
        (root / "kit" / "bin" / "gh").write_bytes(PROGRAM)
        (self.base / "out").mkdir(exist_ok=True)
        result = pack.pack(root, TAG, self.base / "out")
        kit_dir = self.base / "unpacked"
        with tarfile.open(result.archive, "r:gz") as tar:
            for info in tar.getmembers():
                if info.name.startswith("dist/kit/"):
                    member_file = tar.extractfile(info)
                    assert member_file is not None
                    where = kit_dir / info.name.removeprefix("dist/kit/")
                    where.parent.mkdir(parents=True, exist_ok=True)
                    where.write_bytes(member_file.read())
                    os.chmod(where, info.mode & 0o777)
        self.tool_for_installer = archive
        return kit_dir

    def run_installer(self, kit_dir: Path, want: str | None = None) -> subprocess.CompletedProcess[str]:
        root = self.base / "root"
        binhash = self.base / "binhash"
        binhash.mkdir(exist_ok=True)
        env = dict(
            PATH=f"{self.stub}:{self.jail}",
            KIT_ROOT=str(root),
            KIT_BIN=str(binhash),
            TEHAS_TOOL=str(self.tool_for_installer),
            RM_LOG=str(self.base / "rm.log"),
        )
        hash_of = want if want is not None else sha((kit_dir / "kit.json").read_bytes())
        return subprocess.run(
            ["sh", str(INSTALLER), str(kit_dir), hash_of],
            capture_output=True, text=True, check=False, env=env,
        )

    def untouched(self) -> None:
        root = self.base / "root"
        files = [name for _, _, names in os.walk(root) for name in names] if root.exists() else []
        self.assertEqual(files, [], "a refusal left a half kit")
        self.assertEqual(list((self.base / "binhash").iterdir()), [], "a refusal linked into the path folder")

    def test_the_packed_kit_installs_at_the_seams_the_image_takes(self) -> None:
        kit_dir = self.packed_kit()
        answer = self.run_installer(kit_dir)
        self.assertEqual(answer.returncode, 0, f"the installer refused: {answer.stderr}")
        root = self.base / "root"
        program = root / "bin" / "gh"
        tool = root / "gh-cli"
        self.assertEqual(program.read_bytes(), PROGRAM, "the program is not the packed bytes")
        self.assertEqual(tool.read_bytes(), TOOL_BIN, "the tool is not the archive's named member")
        self.assertEqual(program.stat().st_mode & 0o777, 0o755, "the program is not mode 755")
        self.assertEqual(tool.stat().st_mode & 0o777, 0o755, "the tool is not mode 755")
        link = self.base / "binhash" / "gh"
        self.assertTrue(link.is_symlink(), "the program answers to no link on the path")
        self.assertEqual(os.readlink(link), str(program), "the path link stands elsewhere")
        logged = (self.base / "rm.log").read_text(encoding="utf-8")
        self.assertIn("/usr/bin/gh", logged, "the kit of a brought gh did not ask the image's gh to leave")
        self.assertIn(str(self.base / "binhash" / "gh"), logged, "the path folder's old gh did not leave")

    def test_kit_json_of_another_hash_refuses_with_no_half_kit(self) -> None:
        kit_dir = self.packed_kit()
        answer = self.run_installer(kit_dir, "0" * 64)
        self.assertEqual(answer.returncode, 1, "an answer of another hash installed")
        self.assertIn("kit.json is not the hash the build was given", answer.stderr)
        self.untouched()

    def test_a_program_of_another_hash_refuses_with_no_half_kit(self) -> None:
        kit_dir = self.kit_folder(program_sha="f" * 64)
        answer = self.run_installer(kit_dir)
        self.assertEqual(answer.returncode, 1, "a program of another hash installed")
        self.assertIn("program gh is not the hash its record names", answer.stderr)
        self.untouched()

    def test_a_name_that_stands_twice_refuses_with_no_half_kit(self) -> None:
        kit_dir = self.kit_folder(tool_name="gh")
        answer = self.run_installer(kit_dir)
        self.assertEqual(answer.returncode, 1, "one name standing twice installed")
        self.assertIn("the kit names one name twice", answer.stderr)
        self.untouched()

    def test_a_tool_of_another_archive_refuses_with_no_half_kit(self) -> None:
        kit_dir = self.kit_folder(tool_sha="1" * 64)
        answer = self.run_installer(kit_dir)
        self.assertEqual(answer.returncode, 1, "a tool of another archive installed")
        self.assertIn("tool gh-cli is not the archive its record names", answer.stderr)
        self.untouched()

    def test_a_member_that_is_a_link_refuses_with_no_half_kit(self) -> None:
        kit_dir = self.kit_folder(member_is_link=True)
        answer = self.run_installer(kit_dir)
        self.assertEqual(answer.returncode, 1, "a member that is a link installed")
        self.assertIn("names a member that is a link", answer.stderr)
        self.untouched()


if __name__ == "__main__":
    unittest.main()
