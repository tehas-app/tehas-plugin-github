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
"""

import json
import sys
from pathlib import Path
from typing import Final

# The one left line an adapter with no JavaScript and no vendor files
# keeps, the factory's TESTS constant, verbatim.
TESTS: Final[str] = "that the plugin's tests pass, which run in tehas plugin test"

ALLOWED_LEFT: Final[tuple[str, ...]] = (TESTS,)


def grade(answer: object) -> str:
    """Return the empty word when the answer passes, one plain line otherwise."""
    if not isinstance(answer, dict):
        return "the answer is not a JSON object"
    if "refusals" not in answer:
        return "the answer has no refusals key"
    refusals = answer["refusals"]
    if not isinstance(refusals, list):
        return "the answer's refusals is not a list"
    if "left" not in answer:
        return "the answer has no left key"
    left = answer["left"]
    if not isinstance(left, list):
        return "the answer's left is not a list"
    for entry in left:
        if not isinstance(entry, str):
            return "the answer has a left entry that is not a string"
        if entry not in ALLOWED_LEFT:
            return f"the answer leaves more than the tests: {entry}"
    if refusals:
        return f"the answer carries {len(refusals)} refusal(s): {refusals[0]}"
    return ""


def main(argv: list[str]) -> int:
    if len(argv) != 1:
        print("usage: plugin_check.py <answer.json>", file=sys.stderr)
        return 2
    path = Path(argv[0])
    try:
        text = path.read_text(encoding="utf-8")
    except OSError as error:
        print(f"the answer cannot be read: {path}: {error}", file=sys.stderr)
        return 2
    try:
        answer = json.loads(text)
    except ValueError as error:
        print(f"the answer is not JSON: {path}: {error}", file=sys.stderr)
        return 2
    why = grade(answer)
    if why:
        print(why, file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
