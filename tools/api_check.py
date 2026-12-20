#!/usr/bin/env python3
"""Hold the route table and the stored documents against what GitHub publishes
(tehas-app/tehas-plugin-github#312, asked again by #314).

    python3 -I tools/api_check.py [--cache-dir DIR] [--offline]

Every rest route of src/routes.json on the api origin, its method and
its path, must stand in GitHub's published REST description
(github/rest-api-description, descriptions/api.github.com/api.github.com.json),
and every document of src/operations.json must parse and validate
against GitHub's public GraphQL schema
(https://docs.github.com/public/fpt/schema.docs.graphql). The tests
replay recorded answers and never meet the real site, so a route that
answers 404 and a document that GraphQL's rule of fields that merge
refuses pass them: this check reads the descriptions GitHub publishes,
before the factory's daily tidy meets them.

Only api.github.com has a REST description, so rest routes on another
origin (the OAuth token exchange on github.com) cannot be held to it:
the check names them as unchecked and passes them. A named finding on
the known-exception list below is printed as known and does not fail
the run; each entry carries the ticket that owns it.

The two descriptions are pinned: the REST one by the commit of
github/rest-api-description it was read from and its sha256, the schema
by its sha256. The tool keeps them under $XDG_CACHE_HOME (default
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

# The two descriptions, each pinned by bytes. Change only together with
# a run of this tool over the new file, and say the new commit or date
# in the pull request; the pinned sum is the whole point.
REST_URL: Final = (
    "https://raw.githubusercontent.com/github/rest-api-description/"
    "d8b85842374ccd9fcb57bcaddae461ed98274794/"
    "descriptions/api.github.com/api.github.com.json"
)
REST_SHA256: Final = "fa4e89b4a2a9f465c143fbd1f364c117748f6cd75931dfbbd33207383d4c9f9b"
SCHEMA_URL: Final = "https://docs.github.com/public/fpt/schema.docs.graphql"
SCHEMA_SHA256: Final = "eaa0503910c1b5f7e03eae4cd0835d5e3c11fb7b27feebd04285ec365e634992"

# The origins the REST description cannot speak for: rest routes there
# are named as unchecked and pass. The OAuth token exchange lives on
# github.com, outside the api.github.com description entirely.
UNCHECKED_ORIGINS: Final = {"web"}

# Findings the repository leaves open on purpose, each with the ticket
# that owns it: (kind, name, holds-in-the-message, why). A listed
# finding is printed as known and does not fail the run; the message
# word keeps an exception to the one finding it was opened for, so a
# wrong method on the same route still fails. Keep the list short and
# every entry named.
# The one entry is no fault of the route: GitHub's ref endpoint keeps
# the ref in one path parameter that may hold a slash, so a request for
# refs under tags/ reads /git/ref/tags/v1, bytes the published
# description cannot name (it gives {ref} a single segment). Every
# other rest route holds tight.
KNOWN: Final[tuple[tuple[str, str, str, str], ...]] = (
    (
        "rest",
        "git.get_ref",
        "is no path of the description",
        "GitHub answers /git/ref/tags/<name>, where its {ref} parameter holds the slash; "
        "the published description gives {ref} a single segment",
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
    with urllib.request.urlopen(request) as answer, dest.open("wb") as handle:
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
        download(url, temp)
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


def template(pattern: str) -> str:
    """A description path as a regular expression: every word its own,
    every {parameter} exactly one path segment. No parameter swallows
    a slash: a route invented one where GitHub has no path (a
    review-comments under pulls, say) is found, not matched away by a
    greedier template. The one route whose parameter does hold a slash
    on the real site sits on the known list above."""
    segments = pattern.split("/")[1:]
    out: list[str] = []
    for segment in segments:
        if segment.startswith("{"):
            out.append("[^/]+")
        else:
            out.append(re.escape(segment))
    return "^/" + "/".join(out) + "$"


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
    patterns = [(path, re.compile(template(path))) for path in paths]
    findings: list[Finding] = []
    for route in routes:
        kind = route.get("kind")
        if kind != "rest":
            continue
        name = str(route.get("operation", "?"))
        method = str(route.get("method", ""))
        path = str(route.get("path", ""))
        origin = str(route.get("origin", ""))
        if origin in UNCHECKED_ORIGINS:
            continue
        if origin != "api":
            findings.append(Finding("rest", name, f"origin {origin} has no published REST description"))
            continue
        matched = next((p for p, pattern in patterns if pattern.match(path)), None)
        if matched is None:
            findings.append(Finding("rest", name, f"{path} is no path of the description"))
            continue
        operations_raw = paths.get(matched)
        if not isinstance(operations_raw, dict):
            findings.append(Finding("rest", name, f"{matched} holds no operations"))
            continue
        if method.lower() not in operations_raw:
            findings.append(
                Finding("rest", name, f"{method} {path} is no {method} of the description")
            )
    return findings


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


def drop_known(findings: list[Finding]) -> tuple[list[Finding], list[Finding]]:
    """Split the findings into the failures and the known ones the list
    above names; each known finding is reported with its ticket."""
    failed: list[Finding] = []
    passed: list[Finding] = []
    for finding in findings:
        reason = next(
            (
                why
                for kind, name, word, why in KNOWN
                if kind == finding.kind
                and name == finding.name
                and word in finding.message
            ),
            None,
        )
        if reason is None:
            failed.append(finding)
        else:
            passed.append(
                Finding(finding.kind, finding.name, f"known: {reason} ({KNOWN_ISSUE})")
            )
    return failed, passed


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

        rest_path = pinned_file(
            f"rest-api-description-{REST_SHA256[:12]}.json", REST_URL, REST_SHA256, args.cache_dir, args.offline
        )
        schema_path = pinned_file(
            f"schema.docs.graphql-{SCHEMA_SHA256[:12]}.graphql", SCHEMA_URL, SCHEMA_SHA256, args.cache_dir, args.offline
        )
        rest_raw = read_json(rest_path, "pinned REST description")
        if not isinstance(rest_raw, dict):
            raise CheckError("the pinned REST description is a JSON object")
        try:
            schema = build_schema(schema_path.read_text(encoding="utf-8"))
        except graphql.GraphQLError as error:
            raise CheckError(f"the pinned schema does not build: {error.message}") from error

        findings = check_rest(routes, rest_raw)
        findings += check_graphql_routes(routes, documents)
        findings += check_sinks(routes, origins)
        findings += check_documents(schema, documents)
    except CheckError as error:
        refuse(str(error))

    failed, known = drop_known(findings)
    for finding in known:
        print(finding.line())
    for finding in failed:
        print(finding.line())
    unchecked = sum(
        1
        for route in routes
        if route.get("kind") == "rest" and str(route.get("origin", "")) in UNCHECKED_ORIGINS
    )
    if failed:
        print(f"api_check: {len(failed)} finding(s)", file=sys.stderr)
        return 1
    print(
        f"api_check: ok ({len(routes)} routes, {len(documents)} documents, "
        f"{unchecked} origin(s) outside the REST description)"
    )
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
