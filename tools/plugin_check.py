#!/usr/bin/env python3
"""Grade one `tehas plugin check --json` answer (tehas-factory#3301).

    python3 -I tools/plugin_check.py <answer.json>

The check is met when the answer carries no refusal and asks nothing the
harness does not allow to stay: exit 0 when `refusals` is an empty list
and every `left` entry is on the allow-list below, non-zero otherwise,
with one plain line on standard error naming why. Every other field is
ignored, so the check's answer and the review's samples both read.

The allow-list holds the one left line an adapter keeps. This plugin has
no JavaScript and no vendor files, so the engine parse, the vendor
comparison and the module audit have nothing to answer here, and only
"that the plugin's tests pass, which run in tehas plugin test" stays:
the factory's TESTS constant, in console/core/src/plugin/dist.rs. The
tests pin its words; if review moves them, this string and the fixture
move together.

Exit 0: the answer passes. Exit 1: the answer was read and fails the
grade (a refusal, or a left line beyond the tests line). Exit 2: there
is no answer to grade: no argument, an unreadable file, bytes that are
not UTF-8, text that is not JSON, JSON nested past what the reader
holds, a key given twice, or a missing key or wrong type. The reason is
always one line: entries are quoted as JSON strings, so a newline inside
one cannot split it.

Two choices the rule implies, written down: an empty left passes (it
leaves nothing beyond the tests), and the tests line given twice passes
(every entry is on the allow-list). A key given twice is refused rather
than read as its last value, so `"refusals": [...]` cannot be hidden by
a later empty one.
"""

import json
import sys
from pathlib import Path
from typing import Final

# The one left line an adapter with no JavaScript and no vendor files
# keeps, the factory's TESTS constant, verbatim.
TESTS: Final[str] = "that the plugin's tests pass, which run in tehas plugin test"

ALLOWED_LEFT: Final[tuple[str, ...]] = (TESTS,)


class Unreadable(Exception):
    """The answer cannot be graded at all: exit 2, with the reason."""


def grade(answer: object) -> str:
    """Return the empty word when the answer passes, one plain line otherwise.

    Raises Unreadable when the answer's shape leaves nothing to grade.
    """
    if not isinstance(answer, dict):
        raise Unreadable("the answer is not a JSON object")
    if "refusals" not in answer:
        raise Unreadable("the answer has no refusals key")
    refusals = answer["refusals"]
    if not isinstance(refusals, list):
        raise Unreadable("the answer's refusals is not a list")
    if "left" not in answer:
        raise Unreadable("the answer has no left key")
    left = answer["left"]
    if not isinstance(left, list):
        raise Unreadable("the answer's left is not a list")
    for entry in left:
        if not isinstance(entry, str):
            raise Unreadable("the answer has a left entry that is not a string")
    for entry in left:
        if entry not in ALLOWED_LEFT:
            return f"the answer leaves more than the tests: {json.dumps(entry)}"
    if refusals:
        return f"the answer carries {len(refusals)} refusal(s): {json.dumps(refusals[0])}"
    return ""


def no_repeated_keys(pairs: list[tuple[str, object]]) -> dict[str, object]:
    """Build one JSON object, refusing a key given twice."""
    built: dict[str, object] = {}
    for key, value in pairs:
        if key in built:
            raise Unreadable(f"the answer gives the key {json.dumps(key)} twice")
        built[key] = value
    return built


def read(path: Path) -> object:
    """The answer file as JSON, or Unreadable with the one-line reason."""
    try:
        data = path.read_bytes()
    except OSError as error:
        raise Unreadable(f"the answer cannot be read: {path}: {error.strerror}") from None
    try:
        text = data.decode("utf-8")
    except UnicodeDecodeError:
        raise Unreadable(f"the answer is not UTF-8: {path}") from None
    try:
        return json.loads(text, object_pairs_hook=no_repeated_keys)
    except RecursionError:
        raise Unreadable(f"the answer nests deeper than the reader holds: {path}") from None
    except ValueError as error:
        reason = " ".join(str(error).split())
        raise Unreadable(f"the answer is not JSON: {path}: {reason}") from None


def main(argv: list[str]) -> int:
    if len(argv) != 1:
        print("usage: plugin_check.py <answer.json>", file=sys.stderr)
        return 2
    try:
        why = grade(read(Path(argv[0])))
    except Unreadable as error:
        print(" ".join(str(error).split()), file=sys.stderr)
        return 2
    if why:
        print(why, file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
