"""The manifest, `tehas-plugin.json`, read against the host's schema and the
plugin standard's rules for an adapter plugin (tehas-standard std4,
plugins.md sections 2a and 13).

Run from the repository root, with the pinned tools of
tests/requirements.txt installed:

    python3 -I -m unittest discover -s tests
"""

import copy
import hashlib
import json
import re
import subprocess
import tomllib
import unittest
from pathlib import Path

from jsonschema import Draft202012Validator

ROOT = Path(__file__).resolve().parent.parent
MANIFEST = ROOT / "tehas-plugin.json"
SCHEMA_DIR = ROOT / "schema"
SCHEMA = SCHEMA_DIR / "plugin-manifest.schema.json"
PINS = SCHEMA_DIR / "factory.sha256"

# The adapter world the manifest names: the factory's 3.1.0
# (tehas-app/tehas-factory#5666), which only adds to 3.0.0; the manifest's
# "plugin" number stays 2.
WORLD = "tehas:adapter@3.1.0"
WORLD_WIT = ROOT / "wit" / "adapter.wit"

# The values the plugin specification's part 10.1 writes for this adapter,
# at the revision its status line names. Each is pinned whole: a changed,
# added or removed value fails here, not first at the host's vetting.
SPEC = "2.0.0-r13"
REALMS = ["code-host", "issues", "tickets"]
# How long a write of GitHub's whose answer was lost may still land or stay
# out of its reads, in seconds. GitHub promises no such time: the number is
# this plugin's own, with a margin (BUILD.md, What the component answers).
SETTLE_SECONDS = 60
PORTS = [
    "tickets",
    "ticket-writes",
    "blueprints",
    "blueprint-writes",
    "code-host",
    "code-host-writes",
    "identity",
    "board",
    "runs",
]
# The four origins of part 10.1's manifest, which the built-in adapter
# reaches today; the host's credential goes to the API origin and to no
# other. The manifest owns them; the mapping's copy of each id and host
# is tied to the manifest's below.
ORIGINS: dict[str, object] = {
    "api": {
        "url": "https://api.github.com",
        "credential": True,
        "methods": ["GET", "POST", "PATCH", "PUT", "DELETE"],
        "body": "bounded(8388608)",
    },
    "web": {
        "url": "https://github.com",
        "credential": False,
        "methods": ["GET"],
        "body": "none",
    },
    "assets": {
        "url": "https://release-assets.githubusercontent.com",
        "credential": False,
        "methods": ["GET"],
        "body": "none",
    },
    "objects": {
        "url": "https://objects.githubusercontent.com",
        "credential": False,
        "methods": ["GET"],
        "body": "none",
    },
    # The store of images pasted before the attachment folders, and the
    # storage the site sends asset fetches on to: both stand under no
    # credential, and their exact rows name the only addresses the fetch
    # may reach (tehas-app/tehas-plugin-github#144). The images store is
    # asked directly and 2.1 read those links, so it stands though no
    # measured redirect goes to it: the manager's rule takes out origins
    # that nothing asks and nothing redirects to, and this one is asked
    # (tehas-app/tehas-plugin-github#278).
    "images": {
        "url": "https://user-images.githubusercontent.com",
        "credential": False,
        "methods": ["GET"],
        "body": "none",
    },
    "user-asset": {
        "url": "https://github-production-user-asset-6210df.s3.amazonaws.com",
        "credential": False,
        "methods": ["GET"],
        "body": "none",
    },
    # The source host a commit archive is redirected to, measured on a
    # public project with a plain anonymous request
    # (tehas-app/tehas-plugin-github#278): it takes no credential, and
    # its one route names the archive path of the instance's own
    # project. For a private project GitHub may add a query there; that
    # hop is the host's half of tehas-app/tehas-factory#5526 and is
    # written as not measured.
    "codeload": {
        "url": "https://codeload.github.com",
        "credential": False,
        "methods": ["GET"],
        "body": "none",
    },
}
CREDENTIALED = ["api"]

# The port mapping the host's gate reads (spec 10.1), which this
# repository carries in src/, where the component compiles it in;
# bin/build copies it to dist/routes.json in the package. It began as
# the factory's own bytes, and the plugin's own table now departs from
# them: it names its methods. The `methods` map gives each port method
# the plugin serves, by the shim's entry name, its credential, the most
# writes one call may make and every route it may send, and a write its
# intent (tests/test_methods.py holds the map to the host's schema and
# rules). The rest routes it adds read and write the instance's
# repository alone, under /repos/{owner}/{repo}. A graphql route it adds
# asks a document of src/operations.json, the plugin's own list. On every
# persisted graphql route the variable `name`, the repository's name,
# is an instance word beside `owner`, so the host fills both from the
# instance (the ruling of 2026-12-09 on tehas-factory#3326); every
# other variable of a graphql route stays an argument word, which the
# host fills from the typed arguments of the port call in flight. The
# four write routes the tickets share with the blueprints and the
# changes (an issue's update and comment, a label put on and taken off)
# name their issue `no`, of the intent: the shim gives every such write
# its issue's number by that name, and the host fills the path from the
# call and refuses another (tehas-app/tehas-factory#4684). Each served
# read and write names every route its code sends, and no other; the
# comments by id read each comment by its REST number, and a change
# opened reads the repository first.
# The factory's copy of the table moves with these bytes. The sha256 pins
# the mapping whole: a changed, added or removed route or method, or a
# source word moved either way, fails here, not first at the host's
# vetting.
ROUTES = ROOT / "src" / "routes.json"
# What each vendored crate under crates/ was copied from, as data beside
# the crates it describes; bin/build copies it to dist/PROVENANCE.
PROVENANCE = ROOT / "crates" / "PROVENANCE"
# Where the manifest names the component, and where bin/build writes it.
COMPONENT = "dist/wasm/adapter.wasm"
ROUTES_SHA256 = "01df8b485d6a471abec0ffb73706439778f66d889cbce50504a1441c0cce4aec"
# The typed value words a route may name, closed, and the host's
# composites that no route may ask for. The words are the host's own
# grammar, written out here because this tree holds no copy of it: the
# factory contract's list of variable types (host/docs/contract.md),
# which the host's route table check implements. A base word is one of
# BASE_WORDS or text(N) with N a positive integer with no leading 0; a
# word is a base word or list( one base word, itself with an optional
# ? ), the whole with an optional trailing ?.
# Beside the host's own list the four words the credential rows spell
# (tehas-app/tehas-plugin-github#131), which the vendored ports hold:
# `word`, the word of the instance, and the edge's `code`, `link` and
# `client` shapes.
BASE_WORDS = ("number", "bigid", "sha", "ref", "tag", "filename", "label", "login", "datetime", "bool", "id", "cursor", "word", "code", "link", "client")
BASE_WORD = "(?:" + "|".join(BASE_WORDS) + r"|text\([1-9][0-9]*\))"
TYPED_WORD = re.compile(rf"(?:{BASE_WORD}|list\({BASE_WORD}\??\))\??")
HOST_COMPOSITES = frozenset({"head", "search"})


def is_typed_word(ty: str) -> bool:
    """Whether `ty` is a typed word of the host's grammar."""
    return TYPED_WORD.fullmatch(ty) is not None


def read_object(path: Path) -> dict[str, object]:
    """A JSON object from `path`, or the test fails naming the file."""
    if not path.is_file():
        raise AssertionError(f"{path.relative_to(ROOT)}: missing")
    value: object = json.loads(path.read_text(encoding="utf-8"))
    if not isinstance(value, dict):
        raise AssertionError(f"{path.relative_to(ROOT)}: not a JSON object")
    return value


def schema_errors(manifest: dict[str, object]) -> list[str]:
    """Each place `manifest` breaks the host's schema, as text."""
    validator = Draft202012Validator(read_object(SCHEMA))
    return [
        f"{'/'.join(str(p) for p in e.absolute_path) or '(root)'}: {e.message}"
        for e in validator.iter_errors(manifest)
    ]


def mapping_origins() -> list[dict[str, object]]:
    """The origins of the mapping, `src/routes.json`, each an object."""
    value: object = json.loads(ROUTES.read_text(encoding="utf-8"))
    if not isinstance(value, dict) or not isinstance(value.get("origins"), list):
        raise AssertionError("src/routes.json: no origins list")
    origins = [o for o in value["origins"] if isinstance(o, dict)]
    if len(origins) != len(value["origins"]):
        raise AssertionError("src/routes.json: an origin that is not an object")
    return origins


def adapter_section(manifest: dict[str, object]) -> dict[str, object]:
    section = manifest.get("adapter")
    if not isinstance(section, dict):
        raise AssertionError("tehas-plugin.json: no adapter object")
    return section


def exact_rows() -> list[dict[str, object]]:
    """The exact rows of the manifest's reach, each an object: the
    reads beside the roots the reach opens, with the methods the row
    lists for that path."""
    reach = adapter_section(read_object(MANIFEST)).get("reach")
    if not isinstance(reach, dict):
        raise AssertionError("tehas-plugin.json: the adapter names no reach")
    rows = reach.get("exact")
    if not isinstance(rows, list) or not all(isinstance(row, dict) for row in rows):
        raise AssertionError("reach: exact is no list of objects")
    return [row for row in rows if isinstance(row, dict)]


def route_map() -> dict[str, dict[str, object]]:
    """The routes of the mapping, by operation."""
    routes = read_object(ROUTES).get("routes")
    if not isinstance(routes, list) or not all(isinstance(route, dict) for route in routes):
        raise AssertionError("src/routes.json: no list of route objects")
    return {str(route.get("operation")): route for route in routes if isinstance(route, dict)}


class SchemaCopy(unittest.TestCase):
    def test_the_copy_is_the_one_pinned(self) -> None:
        lines = PINS.read_text(encoding="utf-8").splitlines()
        self.assertTrue(lines, "schema/factory.sha256 pins nothing")
        for line in lines:
            digest, name = line.split(maxsplit=1)
            data = (SCHEMA_DIR / name).read_bytes()
            self.assertEqual(hashlib.sha256(data).hexdigest(), digest, f"schema/{name} differs from its pin")

    def test_the_schema_is_enforced_not_skipped(self) -> None:
        # A validator that passes everything would pass the manifest too.
        manifest = read_object(MANIFEST)
        unknown = copy.deepcopy(manifest)
        unknown["licence"] = "Apache-2.0"
        self.assertTrue(schema_errors(unknown), "an unknown field is not refused")
        ordinary = copy.deepcopy(manifest)
        ordinary["kind"] = "plugin"
        self.assertTrue(schema_errors(ordinary), "an ordinary plugin with http and an adapter object is not refused")


class Manifest(unittest.TestCase):
    def setUp(self) -> None:
        self.manifest = read_object(MANIFEST)

    def test_it_passes_the_hosts_schema(self) -> None:
        self.assertEqual(schema_errors(self.manifest), [])

    def test_it_is_a_version_2_manifest(self) -> None:
        self.assertEqual(self.manifest.get("plugin"), 2)

    def test_it_is_an_adapter(self) -> None:
        self.assertEqual(self.manifest.get("kind"), "adapter")

    def test_it_asks_http_and_nothing_else(self) -> None:
        # Section 13: an adapter asks http and nothing a view, schedule,
        # hook, tool or gate needs.
        self.assertEqual(self.manifest.get("asks"), ["http"])

    def test_it_is_one_component(self) -> None:
        self.assertEqual(self.manifest.get("runtime"), "component")

    def test_it_implements_the_adapter_world(self) -> None:
        self.assertEqual(adapter_section(self.manifest).get("world"), WORLD)
        # The component is built from wit/, so the manifest names its version.
        self.assertIn(f"\npackage {WORLD};\n", "\n" + WORLD_WIT.read_text(encoding="utf-8"))

    def test_it_names_the_spec_revision(self) -> None:
        self.assertEqual(self.manifest.get("spec"), SPEC)

    def test_the_credential_goes_to_the_api_origin_alone(self) -> None:
        origins = self.manifest.get("origins")
        self.assertIsInstance(origins, dict, "no origins object")
        assert isinstance(origins, dict)
        credentialed = sorted(
            name for name, origin in origins.items() if not isinstance(origin, dict) or origin.get("credential") is not False
        )
        self.assertEqual(credentialed, CREDENTIALED)

    def test_it_reaches_the_four_origins_and_no_other(self) -> None:
        self.assertEqual(self.manifest.get("origins"), ORIGINS)

    def test_it_states_the_settle_time(self) -> None:
        # Without it the host waits ten minutes before it takes a lost
        # write as not made.
        self.assertEqual(adapter_section(self.manifest).get("settle_seconds"), SETTLE_SECONDS)

    def test_it_needs_the_tehas_that_reads_the_settle_time(self) -> None:
        # A tehas before 2.3 refuses a manifest with `settle_seconds`, a
        # field it does not know.
        self.assertEqual(self.manifest.get("requires"), {"tehas": "2.3"})

    def test_it_serves_the_realms_of_part_10_1(self) -> None:
        self.assertEqual(adapter_section(self.manifest).get("realms"), REALMS)

    def test_it_maps_the_ports_of_part_10_1(self) -> None:
        self.assertEqual(adapter_section(self.manifest).get("ports"), PORTS)


class Data(unittest.TestCase):
    """The data the component and the package carry that is not built:
    the factory's mapping and the vendoring rows, tracked outside dist/."""

    def test_the_mapping_is_the_one_pinned(self) -> None:
        data = ROUTES.read_bytes()
        self.assertEqual(
            hashlib.sha256(data).hexdigest(),
            ROUTES_SHA256,
            "src/routes.json is not the table pinned here",
        )

    def test_the_mapping_is_mapping_one_with_origins_and_routes(self) -> None:
        value: object = json.loads(ROUTES.read_text(encoding="utf-8"))
        self.assertIsInstance(value, dict, "src/routes.json is not an object")
        assert isinstance(value, dict)
        self.assertEqual(value.get("mapping"), 1)
        self.assertIsInstance(value.get("origins"), list)
        routes = value.get("routes")
        self.assertIsInstance(routes, list, "the mapping holds no routes")
        assert isinstance(routes, list)
        self.assertTrue(routes, "the mapping holds no routes")

    def test_owner_and_name_are_the_only_instance_words_of_a_persisted_route(self) -> None:
        # The ruled departure of the graphql routes: on every
        # persisted graphql route `owner` and `name` are instance words
        # and every other variable is an argument word, filled by the
        # host from the port call in flight. The component refuses the
        # whole mapping at load when this does not hold (the runtime
        # law is in tests/operations_laws.rs); this law pins the
        # committed bytes so the refusal never arrives from a build.
        value: object = json.loads(ROUTES.read_text(encoding="utf-8"))
        self.assertIsInstance(value, dict)
        assert isinstance(value, dict)
        routes = value.get("routes")
        self.assertIsInstance(routes, list)
        assert isinstance(routes, list)
        persisted = 0
        for route in routes:
            self.assertIsInstance(route, dict)
            assert isinstance(route, dict)
            if route.get("kind") != "graphql":
                continue
            persisted += 1
            # A document that ends in Counted has the variables of the one
            # without that end (tests/test_operations.py, Counted).
            # One that ends in CountedMarked has those too, and its labels.
            marked = str(route.get("operation")).endswith("CountedMarked")
            operation = str(route.get("operation"))
            operation = (operation.removesuffix("Marked") if marked else operation).removesuffix("Counted")
            variables = route.get("variables", [])
            self.assertIsInstance(variables, list)
            assert isinstance(variables, list)
            for variable in variables:
                self.assertIsInstance(variable, dict)
                assert isinstance(variable, dict)
                name = variable.get("name")
                if marked and name in {f"label{n}" for n in range(20)}:
                    # The labels the open work is narrowed by, which the
                    # component names: the host gives no list of its words.
                    self.assertEqual((variable.get("ty"), variable.get("source")), ("label", "adapter"))
                    continue
                # The ruled departures of the component's own words,
                # all by ruling: on the board's four closed and target
                # documents alone the paging cursor and the closed
                # stamp are the component's own words, of the kinds
                # `cursor` and `datetime` (the runtime law is in
                # tests/operations_laws.rs), the by-number comment
                # edits walk carries its issue number and its page
                # mark, and the walks of the last window carry their
                # page mark on the two last-page documents.
                adapter_word = (
                    operation
                    in (
                        "BoardClosed",
                        "BoardClosedClosers",
                        "BoardTarget",
                        "BoardTargetClosers",
                    )
                    and name in ("after", "since")
                ) or (
                    operation == "IssueCommentEdits"
                    and name in ("number", "cursor")
                ) or (
                    # The smaller pages of a list that carries texts: the
                    # page size, and the versions of a history, are the
                    # walk's own words beside its number and page mark.
                    operation == "IssueCommentEditsPage"
                    and name in ("number", "cursor", "first", "versions")
                ) or (
                    operation
                    in (
                        "PullsListPage",
                        "PullsListViewerPage",
                        "PullsListBodiesPage",
                        "PullsListViewerBodiesPage",
                    )
                    and name in ("after", "first")
                ) or (
                    operation in ("DeltaIssuesPage", "DeltaPullsOldestPage")
                    and name == "first"
                ) or (
                    # One history or one change of several, asked alone by
                    # its number.
                    operation in ("BodyHistory", "PullByNumber")
                    and name == "number"
                ) or (
                    # An issue's text beside its last edit, and that edit
                    # alone, which no read asks now: the number
                    # of the issue that changed is the
                    # component's own word, as on the comment walk.
                    operation in ("BodyEdit", "IssueText")
                    and name == "number"
                ) or (
                    operation
                    in ("IssueEvents", "IssueEventsLast", "PullEvents", "PullEventsLast")
                    and name == "cursor"
                ) or (
                    # The apart history read of a busy queue ticket
                    # asks by the number the component holds itself,
                    # the word of the ticket the page vouched.
                    operation == "IssueEventsLast"
                    and name == "number"
                ) or (
                    # The changes walk: the page cursor the walked pulls
                    # list carries, on the list, its viewer twin and the
                    # two Bodies twins (tehas-app/tehas-plugin-github#145).
                    operation
                    in (
                        "PullsList",
                        "PullsListBodies",
                        "PullsListViewer",
                        "PullsListViewerBodies",
                    )
                    and name == "after"
                ) or (
                    # The open changes walk: the cursor of the two queue
                    # pages, the number and the files mark of the later
                    # files pages, and the number of the one-change and
                    # the two events questions
                    # (tehas-app/tehas-plugin-github#145).
                    operation == "BoardPulls"
                    and name == "cursor"
                ) or (
                    operation == "BoardPullsFiles"
                    and name == "cursor"
                ) or (
                    # The open work queue walk: the page mark the walked
                    # queue carries on its four documents, the words the
                    # read speaks itself page to page.
                    operation
                    in (
                        "OpenWork",
                        "OpenWorkEvents",
                        "OpenWorkChanges",
                        "OpenWorkEventsChanges",
                    )
                    and name == "cursor"
                ) or (
                    operation == "BoardMoreFiles"
                    and name in ("number", "files")
                ) or (
                    operation == "ChangeCloses"
                    and name in ("number", "after")
                ) or (
                    operation == "OpenPulls"
                    and name == "after"
                ) or (
                    operation == "TicketClosers"
                    and name in ("number", "after", "every")
                ) or (
                    operation
                    in ("BoardOnePull", "PullEvents")
                    and name == "number"
                ) or (
                    operation == "PullEventsLast"
                    and name in ("cursor", "number")
                ) or (
                    # The notes twins of the open work queue walk: the
                    # page size and the note window the read halves and
                    # names itself, beside the page mark the standing
                    # documents already speak (tehas-app/
                    # tehas-plugin-github#300).
                    operation
                    in (
                        "OpenWorkNotes",
                        "OpenWorkChangesNotes",
                        "OpenWorkEventsNotes",
                        "OpenWorkEventsChangesNotes",
                    )
                    and name in ("cursor", "first", "notes")
                ) or (
                    # The twins that select a ticket's move beside the
                    # other events: the words of their documents.
                    operation.endswith("Moved")
                    and name in ("cursor", "first", "notes")
                ) or (
                    operation == "IssueEventsLastMoved"
                    and name == "number"
                ) or (
                    # The tickets one question of several asks, for a call
                    # asks more than one; what it takes of each: its lists,
                    # and how many of its newest notes.
                    operation == "WorkItems"
                    and name in (
                        "n0", "use0", "n1", "use1", "n2", "use2",
                        "events", "changes", "every", "noted", "notes",
                    )
                ) or (
                    # The one-ticket twin: the number no open-work port
                    # call names, the window it holds and the mark it
                    # walks back under, as the apart history read's own
                    # number was ruled.
                    operation == "OneTicketNotes"
                    and name in ("number", "notes", "before")
                ) or (
                    # The closing changes of every state of one ticket,
                    # asked by the number the read holds.
                    operation == "OneTicketClosers"
                    and name == "number"
                ) or (
                    # The walks of the filtered tickets reads: the page
                    # mark the walked pages carry, the stamp of the
                    # closed walk, and the search string of the walked
                    # search and of the count; the two marked twins ride
                    # the same words as the plain documents, and the
                    # walked parts of a ticket carry the page mark too.
                    operation
                    in (
                        "IssueList",
                        "IssueListMarked",
                        "IssueParts",
                        "SearchIssuesPage",
                        "ClosedSince",
                        "ClosedSinceMarked",
                        "DeltaIssues",
                        "DeltaIssuesPage",
                        "DeltaPullsOldest",
                        "DeltaPullsOldestPage",
                        # The walked marks: the page mark the marks
                        # walk carries on both labels documents.
                        "LabelsHeld",
                        "LabelsWithIds",
                    )
                    and name == "cursor"
                ) or (
                    operation
                    in ("ClosedSince", "ClosedSinceMarked", "DeltaIssues", "DeltaIssuesPage")
                    and name == "since"
                ) or (
                    # The label of the one mark the marked walks ask: the
                    # one word the component composes itself, the host
                    # knowing no label names of the site.
                    operation
                    in ("IssueListMarked", "ClosedSinceMarked")
                    and name == "label"
                ) or (
                    # The search string the component composes itself,
                    # from its own filter words: on the first page, on
                    # the walked page and on the count.
                    operation
                    in ("SearchIssues", "SearchIssuesPage", "SearchCount")
                    and name == "q"
                ) or (
                    # The tags walk: the page mark it carries on the
                    # tags document and its time-ordered twin.
                    operation in ("Tags", "TagsByTime", "BranchChecksPage")
                    and name == "after"
                )
                if variable.get("source") == "adapter":
                    self.assertIn(
                        (operation, name, variable.get("ty")),
                        (
                            ("IssueCommentEdits", "number", "number"),
                            ("IssueCommentEdits", "cursor", "cursor"),
                            ("IssueCommentEditsPage", "number", "number"),
                            ("IssueCommentEditsPage", "cursor", "cursor"),
                            ("IssueCommentEditsPage", "first", "number"),
                            ("IssueCommentEditsPage", "versions", "number"),
                            ("BodyHistory", "number", "number"),
                            ("PullByNumber", "number", "number"),
                            ("BodyEdit", "number", "number"),
                            ("IssueText", "number", "number"),
                            ("IssueEvents", "cursor", "cursor"),
                            ("IssueEventsLast", "cursor", "cursor"),
                            # the apart history read of a busy queue
                            # ticket asks its own number, the word the
                            # component speaks page to page.
                            ("IssueEventsLast", "number", "number"),
                            ("PullEventsLast", "cursor", "cursor"),
                            ("BoardClosed", "after", "cursor"),
                            ("BoardClosed", "since", "datetime"),
                            ("BoardClosedClosers", "after", "cursor"),
                            ("BoardClosedClosers", "since", "datetime"),
                            ("BoardTarget", "after", "cursor"),
                            ("BoardTarget", "since", "datetime"),
                            ("BoardTargetClosers", "after", "cursor"),
                            ("BoardTargetClosers", "since", "datetime"),
                            ("IssueList", "cursor", "cursor"),
                            ("IssueParts", "cursor", "cursor"),
                            ("IssueListMarked", "cursor", "cursor"),
                            ("IssueListMarked", "label", "label"),
                            ("SearchIssuesPage", "cursor", "cursor"),
                            # the search string the component composes
                            # itself, on the first page as on the
                            # walked page and the count.
                            ("SearchIssues", "q", "text(255)"),
                            ("SearchIssuesPage", "q", "text(255)"),
                            ("SearchCount", "q", "text(255)"),
                            ("ClosedSince", "cursor", "cursor"),
                            ("ClosedSince", "since", "datetime"),
                            ("ClosedSinceMarked", "cursor", "cursor"),
                            ("ClosedSinceMarked", "since", "datetime"),
                            ("ClosedSinceMarked", "label", "label"),
                            ("DeltaIssues", "cursor", "cursor"),
                            ("DeltaIssues", "since", "datetime"),
                            ("DeltaPullsOldest", "cursor", "cursor"),
                            ("DeltaIssuesPage", "cursor", "cursor"),
                            ("DeltaIssuesPage", "since", "datetime"),
                            ("DeltaIssuesPage", "first", "number"),
                            ("DeltaPullsOldestPage", "cursor", "cursor"),
                            ("DeltaPullsOldestPage", "first", "number"),
                            # the page mark the marks walk carries on
                            # both labels documents.
                            ("LabelsHeld", "cursor", "cursor"),
                            ("LabelsWithIds", "cursor", "cursor"),
        ("PullsList", "after", "cursor"),
        ("PullsListBodies", "after", "cursor"),
        ("PullsListViewer", "after", "cursor"),
        ("PullsListViewerBodies", "after", "cursor"),
        ("PullsListPage", "after", "cursor"),
        ("PullsListPage", "first", "number"),
        ("PullsListViewerPage", "after", "cursor"),
        ("PullsListViewerPage", "first", "number"),
        ("PullsListBodiesPage", "after", "cursor"),
        ("PullsListBodiesPage", "first", "number"),
        ("PullsListViewerBodiesPage", "after", "cursor"),
        ("PullsListViewerBodiesPage", "first", "number"),
        ("BoardPulls", "cursor", "cursor"),
        ("BoardPullsFiles", "cursor", "cursor"),
        ("OpenWork", "cursor", "cursor"),
        ("OpenWorkEvents", "cursor", "cursor"),
        ("OpenWorkChanges", "cursor", "cursor"),
        ("OpenWorkEventsChanges", "cursor", "cursor"),
        # The notes twins: the page size and the note window the walk
        # halves and names itself, beside the page mark (tehas-app/
        # tehas-plugin-github#300).
        ("OpenWorkNotes", "cursor", "cursor"),
        ("OpenWorkNotes", "first", "number"),
        ("OpenWorkNotes", "notes", "number"),
        ("OpenWorkChangesNotes", "cursor", "cursor"),
        ("OpenWorkChangesNotes", "first", "number"),
        ("OpenWorkChangesNotes", "notes", "number"),
        ("OpenWorkEventsNotes", "cursor", "cursor"),
        ("OpenWorkEventsNotes", "first", "number"),
        ("OpenWorkEventsNotes", "notes", "number"),
        ("OpenWorkEventsChangesNotes", "cursor", "cursor"),
        ("OpenWorkEventsChangesNotes", "first", "number"),
        ("OpenWorkEventsChangesNotes", "notes", "number"),
        # The one-ticket twin of the notes family: the number the read
        # holds, its window, and the mark to walk back under.
        ("OneTicketClosers", "number", "number"),
        ("OneTicketNotes", "number", "number"),
        ("OneTicketNotes", "notes", "number"),
        ("OneTicketNotes", "before", "cursor"),
        ("ChangeCloses", "number", "number"),
        ("ChangeCloses", "after", "cursor"),
        ("OpenPulls", "after", "cursor"),
        ("TicketClosers", "number", "number"),
        ("TicketClosers", "after", "cursor"),
        ("TicketClosers", "every", "bool"),
        ("BoardMoreFiles", "number", "number"),
        ("BoardMoreFiles", "files", "cursor"),
        ("BoardOnePull", "number", "number"),
        ("PullEvents", "number", "number"),
        ("PullEvents", "cursor", "cursor"),
        ("PullEventsLast", "number", "number"),
        ("Tags", "after", "cursor"),
        ("BranchChecksPage", "after", "cursor"),
        ("TagsByTime", "after", "cursor"),
        # The twins that select a ticket's move, and what the question of
        # several tickets takes of each.
        ("IssueEventsMoved", "cursor", "cursor"),
        ("IssueEventsLastMoved", "number", "number"),
        ("IssueEventsLastMoved", "cursor", "cursor"),
        ("OpenWorkEventsMoved", "cursor", "cursor"),
        ("OpenWorkEventsChangesMoved", "cursor", "cursor"),
        ("OpenWorkEventsNotesMoved", "cursor", "cursor"),
        ("OpenWorkEventsNotesMoved", "first", "number"),
        ("OpenWorkEventsNotesMoved", "notes", "number"),
        ("OpenWorkEventsChangesNotesMoved", "cursor", "cursor"),
        ("OpenWorkEventsChangesNotesMoved", "first", "number"),
        ("OpenWorkEventsChangesNotesMoved", "notes", "number"),
        ("WorkItems", "n0", "number"),
        ("WorkItems", "use0", "bool"),
        ("WorkItems", "n1", "number"),
        ("WorkItems", "use1", "bool"),
        ("WorkItems", "n2", "number"),
        ("WorkItems", "use2", "bool"),
        ("WorkItems", "events", "bool"),
        ("WorkItems", "changes", "bool"),
        ("WorkItems", "every", "bool"),
        ("WorkItems", "noted", "bool"),
        ("WorkItems", "notes", "number"),
                        ),
                        f"{route.get('operation')}: {name} is no ruled adapter word",
                    )
                if name in ("owner", "name"):
                    want = "instance"
                elif adapter_word:
                    want = "adapter"
                else:
                    want = "argument"
                self.assertEqual(
                    variable.get("source"),
                    want,
                    f"{route.get('operation')}: the variable {name} is not an {want} word",
                )
        self.assertGreater(persisted, 50, f"the mapping holds {persisted} graphql routes")

    def test_no_route_lets_the_caller_choose_the_repository(self) -> None:
        # The repository is the host's (part 10.1): the owner and repo
        # words of every route, and the repository name of a graphql
        # route, are instance words the host fills. The name of a rest
        # or sink route names a label or an object, never a repository,
        # and stays the caller's.
        value: object = json.loads(ROUTES.read_text(encoding="utf-8"))
        self.assertIsInstance(value, dict)
        assert isinstance(value, dict)
        routes = value.get("routes")
        self.assertIsInstance(routes, list)
        assert isinstance(routes, list)
        for route in routes:
            self.assertIsInstance(route, dict)
            assert isinstance(route, dict)
            operation = route.get("operation")
            variables = route.get("variables", [])
            self.assertIsInstance(variables, list)
            assert isinstance(variables, list)
            for variable in variables:
                self.assertIsInstance(variable, dict)
                assert isinstance(variable, dict)
                name = variable.get("name")
                host_word = name in ("owner", "repo") or (
                    route.get("kind") == "graphql" and name == "name"
                )
                if host_word:
                    self.assertEqual(
                        variable.get("source"),
                        "instance",
                        f"{operation}: the caller may choose the repository word {name}",
                    )
            path = route.get("path")
            if isinstance(path, str):
                for part in path.split("/"):
                    if part in ("{owner}", "{repo}"):
                        word = part[1:-1]
                        named = [
                            v
                            for v in variables
                            if isinstance(v, dict) and v.get("name") == word
                        ]
                        self.assertEqual(
                            len(named),
                            1,
                            f"{operation}: the template word {word} names no variable",
                        )
                        self.assertEqual(
                            named[0].get("source"),
                            "instance",
                            f"{operation}: the caller may fill the repository word {word}",
                        )

    def test_the_mapping_reaches_the_manifests_origins_at_their_hosts(self) -> None:
        # The manifest owns the origins: it is what the host's schema and
        # the vetted entry read. The mapping carries the factory's
        # origins unchanged, so its copy of each id and host is tied to
        # the manifest here, whole.
        declared = read_object(MANIFEST)["origins"]
        assert isinstance(declared, dict)
        hosts: dict[str, str] = {}
        for name, origin in declared.items():
            assert isinstance(origin, dict)
            url = origin.get("url")
            assert isinstance(url, str)
            hosts[str(name)] = url.removeprefix("https://")
        mapped = {str(o.get("id")): o.get("host") for o in mapping_origins()}
        self.assertEqual(len(mapped), len(mapping_origins()), "the mapping names an origin twice")
        self.assertEqual(mapped, hosts, "the mapping and the manifest name different origins or hosts")

    def test_no_route_carries_a_credential_to_an_origin_the_manifest_keeps_it_from(self) -> None:
        # The manifest's flag says whether an origin takes the credential
        # as its own; a route's credential word names the kind. A route
        # on an origin the manifest keeps the credential from names none,
        # except on its exact row: the gate of the host attaches the
        # factory's token to a first hop by the exact row it names it on
        # (the ruling of 2026-12-18 on tehas-app/tehas-factory#5515, the
        # design's DS5 G-BP3), so a route of the factory credential may
        # stand on a credential-free origin only where the reach holds
        # its row, whole, of that credential. No other kind reaches an
        # origin the manifest keeps the credential from.
        declared = read_object(MANIFEST)["origins"]
        assert isinstance(declared, dict)
        value: object = json.loads(ROUTES.read_text(encoding="utf-8"))
        assert isinstance(value, dict)
        routes = value.get("routes")
        assert isinstance(routes, list)
        for route in routes:
            assert isinstance(route, dict)
            origin = declared.get(str(route.get("origin")))
            self.assertIsInstance(origin, dict, f"{route.get('operation')}: an origin the manifest does not name")
            assert isinstance(origin, dict)
            if origin.get("credential") is False:
                credential = route.get("credential")
                if credential == "none":
                    continue
                self.assertEqual(
                    credential,
                    "factory",
                    f"{route.get('operation')}: {credential!r} on an origin the manifest keeps the credential from",
                )
                row = next(
                    (
                        r
                        for r in exact_rows()
                        if r.get("origin") == route.get("origin")
                        and r.get("method") == route.get("method")
                        and r.get("path") == route.get("path")
                    ),
                    None,
                )
                self.assertIsNotNone(
                    row,
                    f"{route.get('operation')}: a credential on an origin the manifest keeps it from, with no exact row",
                )
                assert isinstance(row, dict)
                self.assertEqual(
                    row.get("credential"),
                    "factory",
                    f"{route.get('operation')}: its exact row does not carry the factory credential",
                )

    def test_every_typed_value_names_a_closed_typed_word_and_never_a_host_composite(self) -> None:
        # Each typed value a route names, a variable's type and a query
        # key's type alike (the two the removed mapping check read), is
        # a word of the host's grammar (TYPED_WORD). The composites
        # `head` and `search` are the host's to build, never a route's
        # ask; a value may be named head, its type never.
        value: object = json.loads(ROUTES.read_text(encoding="utf-8"))
        assert isinstance(value, dict)
        routes = value.get("routes")
        assert isinstance(routes, list)
        typed: list[tuple[str, object]] = []
        for route in routes:
            assert isinstance(route, dict)
            operation = route.get("operation")
            variables = route.get("variables", [])
            assert isinstance(variables, list)
            for variable in variables:
                assert isinstance(variable, dict)
                typed.append((f"{operation}: the variable {variable.get('name')}", variable.get("ty")))
            keys = route.get("keys", [])
            assert isinstance(keys, list)
            for key in keys:
                self.assertIsInstance(key, list, f"{operation}: a key that is not a pair")
                assert isinstance(key, list)
                self.assertEqual(len(key), 2, f"{operation}: a key that is not a pair")
                typed.append((f"{operation}: the key {key[0]}", key[1]))
        self.assertTrue(any(" the variable " in where for where, _ in typed), "the mapping names no variable")
        self.assertTrue(any(" the key " in where for where, _ in typed), "the mapping names no query key")
        for where, ty in typed:
            self.assertNotIn(ty, HOST_COMPOSITES, f"{where}: {ty} is the host's to build")
            self.assertIsInstance(ty, str, f"{where}: no type")
            assert isinstance(ty, str)
            self.assertTrue(is_typed_word(ty), f"{where}: {ty!r} is no typed word of the mapping")

    def test_the_typed_word_grammar_takes_the_host_words_and_refuses_the_rest(self) -> None:
        # The host's grammar, word for word: the base words, text(N), a
        # list of one base word that may itself be null, and a trailing
        # ? on the whole. A host composite is no word of it in any
        # shape, and a malformed word is refused.
        for ty in (
            "number",
            "bigid",
            "sha",
            "ref",
            "tag",
            "label",
            "login",
            "datetime",
            "bool",
            "id",
            "cursor",
            "text(1)",
            "text(255)",
            "bool?",
            "text(255)?",
            "list(bigid)",
            "list(text(32))",
            "list(text(32))?",
            "list(label?)",
            "list(label?)?",
        ):
            self.assertTrue(is_typed_word(ty), f"{ty!r} is a word of the host's grammar")
        refused = [
            "list()",
            "list(list(label))",
            "list(label",
            "text(0)",
            "text(01)",
            "text()",
            "text(-1)",
            "bool??",
            "list(bool)??",
            "?",
            "",
            "Bool",
            " bool",
        ]
        for composite in sorted(HOST_COMPOSITES):
            refused += [
                composite,
                f"{composite}?",
                f"list({composite})",
                f"list({composite}?)",
                f"list({composite})?",
            ]
        for ty in refused:
            self.assertFalse(is_typed_word(ty), f"{ty!r} is no word of the host's grammar")

    def test_the_provenance_file_names_the_vendored_crates(self) -> None:
        # The vendored copies say, in data beside the crates and not in
        # prose, where each crate under crates/ was copied from and at
        # which exact revision. BUILD.md, The recipe, says so: the
        # revision is data, not prose, so BUILD.md names no commit hash
        # and names this file instead.
        self.assertTrue(PROVENANCE.is_file(), "crates/PROVENANCE: missing")
        fields: dict[str, str] = {}
        for line in PROVENANCE.read_text(encoding="utf-8").splitlines():
            if not line or line.startswith("#"):
                continue
            key, sep, value = line.partition(" = ")
            self.assertTrue(sep, f"{line!r}: not a key = value row")
            self.assertNotIn("=", value, f"{line!r}: the value holds a second =")
            self.assertNotIn(key, fields, f"{key}: named twice")
            fields[key] = value
        for crate in ("tehas-ports", "tehas-core"):
            source = fields.get(f"{crate}.source", "")
            self.assertTrue(source.startswith("tehas-factory "), f"{crate}: the source is not the factory")
            self.assertRegex(fields.get(f"{crate}.rev", ""), r"\A[0-9a-f]{40}\Z", f"{crate}: the rev is not 40 lower-case hex")


class Reach(unittest.TestCase):
    """The exact rows of the manifest's reach, held to the methods map
    of the mapping: the reads and writes each entry sends beside the
    roots the reach opens, and the rows that list its method, are one
    and the same set."""

    def test_each_entry_sends_the_rows_that_list_it(self) -> None:
        # The rows own the paths beside the roots; the methods map owns
        # what each method sends. tests/test_methods.py already holds
        # every rest route of the table to stand under a root or equal
        # one of these rows; what is unchecked until here is the pair
        # between them: an entry may send a route a row opens only
        # where that row lists its method, and every route it sends
        # that equals a row is listed there. The law walks the entries,
        # not the rows: a row may name a method the table does not name
        # yet (a read with no reader registered), and it is then no
        # entry's mismatch.
        routes = route_map()
        methods = read_object(ROUTES).get("methods")
        if not isinstance(methods, dict) or not all(isinstance(m, dict) for m in methods.values()):
            raise AssertionError("src/routes.json: methods is no map of objects")
        rows = exact_rows()

        def paths(row: dict[str, object]) -> tuple[str, str, str]:
            return (str(row.get("origin")), str(row.get("method")), str(row.get("path")))

        checked = 0
        for name, entry in methods.items():
            operations = entry.get("operations")
            if not isinstance(operations, list):
                raise AssertionError(f"{name}: no list of operations")
            sent: set[tuple[str, str, str]] = set()
            for operation in operations:
                route = routes.get(str(operation))
                self.assertIsNotNone(route, f"{name}: {operation} is no route of the table")
                assert route is not None
                if route.get("kind") == "graphql":
                    continue
                for row in rows:
                    if all(route.get(word) == row.get(word) for word in ("origin", "method", "path")):
                        sent.add(paths(row))
            listed: set[tuple[str, str, str]] = set()
            for row in rows:
                names = row.get("methods")
                if isinstance(names, list) and name in names:
                    listed.add(paths(row))
            checked += 1 if sent or listed else 0
            # A sink is sent as a rest read is: the stores a download goes on
            # to are rows of their own, and each is listed by its method.
            self.assertEqual(
                sorted(sent),
                sorted(listed),
                f"{name}: the routes it sends beside the roots and the rows that list it are not one set",
            )
        self.assertGreater(checked, 0, "no method entry meets a row of the reach")


ANSWER_SHAPES = ROOT / "tests" / "answer-shapes.json"


class AnswerShapes(unittest.TestCase):
    """The recorded answer shape of every row that answers: each take
    path of the row walks its shape to a value, each equal word holds
    there, and each word the row shows is a word the shape speaks. The
    shapes are the site's own answer words of these addresses, held
    here so a row that reaches for a word the site never answers, or
    walks a list that is no list of one, fails here first."""

    def test_every_answered_row_walks_its_recorded_shape(self) -> None:
        shapes = read_object(ANSWER_SHAPES)
        answered = 0
        for row in exact_rows():
            answer = row.get("answer")
            if not isinstance(answer, dict):
                continue
            answered += 1
            key = f"{row.get('method')} {row.get('path')}"
            self.assertIn(key, shapes, f"{key}: no recorded shape")
            shape: object = shapes[key]
            self.assertIsInstance(shape, dict, f"{key}: the recorded shape is no object")
            take = answer.get("take")
            if not isinstance(take, dict):
                raise AssertionError(f"{key}: an answer with nothing to take")
            for word, raw in take.items():
                if not isinstance(raw, list) or not raw:
                    raise AssertionError(f"{key}: {word} takes by no path of one to four")
                value = shape
                for depth, member in enumerate(raw):
                    if isinstance(member, int):
                        self.assertEqual(member, 0, f"{key}: {word} walks no single element")
                        self.assertGreater(
                            depth, 0, f"{key}: {word} walks a 0 that opens no member"
                        )
                        if not isinstance(value, list) or len(value) != 1:
                            raise AssertionError(f"{key}: {word} walks no list of one")
                        value = value[0]
                    elif isinstance(member, str):
                        if not isinstance(value, dict) or member not in value:
                            raise AssertionError(
                                f"{key}: {word} walks a word the shape does not answer: {member}"
                            )
                        value = value[member]
                    else:
                        raise AssertionError(f"{key}: {word} walks no member: {member}")
            equal = answer.get("equal")
            if isinstance(equal, dict):
                assert isinstance(shape, dict)
                for word, want in equal.items():
                    self.assertIn(word, shape, f"{key}: the shape answers no {word} to equal")
                    self.assertEqual(shape[word], want, f"{key}: the shape's {word} is no {want}")
            show = answer.get("show")
            if isinstance(show, list):
                assert isinstance(shape, dict)
                for word in show:
                    self.assertIn(word, shape, f"{key}: the shape speaks no shown word {word}")
        self.assertGreater(answered, 0, "no row of the reach answers")

    def test_only_the_rows_that_take_a_token_name_a_project(self) -> None:
        # The project a row names out of an answer is the project the
        # row's token stands for: a mint that names no project mints
        # for every project of the installation, and a row that walks
        # the one element of a list reads one project out of an answer
        # that named several. A row that takes no token therefore
        # names no project and walks no list of one.
        for row in exact_rows():
            answer = row.get("answer")
            if not isinstance(answer, dict):
                continue
            take = answer.get("take")
            if not isinstance(take, dict) or "token" in take:
                continue
            key = f"{row.get('method')} {row.get('path')}"
            for word in ("project", "project-id"):
                self.assertNotIn(word, take, f"{key}: a row that takes no token names no project")
            for word, raw in take.items():
                if isinstance(raw, list):
                    self.assertNotIn(0, raw, f"{key}: {word} walks a list of one that no token proves")


class Tree(unittest.TestCase):
    """dist/ is built, never tracked (plugin standard std4 section 3): the
    release workflow runs bin/build and ships the package, and the host
    never reads dist/ from the tree."""

    def test_dist_is_not_tracked(self) -> None:
        listed = subprocess.run(
            ["git", "-C", str(ROOT), "ls-files", "--", "dist"],
            capture_output=True,
            text=True,
            check=True,
        ).stdout
        self.assertEqual(listed, "", "the tree tracks files under dist/")

    def test_gitignore_names_dist(self) -> None:
        lines = (ROOT / ".gitignore").read_text(encoding="utf-8").splitlines()
        self.assertIn("/dist/", lines, ".gitignore does not name /dist/")

    def test_the_manifest_names_the_component_where_the_build_writes_it(self) -> None:
        self.assertEqual(adapter_section(read_object(MANIFEST)).get("component"), COMPONENT)
        build = (ROOT / "bin" / "build").read_text(encoding="utf-8")
        self.assertIn(COMPONENT, build, "bin/build does not write the component the manifest names")

    def test_the_component_compiles_the_tracked_mapping(self) -> None:
        # The component reads the mapping from src/, never from a built
        # dist/ that a fresh checkout does not have.
        for name in ("routes.rs", "adapter_export.rs"):
            source = (ROOT / "src" / name).read_text(encoding="utf-8")
            self.assertNotIn("dist/", source, f"src/{name} reads from dist/")
            self.assertIn('include_str!("routes.json")', source, f"src/{name} does not compile src/routes.json")


class Component(unittest.TestCase):
    """The crate that builds the component, and the page that says how."""

    def test_build_md_holds_no_hex_run(self) -> None:
        # Prose stays hash-free: the vendored revision is data in
        # crates/PROVENANCE (BUILD.md, The recipe), digests and revisions
        # live in the data files, and BUILD.md only names them.
        text = (ROOT / "BUILD.md").read_text(encoding="utf-8")
        hit = re.search(r"\b[0-9a-f]{7,40}\b", text)
        self.assertIsNone(hit, f"BUILD.md carries a hex run: {hit.group(0) if hit else ''}")

    def test_the_crate_has_no_native_feature(self) -> None:
        # The crate has one shape, the component: no feature names a
        # second one, and no line of src/ is compiled only under it. The
        # built-in adapter's effect paths went with that shape.
        manifest = tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf-8"))
        features = manifest.get("features", {})
        self.assertIsInstance(features, dict, "Cargo.toml: features is not a table")
        self.assertNotIn("native", features, "Cargo.toml names a native feature")
        hits = [
            str(path.relative_to(ROOT))
            for path in sorted((ROOT / "src").rglob("*.rs"))
            if 'feature = "native"' in path.read_text(encoding="utf-8")
        ]
        self.assertEqual(hits, [], "src/ compiles code under a native feature")

    def test_the_export_names_the_realms_in_the_manifest_order(self) -> None:
        # The realm words are the manifest's, in the manifest's order: the
        # host meets the supplier's realms by name, so the two lists are
        # one list written twice.
        wanted = {
            "code-host": "CodeHost",
            "issues": "Issues",
            "tickets": "Tickets",
        }
        source = (ROOT / "src" / "adapter_export.rs").read_text(encoding="utf-8")
        _, _, body = source.partition("fn realms()")
        self.assertTrue(body, "the export of the world names no realms")
        places = []
        for realm in REALMS:
            word = wanted[realm]
            self.assertIn(f"Realm::{word}", body, f"the export answers no {realm} realm")
            places.append(body.index(f"Realm::{word}"))
        self.assertEqual(places, sorted(places), "the export's realms depart from the manifest's order")


class KitRow(unittest.TestCase):
    """The kit row of the manifest and the kit at kit/, as the release
    carries them and as the factory's kit reader and image installer will
    hold them: the row names what the kit names, no name stands twice, the
    hashes answer the files, and the shim asks the tool where the
    installer places it (tehas-app/tehas-plugin-github#125)."""

    def kit_doc(self) -> dict[str, object]:
        return read_object(ROOT / "kit" / "kit.json")

    def kit_names(self) -> list[str]:
        doc = self.kit_doc()
        programs = doc.get("programs")
        tools = doc.get("tools")
        if not isinstance(programs, list) or not isinstance(tools, list):
            raise AssertionError("kit/kit.json: programs and tools are no lists")
        names: list[str] = []
        for row in [*programs, *tools]:
            if not isinstance(row, dict) or not isinstance(row.get("name"), str):
                raise AssertionError("kit/kit.json: a row names no word")
            names.append(row["name"])
        return names

    def test_the_row_names_the_kit_and_no_word_stands_twice(self) -> None:
        names = self.kit_names()
        self.assertEqual(names, ["gh", "gh-cli"], "the kit names its program gh and its tool gh-cli")
        self.assertEqual(len(set(names)), len(names), "one name stands twice")
        row = adapter_section(read_object(MANIFEST))
        self.assertEqual(row.get("kit_names"), names, "the row names another kit than the tree carries")

    def test_the_row_holds_the_hash_of_the_kit_file_itself(self) -> None:
        row = adapter_section(read_object(MANIFEST))
        raw = (ROOT / "kit" / "kit.json").read_bytes()
        self.assertEqual(
            row.get("kit_sha256"), hashlib.sha256(raw).hexdigest(), "the row's hash is not kit.json's bytes"
        )

    def test_every_program_hash_answers_its_file(self) -> None:
        doc = self.kit_doc()
        programs = doc.get("programs")
        assert isinstance(programs, list)
        for program in programs:
            assert isinstance(program, dict)
            name, digest, path = program.get("name"), program.get("sha256"), program.get("path")
            self.assertEqual(path, f"dist/kit/bin/{name}", "a program names no path of ours")
            data = (ROOT / "kit" / "bin" / str(name)).read_bytes()
            self.assertEqual(digest, hashlib.sha256(data).hexdigest(), f"the program {name}'s hash is not its bytes")

    def test_the_tool_takes_its_program_by_address_hash_and_member(self) -> None:
        doc = self.kit_doc()
        tools = doc.get("tools")
        assert isinstance(tools, list)
        self.assertEqual(len(tools), 1, "the kit brings one tool")
        tool = tools[0]
        assert isinstance(tool, dict)
        self.assertEqual(tool.get("name"), "gh-cli", "the tool is not named apart from the program")
        url, digest, member = tool.get("url"), tool.get("sha256"), tool.get("member")
        self.assertIsInstance(url, str)
        assert isinstance(url, str)
        self.assertTrue(url.startswith("https://"), "the tool answers to no https address")
        self.assertIsInstance(digest, str)
        self.assertRegex(str(digest), r"\A[0-9a-f]{64}\Z", "the tool's hash is no 64 hex digits")
        self.assertEqual(member, "gh_2.107.0_linux_amd64/bin/gh", "the tool takes another member")

    def test_the_shim_asks_the_tool_where_the_installer_places_it(self) -> None:
        shim = (ROOT / "kit" / "bin" / "gh").read_text(encoding="utf-8")
        self.assertIn(
            "${TEHAS_GH_BIN:-/opt/tehas/kit/gh-cli}",
            shim,
            "the shim asks the tool elsewhere than /opt/tehas/kit/gh-cli, where the installer places gh-cli",
        )


if __name__ == "__main__":
    unittest.main()
