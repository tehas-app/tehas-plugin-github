"""The release notes script, `scripts/release-notes.sh`: the body a release
page carries, read from `CHANGELOG.md`. A tag with a section of its own gets
that section, without its heading line and with the date after the name
tolerated. A final release without a section of its own prints nothing and
exits 1, and a bad argument exits 64. A prerelease without one gets what is
new since the tag before it, read with git, and never the whole of Unreleased.

    python3 -I -m unittest discover -s tests
"""

import subprocess
import tempfile
import unittest
from pathlib import Path
from typing import Optional

ROOT = Path(__file__).resolve().parent.parent
SCRIPT = ROOT / "scripts" / "release-notes.sh"

# A changelog of the plugin's own shape: Unreleased on top with one bullet and
# an Adopter passage, a section of its own for the final, and a range section.
CHANGELOG = """\
# Changelog

## Unreleased

- The old read answers whole (tehas-app/tehas-plugin-github#1)

### Adopter action

The host names the repository before any board read answers.

## v1.0.0 (2026-12-15)

The first final of the plugin line.

- It serves the reads the port names.

## v1.0.0-rc.3 to v1.0.0-rc.10 (2026-12-09 to 2026-12-15)
"""

# The item the prerelease brings: a bullet with its continuation line, which
# Unreleased holds at its tag alone.
NEW_ITEM = """\
- The board answers its open work page by page,
  each item with the numbers its own document gives.
"""
ARRIVED = CHANGELOG.replace("- The old read", NEW_ITEM + "- The old read")
OWN_NOTES = "The first final of the plugin line.\n\n- It serves the reads the port names.\n"
NEW_NOTES = ("New since v1.0.0.\n\n"
             "- The board answers its open work page by page,\n"
             "  each item with the numbers its own document gives.\n"
             "\n### Adopter action\nNone.\n")


class ReleaseNotes(unittest.TestCase):

    def setUp(self) -> None:
        holder = tempfile.TemporaryDirectory(prefix="release-notes-")
        self.addCleanup(holder.cleanup)
        self.tmp = Path(holder.name)

    def git(self, *args: str) -> None:
        """One git command in the fixture's repository, the person's own
        settings out of it."""
        answer = subprocess.run(["git", *args], cwd=str(self.tmp),
                                capture_output=True, text=True)
        self.assertEqual(answer.returncode, 0, f"git {' '.join(args)}: {answer.stderr}")

    def commit(self, message: str, tag: str) -> None:
        self.git("-c", "user.name=law", "-c", "user.email=law@example.invalid",
                 "-c", "commit.gpgsign=false", "commit", "-q", "-m", message)
        self.git("tag", tag)

    def file(self, text: str = CHANGELOG) -> str:
        """The changelog as a file the script is pointed at."""
        path = self.tmp / "CHANGELOG.md"
        path.write_text(text, encoding="utf-8")
        return str(path)

    def fixture(self, text: str, tag: str, next_text: Optional[str] = None,
                next_tag: Optional[str] = None) -> str:
        """A repository of the plugin's shape: one commit holding the changelog
        under the tag, and, when a second changelog comes, a second commit
        holding it under the second tag. The changelog's path back."""
        self.git("init", "-q", "-b", "main")
        self.file(text)
        self.git("add", "CHANGELOG.md")
        self.commit("The changelog of the first release", tag)
        if next_text is not None and next_tag is not None:
            self.file(next_text)
            self.git("add", "CHANGELOG.md")
            self.commit("The board's open work arrives", next_tag)
        return str(self.tmp / "CHANGELOG.md")

    def notes(self, *argv: str, stdin: Optional[str] = None) -> subprocess.CompletedProcess[str]:
        """The script on the arguments it is given: the file it names, and git
        beside that file."""
        return subprocess.run([str(SCRIPT), *argv], cwd=str(self.tmp), input=stdin,
                              capture_output=True, text=True)

    def test_the_section_of_the_tag_prints_without_its_heading_or_its_date(self) -> None:
        answer = self.notes("v1.0.0", self.file())
        self.assertEqual((answer.returncode, answer.stdout), (0, OWN_NOTES))
        self.assertNotIn("## v1.0.0", answer.stdout, "the heading line came along")
        self.assertNotIn("2026-12-15", answer.stdout, "the date after the name came along")

    def test_a_final_without_its_own_section_fails_with_no_notes(self) -> None:
        # The file holds v1.0.0 and a range section over the candidates, and
        # nothing for v1.0.1: a final with no section prints nothing.
        answer = self.notes("v1.0.1", self.file())
        self.assertEqual((answer.returncode, answer.stdout), (1, ""))

    def test_a_prerelease_without_its_own_section_prints_only_what_is_new(self) -> None:
        changelog = self.fixture(CHANGELOG, "v1.0.0", ARRIVED, "v2.0.0-alpha.1")
        answer = self.notes("v2.0.0-alpha.1", changelog)
        self.assertEqual((answer.returncode, answer.stdout), (0, NEW_NOTES))
        self.assertNotIn("The old read answers whole", answer.stdout, "an old item came along")

    def test_an_adopter_action_heading_with_nothing_new_says_none(self) -> None:
        # The passage under Adopter action is the same at both tags, so the
        # heading stays on the page and says None. under it.
        changelog = self.fixture(CHANGELOG, "v1.0.0", ARRIVED, "v2.0.0-alpha.1")
        answer = self.notes("v2.0.0-alpha.1", changelog)
        self.assertEqual(answer.returncode, 0, answer.stderr)
        self.assertEqual(answer.stdout.splitlines()[-2:], ["### Adopter action", "None."])
        self.assertNotIn("The host names the repository", answer.stdout, "a passage came along")

    def test_a_prerelease_with_no_tag_before_it_fails_without_printing_unreleased(self) -> None:
        # One tag, no tag below it: the tag before cannot be read, so the notes
        # fail, and never with the whole of Unreleased in its place.
        answer = self.notes("v2.0.0-alpha.1", self.fixture(ARRIVED, "v2.0.0-alpha.1"))
        self.assertEqual((answer.returncode, answer.stdout), (1, ""))

    def test_a_tag_read_from_standard_input_prints_its_section(self) -> None:
        answer = self.notes("v1.0.0", "-", stdin=CHANGELOG)
        self.assertEqual((answer.returncode, answer.stdout), (0, OWN_NOTES))

    def test_a_prerelease_from_standard_input_needs_its_own_section(self) -> None:
        # Standard input carries no git, so a prerelease read from it fails
        # rather than being answered with the whole of Unreleased.
        answer = self.notes("v2.0.0-alpha.1", "-", stdin=ARRIVED)
        self.assertEqual((answer.returncode, answer.stdout), (1, ""))

    def test_a_bad_argument_exits_64(self) -> None:
        for argv in ([], ["v1.0.0", "CHANGELOG.md", "extra"], ["1.0.0"], [""],
                     ["v1.0.0-rc.3 to v1.0.0-rc.10"]):
            answer = self.notes(*argv)
            self.assertEqual((answer.returncode, answer.stdout), (64, ""),
                             f"{argv}: {answer.stderr}")


if __name__ == "__main__":
    unittest.main()
