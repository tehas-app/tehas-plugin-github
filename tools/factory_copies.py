#!/usr/bin/env python3
"""The files copied from the factory, and the list of their sums.

    python3 -I tools/factory_copies.py

writes `crates/factory.sha256` from the copies as they stand, for the
commit that moves them (BUILD.md, The recipe). The copies are every file
under wit/ and crates/ but the glue GLUE names. The tests hold each to
its row, offline. A sum made afresh says nothing of where a file came
from, so `tools/host_check.py` compares the copies, and the schema's,
with the factory's files at the commit `crates/PROVENANCE` names
(`apart`). Neither follows a link: one in the place of a file or of a
folder on its way is refused by name.

The schema is not in this list: `schema/` is one of the gates, and its
pin stays inside it, in `schema/factory.sha256`.

Exit status: 0 when the list is written; 2 when a link stands where it
or a copy belongs, and nothing is written.
"""

from __future__ import annotations

import hashlib
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SUMS = "crates/factory.sha256"
PROVENANCE = "crates/PROVENANCE"
SCHEMA = "schema/plugin-manifest.schema.json"
# This repository's own files beside the copies, which PROVENANCE names
# as glue, and the two data files that describe the copies.
GLUE = ("crates/tehas-core/Cargo.toml", "crates/tehas-core/src/lib.rs", PROVENANCE, SUMS)
# What is copied, by its place in the factory: a folder's files by a
# pattern, and where they go here.
SOURCES = (
    ("api/adapter", "*.wit", "wit"),
    ("console/ports", "Cargo.toml", "crates/tehas-ports"),
    ("console/ports", "src/**/*", "crates/tehas-ports"),
    ("console/core", "src/sum.rs", "crates/tehas-core"),
    ("api", "plugin-manifest.schema.json", "schema"),
)


def commit(root: Path) -> str:
    """The factory's commit the copies come from: the one revision the
    rows of PROVENANCE name."""
    text = (root / PROVENANCE).read_text(encoding="utf-8")
    named: list[tuple[str, str]] = re.findall(r"^(\S+)\.rev = (.*)$", text, re.MULTILINE)
    revisions = {revision for _, revision in named}
    if [crate for crate, _ in named] != ["tehas-ports", "tehas-core"] or len(revisions) != 1:
        raise ValueError(f"{PROVENANCE}: not one revision for tehas-ports and tehas-core")
    revision = revisions.pop()
    if re.fullmatch(r"[0-9a-f]{40}", revision) is None:
        raise ValueError(f"{PROVENANCE}: {revision!r} is no whole commit")
    return revision


def link(root: Path, name: str) -> str | None:
    """The link on the way from `root` to `name`, itself included."""
    here = Path()
    for part in Path(name).parts:
        here /= part
        if (root / here).is_symlink():
            return here.as_posix()
    return None


def copies(root: Path) -> list[str]:
    """Every file under wit/ and crates/ but the glue, by its name."""
    found = [p for top in ("wit", "crates") for p in (root / top).rglob("*") if p.is_symlink() or not p.is_dir()]
    return sorted({p.relative_to(root).as_posix() for p in found} - set(GLUE))


def listing(root: Path) -> str:
    """The list of the copies as they stand, as sha256sum writes one."""
    return "".join(f"{hashlib.sha256((root / name).read_bytes()).hexdigest()}  {name}\n" for name in copies(root))


def unlisted(root: Path) -> list[str]:
    """Each copy that is not as the list has it."""
    rows = [line.partition("  ") for line in (root / SUMS).read_text(encoding="utf-8").splitlines()]
    listed = {name: digest for digest, _, name in rows}
    here = copies(root)
    wrong = [f"{name}: missing" for name in listed if name not in here]
    for name in here:
        if (linked := link(root, name)) is not None:
            wrong.append(f"{linked}: a link, not a copy")
        elif name not in listed:
            wrong.append(f"{name}: not listed")
        elif hashlib.sha256((root / name).read_bytes()).hexdigest() != listed[name]:
            wrong.append(f"{name}: changed")
    return sorted(set(wrong))


def apart(root: Path, factory: Path) -> list[str]:
    """Each copy, the schema's too, that is not byte for byte the file of
    the factory's tree at `factory`, and each file there with no copy."""
    originals = {
        f"{here}/{path.relative_to(factory / folder).as_posix()}": path
        for folder, pattern, here in SOURCES
        for path in (factory / folder).glob(pattern)
        if path.is_symlink() or path.is_file()
    }
    there = [*(folder for folder, _, _ in SOURCES), *(p.relative_to(factory).as_posix() for p in originals.values())]
    linked = {f"the factory's {at}: a link" for name in there if (at := link(factory, name)) is not None}
    mine = [*copies(root), SCHEMA]
    linked |= {f"{at}: a link, not a copy" for name in mine if (at := link(root, name)) is not None}
    if linked:
        return sorted(linked)
    wrong = [f"{name}: not copied" for name in originals if name not in mine]
    for name in mine:
        if name not in originals:
            wrong.append(f"{name}: the factory has no such file")
        elif (root / name).read_bytes() != originals[name].read_bytes():
            wrong.append(f"{name}: not the factory's bytes")
    return sorted(wrong)


def main() -> int:
    linked = {at for name in (SUMS, *copies(ROOT)) if (at := link(ROOT, name)) is not None}
    if linked:
        print("\n".join(f"factory_copies: {at}: a link, nothing is written" for at in sorted(linked)), file=sys.stderr)
        return 2
    (ROOT / SUMS).write_text(listing(ROOT), encoding="utf-8")
    print(f"factory_copies: {SUMS} lists {len(copies(ROOT))} files")
    return 0


if __name__ == "__main__":
    sys.exit(main())
