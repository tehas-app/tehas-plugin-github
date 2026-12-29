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
from typing import Any

ROOT = Path(__file__).resolve().parent.parent
SOURCE = ROOT / "src" / "operations.json"
DIST = ROOT / "dist" / "operations.json"
ROUTES = ROOT / "src" / "routes.json"
PROVENANCE = ROOT / "tests" / "operations" / "PROVENANCE"
RELEASED = ROOT / "tests" / "operations" / "released.json"
CORPUS_MODULE = ROOT / "src" / "corpus.rs"
MANIFEST = ROOT / "tehas-plugin.json"
EXCHANGES = ROOT / "tests" / "replay" / "exchanges.json"

NAME = re.compile(r"[A-Za-z][A-Za-z0-9_]*\Z")
SHA256 = re.compile(r"[0-9a-f]{64}\Z")
PRERELEASE = re.compile(r"\Av[0-9]+\.[0-9]+\.[0-9]+-(alpha|beta|rc)\.[0-9]+\Z")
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


class Released(unittest.TestCase):
    """A document keeps its name only with its text, and none leaves the
    package. What takes the stored queries of another release, an industry or
    a factory of an older one, knows each by its name and its sha256, so a
    text that changes under a name it knows is refused there, and so is a
    name that is gone; a new name is one it does not know."""

    def test_a_document_of_a_release_keeps_its_text(self) -> None:
        released = json.loads(RELEASED.read_text(encoding="utf-8"))
        self.assertEqual(set(released), {"release", "operations", "prereleases"})
        self.assertGreater(len(released["operations"]), 60)
        now = {op["name"]: op["sha256"] for op in json.loads(SOURCE.read_text(encoding="utf-8"))["operations"]}
        for release, operations in [(released["release"], released["operations"]), *released["prereleases"].items()]:
            missing = sorted(set(operations) - set(now))
            self.assertEqual(missing, [], f"of {release} and not in the package: {missing}")
            changed = sorted(name for name, sha256 in operations.items() if now[name] != sha256)
            self.assertEqual(changed, [], f"changed since {release} under the same name: {changed}")

    def test_a_prerelease_lists_what_it_brought_first(self) -> None:
        # A prerelease is a package a host may run too. Its list holds the
        # documents no list before it has, so each stands under the release
        # that brought it; `operations` stays the last release's alone, which
        # the component's own law of the added documents reads.
        released = json.loads(RELEASED.read_text(encoding="utf-8"))
        self.assertIn("v2.1.0-alpha.1", released["prereleases"])
        before = set(released["operations"])
        for release, operations in released["prereleases"].items():
            self.assertRegex(release, PRERELEASE)
            self.assertNotEqual(operations, {}, release)
            self.assertEqual(before & set(operations), set(), release)
            for name, sha256 in operations.items():
                self.assertRegex(sha256, SHA256, f"{release}: {name}")
            before |= set(operations)


# What a twin that takes the page size, or a page after the first, has in
# other words than its standing document, beside its name: each pair is that document's words and the
# twin's, once in the text.
_LIST = [
    ("$after: String, ", "$after: String, $first: Int!, "),
    ("pullRequests(first: 100, ", "pullRequests(first: $first, "),
]
# GitHub works these out for each pull request as it is asked.
_LIGHT = [
    ("mergeable mergeStateStatus ", ""),
    ("additions deletions changedFiles ", ""),
]
_QUEUE = [
    ("$cursor: String", "$cursor: String, $first: Int!, $notes: Int!"),
    ("issues(states: [OPEN], first: 25, ", "issues(states: [OPEN], first: $first, "),
    (
        "comments { totalCount }",
        "comments(last: $notes) { totalCount pageInfo { hasPreviousPage startCursor } nodes { "
        "...on IssueComment { databaseId body author { __typename login ...on User { databaseId } "
        "...on Bot { databaseId } } createdAt lastEditedAt editor { __typename login "
        "...on User { databaseId } ...on Bot { databaseId } } } } }",
    ),
]
# The issues that carry any of the labels asked: a variable for each, for the
# component gives the host no list.
_LABELS = [f"$label{n}" for n in range(20)]
_MARKED = [
    ("$cursor: String, ", "$cursor: String, " + "".join(f"{label}: String!, " for label in _LABELS)),
    ("issues(states: [OPEN], ", f"issues(states: [OPEN], labels: [{', '.join(_LABELS)}], "),
]
TWINS: dict[str, tuple[str, list[tuple[str, str]]]] = {
    "PullsListPage": ("PullsList", _LIST + _LIGHT),
    "PullsListViewerPage": ("PullsListViewer", _LIST + _LIGHT),
    "PullsListBodiesPage": ("PullsListBodies", _LIST),
    "PullsListViewerBodiesPage": ("PullsListViewerBodies", _LIST),
    "DeltaIssuesPage": (
        "DeltaIssues",
        [("$cursor: String, ", "$cursor: String, $first: Int!, "), ("issues(first: 100, ", "issues(first: $first, ")],
    ),
    "DeltaPullsOldestPage": (
        "DeltaPullsOldest",
        [
            ("$cursor: String)", "$cursor: String, $first: Int!)"),
            ("pullRequests(first: 100, ", "pullRequests(first: $first, "),
        ],
    ),
    "BranchChecksPage": (
        "BranchChecks",
        [
            ("$check: String!", "$check: String!, $after: String"),
            (
                "checkSuites(first: 100) { totalCount ",
                "checkSuites(first: 100, after: $after) { totalCount pageInfo { hasNextPage endCursor } ",
            ),
        ],
    ),
    "SearchIssuesPage": (
        "SearchIssues",
        [
            ("$first: Int!", "$cursor: String"),
            ("first: $first) {", "first: 100, after: $cursor) {"),
            ("pageInfo { hasNextPage }", "issueCount pageInfo { hasNextPage endCursor }"),
        ],
    ),
    "OpenWorkNotes": ("OpenWork", _QUEUE),
    "OpenWorkChangesNotes": ("OpenWorkChanges", _QUEUE),
    "OpenWorkEventsNotes": ("OpenWorkEvents", _QUEUE),
    "OpenWorkEventsChangesNotes": ("OpenWorkEventsChanges", _QUEUE),
    "OpenWorkEventsNotesMoved": ("OpenWorkEventsMoved", _QUEUE),
    "OpenWorkEventsChangesNotesMoved": ("OpenWorkEventsChangesMoved", _QUEUE),
    "OpenWorkEventsChangesCountedMarked": ("OpenWorkEventsChangesCounted", _MARKED),
    "OpenWorkEventsChangesNotesCountedMarked": ("OpenWorkEventsChangesNotesCounted", _MARKED),
}
# A document that asks alone what another asks of several.
ALONE = {"PullByNumber": "PullsByNumberViewerBodies", "BodyHistory": "BodiesHistory"}


class Counted(unittest.TestCase):
    """GitHub leaves a blocker or a part of a repository the token may not see
    out of the list and out of the list's count, and only the summary beside
    the list counts it. The documents that end in Counted ask that summary;
    each is the one without that end, which stays for the hosts that know
    it."""

    SUMMARIES = (
        (" blockedBy(", " issueDependenciesSummary { blockedBy } blockedBy("),
        (" subIssues(", " subIssuesSummary { total completed } subIssues("),
    )

    def setUp(self) -> None:
        operations = json.loads(SOURCE.read_text(encoding="utf-8"))["operations"]
        self.texts: dict[str, str] = {op["name"]: op["text"] for op in operations}
        mapping = json.loads(ROUTES.read_text(encoding="utf-8"))
        self.routes = {r["operation"]: r for r in mapping["routes"]}
        self.asked = {op for entry in mapping["methods"].values() for op in entry["operations"]}

    def test_every_document_with_such_a_list_has_one_that_counts(self) -> None:
        # One that ends in CountedMarked is held to the one it stands for (Twins).
        listing = {
            n
            for n, t in self.texts.items()
            if any(plain in t for plain, _ in self.SUMMARIES) and not n.endswith("CountedMarked")
        }
        counting = {n for n in listing if n.endswith("Counted")}
        self.assertEqual({n.removesuffix("Counted") for n in counting}, listing - counting)
        self.assertGreater(len(counting), 20)
        for name in counting:
            with self.subTest(name):
                older = name.removesuffix("Counted")
                want = self.texts[older].replace(f"query {older}(", f"query {name}(")
                for plain, beside in self.SUMMARIES:
                    want = want.replace(plain, beside)
                self.assertEqual(self.texts[name], want)
                route = {k: v for k, v in self.routes[name].items() if k != "operation"}
                self.assertEqual(route, {k: v for k, v in self.routes[older].items() if k != "operation"})

    def test_no_method_asks_the_list_without_the_count(self) -> None:
        plain = {n.removesuffix("Counted") for n in self.texts if n.endswith("Counted")}
        self.assertEqual(plain & self.asked, set())
        self.assertEqual({f"{n}Counted" for n in plain} - self.asked, set())


class Twins(unittest.TestCase):
    """A question asked smaller asks the fields of the one it stands for:
    what one leaves out would be missing from an answer with no word of it."""

    def setUp(self) -> None:
        operations = json.loads(SOURCE.read_text(encoding="utf-8"))["operations"]
        self.texts = {op["name"]: op["text"] for op in operations}

    def test_a_twin_asks_what_its_standing_document_asks(self) -> None:
        for twin, (standing, words) in TWINS.items():
            with self.subTest(twin):
                want = self.texts[standing].replace(f"query {standing}(", f"query {twin}(")
                for old, new in words:
                    self.assertEqual(want.count(old), 1, old)
                    want = want.replace(old, new)
                self.assertEqual(self.texts[twin], want)

    def test_the_smaller_page_of_the_note_edits_asks_the_same(self) -> None:
        # Its two sizes stand twice, under an issue and a pull request.
        want = self.texts["IssueCommentEdits"]
        for old, new, times in (
            ("query IssueCommentEdits(", "query IssueCommentEditsPage(", 1),
            ("$number: Int!, ", "$number: Int!, $first: Int!, $versions: Int!, ", 1),
            (" comments(first: 100, ", " comments(first: $first, ", 2),
            ("userContentEdits(first: 100)", "userContentEdits(first: $versions)", 2),
        ):
            self.assertEqual(want.count(old), times, old)
            want = want.replace(old, new)
        self.assertEqual(self.texts["IssueCommentEditsPage"], want)

    def test_one_asked_alone_is_asked_what_several_are(self) -> None:
        for alone, several in ALONE.items():
            with self.subTest(alone):
                text = self.texts[several]
                start = text.index("s0: ")
                first = text[start : text.index(" s1: ")]
                first = first.replace("number: $n0", "number: $number").replace(" @include(if: $use0)", "")
                # The host names the size of the histories; one alone is
                # asked with the most a page holds.
                first = first.replace("first: $first", "first: 100")
                got = self.texts[alone]
                self.assertEqual(got[got.index("s0: ") :], first + " } }")

    def test_every_document_with_a_twin_is_held(self) -> None:
        held = {*TWINS, *ALONE, "IssueCommentEditsPage"}
        # One that ends in Counted is held to the one without (Counted).
        texts = {name for name in self.texts if not name.endswith("Counted")}
        queue = {name for name in texts if name.startswith("OpenWork")}
        self.assertEqual({standing for standing, _ in TWINS.values()} & queue, queue - held)
        paged = {name for name in texts if name.endswith("Page") or (name in queue and "Notes" in name)}
        self.assertEqual(paged - held, set())


# The most bytes the factory's host sends as the body of a stored
# document, its text, its variables and the JSON around them:
# `PERSISTED_BODY` of the factory's console/adapter/src/host/table.rs. The
# host holds a document to it twice: when it loads the route table, with no
# variables, and at each send, with them.
PERSISTED_BODY = 20480

# The longest a value of each type of a route may be, as it stands in the
# body: the factory's console/ports/src/reach.rs bounds each. A text's bound
# is in bytes, and the worst of them, a quote, takes two in JSON. The host
# gives an owner and a project no bound but their route's type, 255; they are
# counted at that, though GitHub's are shorter (39 and 100 characters).
LONGEST = {
    "bool": False,
    "number": 9_999_999_999,
    "cursor": '"' * 256,
    "datetime": "2026-12-31T23:59:59Z",
    "label": "x" * 50,
}
TEXT = re.compile(r"text\(([0-9]+)\)\Z")
LIST = re.compile(r"list\((.+)\)\Z")

# The words of a list whose route names no rows for them: the states GitHub
# has for a pull request, the longer of its two lists of states.
STATES = ["OPEN", "CLOSED", "MERGED"]

# Nothing bounds how many labels a list of pull requests is asked for: the
# caller's filter names them. This many of the longest are counted. The
# host always sends `labels`, null where the filter names none.
LABELS = 20


def longest(variable: dict[str, Any]) -> object:
    """The longest value the route lets `variable` have. An optional one
    is given: left out or null it is shorter."""
    ty = variable["ty"].removesuffix("?")
    if ty in LONGEST:
        return LONGEST[ty]
    text = TEXT.match(ty)
    if text is not None:
        return '"' * int(text[1])
    each = LIST.match(ty)
    assert each is not None, f"{variable}: a type of no known length"
    if "words" in variable:
        return [row["word"] for row in variable["words"]]
    if variable["name"] == "states":
        return STATES
    assert variable["name"] == "labels", f"{variable}: a list of no known length"
    return [longest({"ty": each[1]})] * LABELS


def body_of(operation: dict[str, str], variables: dict[str, object]) -> int:
    """The bytes of the request the host sends for `operation`."""
    sent = {
        "operationName": operation["name"],
        "query": operation["text"],
        "variables": variables,
    }
    return len(json.dumps(sent, separators=(",", ":"), ensure_ascii=False).encode("utf-8"))


def bodies() -> list[tuple[str, int, int]]:
    """Each document with the bytes of its text and of the greatest body
    it is sent in, the greatest first."""
    routes = {
        route["operation"]: {v["name"]: longest(v) for v in route.get("variables", [])}
        for route in json.loads(ROUTES.read_text(encoding="utf-8"))["routes"]
        if route["kind"] == "graphql"
    }
    documents = json.loads(SOURCE.read_text(encoding="utf-8"))["operations"]
    rows = [
        (op["name"], len(op["text"].encode("utf-8")), body_of(op, routes[op["name"]]))
        for op in documents
    ]
    return sorted(rows, key=lambda row: -row[2])


class Size(unittest.TestCase):
    """The host sends every document, whatever is asked with it."""

    def test_the_greatest_body_of_each_document_is_under_the_hosts_cap(self) -> None:
        over = [
            f"{name}: a text of {text} bytes is sent in {body}, {body - PERSISTED_BODY} too many"
            for name, text, body in bodies()
            if body > PERSISTED_BODY
        ]
        self.assertEqual(over, [])

    def test_a_body_is_counted_as_it_is_sent(self) -> None:
        # The quotes of a text and of a value take two bytes each.
        operation = {"name": "One", "text": 'query One { a(b: "c") }'}
        sent = r'{"operationName":"One","query":"query One { a(b: \"c\") }","variables":{"n":1,"q":"\""}}'
        self.assertEqual(body_of(operation, {"n": 1, "q": '"'}), len(sent))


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
        "OpenWorkEventsMoved",
        "OpenWorkEventsChangesMoved",
        "OpenWorkEventsNotesMoved",
        "OpenWorkEventsChangesNotesMoved",
        "WorkItems",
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
        "DeltaPullsOldestPage",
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
        # One that ends in Counted asks what the one without asks (Counted),
        # and one that ends in CountedMarked asks it of fewer issues (Twins).
        asking = {
            n.removesuffix("Marked").removesuffix("Counted") if n.endswith("CountedMarked") else n.removesuffix("Counted")
            for n, t in self.by_name.items()
            if "authorAssociation" in t
        }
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
