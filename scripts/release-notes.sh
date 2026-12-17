#!/usr/bin/env bash
# Print the release notes of a tag from CHANGELOG.md: the text of the page
# GitHub shows for the release. The release workflow calls this for the body
# of a release, and a failure here publishes nothing.
#
# A section starts at a line "## <name>", with anything after the name, such
# as the date, and ends before the next "## " line. A tag with a section of
# its own gets that section, without its heading line. A final release
# vX.Y.Z needs one: without it the script prints nothing and exits 1.
#
# A prerelease (vX.Y.Z-alpha.N, -beta.N or -rc.N) without a section of its
# own gets what is new since the tag before it: a line "New since <tag>." and
# then the items of Unreleased at the prerelease's tag that Unreleased at the
# tag before did not have, under their headings, with "None." under an Adopter
# action heading with nothing new. An item is a bullet with its continuation
# lines, or a paragraph under "### Adopter action". The tag before is the
# highest vX.Y.Z or prerelease tag below this one whose commit the tag's
# commit reaches. Both readings of Unreleased come from git, so the tag must
# stand in the repository of the file; the file itself is read only for a
# section of the tag's own. When the tag before cannot be read the script
# fails: it never prints the whole of Unreleased, which holds every
# prerelease's changes since the last release.
#
# This repository keeps no changelog fragment directory: CHANGELOG.md alone
# holds the entries, and this script reads that file, or standard input, plus
# git for the prerelease case. No build tool, no network, nothing else.
#
# Usage: scripts/release-notes.sh <tag> [<file>]
#   <tag>   a vX.Y.Z tag, a prerelease vX.Y.Z-alpha.N, -beta.N or -rc.N, or
#           Unreleased for the section at the top
#   <file>  the changelog to read, default the CHANGELOG.md beside scripts/;
#           - reads standard input, where a prerelease needs its own section
#
# Exit: 0 the notes are printed; 1 the file has no section for the release or
# cannot be read, or what is new since the tag before cannot be read with git;
# 64 a bad argument.
set -uo pipefail

here=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd) || exit 1

# The work itself, standard library only. The root comes first so the caller's
# arguments follow it and standard input stays free for the file named "-".
program=$(
  cat <<'PY'
"""Print a tag's release notes from the plugin's changelog."""

from __future__ import annotations

import re
import subprocess
import sys
from pathlib import Path
from typing import NoReturn, Optional

EXIT_NOTES = 1   # the notes cannot be made, and nothing is printed
EXIT_USAGE = 64  # a bad argument; the header above says what each case is
USAGE = "usage: scripts/release-notes.sh <tag> [<file>]"
NUMBER = r"(0|[1-9][0-9]*)"
FINAL = re.compile(rf"\Av{NUMBER}\.{NUMBER}\.{NUMBER}\Z")
PRERELEASE = re.compile(rf"\Av{NUMBER}\.{NUMBER}\.{NUMBER}-(alpha|beta|rc)\.{NUMBER}\Z")
ANY_TAG = re.compile(rf"\Av{NUMBER}\.{NUMBER}\.{NUMBER}(-([0-9A-Za-z][0-9A-Za-z.-]*))?\Z")
SUBHEADING = re.compile(r"\A#{3,}\s+\S.*\Z")
ADOPTER = "Adopter action"
KINDS = {"alpha": 0, "beta": 1, "rc": 2}
Item = tuple[Optional[str], str, list[str]]  # heading, words, lines as written


def refuse(message: str, code: int = EXIT_NOTES) -> NoReturn:
    print(message, file=sys.stderr)
    raise SystemExit(code)


def run_git(repo: Path, *args: str) -> Optional[str]:
    """One git command in the repository of the file; nothing when it fails."""
    result = subprocess.run(["git", "-C", str(repo), *args], capture_output=True, text=True)
    return None if result.returncode != 0 else result.stdout


def version_key(tag: str) -> Optional[tuple[int, int, int, int, int, int]]:
    """A tag's place in the order: a prerelease sits below the final of its
    own version, its kind and number ordering themselves as they read."""
    match = ANY_TAG.match(tag)
    if match is None:
        return None
    major, minor, patch, _, pre = match.groups()
    base = (int(major), int(minor), int(patch))
    if pre is None:
        return (*base, 1, 0, 0)
    kind, _, number = pre.partition(".")
    return (*base, 0, KINDS.get(kind, len(KINDS)), int(number) if number.isdigit() else 0)


def sections(text: str) -> dict[str, list[str]]:
    """Each "## <name>" section by the first word of its heading: the tag,
    with anything after it, the date among it, counted then left behind."""
    found: dict[str, list[str]] = {}
    name: Optional[str] = None
    body: list[str] = []
    for line in text.splitlines():
        if line.startswith("## "):
            if name is not None:
                found.setdefault(name, body)
            head = line[3:].strip()
            name = head.split(" ", 1)[0] if head else ""
            body = []
        elif name is not None:
            body.append(line)
    if name is not None:
        found.setdefault(name, body)
    return found


def trimmed(body: list[str]) -> str:
    """A section's body, its heading line gone with the blank lines around
    it; the indentation inside it stands as the changelog writes it."""
    text = "\n".join(body).strip("\n")
    return text + "\n" if text else ""


def items(body: list[str]) -> tuple[list[Item], list[Optional[str]]]:
    """A section's items, and its headings in the order they come: a bullet
    with its continuation lines, anywhere, or a paragraph between two blank
    lines under an Adopter action heading. A passage elsewhere tells the
    reader the section and is no item of what is new."""
    found: list[Item] = []
    headings: list[Optional[str]] = [None]
    heading: Optional[str] = None
    index = 0
    while index < len(body):
        line = body[index]
        under = heading is not None and heading.lstrip("#").strip() == ADOPTER
        if not line.strip():
            index += 1
        elif SUBHEADING.match(line.strip()):
            heading = line.strip()
            if heading not in headings:
                headings.append(heading)
            index += 1
        elif line.startswith("- ") or under:
            # a bullet keeps the indented lines under it; a paragraph keeps
            # its lines until the next bullet
            bullet = line.startswith("- ")
            block: list[str] = []
            while (index < len(body) and body[index].strip()
                    and not SUBHEADING.match(body[index].strip())):
                stops = body[index][:1] not in " \t" if bullet else body[index].startswith("- ")
                if block and stops:
                    break
                block.append(body[index])
                index += 1
            # the item's words, its layout left out: what tells one item from
            # the same item at another tag
            key = " ".join(text.strip() for text in block if text.strip())
            found.append((heading, key, block))
        else:
            index += 1
    return found, headings


def notes_since(new: list[Item], old: list[Item], headings: list[Optional[str]],
                previous: str) -> str:
    """What the prerelease's Unreleased holds that the tag before it did not,
    under the headings it stands under. An Adopter action heading with nothing
    new stays on the page and says None. under it."""
    kept = {(item[0], item[1]) for item in old}
    seen: set[tuple[Optional[str], str]] = set()
    out: list[str] = [f"New since {previous}."]
    for heading in headings:
        fresh: list[list[str]] = []
        for item in new:
            ident = (item[0], item[1])
            if item[0] == heading and ident not in kept and ident not in seen:
                seen.add(ident)
                fresh.append(item[2])
        if not fresh and not (heading is not None and heading.lstrip("#").strip() == ADOPTER):
            continue
        out.append("")
        if heading is not None:
            out.append(heading)
        if not fresh:
            out.append("None.")
        for block in fresh:
            out.extend(block)
    return "\n".join(out) + "\n"


def repository_of(path: Path) -> tuple[Path, str]:
    """The repository the file stands in, and the file's name within it: a
    prerelease's two readings of Unreleased come from git there."""
    top = run_git(path.parent, "rev-parse", "--show-toplevel")
    if top is None:
        refuse(f"{path}: not inside a git repository, and a prerelease's notes come from git")
    repo = Path(top.strip())
    try:
        name = path.resolve().relative_to(repo.resolve()).as_posix()
    except ValueError:
        refuse(f"{path}: not inside {repo}, the repository it stands in")
    return repo, name


def unreleased_at(repo: Path, tag: str, name: str) -> list[str]:
    """The Unreleased section of the changelog as the tag holds it."""
    text = run_git(repo, "show", f"{tag}:{name}")
    if text is None:
        refuse(f"{tag}:{name}: cannot be read from the repository")
    body = sections(text).get("Unreleased")
    if body is None:
        refuse(f"{tag}:{name}: no Unreleased section to read")
    return body


def tag_before(repo: Path, tag: str) -> str:
    """The highest vX.Y.Z or prerelease tag below this one whose commit the
    tag's commit reaches. Without one the notes fail: the whole of Unreleased
    is never printed in the tag before's place."""
    asked = version_key(tag)
    listed = run_git(repo, "tag", "--list")
    if asked is None or listed is None:
        refuse(f"{tag}: its tags cannot be read from the repository")
    best: Optional[tuple[tuple[int, int, int, int, int, int], str]] = None
    for name in (line.strip() for line in listed.splitlines()):
        candidate = version_key(name)
        if candidate is None or candidate >= asked:
            continue
        if run_git(repo, "merge-base", "--is-ancestor",
                   f"{name}^{{commit}}", f"{tag}^{{commit}}") is None:
            continue
        if best is None or candidate > best[0]:
            best = (candidate, name)
    if best is None:
        refuse(f"{tag}: no release tag below it reaches its commit")
    return best[1]


def main(argv: list[str]) -> int:
    # The wrapper passes the root first, so the caller's arguments start at argv[2].
    if len(argv) < 3 or len(argv) > 4:
        refuse("one tag, and the file to read when it is not the default\n" + USAGE, EXIT_USAGE)
    tag = argv[2]
    file_arg: Optional[str] = argv[3] if len(argv) == 4 else None
    if not (FINAL.match(tag) or PRERELEASE.match(tag) or tag == "Unreleased"):
        refuse(f"{tag}: not a vX.Y.Z tag, a prerelease of one, or Unreleased\n{USAGE}", EXIT_USAGE)
    from_stdin = file_arg == "-"
    path: Optional[Path] = None
    if from_stdin:
        text = sys.stdin.read()
    else:
        path = Path(file_arg) if file_arg is not None else Path(argv[1]) / "CHANGELOG.md"
        try:
            text = path.read_text(encoding="utf-8")
        except OSError as error:
            refuse(f"{path}: cannot be read ({error.strerror})")
    body = sections(text).get(tag)
    if body is not None:
        notes = trimmed(body)
        if not notes:
            refuse(f"{tag}: its section holds nothing")
        sys.stdout.write(notes)
        return 0
    if from_stdin:
        refuse(f"{tag}: standard input holds no section of its own, and a"
               " prerelease read from it needs one")
    if path is None or FINAL.match(tag):
        refuse(f"{tag}: the changelog holds no section of its own, and a final"
               " release needs one")
    repo, name = repository_of(path)
    if run_git(repo, "rev-parse", "--verify", "--quiet", f"{tag}^{{commit}}") is None:
        refuse(f"{tag}: the tag does not stand in the repository of {path}")
    previous = tag_before(repo, tag)
    new, headings = items(unreleased_at(repo, tag, name))
    old, _ = items(unreleased_at(repo, previous, name))
    sys.stdout.write(notes_since(new, old, headings, previous))
    return 0


raise SystemExit(main(sys.argv))
PY
)

exec python3 -I -c "$program" "$here" "$@"
