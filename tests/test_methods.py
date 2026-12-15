"""The route table's `methods` map, `src/routes.json`, held to the host's
rules for a table that names its port methods.

The host routes a port call only through the method the table names for
it (tehas-factory#4569): each method's credential, the most writes one
call of it may make, the route operations it may send, and for a write
its typed intent. A route variable whose source is `intent` is filled by
the host from the call's value of the same name, which the factory's
shim gives each write entry (`console/adapter-api/src/shim.rs`,
`Entry::of`); a call that gives no value of that name leaves the route
out, so its request is refused. The laws here read the committed table
against an explicit list of the methods this plugin serves, against the
host's own schema (a byte copy in `tests/routes_schema/`), and against
the gate's rules of the factory's host
(`console/adapter/src/host/table.rs`, `console/adapter-api/src/http/`).

Run from the repository root, with the pinned tools of
tests/requirements.txt installed:

    python3 -I -m unittest discover -s tests
"""

import copy
import hashlib
import json
import re
import unittest
from pathlib import Path

from jsonschema import Draft202012Validator

ROOT = Path(__file__).resolve().parent.parent
ROUTES = ROOT / "src" / "routes.json"
OPERATIONS = ROOT / "src" / "operations.json"
SCHEMA = ROOT / "tests" / "routes_schema" / "adapter-routes.schema.json"
# The factory's bytes of api/adapter-routes.schema.json, as
# tehas-factory#4432 left them.
SCHEMA_SHA256 = "45327d27133b45369cadd8591873260cfee6fb018dfd75b3322f3542762a9460"
# The persisted operations stay the factory's corpus, byte for byte: the
# table adds no graphql route, and every write goes over REST.
OPERATIONS_SHA256 = "a6ffbd46d5dc788d36729e5ffa9990bf0db418e373e3c77f5d76cfc30904a719"

# The reads the plugin serves, each by the shim's entry name, with every
# route operation a call of it may send, in the order the table names
# them. The served reads of src/adapter_export.rs (SERVED_READS) are here
# by the entry their port method enters: a read the component answers on
# more than one document, by the filter asked, names each of them, and a
# read that asks a question beside its own names the question's route
# too (ENTRY_ROWS below says which rows each entry's code asks). The
# last five are the reads the table adds over REST.
READS: dict[str, tuple[str, ...]] = {
    "tickets.notes": ("tickets.notes",),
    "code-host.releases": ("code_host.releases",),
    "identity.me": ("Viewer",),
    "code-host.branch": ("Branch",),
    "code-host.resolve_tag": ("OneTag",),
    "code-host.tags": ("Tags",),
    "code-host.branch_checks": ("BranchChecks",),
    "tickets.history": ("IssueEvents",),
    "tickets.blockers": ("IssueBlockers",),
    "tickets.parts": ("IssueParts",),
    "tickets.recent": ("SearchIssues",),
    "tickets.search": ("SearchIssues",),
    "tickets.closed_since": ("ClosedSince",),
    "tickets.kinds": ("IssueTypes",),
    "tickets.marks": ("LabelsWithIds",),
    "tickets.list": ("IssueList",),
    "tickets.count": ("SearchCount",),
    "tickets.several_with_closers": ("IssuesWithClosers",),
    "tickets.several": ("IssuesWithClosers",),
    "tickets.what_is": ("Items",),
    "tickets.what_are": ("Items",),
    "blueprints.search": ("SearchIssues",),
    "blueprints.body_edits": ("BodiesHistory",),
    "blueprints.body_edits_of": ("BodiesHistory",),
    "blueprints.body_edits_together": ("BodiesHistory",),
    "code-host.changed_files": ("BoardMoreFiles",),
    "board.open_work": ("OpenWork",),
    "board.as_blockers": ("ItemsWithState",),
    "board.open_changes": ("BoardPulls", "BoardPullsFiles"),
    "code-host.changes": (
        "PullsList",
        "PullsListViewer",
        "PullsByNumber",
        "PullsByNumberViewer",
        "PullsListBodies",
        "PullsListViewerBodies",
        "PullsByNumberBodies",
        "PullsByNumberViewerBodies",
    ),
    "code-host.activity": ("PullEvents",),
    "code-host.facts": ("repos.get",),
    "code-host.remote": ("repos.get",),
    "blueprints.blueprint": ("issues.get", "BodyEdit", "tickets.notes"),
    "tickets.ticket": ("issues.get", "IssueFirst", "repos.get"),
    "blueprints.comments": ("issues.get", "tickets.notes"),
    "blueprints.comments_by_id": ("comments.get",),
    "tickets.targets": ("tickets.targets",),
    "code-host.change": (
        "pulls.get",
        "tickets.notes",
        "pulls.reviews",
        "pulls.review_comments",
        "BoardMoreFiles",
        "ChangeEdits",
    ),
    "code-host.reviews": ("pulls.reviews",),
    "code-host.review_comments": ("pulls.review_comments",),
    "code-host.conversation": ("tickets.notes",),
    # The releases singles, the file and the tarball the sink answers,
    # and the board's work item, which is the ticket read under the
    # board's name: the issue, the question beside it, the body's edit
    # where the issue changed, and the repository once on a 404.
    "code-host.release": ("code_host.release",),
    "code-host.latest_release": ("code_host.latest_release", "repos.get"),
    "code-host.recent_releases": ("code_host.recent_releases",),
    "code-host.download": ("code_host.release", "code_host.release_file"),
    "code-host.archive": ("code_host.source_archive",),
    "board.work_item": ("issues.get", "IssueFirst", "BodyEdit", "repos.get"),
}

# The rows of SERVED_READS (src/adapter_export.rs), each `port.method`,
# that the code of each entry asks: the gate of the export lets a port
# ask only its own rows, each row one operation. Each served
# read is the export's method of the entry's name; the reads of one
# issue are `reads_rest::issue`'s (src/reads_issue.rs): `blueprint`
# reads the issue, its last body edit where it changed, and its notes;
# `comments` reads the issue and one page of its notes; `ticket` reads
# the issue, the question beside it, and the repository once on a 404
# (`visible_or`). The changes read asks the document of its filter
# (`changes`, the eight documents of the list, the viewer, the numbers
# and their Bodies twins), and the board's open changes ask the files'
# document where the files are asked.
ENTRY_ROWS: dict[str, tuple[str, ...]] = {
    "tickets.notes": ("tickets.notes",),
    "code-host.releases": ("code_host.releases",),
    "identity.me": ("identity.me",),
    "code-host.branch": ("code_host.branch",),
    "code-host.resolve_tag": ("code_host.resolve-tag",),
    "code-host.tags": ("code_host.tags",),
    "code-host.branch_checks": ("code_host.branch-checks",),
    "tickets.history": ("tickets.history",),
    "tickets.blockers": ("tickets.blockers",),
    "tickets.parts": ("tickets.parts",),
    "tickets.recent": ("tickets.recent",),
    "tickets.search": ("tickets.search",),
    "tickets.closed_since": ("tickets.closed-since",),
    "tickets.kinds": ("tickets.kinds",),
    "tickets.marks": ("tickets.marks",),
    "tickets.list": ("tickets.list",),
    "tickets.count": ("tickets.count",),
    "tickets.several_with_closers": ("tickets.several-with-closers",),
    "tickets.several": ("tickets.several",),
    "tickets.what_is": ("tickets.what-is",),
    "tickets.what_are": ("tickets.what-are",),
    "blueprints.search": ("blueprints.search",),
    "blueprints.body_edits": ("blueprints.body-edits",),
    "blueprints.body_edits_of": ("blueprints.body-edits-of",),
    "blueprints.body_edits_together": ("blueprints.body-edits-together",),
    "code-host.changed_files": ("code_host.changed-files",),
    "board.open_work": ("board.open-work",),
    "board.as_blockers": ("board.as-blockers",),
    "board.open_changes": ("board.open-changes", "board.open-changes-files"),
    "code-host.changes": (
        "code_host.changes",
        "code_host.changes-viewer",
        "code_host.changes-numbers",
        "code_host.changes-numbers-viewer",
        "code_host.changes-bodies",
        "code_host.changes-viewer-bodies",
        "code_host.changes-numbers-bodies",
        "code_host.changes-numbers-viewer-bodies",
    ),
    "code-host.activity": ("code_host.activity",),
    "code-host.facts": ("code_host.facts",),
    "code-host.remote": ("code_host.remote",),
    "blueprints.blueprint": ("blueprints.blueprint", "blueprints.blueprint-edit", "blueprints.blueprint-notes"),
    "tickets.ticket": ("tickets.ticket", "tickets.ticket-beside", "tickets.ticket-seen"),
    "blueprints.comments": ("blueprints.comments", "blueprints.blueprint-notes"),
    "blueprints.comments_by_id": ("blueprints.comments-by-id",),
    "tickets.targets": ("tickets.targets",),
    # The change read whole (`reads_rest::issue`'s `change`): the pull
    # request, its pages of conversation comments, files, reviews and
    # review comments, and the one question beside them, each on a row
    # of its own; the three list reads of the code host ask their one
    # page route alone.
    "code-host.change": (
        "code_host.change",
        "code_host.change-comments",
        "code_host.change-files",
        "code_host.change-reviews",
        "code_host.change-notes",
        "code_host.change-edits",
    ),
    "code-host.reviews": ("code_host.reviews",),
    "code-host.review_comments": ("code_host.review-comments",),
    "code-host.conversation": ("code_host.conversation",),
    "code-host.release": ("code_host.release",),
    "code-host.latest_release": ("code_host.latest-release", "code_host.latest-release-seen"),
    "code-host.recent_releases": ("code_host.recent-releases",),
    "code-host.download": ("code_host.download", "code_host.download-file"),
    "code-host.archive": ("code_host.archive",),
    "board.work_item": (
        "board.work-item",
        "board.work-item-beside",
        "board.work-item-edit",
        "board.work-item-seen",
    ),
}

EXPORT = ROOT / "src" / "adapter_export.rs"
SERVED_ROW = re.compile(
    r'ServedRead\s*\{\s*port:\s*"([^"]+)",\s*method:\s*"([^"]+)",\s*operation:\s*"([^"]+)",\s*\}'
)

# The labels of the factory's table (host/labels.tsv, nineteen rows),
# each made or put back at most by a create and the update that follows
# its 422.
LABELS = 19

# The writes the plugin serves, each by the shim's entry name: the most
# writes one call may make, a conditional one counted, and every route
# it may send, its reads before and after the write included. The reads
# are the in-tree adapter's: a label read before it is made or put back
# (console/github/src/vocabulary.rs, label_held), the issue read before
# a close, a note or an edit and to settle one (port/writes.rs,
# read_first), the comment read before its edit (port/blueprint_writes.rs,
# comment_before), the pull read before a change's mark or comment and to
# settle one (port/code_host_writes.rs, pull_before), the repository
# before a change is opened, which names the head's owner and the full
# name every pull request is held to (forge.rs:384-444, confirm_here),
# and the open pulls of a head before a change is
# opened and to settle one (port/code_host_writes/open.rs, pulls_of),
# and the issue's comments, which settle a note or a change comment that
# may have landed by one read at the place the read before counted. A
# mark on a ticket reads
# nothing first, as in-tree (port/writes.rs:11 and :122-126), and the
# issue settles it.
WRITES: dict[str, tuple[int, tuple[str, ...]]] = {
    "ticket-writes.mark": (1, ("issue_labels.add", "issues.get")),
    "ticket-writes.unmark": (1, ("issue_labels.remove", "issues.get")),
    "ticket-writes.ensure_mark": (2, ("labels.create", "labels.update")),
    "ticket-writes.prepare": (2 * LABELS, ("labels.get", "labels.create", "labels.update")),
    "ticket-writes.prepare_one": (2, ("labels.get", "labels.create", "labels.update")),
    "ticket-writes.close": (1, ("issues.get", "issues.update")),
    "ticket-writes.close_at": (1, ("issues.get", "issues.update")),
    "ticket-writes.note": (1, ("issues.get", "issues.comment", "tickets.notes")),
    "ticket-writes.edit": (1, ("issues.get", "issues.update")),
    "blueprint-writes.open": (1, ("issues.create",)),
    "blueprint-writes.edit": (1, ("issues.get", "issues.update")),
    "blueprint-writes.comment": (1, ("issues.get", "issues.comment")),
    "blueprint-writes.edit_comment": (1, ("comments.get", "comments.update")),
    "code-host-writes.open_change": (1, ("repos.get", "pulls.by_head", "pulls.create")),
    "code-host-writes.mark_change": (1, ("pulls.get", "issue_labels.add")),
    "code-host-writes.unmark_change": (1, ("pulls.get", "issue_labels.remove")),
    "code-host-writes.comment_change": (1, ("pulls.get", "issues.comment", "tickets.notes")),
}

# The values the shim gives each write entry, by name: what the host
# fills a route's intent variable from (shim.rs, `Entry::of` of each
# write). A ticket names its `key`, and beside it its issue's number as
# `no` (`Entry::issue`, tehas-app/tehas-factory#4684); a blueprint and
# a change name theirs `no`, and a comment its id `id`.
SHIM_VALUES: dict[str, tuple[str, ...]] = {
    "ticket-writes.mark": ("key", "no"),
    "ticket-writes.unmark": ("key", "no"),
    "ticket-writes.ensure_mark": (),
    "ticket-writes.prepare": (),
    "ticket-writes.prepare_one": (),
    "ticket-writes.close": ("key", "no"),
    "ticket-writes.close_at": ("key", "no"),
    "ticket-writes.note": ("key", "no", "body"),
    "ticket-writes.edit": ("key", "no", "title", "text"),
    "blueprint-writes.open": (),
    "blueprint-writes.edit": ("no", "title", "body"),
    "blueprint-writes.comment": ("no", "body"),
    "blueprint-writes.edit_comment": ("id", "body"),
    "code-host-writes.open_change": (),
    "code-host-writes.mark_change": ("no",),
    "code-host-writes.unmark_change": ("no",),
    "code-host-writes.comment_change": ("no", "body"),
}

# The value of each write that names what it writes to, and its type:
# the write's intent. A write of no such value (a new item, a label of
# the repository) has an empty intent. A ticket's `key` is no target: it
# may be a key and not a number, and its issue's number comes beside it
# as `no`, the one word a route shared with blueprints and changes binds.
TARGETS: dict[str, tuple[str, str]] = {
    "no": ("no", "number"),
    "id": ("id", "bigid"),
}

# The write routes the tickets share with the blueprints and the changes,
# each with its path as the frozen names give it (rc.6): each binds its
# issue as the shim's `no`, of the intent, so the host fills it from the
# call and refuses another (tehas-app/tehas-factory#4684).
ISSUE_WRITES: dict[str, str] = {
    "issues.update": "/repos/{owner}/{repo}/issues/{number}",
    "issues.comment": "/repos/{owner}/{repo}/issues/{number}/comments",
    "issue_labels.add": "/repos/{owner}/{repo}/issues/{number}/labels",
    "issue_labels.remove": "/repos/{owner}/{repo}/issues/{number}/labels/{name}",
}

# The words the gate has a type of (table.rs, `typed`): the contract's
# list without `id`, which the host refuses as a ty.
GATE_BASE = r"(?:number|bigid|sha|ref|tag|label|login|datetime|bool|text\([1-9][0-9]*\))"
GATE_WORD = re.compile(rf"(?:{GATE_BASE}|list\({GATE_BASE}\))\??")


def served() -> dict[str, tuple[int, tuple[str, ...]]]:
    """Every method the plugin serves: its writes and its operations."""
    every: dict[str, tuple[int, tuple[str, ...]]] = {m: (0, ops) for m, ops in READS.items()}
    every.update(WRITES)
    return every


def intent_of(method: str) -> dict[str, str]:
    """The intent `method` carries: its target value with its type. A
    read gives no value of a write, so it carries none."""
    return dict(TARGETS[v] for v in SHIM_VALUES.get(method, ()) if v in TARGETS)


def table() -> dict[str, object]:
    """The committed table, as an object."""
    value: object = json.loads(ROUTES.read_text(encoding="utf-8"))
    if not isinstance(value, dict):
        raise AssertionError("src/routes.json is not an object")
    return value


def routes_of(t: dict[str, object]) -> list[dict[str, object]]:
    """The routes of `t`, each an object."""
    routes = t.get("routes")
    if not isinstance(routes, list) or not all(isinstance(r, dict) for r in routes):
        raise AssertionError("src/routes.json: no list of route objects")
    return routes


def methods_of(t: dict[str, object]) -> dict[str, dict[str, object]]:
    """The methods map of `t`, each an object; empty where it has none."""
    methods = t.get("methods", {})
    if not isinstance(methods, dict) or not all(isinstance(m, dict) for m in methods.values()):
        raise AssertionError("src/routes.json: methods is no map of objects")
    return methods


def naming_of(methods: dict[str, dict[str, object]], operation: str) -> list[str]:
    """The methods of `methods` that name `operation` among their routes."""
    named = []
    for name, m in methods.items():
        operations = m.get("operations", [])
        if not isinstance(operations, list):
            raise AssertionError(f"{name}: no list of operations")
        if operation in operations:
            named.append(name)
    return named


def variables_of(route: dict[str, object]) -> list[dict[str, object]]:
    """The variables of `route`, each an object."""
    variables = route.get("variables", [])
    if not isinstance(variables, list) or not all(isinstance(v, dict) for v in variables):
        raise AssertionError(f"{route.get('operation')}: no list of variable objects")
    return variables


def text(value: object) -> str:
    """`value` as a string, or the test fails."""
    if not isinstance(value, str):
        raise AssertionError(f"{value!r} is not a string")
    return value


def path_names(route: dict[str, object]) -> list[str]:
    """The variable names of `route`'s path, in order."""
    path = text(route.get("path", ""))
    return [s[1:-1] for s in path.split("/") if s.startswith("{") and s.endswith("}")]


def write_route(route: dict[str, object]) -> bool:
    """Whether the host takes `route` as a write: a rest route of a
    method other than GET, or a graphql route of a mutation."""
    if route.get("kind") == "graphql":
        return route.get("type") == "mutation"
    return route.get("kind") == "rest" and route.get("method") != "GET"


def segments(path: str) -> list[str]:
    """`path` split on `/`, a trailing empty segment dropped but the root's."""
    s = path.split("/")
    if len(s) > 2 and s[-1] == "":
        s.pop()
    return s


def overlap(a: str, b: str) -> bool:
    """Whether templates `a` and `b` can name one path, as the gate's
    `rules::overlap` reads them: as many segments, and each pair the
    same in any case, or one a variable and the other not empty."""
    x, y = segments(a), segments(b)

    def var(s: str) -> bool:
        return s.startswith("{") and s.endswith("}")

    return len(x) == len(y) and all(
        (p.lower() == q.lower()) if not (var(p) or var(q)) else (p != "" and q != "")
        for p, q in zip(x, y)
    )


class Methods(unittest.TestCase):
    """(a) The methods map names each served method, with exactly the
    routes it can send, and nothing else."""

    def test_every_served_method_names_exactly_the_routes_it_can_send(self) -> None:
        methods = methods_of(table())
        for name, (writes, operations) in served().items():
            self.assertIn(name, methods, f"{name}: the table does not name it")
            m = methods[name]
            self.assertEqual(m.get("operations"), list(operations), f"{name}: not the routes it sends")
            self.assertEqual(m.get("writes"), writes, f"{name}: not the writes one call may make")

    def test_every_served_read_names_exactly_the_routes_its_rows_ask(self) -> None:
        source = EXPORT.read_text(encoding="utf-8")
        _, _, body = source.partition("const SERVED_READS")
        rows = {f"{p}.{m}": o for p, m, o in SERVED_ROW.findall(body.partition("];")[0])}
        self.assertGreater(len(rows), 40, "SERVED_READS reads as too few rows")
        asked = {row for named in ENTRY_ROWS.values() for row in named}
        self.assertEqual(sorted(set(rows) - asked), [], "a served read no entry asks")
        self.assertEqual(sorted(asked - set(rows)), [], "an entry asks a row SERVED_READS lacks")
        self.assertEqual(sorted(ENTRY_ROWS), sorted(READS), "an entry with no rows, or rows of no entry")
        for entry, named in ENTRY_ROWS.items():
            sent = {rows[r] for r in named}
            self.assertEqual(sorted(sent), sorted(READS[entry]), f"{entry}: not the routes its rows ask")
            self.assertEqual(len(READS[entry]), len(set(READS[entry])), f"{entry}: a route named twice")

    def test_the_table_names_no_method_outside_the_served_set(self) -> None:
        extra = sorted(set(methods_of(table())).difference(served()))
        self.assertEqual(extra, [], "the table names a method the plugin does not serve")

    def test_every_method_carries_the_factorys_credential(self) -> None:
        for name, m in methods_of(table()).items():
            self.assertEqual(m.get("credential"), "factory", f"{name}: not the factory's credential")

    def test_every_operation_a_method_names_is_a_route_of_the_table(self) -> None:
        t = table()
        names = {r.get("operation") for r in routes_of(t)}
        for name, m in methods_of(t).items():
            operations = m.get("operations")
            assert isinstance(operations, list)
            for o in operations:
                self.assertIn(o, names, f"{name}: {o} is no route of the table")

    def test_a_write_methods_writes_cover_its_write_routes(self) -> None:
        t = table()
        writing = {text(r.get("operation")) for r in routes_of(t) if write_route(r)}
        for name, (writes, operations) in WRITES.items():
            sent = [o for o in operations if o in writing]
            self.assertTrue(sent, f"{name}: a write method that sends no write")
            self.assertGreaterEqual(writes, len(sent), f"{name}: fewer writes than its write routes")


class Intents(unittest.TestCase):
    """(b) A write route is named only by write methods, each with its
    intent, and a route variable bound to the intent carries the shim's
    value name."""

    def test_a_write_route_is_named_only_by_methods_of_writes_with_an_intent(self) -> None:
        t = table()
        methods = methods_of(t)
        for route in routes_of(t):
            if not write_route(route):
                continue
            op = route.get("operation")
            naming = naming_of(methods, text(op))
            self.assertTrue(naming, f"{op}: a write no method names")
            for n in naming:
                m = methods[n]
                writes = m.get("writes")
                assert isinstance(writes, int)
                self.assertGreaterEqual(writes, 1, f"{op}: named by {n}, a method of no writes")
                self.assertIn("intent", m, f"{op}: named by {n}, a method of no intent")

    def test_every_write_method_carries_its_target_as_its_intent(self) -> None:
        methods = methods_of(table())
        for name in WRITES:
            self.assertEqual(methods[name].get("intent"), intent_of(name), f"{name}: not its intent")
        for name in READS:
            self.assertNotIn("intent", methods[name], f"{name}: a read with an intent")

    def test_an_intent_field_is_a_value_the_shim_gives(self) -> None:
        for name, m in methods_of(table()).items():
            intent = m.get("intent", {})
            assert isinstance(intent, dict)
            for field in intent:
                self.assertIn(field, SHIM_VALUES.get(name, ()), f"{name}: {field} is no value of its entry")

    def test_an_intent_variable_carries_the_shims_value_name(self) -> None:
        t = table()
        methods = methods_of(t)
        bound = 0
        for route in routes_of(t):
            op = route.get("operation")
            naming = naming_of(methods, text(op))
            for v in variables_of(route):
                if v.get("source") != "intent":
                    continue
                bound += 1
                self.assertTrue(naming, f"{op}: an intent variable no method fills")
                for n in naming:
                    intent = methods[n].get("intent", {})
                    assert isinstance(intent, dict)
                    self.assertEqual(
                        intent.get(text(v.get("name"))),
                        v.get("ty"),
                        f"{op}: {n} gives no {v.get('name')} of type {v.get('ty')}",
                    )
        self.assertGreater(bound, 0, "no route binds a variable to the intent")

    def test_a_write_route_whose_methods_share_one_target_binds_it(self) -> None:
        t = table()
        methods = methods_of(t)
        for route in routes_of(t):
            if not write_route(route):
                continue
            op = text(route.get("operation"))
            naming = naming_of(methods, text(op))
            targets = {tuple(intent_of(n).items()) for n in naming}
            if targets == {()}:
                continue
            self.assertEqual(len(targets), 1, f"{op}: two targets, so it is unbound")
            [(field, ty)] = list(targets)[0]
            want = {"name": field, "ty": ty, "source": "intent"}
            self.assertIn(want, variables_of(route), f"{op}: its target {field} is not bound")
            self.assertIn(field, path_names(route), f"{op}: its target {field} is no path variable")

    def test_each_shared_issue_write_binds_no_of_the_intent(self) -> None:
        t = table()
        by_name = {text(r.get("operation")): r for r in routes_of(t)}
        for op, frozen in ISSUE_WRITES.items():
            route = by_name[op]
            path = text(route.get("path"))
            # The same path the frozen name gives, its issue's place named
            # `no`: filled with the same number, the same bytes.
            self.assertEqual(path.replace("{no}", "{number}"), frozen, f"{op}: not its frozen path")
            self.assertIn("no", path_names(route), f"{op}: no `no` in its path")
            issue = [v for v in variables_of(route) if v.get("name") in ("no", "number")]
            self.assertEqual(issue, [{"name": "no", "ty": "number", "source": "intent"}], f"{op}: its issue")

    def test_every_method_naming_a_shared_issue_write_carries_no_in_its_intent(self) -> None:
        methods = methods_of(table())
        named = 0
        for op in ISSUE_WRITES:
            for n in naming_of(methods, op):
                named += 1
                intent = methods[n].get("intent")
                self.assertIsInstance(intent, dict, f"{op}: named by {n}, a method of no intent")
                assert isinstance(intent, dict)
                self.assertEqual(intent.get("no"), "number", f"{op}: {n} gives no `no` of type number")
                self.assertIn("no", SHIM_VALUES.get(n, ()), f"{op}: {n}'s entry gives no `no`")
        self.assertEqual(named, 11, "the shared issue writes are not named by their eleven methods")


class NoMutation(unittest.TestCase):
    """(c) No route is a mutation, and the persisted operations stay the
    factory's corpus."""

    def test_no_route_is_a_mutation(self) -> None:
        for route in routes_of(table()):
            self.assertNotEqual(route.get("type"), "mutation", f"{route.get('operation')}: a mutation")
            if route.get("kind") == "graphql":
                self.assertIn(route.get("pools"), (["calls"], ["search"]), f"{route.get('operation')}")

    def test_every_persisted_operation_is_a_query(self) -> None:
        value: object = json.loads(OPERATIONS.read_text(encoding="utf-8"))
        assert isinstance(value, dict)
        operations = value.get("operations")
        assert isinstance(operations, list)
        for o in operations:
            assert isinstance(o, dict)
            self.assertEqual(o.get("type"), "query", f"{o.get('name')}: not a query")

    def test_the_persisted_operations_are_the_corpus_unchanged(self) -> None:
        self.assertEqual(hashlib.sha256(OPERATIONS.read_bytes()).hexdigest(), OPERATIONS_SHA256)


class OnTheInstance(unittest.TestCase):
    """(e) Every rest route is under /repos/{owner}/{repo} of the
    instance, as the host's `under_repos` holds it."""

    def test_every_rest_route_is_under_the_instances_repository(self) -> None:
        rests = [r for r in routes_of(table()) if r.get("kind") == "rest"]
        self.assertGreater(len(rests), 2)
        for route in rests:
            op = route.get("operation")
            path = text(route.get("path"))
            parts = path.split("/")
            self.assertEqual(parts[:4], ["", "repos", "{owner}", "{repo}"], f"{op}: {path}")
            self.assertEqual(route.get("origin"), "api", f"{op}: off the api origin")
            for word in ("owner", "repo"):
                held = [v for v in variables_of(route) if v.get("name") == word]
                self.assertEqual(held, [{"name": word, "ty": "text(100)", "source": "instance"}], f"{op}")
            for part in parts[4:]:
                self.assertNotIn(part.lower(), ("repos", "networks"), f"{op}: names another repository")
                self.assertNotIn("%", part, f"{op}: a percent escape")
                self.assertTrue(part, f"{op}: an empty segment")


class GateWords(unittest.TestCase):
    """(f) The table's words are the gate's: a ty the gate has a type
    of (never `id`), a rest path variable of a segment's type, no list
    on a rest route, and no source of no variable."""

    def test_every_ty_is_a_word_the_gate_types(self) -> None:
        t = table()
        for route in routes_of(t):
            op = route.get("operation")
            for v in variables_of(route):
                ty = text(v.get("ty"))
                self.assertRegex(ty, GATE_WORD, f"{op}: {v.get('name')}")
            keys = route.get("keys", [])
            assert isinstance(keys, list)
            for k in keys:
                assert isinstance(k, list)
                self.assertRegex(text(k[1]), GATE_WORD, f"{op}: the key {k[0]}")
        for name, m in methods_of(t).items():
            intent = m.get("intent", {})
            assert isinstance(intent, dict)
            for field, ty in intent.items():
                self.assertRegex(text(ty), GATE_WORD, f"{name}: the intent's {field}")

    def test_the_word_id_is_refused(self) -> None:
        for word in ("id", "id?", "list(id)", "list(id)?"):
            self.assertIsNone(GATE_WORD.fullmatch(word), f"{word} has no type of the gate")
        for word in ("bigid", "number?", "text(295)", "list(text(32))?"):
            self.assertIsNotNone(GATE_WORD.fullmatch(word), word)

    def test_a_rest_routes_variables_fill_its_path_each_of_a_segments_type(self) -> None:
        for route in routes_of(table()):
            if route.get("kind") != "rest":
                continue
            op = route.get("operation")
            names = path_names(route)
            for v in variables_of(route):
                name, ty = text(v.get("name")), text(v.get("ty"))
                self.assertIn(name, names, f"{op}: {name} fills no path variable")
                self.assertFalse(ty.startswith("list("), f"{op}: {name} is a list the gate cannot fill")
                if v.get("source") == "argument":
                    bare = ty.rstrip("?")
                    self.assertFalse(
                        bare.startswith("text(") or bare in ("ref", "bool"),
                        f"{op}: {name} is not a segment's type",
                    )
            for name in names:
                self.assertTrue(any(v.get("name") == name for v in variables_of(route)), f"{op}: {name}")

    def test_no_method_sends_two_classes_on_one_path(self) -> None:
        t = table()
        by_name = {text(r.get("operation")): r for r in routes_of(t)}
        for name, m in methods_of(t).items():
            operations = m.get("operations")
            assert isinstance(operations, list)
            sent = [by_name[text(o)] for o in operations]
            for i, r in enumerate(sent):
                for p in sent[:i]:
                    if p.get("method") != r.get("method") or write_route(p) == write_route(r):
                        continue
                    self.assertFalse(
                        overlap(text(p.get("path")), text(r.get("path"))),
                        f"{name}: {p.get('operation')} and {r.get('operation')} name one path",
                    )


class HostSchema(unittest.TestCase):
    """(g) The table passes the host's own schema, and the schema is
    enforced, not skipped."""

    def schema(self) -> dict[str, object]:
        value: object = json.loads(SCHEMA.read_text(encoding="utf-8"))
        assert isinstance(value, dict)
        return value

    def errors(self, t: dict[str, object]) -> list[str]:
        validator = Draft202012Validator(self.schema())
        return [
            f"{'/'.join(str(p) for p in e.absolute_path) or '(root)'}: {e.message}"
            for e in validator.iter_errors(t)
        ]

    def test_the_schema_is_the_factorys_copy(self) -> None:
        self.assertEqual(hashlib.sha256(SCHEMA.read_bytes()).hexdigest(), SCHEMA_SHA256)

    def test_the_table_passes_the_hosts_schema(self) -> None:
        t = table()
        self.assertIn("methods", t, "the table names no methods")
        self.assertEqual(self.errors(t), [])

    def test_the_schema_is_enforced_not_skipped(self) -> None:
        t = table()
        for broken in (
            {"Tickets.notes": {"credential": "factory", "writes": 0, "operations": ["tickets.notes"]}},
            {"tickets.notes": {"credential": "factory", "writes": 0, "operations": ["tickets.notes"], "intent": {}}},
            {"tickets.notes": {"credential": "app", "writes": 0, "operations": ["tickets.notes"]}},
            {"tickets.notes": {"credential": "factory", "writes": 0, "operations": []}},
        ):
            b = copy.deepcopy(t)
            b["methods"] = broken
            self.assertTrue(self.errors(b), f"{broken} passes the schema")


if __name__ == "__main__":
    unittest.main()
