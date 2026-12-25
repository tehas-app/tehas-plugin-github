"""The persisted operations, `src/operations.json` and its copy
`dist/operations.json`: the plugin's own corpus, held as a pinned byte
copy with a recorded source, read against the factory's own schema
shape, and tied name for name to the graphql routes of the mapping.

The corpus is the plugin's own: its laws run here, this file and
`tests/operations_laws.rs`, on the words of the manifest's reach answers
of `tehas-plugin.json`. The factory's vetting tool is the vetting and
holds the same laws; this copy exists to fail early. The bytes are
pinned as they came: the source rows below record the factory file and
revision they were cut from, and the record stays honest.

The source rows live in `tests/operations/PROVENANCE`, machine-read here
the way `tests/test_manifest.py` reads `crates/PROVENANCE`: the factory
path, the exact revision, and the sha256 of the file as the factory held
it. A document missing or differing by one byte fails here and in the
build, and the component refuses the read before any request
(`src/corpus.rs`).

The component embeds the same bytes: the check reads that `src/corpus.rs`
includes `src/operations.json`, so the list the release ships and the
list the component answers from are one file.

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
SOURCE = ROOT / "src" / "operations.json"
DIST = ROOT / "dist" / "operations.json"
ROUTES = ROOT / "src" / "routes.json"
PROVENANCE = ROOT / "tests" / "operations" / "PROVENANCE"
CORPUS_MODULE = ROOT / "src" / "corpus.rs"
MANIFEST = ROOT / "tehas-plugin.json"
EXCHANGES = ROOT / "tests" / "replay" / "exchanges.json"

NAME = re.compile(r"[A-Za-z][A-Za-z0-9_]*\Z")
SHA256 = re.compile(r"[0-9a-f]{64}\Z")
ROW = re.compile(r"\A([a-z0-9.]+) = (.+)\Z")


def source_rows() -> dict[str, str]:
    """The rows of `tests/operations/PROVENANCE`, key to value."""
    rows: dict[str, str] = {}
    for line in PROVENANCE.read_text(encoding="utf-8").splitlines():
        if not line.strip() or line.lstrip().startswith("#"):
            continue
        match = ROW.match(line)
        assert match is not None, f"{line!r}: not a row"
        rows[match.group(1)] = match.group(2)
    return rows


class Provenance(unittest.TestCase):
    """The copy is the factory's file, byte for byte."""

    def test_the_rows_name_the_factory_file_a_revision_and_a_sha(self) -> None:
        rows = source_rows()
        self.assertEqual(
            set(rows),
            {"operations.source", "operations.rev", "operations.sha256"},
            f"the rows are {sorted(rows)}",
        )
        self.assertEqual(
            rows["operations.source"],
            "tehas-factory console/github/query-corpus.json",
        )
        self.assertRegex(rows["operations.rev"], r"\A[0-9a-f]{40}\Z")
        self.assertRegex(rows["operations.sha256"], SHA256)

    def test_the_copy_is_the_recorded_bytes(self) -> None:
        # Fail closed: a file differing by one byte from the recorded
        # sha256 of the factory's corpus is refused here and in the build.
        rows = source_rows()
        got = hashlib.sha256(SOURCE.read_bytes()).hexdigest()
        self.assertEqual(
            got,
            rows["operations.sha256"],
            "src/operations.json is not the recorded copy of the factory's corpus",
        )


class Shape(unittest.TestCase):
    """The copy reads as the factory's schema describes it: corpus 2 and
    operations, each a name, a type, a sha256 and a text, with nothing
    else held and nothing missing."""

    def setUp(self) -> None:
        self.list = json.loads(SOURCE.read_text(encoding="utf-8"))

    def test_the_list_holds_corpus_two_and_operations(self) -> None:
        self.assertEqual(set(self.list), {"corpus", "operations"})
        self.assertEqual(self.list["corpus"], 2)
        self.assertTrue(self.list["operations"], "operations hold none")

    def test_each_operation_is_a_query_with_a_sha_that_recomputes(self) -> None:
        for op in self.list["operations"]:
            self.assertEqual(
                set(op), {"name", "type", "sha256", "text"}, f"{op.get('name')!r}: the fields"
            )
            self.assertRegex(op["name"], NAME, "the name")
            self.assertEqual(op["type"], "query", f"{op['name']}: the type")
            self.assertRegex(op["sha256"], SHA256, f"{op['name']}: the sha256")
            self.assertTrue(op["text"], f"{op['name']}: an empty text")
            recomputed = hashlib.sha256(op["text"].encode("utf-8")).hexdigest()
            self.assertEqual(recomputed, op["sha256"], f"{op['name']}: the sha does not recompute")

    def test_no_name_stands_twice(self) -> None:
        names = [op["name"] for op in self.list["operations"]]
        self.assertEqual(len(names), len(set(names)), "a name stands twice")


class Standing(unittest.TestCase):
    """The factory's standing ask travels with the copy: every document
    that fills a ticket digest asks who the author is to the site, in the
    shape the factory's corpus holds it, and no other document asks it
    save the pull documents that always did."""

    # The documents whose answers fill a ticket digest: the issues list,
    # the closed reads, the search pages, the open work board with its
    # windowed variants, and the closed and target board lists, each with
    # and without its nested closers.
    DIGEST_FILLING = {
        "IssueList",
        "IssueListMarked",
        "ClosedMarked",
        "ClosedSince",
        "ClosedSinceMarked",
        "IssuesWithClosers",
        "SearchIssues",
        "SearchIssuesPage",
        "OpenWork",
        "OpenWorkChanges",
        "OpenWorkEvents",
        "OpenWorkEventsChanges",
        "OpenWorkNotes",
        "OpenWorkChangesNotes",
        "OpenWorkEventsNotes",
        "OpenWorkEventsChangesNotes",
        "BoardClosed",
        "BoardClosedClosers",
        "BoardTarget",
        "BoardTargetClosers",
    }
    # The pull documents: the only others that ask the standing word.
    PULLS = {
        "PullByNumber",
        "PullsByNumber",
        "PullsByNumberBodies",
        "PullsByNumberViewer",
        "PullsByNumberViewerBodies",
        "PullsList",
        "PullsListBodies",
        "PullsListBodiesPage",
        "PullsListPage",
        "PullsListViewer",
        "PullsListViewerBodies",
        "PullsListViewerBodiesPage",
        "PullsListViewerPage",
        "DeltaPullsOldest",
    }

    # The standing ask of the factory's shape: the author with its
    # typename and login, the database id on both the user arm and the
    # bot arm, and the association word directly after the author node.
    ASK = re.compile(
        r"author\s*\{\s*__typename\s+login\s+\.\.\.on\s+User\s*\{\s*"
        r"databaseId\s*\}\s+\.\.\.on\s+Bot\s*\{\s*databaseId\s*\}\s*\}\s*"
        r"authorAssociation"
    )

    def setUp(self) -> None:
        ops = json.loads(SOURCE.read_text(encoding="utf-8"))["operations"]
        self.by_name = {op["name"]: op["text"] for op in ops}

    def test_every_digest_filling_document_asks_the_standing_word(self) -> None:
        missing = sorted(
            n
            for n in self.DIGEST_FILLING
            if not (n in self.by_name and self.ASK.search(self.by_name[n]))
        )
        self.assertEqual(missing, [], f"digest documents without the standing ask: {missing}")

    def test_only_the_digest_documents_and_the_pulls_ask_it(self) -> None:
        asking = {n for n, t in self.by_name.items() if "authorAssociation" in t}
        self.assertEqual(asking, self.DIGEST_FILLING | self.PULLS, "the asking set moved")


class Routes(unittest.TestCase):
    """The corpus and the mapping are one set: each graphql route has its
    document, each document answers one route, and no rest or sink route
    holds a name in the corpus."""

    def setUp(self) -> None:
        self.operations = [op["name"] for op in json.loads(SOURCE.read_text(encoding="utf-8"))["operations"]]
        mapping = json.loads(ROUTES.read_text(encoding="utf-8"))
        self.graphql = [r["operation"] for r in mapping["routes"] if r["kind"] == "graphql"]
        self.others = [r["operation"] for r in mapping["routes"] if r["kind"] != "graphql"]

    def test_the_graphql_routes_and_the_documents_are_one_set(self) -> None:
        self.assertEqual(sorted(self.graphql), sorted(self.operations))

    def test_no_other_route_holds_a_document(self) -> None:
        for operation in self.others:
            self.assertNotIn(operation, self.operations, f"{operation} is no graphql route")


class Replay(unittest.TestCase):
    """The cross-check the factory line asks for: every exchange of
    `tests/replay/exchanges.json` names an operation that exists. A
    graphql exchange names a document of the corpus, and its route
    names it as graphql; any other exchange names a route of the
    mapping that holds no name in the corpus. A name of no route names
    a document that is gone: the bug is reported here, nothing is
    renamed by this test."""

    def setUp(self) -> None:
        self.operations = [op["name"] for op in json.loads(SOURCE.read_text(encoding="utf-8"))["operations"]]
        mapping = json.loads(ROUTES.read_text(encoding="utf-8"))
        self.kinds = {r["operation"]: r["kind"] for r in mapping["routes"]}
        exchanges = json.loads(EXCHANGES.read_text(encoding="utf-8"))
        self.exchanges: list[dict[str, object]] = exchanges["exchanges"]

    def operation_of(self, x: dict[str, object]) -> str:
        """The name of one exchange's operation, read whole."""
        operation = x["operation"]
        assert isinstance(operation, str), f"{operation!r}: an exchange of no operation name"
        return operation

    def test_every_exchange_names_an_operation_that_exists(self) -> None:
        gone = sorted({o for x in self.exchanges if (o := self.operation_of(x)) not in self.kinds})
        self.assertEqual(gone, [], f"exchanges name operations of no route: {gone}")

    def test_a_graphql_exchange_names_a_document(self) -> None:
        for x in self.exchanges:
            operation = self.operation_of(x)
            kind = self.kinds.get(operation)
            if kind == "graphql":
                self.assertIn(operation, self.operations, f"{operation}: no document for the route")
            elif operation in self.operations:
                self.fail(f"{operation}: a document of no graphql route")


class Search(unittest.TestCase):
    """The cross-check the factory line asks for: the search words the
    corpus carries are exactly the nine the factory's search rule held
    plus the two the vet gained, no more and none fewer. The corpus
    carries them through the manifest's reach search rule, the one held
    variable of its found-root documents: the plain qualifiers and the
    dated ones."""

    # Nine of the factory's search rule
    # (adapter-api/src/http/search_rule.rs at tehas-app/tehas-factory
    # v2.1.3: is, label, sort, closed, created, updated, in, state, no),
    # the qualifiers a search may hold beside its one repo scope, as the
    # factory's replay reads them, plus the two the vet gained (type and
    # milestone, tehas-app/tehas-plugin-github#305): the reads compose
    # them into the search string when searching by kind and target, and
    # the vetted reach of the manifest carries what the reads send.
    QUALIFIERS = {
        "closed",
        "created",
        "in",
        "is",
        "label",
        "milestone",
        "no",
        "sort",
        "state",
        "type",
        "updated",
    }

    def setUp(self) -> None:
        manifest = json.loads(MANIFEST.read_text(encoding="utf-8"))
        self.search: dict[str, object] = manifest["adapter"]["reach"]["search"]

    def test_the_corpus_search_words_are_the_rule_nine_plus_the_two_of_the_vet(
        self,
    ) -> None:
        plain = self.search["plain"]
        dated = self.search["dated"]
        assert isinstance(plain, list) and isinstance(dated, list)
        words = set(plain) | set(dated)
        self.assertEqual(
            words,
            self.QUALIFIERS,
            f"the search words the corpus carries are {sorted(words)}",
        )
        self.assertEqual(len(words), 11, "the eleven as they stand today")
        self.assertEqual(len(plain), 8, "the plain eight")
        self.assertEqual(len(dated), 3, "the dated three")


class Component(unittest.TestCase):
    """The component answers from the shipped copy: `src/corpus.rs`
    includes `src/operations.json`, and the list fails closed, so a
    document missing or differing is refused before any request."""

    def test_the_component_reads_the_shipped_copy(self) -> None:
        text = CORPUS_MODULE.read_text(encoding="utf-8")
        self.assertIn('include_str!("operations.json")', text)


class Built(unittest.TestCase):
    """The dist/ bin/build wrote: its operations.json is the tracked
    copy, byte for byte. Skipped when bin/build has written no dist/."""

    def test_dist_operations_is_the_tracked_copy(self) -> None:
        if not DIST.exists():
            self.skipTest("bin/build has written no dist/")
        self.assertEqual(DIST.read_bytes(), SOURCE.read_bytes())


if __name__ == "__main__":
    unittest.main()
