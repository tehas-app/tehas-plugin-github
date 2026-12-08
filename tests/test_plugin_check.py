"""The grading harness for a `tehas plugin check --json` answer,
`tools/plugin_check.py`, held at its command line over pinned fixtures.

The fixtures under tests/plugin_check/ pin only the `left` and `refusals`
arrays of the factory's check and review answers, copied from
tehas-app/tehas-factory at 4cb5c547f056e1c746eaa734dc32c945516e72a8:

    api/plugin-review.sample.json   sha256 82511c71...  (refusals empty)
    api/plugin-review.refused.json  sha256 416b7d94...  (one refusal)
    console/core/src/plugin/dist.rs sha256 ff444171...  (the four left lines)

The sample answer, whose left holds the one TESTS line alone, passes; the
refused one fails; the answer that still carries the four left lines of
dist.rs, the shape before tehas-factory#3301 shrinks it, fails too, so a
pre-#3301 binary goes red here and not silently.

Run from the repository root, with the pinned tools of
tests/requirements.txt installed:

    python3 -I -m unittest discover -s tests
"""

import json
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
TOOL = ROOT / "tools" / "plugin_check.py"
FIXTURES = Path(__file__).resolve().parent / "plugin_check"

# The one left line the harness allows, the factory's TESTS constant
# (console/core/src/plugin/dist.rs), verbatim.
TESTS = "that the plugin's tests pass, which run in tehas plugin test"


class GradeAnswer(unittest.TestCase):
    """The harness's exit over each fixture, at its command line."""

    def grade(self, name: str) -> subprocess.CompletedProcess[str]:
        answer = FIXTURES / name
        self.assertTrue(answer.is_file(), f"the fixture {name} is missing")
        return subprocess.run(
            [sys.executable, "-I", str(TOOL), str(answer)],
            capture_output=True,
            text=True,
            check=False,
        )

    def test_the_sample_answer_passes(self) -> None:
        done = self.grade("plugin-review.sample.json")
        self.assertEqual(done.returncode, 0, done.stderr)
        self.assertEqual(done.stdout, "")
        self.assertEqual(done.stderr, "")

    def assertGrade(
        self, done: subprocess.CompletedProcess[str], code: int, start: str
    ) -> None:
        """The exit code, and one stderr line beginning with its reason."""
        self.assertEqual(done.returncode, code, done.stderr)
        self.assertEqual(done.stdout, "")
        self.assertTrue(done.stderr.startswith(start), done.stderr)
        self.assertTrue(done.stderr.endswith("\n"), done.stderr)
        self.assertEqual(done.stderr.count("\n"), 1, done.stderr)

    def run_tool(self, *args: str) -> subprocess.CompletedProcess[str]:
        return subprocess.run(
            [sys.executable, "-I", str(TOOL), *args],
            capture_output=True,
            text=True,
            check=False,
        )

    # Exit 1: an answer read whole that fails the grade.

    def test_a_refusal_fails(self) -> None:
        done = self.grade("plugin-review.refused.json")
        self.assertGrade(done, 1, "the answer carries 1 refusal(s): ")

    def test_the_four_line_left_fails(self) -> None:
        # The shape before tehas-factory#3301: only the TESTS line may
        # stay, so the harness names the first line that does not.
        done = self.grade("dist-legacy-left.json")
        self.assertGrade(done, 1, "the answer leaves more than the tests: ")
        self.assertIn("each vendor library against its upstream", done.stderr)

    def test_a_left_entry_with_a_newline_stays_one_line(self) -> None:
        done = self.grade("answer-left-entry-with-newline.json")
        self.assertGrade(done, 1, "the answer leaves more than the tests: ")
        self.assertIn('"a line\\nand a second line"', done.stderr)

    # Exit 0: the two choices the rule implies.

    def test_an_empty_left_passes(self) -> None:
        done = self.grade("answer-empty-left.json")
        self.assertEqual(done.returncode, 0, done.stderr)
        self.assertEqual(done.stderr, "")

    def test_the_tests_line_twice_passes(self) -> None:
        with tempfile.TemporaryDirectory() as scratch:
            answer = Path(scratch) / "answer.json"
            answer.write_text(
                json.dumps({"left": [TESTS, TESTS], "refusals": []}), encoding="utf-8"
            )
            done = self.run_tool(str(answer))
        self.assertEqual(done.returncode, 0, done.stderr)

    # Exit 2: nothing to grade.

    def test_an_answer_that_is_not_json_fails(self) -> None:
        done = self.grade("answer-not-json.json")
        self.assertGrade(done, 2, "the answer is not JSON: ")

    def test_an_answer_that_is_not_utf8_fails(self) -> None:
        done = self.grade("answer-not-utf8.json")
        self.assertGrade(done, 2, "the answer is not UTF-8: ")

    def test_an_answer_nested_too_deep_fails(self) -> None:
        with tempfile.TemporaryDirectory() as scratch:
            answer = Path(scratch) / "deep.json"
            answer.write_text("[" * 100000 + "]" * 100000, encoding="utf-8")
            done = self.run_tool(str(answer))
        self.assertGrade(done, 2, "the answer nests deeper than the reader holds: ")

    def test_a_key_given_twice_fails(self) -> None:
        # A later empty refusals must not hide an earlier refusal.
        done = self.grade("answer-repeated-key.json")
        self.assertGrade(done, 2, 'the answer gives the key "refusals" twice')

    def test_an_answer_without_the_left_key_fails(self) -> None:
        done = self.grade("answer-no-left.json")
        self.assertGrade(done, 2, "the answer has no left key")

    def test_a_refusals_that_is_not_a_list_fails(self) -> None:
        done = self.grade("answer-refusals-not-a-list.json")
        self.assertGrade(done, 2, "the answer's refusals is not a list")

    def test_a_left_that_is_not_a_list_fails(self) -> None:
        done = self.grade("answer-left-not-a-list.json")
        self.assertGrade(done, 2, "the answer's left is not a list")

    def test_a_left_entry_that_is_not_a_string_fails(self) -> None:
        done = self.grade("answer-left-entry-not-a-string.json")
        self.assertGrade(done, 2, "the answer has a left entry that is not a string")

    def test_a_missing_answer_file_fails(self) -> None:
        done = self.run_tool(str(FIXTURES / "no-such-answer.json"))
        self.assertGrade(done, 2, "the answer cannot be read: ")

    def test_no_argument_fails(self) -> None:
        done = self.run_tool()
        self.assertGrade(done, 2, "usage: plugin_check.py <answer.json>")


class PinnedFixtures(unittest.TestCase):
    """The fixtures hold the two arrays they pin, and nothing else."""

    def load(self, name: str) -> dict[str, object]:
        with (FIXTURES / name).open(encoding="utf-8") as handle:
            loaded = json.load(handle)
        self.assertIsInstance(loaded, dict)
        answer: dict[str, object] = loaded
        return answer

    def test_the_pinned_answers_hold_left_and_refusals_alone(self) -> None:
        for name in ("plugin-review.sample.json", "plugin-review.refused.json"):
            with self.subTest(name=name):
                self.assertEqual(set(self.load(name)), {"left", "refusals"})

    def test_the_sample_answer_is_the_yesed_shape(self) -> None:
        answer = self.load("plugin-review.sample.json")
        self.assertEqual(answer["left"], [TESTS])
        self.assertEqual(answer["refusals"], [])

    def test_the_refused_answer_keeps_the_refusal_and_the_tests_line(self) -> None:
        answer = self.load("plugin-review.refused.json")
        self.assertEqual(answer["left"], [TESTS])
        refusals = answer["refusals"]
        assert isinstance(refusals, list)
        self.assertEqual(len(refusals), 1)
        self.assertIsInstance(refusals[0], str)

    def test_the_legacy_answer_carries_the_four_lines_of_dist_rs(self) -> None:
        answer = self.load("dist-legacy-left.json")
        left = answer["left"]
        assert isinstance(left, list)
        self.assertEqual(len(left), 4)
        self.assertEqual(left[0], TESTS)
        self.assertEqual(answer["refusals"], [])


if __name__ == "__main__":
    unittest.main()
