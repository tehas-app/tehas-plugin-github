"""The recordings under tests/recorded: GitHub's answers to the adapter's
calls, moved from the factory byte for byte. `PROVENANCE` names the
factory revision they came from, as data; `SHA256SUMS` holds each file's
digest as copied, and the copy holds while every file matches its row.

Run from the repository root, with the pinned tools of
tests/requirements.txt installed:

    python3 -I -m unittest discover -s tests
"""

import hashlib
import re
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
RECORDED = ROOT / "tests" / "recorded"
PROVENANCE = RECORDED / "PROVENANCE"
SUMS = RECORDED / "SHA256SUMS"
# The two data files that describe the copy and are not part of it.
OWN = {Path("PROVENANCE"), Path("SHA256SUMS")}


def rows() -> list[tuple[str, str]]:
    """The rows of SHA256SUMS: each a digest and a relative name."""
    out: list[tuple[str, str]] = []
    for line in SUMS.read_text(encoding="utf-8").splitlines():
        digest, sep, name = line.partition("  ")
        out.append((digest, name if sep else ""))
    return out


class TheRecordings(unittest.TestCase):
    def test_the_provenance_names_the_factory_revision(self) -> None:
        self.assertTrue(PROVENANCE.is_file(), "tests/recorded/PROVENANCE: missing")
        fields: dict[str, str] = {}
        for line in PROVENANCE.read_text(encoding="utf-8").splitlines():
            if not line or line.startswith("#"):
                continue
            key, sep, value = line.partition(" = ")
            self.assertTrue(sep, f"{line!r}: not a key = value row")
            self.assertNotIn(key, fields, f"{key}: named twice")
            fields[key] = value
        self.assertEqual(
            fields.get("recorded.source"),
            "tehas-factory console/github/tests/recorded",
            "the recordings name another source",
        )
        self.assertRegex(
            fields.get("recorded.rev", ""),
            r"\A[0-9a-f]{40}\Z",
            "the revision is not 40 lower-case hex",
        )

    def test_the_sums_are_rows_of_sha256sum_sorted(self) -> None:
        listed = rows()
        self.assertTrue(listed, "SHA256SUMS lists nothing")
        for digest, name in listed:
            self.assertRegex(digest, r"\A[0-9a-f]{64}\Z", f"{name}: not a sha256")
            self.assertTrue(name, f"{digest}: no name after two spaces")
        names = [name for _, name in listed]
        self.assertEqual(names, sorted(names), "SHA256SUMS is not sorted")
        self.assertEqual(len(names), len(set(names)), "SHA256SUMS names a file twice")

    def test_every_recording_is_listed_and_every_row_is_a_recording(self) -> None:
        present = {
            str(p.relative_to(RECORDED))
            for p in RECORDED.rglob("*")
            if p.is_file() and p.relative_to(RECORDED) not in OWN
        }
        listed = {name for _, name in rows()}
        self.assertEqual(present - listed, set(), "recordings SHA256SUMS does not list")
        self.assertEqual(listed - present, set(), "rows of SHA256SUMS with no recording")

    def test_every_recording_is_the_byte_for_byte_copy(self) -> None:
        for digest, name in rows():
            data = (RECORDED / name).read_bytes()
            self.assertEqual(hashlib.sha256(data).hexdigest(), digest, f"{name}: changed")

    def test_no_reason_file_of_the_gh_runner_moved(self) -> None:
        # A `.fail` held gh's words and exit codes, never GitHub's answer:
        # the old path's, deleted with it, not a recording of the new one.
        moved = [str(p.relative_to(RECORDED)) for p in RECORDED.rglob("*.fail")]
        self.assertEqual(moved, [], "the gh runner's reason files moved")
        hit = [name for _, name in rows() if re.search(r"\.fail\Z", name)]
        self.assertEqual(hit, [], "SHA256SUMS lists a reason file")


if __name__ == "__main__":
    unittest.main()
