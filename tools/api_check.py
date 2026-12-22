#!/usr/bin/env python3
"""Hold the route table and the stored documents against what GitHub publishes
(tehas-app/tehas-plugin-github#312, asked again by #314).

    python3 -I tools/api_check.py [--cache-dir DIR] [--offline]

Every rest route of src/routes.json on the api origin, and every sink
route there (a download the api serves: a release's file, the archive
of a commit), its method and its path, must stand in GitHub's published
REST description
(github/rest-api-description, descriptions/api.github.com/api.github.com.json),
and every document of src/operations.json must parse and validate
against GitHub's public GraphQL schema
(github/docs, src/graphql/data/fpt/schema.docs.graphql). The tests
replay recorded answers and never meet the real site, so a route that
answers 404 and a document that GraphQL's rule of fields that merge
refuses pass them: this check reads the descriptions GitHub publishes,
before the factory's daily tidy meets them.

Only api.github.com has a REST description, so rest routes on another
origin (the OAuth token exchange on github.com) cannot be held to it:
the check names each of them by name as unchecked and passes them.

Route matching is tight. A route's path and a description path have
the same number of segments; a description {parameter} stands only
for a route {parameter} segment, and a literal word only for the same
word. A route's method is upper case and is compared as given: the
route holds when any matching description path answers it. A route
on the known list below, held by its exact name, method and path, is
checked against the description path the entry names instead, with
its method; each entry carries the ticket that owns it.

The two descriptions are pinned by commit and sum: the REST one by the
commit of github/rest-api-description it was read from, the schema by
the commit of github/docs it was read from, each with its sha256. The
tool keeps them under $XDG_CACHE_HOME (default
~/.cache) in tehas-plugin-github/api-check/, fetches a missing one over
https only, with curl --proto '=https' --tlsv1.2 where curl stands and
the standard library's reader elsewhere, and refuses on a sum that does
not match, cached or fresh. The descriptions are never committed.

--offline reads the cache only and fetches nothing. --cache-dir holds
the descriptions elsewhere than the cache (the tests use it).

Exit 0: every route and every document holds, and the unchecked ones
are only the named ones. Exit 1: a finding, one plain line each.
Exit 2: nothing to check against: an unreadable table or document file,
a missing description with nothing cached, a sum that does not match,
or a fetch that failed.

One departure from graphql-core's plain validate() is deliberate and
says itself in check_document: GitHub's own schema carries deprecation
markers its type system does not accept, so validate()'s whole-schema
assertion fails on the published file. The tool builds the schema and
runs the specification's document rules on it directly, the way
graphql-core's assume_valid option says: what is checked is every
document, against GitHub's published schema, rule for rule.
"""

from __future__ import annotations

import argparse
import hashlib
import json
import os
import re
import shutil
import subprocess
import sys
import tempfile
import urllib.error
import urllib.request
from dataclasses import dataclass
from pathlib import Path
from typing import Final, Mapping, NoReturn, Sequence

import graphql
from graphql import (
    DocumentNode,
    GraphQLError,
    GraphQLSchema,
    ParallelVisitor,
    TypeInfo,
    TypeInfoVisitor,
    ValidationContext,
    build_schema,
    parse,
    specified_rules,
    visit,
)

ROOT: Final = Path(__file__).resolve().parent.parent
ROUTES: Final = ROOT / "src" / "routes.json"
OPERATIONS: Final = ROOT / "src" / "operations.json"

# The two descriptions, each pinned by the commit it is read at and by
# its bytes. Change only together with a run of this tool over the new
# file, and say the new commit in the pull request; the pinned sum is
# the whole point.
REST_URL: Final = (
    "https://raw.githubusercontent.com/github/rest-api-description/"
    "d8b85842374ccd9fcb57bcaddae461ed98274794/"
    "descriptions/api.github.com/api.github.com.json"
)
REST_SHA256: Final = "fa4e89b4a2a9f465c143fbd1f364c117748f6cd75931dfbbd33207383d4c9f9b"
SCHEMA_URL: Final = (
    "https://raw.githubusercontent.com/github/docs/"
    "ccfc6c70f93de0ad357f5471c2198a1edbf70005/"
    "src/graphql/data/fpt/schema.docs.graphql"
)
SCHEMA_SHA256: Final = "eaa0503910c1b5f7e03eae4cd0835d5e3c11fb7b27feebd04285ec365e634992"

# The names the two are cached under, each carrying its sum, so a copy
# of an older pin never stands for the current one.
REST_NAME: Final = f"rest-api-description-{REST_SHA256[:12]}.json"
SCHEMA_NAME: Final = f"schema.docs.graphql-{SCHEMA_SHA256[:12]}.graphql"

# The origins the REST description cannot speak for: rest routes there
# are named one by one as unchecked and pass. The OAuth token exchange lives on
# github.com, outside the api.github.com description entirely.
UNCHECKED_ORIGINS: Final = {"web"}

# Routes the published description cannot name as they stand, each
# with the ticket that owns it. An entry holds one route by its exact
# operation, method and path, and names the description path it is
# checked against instead, with the same method: a route of that name
# with another method or another path is checked as any other and
# fails. Keep the list short and every entry named.
# Neither entry is a fault of the route. GitHub's ref endpoint keeps
# the ref in one path parameter that may hold a slash, so a request for
# refs under tags/ reads /git/ref/tags/v1, bytes the published
# description cannot name (it gives {ref} a single segment). And the
# read of an issue by its repository's id is the address GitHub's 301
# names for a moved issue, which the description gives as a location
# and not as a path of its own.


@dataclass(frozen=True)
class Known:
    """One route checked against another description path, and why."""

    name: str
    method: str
    path: str
    stands_for: str
    why: str


KNOWN: Final[tuple[Known, ...]] = (
    Known(
        "git.get_ref",
        "GET",
        "/repos/{owner}/{repo}/git/ref/tags/{name}",
        "/repos/{owner}/{repo}/git/ref/{ref}",
        "GitHub answers /git/ref/tags/<name>, where its {ref} parameter holds the slash; "
        "the published description marks {ref} x-multi-segment, which this check does not "
        "read yet, so the path is held to /git/ref/{ref} by name",
    ),
    Known(
        "issues.moved",
        "GET",
        "/repositories/{repository_id}/issues/{issue_number}",
        "/repos/{owner}/{repo}/issues/{issue_number}",
        "GitHub answers the read of an issue moved to another repository with a 301 whose "
        "location is /repositories/{repository_id}/issues/{issue_number}, the issue read by "
        "the repository's id; the published description names that address only as the "
        "location of its documented 301, so the route is held to the issue read it stands "
        "for by name (tehas-app/tehas-plugin-github#354)",
    ),
)

# The issue every known exception belongs to.
KNOWN_ISSUE: Final = "tehas-app/tehas-plugin-github#314"


class CheckError(Exception):
    """Nothing to check against: a missing pin, a bad sum, a failed fetch."""


@dataclass(frozen=True)
class Finding:
    """One failed rule, as printed: its kind, its name, its plain reason."""

    kind: str
    name: str
    message: str

    def line(self) -> str:
        return f"{self.kind}: {self.name}: {self.message}"


def refuse(message: str) -> NoReturn:
    """Stop with exit 2 and one plain line: there is nothing to check."""
    print(f"api_check: {message}", file=sys.stderr)
    raise SystemExit(2)


def cache_dir(cache: Path | None) -> Path:
    """The tool's folder under the machine's cache, unless given one."""
    if cache is not None:
        return cache
    base = os.environ.get("XDG_CACHE_HOME")
    root = Path(base) if base else Path.home() / ".cache"
    return root / "tehas-plugin-github" / "api-check"


def digest(path: Path) -> str:
    """The sha256 of a file's bytes, read a megabyte at a time."""
    hasher = hashlib.sha256()
    with path.open("rb") as handle:
        for block in iter(lambda: handle.read(1 << 20), b""):
            hasher.update(block)
    return hasher.hexdigest()


def download(url: str, dest: Path) -> None:
    """Fetch one pinned description over https only, held by the caller
    to its sum. curl with --proto '=https' --tlsv1.2 where it stands,
    the standard library's reader otherwise."""
    if shutil.which("curl"):
        subprocess.run(
            [
                "curl", "-fsSL",
                "--proto", "=https",
                "--tlsv1.2",
                "--retry", "3",
                "--retry-all-errors",
                "-o", str(dest),
                url,
            ],
            check=True,
        )
        return
    if not url.startswith("https://"):
        raise CheckError(f"refusing to fetch {url} over anything but https")
    request = urllib.request.Request(url, headers={"User-Agent": "tehas-plugin-github-api-check"})
    with urllib.request.urlopen(request, timeout=120) as answer, dest.open("wb") as handle:
        handle.write(answer.read())


def pinned_file(
    name: str, url: str, sha256: str, cache: Path | None, offline: bool
) -> Path:
    """The cached copy of one pinned description, fetched when missing,
    read only after its sum is checked. A mismatch is refused, cached or
    fresh: never a silent refetch."""
    folder = cache_dir(cache)
    folder.mkdir(parents=True, exist_ok=True)
    dest = folder / name
    if dest.exists():
        if digest(dest) != sha256:
            raise CheckError(f"{dest} does not match its pinned sum")
        return dest
    if offline:
        raise CheckError(f"{dest} is not cached and --offline fetches nothing")
    fd, temp_name = tempfile.mkstemp(dir=folder, prefix=f".{name}.")
    os.close(fd)
    temp = Path(temp_name)
    try:
        try:
            download(url, temp)
        except (subprocess.CalledProcessError, OSError, urllib.error.URLError) as error:
            raise CheckError(f"{url} could not be fetched: {error}") from error
        if digest(temp) != sha256:
            raise CheckError(f"{url} did not come with its pinned sum")
        os.replace(temp, dest)
    finally:
        temp.unlink(missing_ok=True)
    return dest


def read_json(path: Path, what: str) -> object:
    """One tracked JSON file, or exit 2 naming it."""
    try:
        return json.loads(path.read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError) as error:
        refuse(f"the {what} does not read: {path}: {error}")


PARAMETER: Final = re.compile(r"^\{[^{}/]+\}$")


def path_matches(described: str, path: str) -> bool:
    """Whether a route path stands at one description path: the same
    number of segments, a description {parameter} only against a route
    {parameter} segment, a literal word only against the same word. No
    parameter swallows a slash or a word: a route that invents a word
    where GitHub has none (a review-comments under pulls, a comment
    under issues, a newest under releases) is found, not matched away;
    nor does anything else ride in a segment (a ?query, say)."""
    want = described.split("/")
    have = path.split("/")
    if len(want) != len(have) or want[0] != "" or have[0] != "":
        return False
    for expected, given in zip(want[1:], have[1:]):
        if PARAMETER.match(expected):
            if not PARAMETER.match(given):
                return False
        elif expected != given:
            return False
    return True


def known_entry(name: str, method: str, path: str) -> Known | None:
    """The known-list entry for exactly this route, if there is one."""
    return next(
        (k for k in KNOWN if (k.name, k.method, k.path) == (name, method, path)),
        None,
    )


def check_rest(
    routes: Sequence[Mapping[str, object]], description: Mapping[str, object]
) -> list[Finding]:
    """Every rest route on the api origin, its method and its path, held
    to the published description; a route on an origin the description
    cannot speak for is named in the report and passes unchecked."""
    paths_raw = description.get("paths")
    if not isinstance(paths_raw, dict):
        raise CheckError("the REST description holds no paths object")
    paths: dict[str, object] = paths_raw
    findings: list[Finding] = []
    for route in routes:
        kind = route.get("kind")
        origin = str(route.get("origin", ""))
        # A sink is a download; on the api origin it is one the
        # description names too, and is held to it like a rest route.
        if kind not in ("rest", "sink") or (kind == "sink" and origin != "api"):
            continue
        name = str(route.get("operation", "?"))
        method = str(route.get("method", ""))
        path = str(route.get("path", ""))
        if origin in UNCHECKED_ORIGINS:
            continue
        if origin != "api":
            findings.append(Finding("rest", name, f"origin {origin} has no published REST description"))
            continue
        if not method or method != method.upper():
            findings.append(Finding("rest", name, f"method {method!r} is not upper case"))
            continue
        entry = known_entry(name, method, path)
        if entry is not None:
            matched = [entry.stands_for] if entry.stands_for in paths else []
        else:
            matched = [p for p in paths if path_matches(p, path)]
        if not matched:
            findings.append(Finding("rest", name, f"{path} is no path of the description"))
            continue
        answers = False
        for described in matched:
            operations_raw = paths.get(described)
            if isinstance(operations_raw, dict) and method.lower() in operations_raw:
                answers = True
        if not answers:
            findings.append(
                Finding("rest", name, f"{method} {path} is no {method} of the description")
            )
    return findings


def unchecked_routes(routes: Sequence[Mapping[str, object]]) -> list[str]:
    """The names of the rest routes on an origin no description speaks for."""
    return [
        str(route.get("operation", "?"))
        for route in routes
        if route.get("kind") == "rest" and str(route.get("origin", "")) in UNCHECKED_ORIGINS
    ]


def known_routes(routes: Sequence[Mapping[str, object]]) -> list[Finding]:
    """The routes the known list holds, each as a line naming its ticket."""
    lines: list[Finding] = []
    for route in routes:
        if route.get("kind") != "rest":
            continue
        name = str(route.get("operation", "?"))
        entry = known_entry(name, str(route.get("method", "")), str(route.get("path", "")))
        if entry is not None:
            lines.append(
                Finding(
                    "rest",
                    name,
                    f"known: {entry.method} {entry.path} checked as {entry.method} "
                    f"{entry.stands_for}: {entry.why} ({KNOWN_ISSUE})",
                )
            )
    return lines


def check_graphql_routes(
    routes: Sequence[Mapping[str, object]], documents: Mapping[str, str]
) -> list[Finding]:
    """Every graphql route is the one POST to /graphql on the api
    origin and names a document the corpus holds."""
    findings: list[Finding] = []
    for route in routes:
        if route.get("kind") != "graphql":
            continue
        name = str(route.get("operation", "?"))
        if route.get("method") != "POST" or route.get("path") != "/graphql":
            findings.append(
                Finding("route", name, "a graphql route is a POST of /graphql")
            )
        if route.get("origin") != "api":
            findings.append(Finding("route", name, "a graphql route sits on the api origin"))
        if name not in documents:
            findings.append(Finding("route", name, "names no document of the corpus"))
    return findings


KINDS: Final = ("rest", "graphql", "sink")


def check_kinds(routes: Sequence[Mapping[str, object]]) -> list[Finding]:
    """Every route is of a kind this check reads: one of another kind
    would pass every rule unread."""
    return [
        Finding("route", str(route.get("operation", "?")), f"kind {route.get('kind')!r} is none the check reads")
        for route in routes
        if route.get("kind") not in KINDS
    ]


def check_sinks(
    routes: Sequence[Mapping[str, object]], origins: Sequence[Mapping[str, object]]
) -> list[Finding]:
    """Every sink route sits on a listed origin; nothing else is theirs
    to ask of a description (the bytes they carry are downloads)."""
    listed = {str(origin.get("id")) for origin in origins}
    findings: list[Finding] = []
    for route in routes:
        if route.get("kind") != "sink":
            continue
        name = str(route.get("operation", "?"))
        if str(route.get("origin", "")) not in listed:
            findings.append(Finding("sink", name, "sits on an origin the table does not list"))
    return findings


def document_errors(schema: GraphQLSchema, text: str) -> list[GraphQLError]:
    """The specification's document rules over one text, the way
    graphql-core's validate runs them, save the whole-schema assertion
    GitHub's own deprecation markers fail (see the module doc)."""
    try:
        parsed: DocumentNode = parse(text)
    except graphql.GraphQLError as error:
        return [error]
    for definition in parsed.definitions:
        if isinstance(definition, graphql.FragmentDefinitionNode):
            return [
                GraphQLError(
                    "named fragments are outside what this check runs the rules over"
                )
            ]
    errors: list[GraphQLError] = []
    type_info = TypeInfo(schema)
    context = ValidationContext(schema, parsed, type_info, errors.append)
    visitors = [rule(context) for rule in specified_rules]
    visit(parsed, TypeInfoVisitor(type_info, ParallelVisitor(visitors)))
    return errors


def check_documents(
    schema: GraphQLSchema, documents: dict[str, str]
) -> list[Finding]:
    """Every document of the corpus, parsed and validated against the
    published schema: the fields that merge among them above all, the
    rule that refuses `state` of an Issue and of a PullRequest under
    one response name, and every field that names no part of the
    schema, a totalCount of a search among them."""
    findings: list[Finding] = []
    for name, text in documents.items():
        for error in document_errors(schema, text):
            findings.append(Finding("graphql", name, error.message))
    return findings


def main(argv: list[str]) -> int:
    """Run the whole check; print every finding; exit by the rule above."""
    parser = argparse.ArgumentParser(
        prog="api_check", description="Hold the routes and documents against what GitHub publishes."
    )
    parser.add_argument("--cache-dir", type=Path, default=None, help="hold the pinned descriptions here")
    parser.add_argument("--offline", action="store_true", help="read the cache only, fetch nothing")
    args = parser.parse_args(argv)

    try:
        routes_file = read_json(ROUTES, "route table")
        operations_file = read_json(OPERATIONS, "document corpus")
        if not isinstance(routes_file, dict) or not isinstance(operations_file, dict):
            raise CheckError("the table and the corpus are both JSON objects")
        routes_raw = routes_file.get("routes")
        origins_raw = routes_file.get("origins")
        operations_raw = operations_file.get("operations")
        if not isinstance(routes_raw, list) or not isinstance(origins_raw, list):
            raise CheckError("the table holds its routes and its origins")
        if not isinstance(operations_raw, list):
            raise CheckError("the corpus holds its operations")
        routes: list[dict[str, object]] = [r for r in routes_raw if isinstance(r, dict)]
        origins: list[dict[str, object]] = [o for o in origins_raw if isinstance(o, dict)]
        documents: dict[str, str] = {}
        for entry in operations_raw:
            if isinstance(entry, dict) and isinstance(entry.get("name"), str) and isinstance(entry.get("text"), str):
                documents[entry["name"]] = entry["text"]
            else:
                raise CheckError("every operation of the corpus names itself and holds its text")

        rest_path = pinned_file(REST_NAME, REST_URL, REST_SHA256, args.cache_dir, args.offline)
        schema_path = pinned_file(SCHEMA_NAME, SCHEMA_URL, SCHEMA_SHA256, args.cache_dir, args.offline)
        rest_raw = read_json(rest_path, "pinned REST description")
        if not isinstance(rest_raw, dict):
            raise CheckError("the pinned REST description is a JSON object")
        try:
            schema = build_schema(schema_path.read_text(encoding="utf-8"))
        except graphql.GraphQLError as error:
            raise CheckError(f"the pinned schema does not build: {error.message}") from error

        findings = check_kinds(routes)
        findings += check_rest(routes, rest_raw)
        findings += check_graphql_routes(routes, documents)
        findings += check_sinks(routes, origins)
        findings += check_documents(schema, documents)
    except CheckError as error:
        refuse(str(error))

    for finding in known_routes(routes):
        print(finding.line())
    unchecked = unchecked_routes(routes)
    for name in unchecked:
        print(f"rest: {name}: unchecked: its origin has no published REST description")
    for finding in findings:
        print(finding.line())
    if findings:
        print(f"api_check: {len(findings)} finding(s)", file=sys.stderr)
        return 1
    print(
        f"api_check: ok ({len(routes)} routes, {len(documents)} documents, "
        f"{len(unchecked)} route(s) unchecked: {', '.join(unchecked) or 'none'})"
    )
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
