"""Pack a built plugin tree into its release package (plugin standard std4
section 3a), and print the package digest.

Usage: python3 -I tools/pack.py <root> <tag> <out-dir>

  root     the plugin tree: tehas-plugin.json, the built dist/, and the
           skill files the manifest names
  tag      the release tag, one file name word (v1.0.0)
  out-dir  where `<name>-<tag>.plugin.tgz` is written

It prints the digest, the sha256 of the index `tehas-package.sha256`, on
one line. It writes nothing when any rule of 3a would be broken: a link,
a device or a FIFO under dist/, a name that is not UTF-8 or holds a
backslash, a skill file outside skills/, a kit that breaks its rules.
When the manifest carries its kit fields the package also carries the
kit at dist/kit/: kit/kit.json and every program it names, from kit/ in
the tree, at the dist path the row holds. The archive is written the
same way every time: the entries sorted by path as bytes, times, owners
and groups 0, modes 0644 or 0755, a gzip header with no name and time 0.

Standard library only, so the release workflow runs it with the
runner's Python and nothing installed.
"""

import gzip
import hashlib
import io
import json
import os
import re
import stat
import sys
import tarfile
import tempfile
from dataclasses import dataclass
from pathlib import Path
from urllib.parse import urlsplit

MANIFEST = "tehas-plugin.json"
INDEX = "tehas-package.sha256"
DIST = "dist"
SKILLS = "skills"
# The kit: the container command line the manifest's kit row asks for.
# Its sources sit at kit/ in the tree and travel to dist/kit/ inside the
# package only; the kit's test file and the test fixture are test files
# and are never packed.
KIT = "kit"
KIT_MANIFEST = "kit/kit.json"
KIT_DIST = "dist/kit"
# One file name word: the archive's name is `<name>-<tag>.plugin.tgz`.
WORD = re.compile(r"\A[0-9A-Za-z][0-9A-Za-z._+-]*\Z")
# The kit's own bounds, and the closed shapes of its rows.
KIT_MAX = 16384
PROGRAM_MAX = 262144
PROGRAM_NAME = re.compile(r"\A[a-z][a-z0-9-]{0,31}\Z")
HEX64 = re.compile(r"\A[0-9a-f]{64}\Z")
SHEBANGS = (b"#!/bin/sh", b"#!/usr/bin/env bash")
KIT_KEYS = frozenset({"kit", "programs", "tools", "git_user", "env_prefixes"})
PROGRAM_KEYS = frozenset({"name", "path", "sha256"})
TOOL_KEYS = frozenset({"name", "url", "sha256", "member"})


class PackError(Exception):
    """The tree cannot be packed as 3a says; nothing was written."""


@dataclass(frozen=True)
class Packed:
    archive: Path
    digest: str


@dataclass(frozen=True)
class Entry:
    path: str
    data: bytes | None  # None for a directory
    executable: bool


def checked_name(name: bytes, where: str) -> str:
    """A path segment as text, or the reason it cannot be packed."""
    try:
        text = name.decode("utf-8")
    except UnicodeDecodeError:
        raise PackError(f"{where}: a name that is not UTF-8: {name!r}") from None
    if "\\" in text or "/" in text or text in ("", ".", ".."):
        raise PackError(f"{where}/{text}: a name a package may not hold")
    return text


def read_file(path: Path, rel: str) -> Entry:
    """A regular file, never through a link."""
    info = os.lstat(path)
    if not stat.S_ISREG(info.st_mode):
        raise PackError(f"{rel}: not a regular file")
    return Entry(rel, path.read_bytes(), bool(info.st_mode & 0o111))


def walk(path: Path, rel: str) -> list[Entry]:
    """The directory `path` as entries, itself first, every file whole."""
    info = os.lstat(path)
    if not stat.S_ISDIR(info.st_mode):
        raise PackError(f"{rel}: not a directory")
    found = [Entry(rel, None, True)]
    with os.scandir(os.fsencode(path)) as listing:
        names = sorted(item.name for item in listing)
    for name in names:
        child = f"{rel}/{checked_name(name, rel)}"
        full = Path(os.fsdecode(os.path.join(os.fsencode(path), name)))
        mode = os.lstat(full).st_mode
        if stat.S_ISDIR(mode):
            found.extend(walk(full, child))
        elif stat.S_ISREG(mode):
            found.append(read_file(full, child))
        else:
            raise PackError(f"{child}: neither a regular file nor a directory")
    return found


def skill_entries(root: Path, named: object) -> list[Entry]:
    """The skill files the manifest names, with the directories above them."""
    if named is None:
        return []
    if not isinstance(named, list) or not all(isinstance(n, str) for n in named):
        raise PackError(f"{MANIFEST}: skills is not a list of paths")
    found: dict[str, Entry] = {}
    for name in named:
        assert isinstance(name, str)
        parts = name.split("/")
        if len(parts) < 2 or parts[0] != SKILLS:
            raise PackError(f"{name}: a skill file outside {SKILLS}/")
        for depth in range(1, len(parts)):
            rel = "/".join(parts[:depth])
            for part in parts[:depth]:
                checked_name(part.encode("utf-8"), rel)
            if not stat.S_ISDIR(os.lstat(root / rel).st_mode):
                raise PackError(f"{rel}: not a directory")
            found[rel] = Entry(rel, None, True)
        checked_name(parts[-1].encode("utf-8"), "/".join(parts[:-1]))
        found[name] = read_file(root / name, name)
    return list(found.values())


def has_kit(fields: dict[str, object]) -> bool:
    """Whether the manifest carries the kit row: the kit fields of the
    adapter object, beside container_hosts."""
    adapter = fields.get("adapter")
    return isinstance(adapter, dict) and ("kit_names" in adapter or "kit_sha256" in adapter)


def kit_entries(root: Path) -> list[Entry]:
    """The kit as the package carries it: `kit/kit.json` at
    `dist/kit/kit.json`, and every program it names, read from `kit/` at
    the tail of its dist path, at that path with mode 755. A kit that
    breaks its rules is a PackError, so nothing is written."""
    json_path = root / KIT_MANIFEST
    if not json_path.is_file():
        raise PackError(f"{KIT_MANIFEST}: missing")
    raw = json_path.read_bytes()
    if len(raw) > KIT_MAX:
        raise PackError(f"{KIT_MANIFEST}: over {KIT_MAX} bytes")
    try:
        doc: object = json.loads(raw.decode("utf-8"))
    except (UnicodeDecodeError, json.JSONDecodeError) as error:
        raise PackError(f"{KIT_MANIFEST}: not JSON: {error}") from None
    if not isinstance(doc, dict):
        raise PackError(f"{KIT_MANIFEST}: not a JSON object")
    if set(doc) - KIT_KEYS or KIT_KEYS - set(doc):
        raise PackError(f"{KIT_MANIFEST}: a key off its closed shape")
    if isinstance(doc["kit"], bool) or doc["kit"] != 1:
        raise PackError(f"{KIT_MANIFEST}: kit is not 1")
    entries = [Entry(f"{KIT_DIST}/kit.json", raw, False)]
    # One word names one thing: the kit's names stand once across its
    # programs and its tools together, as the kit reader holds it.
    names: list[str] = []
    programs = doc["programs"]
    if not isinstance(programs, list):
        raise PackError(f"{KIT_MANIFEST}: programs is not a list")
    for program in programs:
        if not isinstance(program, dict) or set(program) != PROGRAM_KEYS:
            raise PackError(f"{KIT_MANIFEST}: a program off its closed shape")
        name, path, digest = program["name"], program["path"], program["sha256"]
        if not isinstance(name, str) or not PROGRAM_NAME.fullmatch(name):
            raise PackError(f"{KIT_MANIFEST}: a program name off its word")
        names.append(name)
        if not isinstance(path, str) or path != f"{KIT_DIST}/bin/{name}":
            raise PackError(f"{KIT_MANIFEST}: {name}: the path is not {KIT_DIST}/bin/<name>")
        tail = path.removeprefix(f"{KIT_DIST}/")
        parts = tail.split("/")
        where = f"{KIT}/{'/'.join(parts)}"
        source = root.joinpath(KIT, *parts)
        if not source.is_file():
            raise PackError(f"{where}: missing")
        data = source.read_bytes()
        if len(data) > PROGRAM_MAX:
            raise PackError(f"{where}: over {PROGRAM_MAX} bytes")
        if not data.startswith(SHEBANGS):
            raise PackError(f"{where}: no sh or bash shebang line")
        if not isinstance(digest, str) or digest != hashlib.sha256(data).hexdigest():
            raise PackError(f"{KIT_MANIFEST}: {name}: the sha256 is not the file's bytes")
        entries.append(Entry(path, data, True))
    tools = doc["tools"]
    if not isinstance(tools, list):
        raise PackError(f"{KIT_MANIFEST}: tools is not a list")
    for tool in tools:
        if not isinstance(tool, dict) or set(tool) != TOOL_KEYS:
            raise PackError(f"{KIT_MANIFEST}: a tool off its closed shape")
        tool_name, tool_sha = tool["name"], tool["sha256"]
        if not isinstance(tool_name, str) or not PROGRAM_NAME.fullmatch(tool_name):
            raise PackError(f"{KIT_MANIFEST}: a tool name off its word")
        names.append(tool_name)
        if not isinstance(tool_sha, str) or not HEX64.fullmatch(tool_sha):
            raise PackError(f"{KIT_MANIFEST}: the tool {tool_name}'s hash is no 64 hex digits")
        url, member = tool["url"], tool["member"]
        if not isinstance(url, str):
            raise PackError(f"{KIT_MANIFEST}: the tool url is not a string")
        try:
            address = urlsplit(url)
        except ValueError:
            raise PackError(f"{KIT_MANIFEST}: the tool url is not a plain https address") from None
        if address.scheme != "https" or "@" in address.netloc or address.query or address.fragment:
            raise PackError(f"{KIT_MANIFEST}: the tool url is not a plain https address")
        if not isinstance(member, str) or member.startswith("/") or "\\" in member:
            raise PackError(f"{KIT_MANIFEST}: the tool member is not a plain relative path")
        if any(part in ("", ".", "..") for part in member.split("/")):
            raise PackError(f"{KIT_MANIFEST}: the tool member is not a plain relative path")
    for seen, name in enumerate(names):
        if name in names[:seen]:
            raise PackError(f"{KIT_MANIFEST}: the kit names {name} twice")
    return entries


def index_of(files: list[Entry]) -> bytes:
    """The index: `<sha256>  <path>` per file, sorted by path as bytes."""
    rows = sorted(files, key=lambda e: e.path.encode("utf-8"))
    return b"".join(
        hashlib.sha256(e.data or b"").hexdigest().encode("ascii") + b"  " + e.path.encode("utf-8") + b"\n"
        for e in rows
    )


def tar_bytes(entries: list[Entry]) -> bytes:
    """A POSIX tar of `entries`, sorted, with times, owners and groups 0."""
    out = io.BytesIO()
    with tarfile.open(fileobj=out, mode="w", format=tarfile.PAX_FORMAT) as tar:
        for entry in sorted(entries, key=lambda e: e.path.encode("utf-8")):
            info = tarfile.TarInfo(entry.path)
            info.mtime = 0
            info.uid = info.gid = 0
            info.uname = info.gname = ""
            if entry.data is None:
                info.type = tarfile.DIRTYPE
                info.mode = 0o755
                tar.addfile(info)
            else:
                info.type = tarfile.REGTYPE
                info.mode = 0o755 if entry.executable else 0o644
                info.size = len(entry.data)
                tar.addfile(info, io.BytesIO(entry.data))
    return out.getvalue()


def gzip_bytes(data: bytes) -> bytes:
    """One gzip member with no name and time 0."""
    out = io.BytesIO()
    with gzip.GzipFile(filename="", mode="wb", fileobj=out, compresslevel=9, mtime=0) as handle:
        handle.write(data)
    return out.getvalue()


def pack(root: Path, tag: str, out_dir: Path) -> Packed:
    """Write `<name>-<tag>.plugin.tgz` into `out_dir` from the tree at `root`."""
    if not WORD.fullmatch(tag):
        raise PackError(f"{tag!r}: the tag is not one file name word")
    if not (root / MANIFEST).is_file():
        raise PackError(f"{MANIFEST}: missing")
    manifest = read_file(root / MANIFEST, MANIFEST)
    assert manifest.data is not None
    try:
        fields: object = json.loads(manifest.data.decode("utf-8"))
    except (UnicodeDecodeError, json.JSONDecodeError) as error:
        raise PackError(f"{MANIFEST}: not JSON: {error}") from None
    if not isinstance(fields, dict):
        raise PackError(f"{MANIFEST}: not a JSON object")
    name = fields.get("name")
    if not isinstance(name, str) or not WORD.fullmatch(name):
        raise PackError(f"{MANIFEST}: the name is not one file name word")
    if not (root / DIST).exists():
        raise PackError(f"{DIST}/: missing; build it first")

    try:
        entries = [manifest, *walk(root / DIST, DIST), *skill_entries(root, fields.get("skills"))]
    except FileNotFoundError as error:
        raise PackError(f"missing: {error.filename}") from None
    if has_kit(fields):
        entries.extend(kit_entries(root))
    paths = [e.path for e in entries]
    if len(paths) != len(set(paths)) or INDEX in paths:
        raise PackError("two entries share a path")
    index = index_of([e for e in entries if e.data is not None])
    archive = gzip_bytes(tar_bytes([*entries, Entry(INDEX, index, False)]))

    target = out_dir / f"{name}-{tag}.plugin.tgz"
    handle, scratch = tempfile.mkstemp(dir=out_dir, prefix=".pack-")
    try:
        with os.fdopen(handle, "wb") as written:
            written.write(archive)
        os.chmod(scratch, 0o644)
        os.replace(scratch, target)
    except BaseException:
        os.unlink(scratch)
        raise
    return Packed(target, hashlib.sha256(index).hexdigest())


def main(argv: list[str]) -> int:
    if len(argv) != 3:
        print("usage: pack.py <root> <tag> <out-dir>", file=sys.stderr)
        return 2
    try:
        result = pack(Path(argv[0]), argv[1], Path(argv[2]))
    except (PackError, OSError) as error:
        print(f"pack: {error}", file=sys.stderr)
        return 1
    print(result.digest)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
