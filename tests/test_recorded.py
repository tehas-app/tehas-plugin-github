"""The recordings under tests/recorded: GitHub's answers to the adapter's
calls, moved from the factory byte for byte, save the what tree: the
`recorded.repointed` row of `PROVENANCE` says how those answers were
restated to the aliases of the component's own document. `PROVENANCE`
names the factory revision they came from, as data; `SHA256SUMS` holds
each file's digest as copied, and the copy holds while every file
matches its row.
The recordings `PROVENANCE` names as left out stay out: no file under
tests/recorded, no row of `SHA256SUMS` and no exchange of the replay law
names one.

Run from the repository root, with the pinned tools of
tests/requirements.txt installed:

    python3 -I -m unittest discover -s tests
"""

import hashlib
import json
import re
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
RECORDED = ROOT / "tests" / "recorded"
PROVENANCE = RECORDED / "PROVENANCE"
SUMS = RECORDED / "SHA256SUMS"
EXCHANGES = ROOT / "tests" / "replay" / "exchanges.json"
# The two data files that describe the copy and are not part of it.
OWN = {Path("PROVENANCE"), Path("SHA256SUMS")}


def rows() -> list[tuple[str, str]]:
    """The rows of SHA256SUMS: each a digest and a relative name."""
    out: list[tuple[str, str]] = []
    for line in SUMS.read_text(encoding="utf-8").splitlines():
        digest, sep, name = line.partition("  ")
        out.append((digest, name if sep else ""))
    return out


def provenance() -> dict[str, str]:
    """The key = value rows of PROVENANCE; a row of another form, or a key
    named twice, is refused with the reason."""
    fields: dict[str, str] = {}
    for line in PROVENANCE.read_text(encoding="utf-8").splitlines():
        if not line or line.startswith("#"):
            continue
        key, sep, value = line.partition(" = ")
        if not sep:
            raise ValueError(f"{line!r}: not a key = value row")
        if key in fields:
            raise ValueError(f"{key}: named twice")
        fields[key] = value
    return fields


def left_out(value: str) -> list[str]:
    """The names of the recorded.left-out row: relative names under
    tests/recorded, split on single spaces, each once. A row that does not
    read so is refused with the reason."""
    names = value.split(" ")
    if not value or "" in names:
        raise ValueError(f"{value!r}: not names split by single spaces")
    for name in names:
        parts = name.split("/")
        if name.startswith("/") or any(p in ("", ".", "..") for p in parts):
            raise ValueError(f"{name!r}: not a relative name under tests/recorded")
    if len(names) != len(set(names)):
        raise ValueError(f"{value!r}: a name is given twice")
    return names


class TheRecordings(unittest.TestCase):
    def test_the_provenance_names_the_factory_revision(self) -> None:
        self.assertTrue(PROVENANCE.is_file(), "tests/recorded/PROVENANCE: missing")
        fields = provenance()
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

    def test_the_recordings_left_out_stay_out(self) -> None:
        # Two recordings carry a person's address as author data and did
        # not move; neither is replayed. The row names them, and this law
        # holds them out of the copy, the sums and the replay law.
        value = provenance().get("recorded.left-out")
        self.assertIsNotNone(value, "PROVENANCE has no recorded.left-out row")
        assert value is not None
        names = left_out(value)
        listed = {name for _, name in rows()}
        data: object = json.loads(EXCHANGES.read_text(encoding="utf-8"))
        assert isinstance(data, dict)
        exchanges = data.get("exchanges")
        assert isinstance(exchanges, list)
        asked = {x.get("recording") for x in exchanges if isinstance(x, dict)}
        for name in names:
            self.assertFalse((RECORDED / name).exists(), f"{name}: left out, but present")
            self.assertNotIn(name, listed, f"{name}: left out, but SHA256SUMS lists it")
            self.assertNotIn(name, asked, f"{name}: left out, but an exchange names it")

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

    def test_the_what_recordings_answer_the_items_shape(self) -> None:
        # The what tree answers the document the component can ask:
        # the one aliased question whose number words the host fills,
        # alias s0 the first number asked, s9 the tenth at most. The
        # factory's own document aliases by number and is not in the
        # frozen corpus, so a recording naming a number alias answers
        # a question no route here can ask, and the suite would be
        # dishonest about what it holds. Each answer's aliases, and
        # each error path that names an alias beside the repository,
        # are therefore words of the ten.
        for _, name in rows():
            if not name.startswith("what/"):
                continue
            data: object = json.loads((RECORDED / name).read_text(encoding="utf-8"))
            self.assertIsInstance(data, dict, f"{name}: not an object")
            assert isinstance(data, dict)
            body = data.get("data")
            if isinstance(body, dict):
                repository = body.get("repository")
                if isinstance(repository, dict):
                    self.assertTrue(repository, f"{name}: the question asked no alias")
                    for alias in repository:
                        self.assertIsNotNone(
                            re.fullmatch(r"s[0-9]", alias),
                            f"{name}: {alias} is no alias of the ten",
                        )
            errors = data.get("errors")
            if isinstance(errors, list):
                for error in errors:
                    assert isinstance(error, dict)
                    path = error.get("path")
                    if isinstance(path, list) and len(path) > 1 and path[:1] == ["repository"]:
                        self.assertIsNotNone(
                            re.fullmatch(r"s[0-9]", str(path[1])),
                            f"{name}: {path} names no alias of the ten",
                        )

    def test_no_reason_file_of_the_gh_runner_moved(self) -> None:
        # A `.fail` held gh's words and exit codes, never GitHub's answer:
        # the old path's, deleted with it, not a recording of the new one.
        moved = [str(p.relative_to(RECORDED)) for p in RECORDED.rglob("*.fail")]
        self.assertEqual(moved, [], "the gh runner's reason files moved")
        hit = [name for _, name in rows() if re.search(r"\.fail\Z", name)]
        self.assertEqual(hit, [], "SHA256SUMS lists a reason file")


if __name__ == "__main__":
    unittest.main()
