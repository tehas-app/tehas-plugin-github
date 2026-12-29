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
the reach the plugin's manifest declares (`tehas-plugin.json`,
`adapter.reach`): the one rule of which paths the adapter may reach.
The manifest's reach is the rule itself, with the reach's own words; the
vendored ports hold it to their `Reach::check` laws in the component's
own tests (`src/routes.rs`), so this file reads the table against the
manifest and nothing else names a path.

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
from typing import Any

from jsonschema import Draft202012Validator

ROOT = Path(__file__).resolve().parent.parent
ROUTES = ROOT / "src" / "routes.json"
OPERATIONS = ROOT / "src" / "operations.json"
SCHEMA = ROOT / "tests" / "routes_schema" / "adapter-routes.schema.json"
# The host's file api/adapter-routes.schema.json whole, with no words
# of our own ahead of it, pinned by the digest of its bytes. To take a
# newer copy: copy the host's file again, move this pin, and name the
# issue that changed it (see tests/routes_schema/README.md).
SCHEMA_SHA256 = "10768bf3d58895c0ccaec2c94df7fa5352681228b31ffd96a4d2a72e0f59d07f"
MANIFEST = ROOT / "tehas-plugin.json"
# The persisted operations are the plugin's own corpus now, held to these
# bytes: the table adds no graphql route the documents do not answer, and
# every write goes over REST.
OPERATIONS_SHA256 = "6bb0a7e62d1c65be337deb3f3a529bba4af8fd7a68aba88ed7711557df8b48e9"

# The reads the plugin serves, each by the shim's entry name, with every
# route operation a call of it may send, in the order the table names
# them. The served reads of src/adapter_export.rs (SERVED_READS) are here
# by the entry their port method enters: a read the component answers on
# more than one document, by the filter asked, names each of them, and a
# read that asks a question beside its own names the question's route
# too (ENTRY_ROWS below says which rows each entry's code asks). The
# last five are the reads the table adds over REST.
# The expectations of each method, one hand-written file per method in
# tests/methods/<method>.json, kept apart from the specs src/registry/
# writes the table from, so these laws stay a second statement of it.
METHODS = ROOT / "tests" / "methods"


def _expectations() -> list[dict[str, Any]]:
    files = [json.loads(p.read_text(encoding="utf-8")) for p in sorted(METHODS.glob("*.json"))]
    for p, f in zip(sorted(METHODS.glob("*.json")), files):
        assert f["name"] == p.stem, f"{p}: names {f['name']!r}"
    return files


EXPECTED = _expectations()

READS: dict[str, tuple[str, ...]] = {f["name"]: tuple(f["reads"]) for f in EXPECTED if "reads" in f}

# The routes an entry's list holds beyond the rows its code asks: the
# store paths the site redirects to, which the host follows on the
# download hop and the component never asks of its own (tehas-
# app/tehas-factory#5526). The table names them to the host's gate; no
# served read stands behind them.
FOLLOWED: dict[str, tuple[str, ...]] = {
    f["name"]: tuple(f["followed"]) for f in EXPECTED if "followed" in f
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
    f["name"]: tuple(f["entry_rows"]) for f in EXPECTED if "entry_rows" in f
}

# The operations the rows of an entry ask, where they differ from the
# routes the entry sends: the standing entry's account row reads the
# shared account route the table keeps for the shared reads, while the
# entry sends its own account route of the call's id word (the ruling of
# 2026-12-19 on tehas-app/tehas-factory#5243). The equality law holds
# each row whole to its route, so the two routes answer no other entry.
ROW_READS: dict[str, tuple[str, ...]] = {
    f["name"]: tuple(f["row_reads"]) for f in EXPECTED if "row_reads" in f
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
    f["name"]: (
        f["writes"]["most_per_label"] * LABELS if "most_per_label" in f["writes"] else f["writes"]["most"],
        tuple(f["writes"]["operations"]),
    )
    for f in EXPECTED
    if "writes" in f
}

# The values the shim gives each write entry, by name: what the host
# fills a route's intent variable from (shim.rs, `Entry::of` of each
# write). A ticket names its `key`, and beside it its issue's number as
# `no` (`Entry::issue`, tehas-app/tehas-factory#4684); a blueprint and
# a change name theirs `no`, and a comment its id `id`. The shim gives
# `merge_as` one value more where the head is to be dropped, the branch's
# `ref`: its entry leaves it out, since no write here takes it until the
# delete is served (tehas-app/tehas-plugin-github#372).
SHIM_VALUES: dict[str, tuple[str, ...]] = {
    f["name"]: tuple(f["shim_values"]) for f in EXPECTED if "shim_values" in f
}

# The value of each write that names what it writes to, and its type:
# the write's intent. A write of no such value (a new item, a label of
# the repository) has an empty intent. A ticket's `key` is no target: it
# may be a key and not a number, and its issue's number comes beside it
# as `no`, the one word a route shared with blueprints and changes binds.
TARGETS: dict[str, tuple[str, str]] = {
    "no": ("no", "number"),
    "id": ("id", "bigid"),
    "ref": ("ref", "ref"),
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
# list without `id`, which the host refuses as a ty, beside the four
# words the credential rows spell (tehas-app/tehas-plugin-github#131),
# which the vendored ports hold: `word` for a word of the instance,
# and the edge's `code`, `link` and `client` shapes.
GATE_BASE = r"(?:number|bigid|sha|ref|tag|filename|label|login|datetime|bool|cursor|word|code|link|client|text\([1-9][0-9]*\))"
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


def reach() -> dict[str, object]:
    """The reach the manifest declares, as an object: the one rule of
    which paths the adapter may reach. Its roots open the instance's
    repository, its exact rows are the reads beside it, its `chosen`
    rows the writes whose item the component names. The vendored ports
    hold these very bytes to their `Reach::check` laws in the
    component's own tests (`src/routes.rs`), so the words read here are
    the ports' own and no second copy of the rule is spelled below."""
    value: object = json.loads(MANIFEST.read_text(encoding="utf-8"))
    if not isinstance(value, dict):
        raise AssertionError("tehas-plugin.json is not an object")
    adapter = value.get("adapter")
    if not isinstance(adapter, dict):
        raise AssertionError("tehas-plugin.json: no adapter object")
    r = adapter.get("reach")
    if not isinstance(r, dict):
        raise AssertionError("tehas-plugin.json: the adapter names no reach")
    return r


def reach_list(reach: dict[str, object], field: str) -> list[dict[str, object]]:
    """One list of the reach, each item an object; empty where absent."""
    items = reach.get(field, [])
    if not isinstance(items, list) or not all(isinstance(i, dict) for i in items):
        raise AssertionError(f"reach: {field} is no list of objects")
    return items


def under_root(path: str, root: dict[str, object]) -> bool:
    """Whether `path` sits under the root's template: the root's
    segments open it, each literal one equal, each variable segment a
    whole one the instance fills."""
    template = text(root.get("path")).split("/")
    given = path.split("/")
    if len(given) < len(template):
        return False
    for t, g in zip(template, given):
        if t.startswith("{") and t.endswith("}"):
            if not g:
                return False
        elif t != g:
            return False
    return True


def fits_exact_row(route: dict[str, object], rows: list[dict[str, object]]) -> dict[str, object] | None:
    """The exact row of the reach `route` equals, or None: origin,
    method, path and credential one and the same. The credential joins
    the three because the reach lets two rows of one place stand side
    by side under another credential (the ports' own law in
    `crates/tehas-ports/src/reach.rs`, tehas-app/tehas-plugin-github#296),
    and the host takes a row for the class of the call alone: a route
    equals the row of its place of its credential, and no other."""
    for x in rows:
        if (
            x.get("origin") == route.get("origin")
            and x.get("method") == route.get("method", "GET")
            and x.get("path") == route.get("path")
            and x.get("credential") == route.get("credential")
        ):
            return x
    return None


def credential_row(route: dict[str, object], rows: list[dict[str, object]]) -> dict[str, object] | None:
    """The exact row of the credential ports `route` equals, or None.
    The host sends those rows at the last trusted hop, fills their
    taken and holder words and holds their variables to the row: the
    reach keeps their laws (the vendored ports' `Reach::check`), and
    `tests/app_setup_laws.rs` pairs each route with its row, so this
    file's laws of the component's own routes do not reach them (the
    same exclusion the write law beside them already makes by
    `fits_exact_row`)."""
    row = fits_exact_row(route, rows)
    if row is None:
        return None
    methods = row.get("methods", [])
    # A standing row is of the same kind (tehas-app/tehas-factory#5243).
    if isinstance(methods, list) and methods and all(
        str(m).startswith("credentials.") or str(m) == "identity.standing" for m in methods
    ):
        return row
    return None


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
            self.assertEqual(
                m.get("operations"),
                list(operations) + list(FOLLOWED.get(name, ())),
                f"{name}: not the routes it sends, with the paths the host follows",
            )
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
            asked_by_rows = ROW_READS.get(entry, READS[entry])
            self.assertEqual(sorted(sent), sorted(asked_by_rows), f"{entry}: not the routes its rows ask")
            self.assertEqual(len(asked_by_rows), len(set(asked_by_rows)), f"{entry}: a route named twice")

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
        # A proposal writes its branch once: the creation of an absent
        # branch (`git.ref`) and the move of a standing one
        # (`git.ref.update`) are alternatives, exactly one of a call;
        # and the one blob (`git.blob`) rides only when the tree's one
        # body will not carry a file. The figure counts the writes of
        # one call, not every route the method names.
        alternatives = {"git.ref", "git.ref.update"}
        conditional = {"git.blob"}
        for name, (writes, operations) in WRITES.items():
            sent = [o for o in operations if o in writing]
            self.assertTrue(sent, f"{name}: a write method that sends no write")
            at_most = len([o for o in sent if o not in alternatives and o not in conditional])
            at_most += min(1, len([o for o in sent if o in alternatives]))
            at_most += len([o for o in sent if o in conditional])
            self.assertGreaterEqual(writes, at_most, f"{name}: fewer writes than its write routes")


class Intents(unittest.TestCase):
    """(b) A write route is named only by write methods, each with its
    intent, and a route variable bound to the intent carries the shim's
    value name."""

    def test_a_write_route_is_named_only_by_methods_of_writes_with_an_intent(self) -> None:
        t = table()
        methods = methods_of(t)
        rows = reach_list(reach(), "exact")
        for route in routes_of(t):
            if not write_route(route):
                continue
            if credential_row(route, rows) is not None:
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
        rows = reach_list(reach(), "exact")
        for route in routes_of(t):
            if not write_route(route):
                continue
            if credential_row(route, rows) is not None:
                continue
            op = text(route.get("operation"))
            naming = naming_of(methods, text(op))
            # A method's intent speaks of this route only where the
            # route names that word in its path: the proposal's `ref`
            # binds the move of the branch, not the change the same
            # call opens.
            names = path_names(route)
            targets = {
                tuple(intent_of(n).items())
                for n in naming
                if any(field in names for (field, _) in intent_of(n).items())
            }
            if not targets or targets == {()}:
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
        self.assertEqual(named, 19, "the shared issue writes are not named by their nineteen methods")


class NoMutation(unittest.TestCase):
    """(c) No route is a mutation, and every persisted operation stays a
    query."""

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


# The planned routes that stand under no root and have no row of the reach,
# each with its reason: behind a gateway they are refused.
NO_ROW: dict[str, str] = {}


class OnTheReach(unittest.TestCase):
    """(e) Every route fits inside the reach the manifest declares: a
    rest route stands under one root, naming the instance's repository,
    or equals one exact row beside it; a sink stands under a root or
    rides an origin the manifest keeps the credential from. The
    manifest is the rule and this file holds the table to it: no word
    of a path is spelled here, and the test and the manifest state one
    rule, not two."""

    def test_every_rest_route_stands_in_the_reach(self) -> None:
        r = reach()
        roots = reach_list(r, "roots")
        rows = reach_list(r, "exact")
        rests = [x for x in routes_of(table()) if x.get("kind") == "rest"]
        self.assertGreater(len(rests), 2)
        self.assertTrue(roots, "the reach opens no root")
        for route in rests:
            op = route.get("operation")
            path = text(route.get("path"))
            row = fits_exact_row(route, rows)
            if row is not None:
                self.assertEqual(
                    route.get("credential"),
                    row.get("credential"),
                    f"{op}: not its row's credential",
                )
                continue
            origin = route.get("origin")
            fit = [x for x in roots if x.get("origin") == origin and under_root(path, x)]
            self.assertTrue(fit, f"{op}: {path} stands under no root and names no exact row")
            root = fit[0]
            template = text(root.get("path")).split("/")
            given = path.split("/")
            barred_value = root.get("barred", [])
            assert isinstance(barred_value, list)
            barred = [str(w).lower() for w in barred_value if str(w)]
            first = template[1].lower()
            for i, part in enumerate(given):
                if i == 0:
                    continue  # the leading empty segment of the leading slash
                self.assertTrue(part, f"{op}: an empty segment")
                self.assertNotIn("%", part, f"{op}: a percent escape")
                if i >= len(template):
                    self.assertNotIn(part.lower(), barred, f"{op}: names another repository")
                    self.assertNotEqual(part.lower(), first, f"{op}: names another repository")
            for word in ("owner", "repo"):
                held = [v for v in variables_of(route) if v.get("name") == word]
                self.assertEqual(
                    held, [{"name": word, "ty": "text(100)", "source": "instance"}], f"{op}"
                )

    def test_every_sink_stands_in_the_reach(self) -> None:
        r = reach()
        roots = reach_list(r, "roots")
        rows = reach_list(r, "exact")
        origins = json.loads(MANIFEST.read_text(encoding="utf-8")).get("origins")
        self.assertIsInstance(origins, dict, "the manifest names no origins")
        assert isinstance(origins, dict)
        for route in routes_of(table()):
            if route.get("kind") != "sink":
                continue
            op = route.get("operation")
            path = text(route.get("path", ""))
            if fits_exact_row(route, rows) is None and not any(
                x.get("origin") == route.get("origin") and under_root(path, x) for x in roots
            ):
                origin = origins.get(text(route.get("origin")))
                self.assertIsInstance(origin, dict, f"{op}: an origin the manifest does not name")
                assert isinstance(origin, dict)
                self.assertIs(
                    origin.get("credential"),
                    False,
                    f"{op}: stands under no root, names no row and rides no credential-free origin",
                )

    def test_every_planned_route_has_its_row_in_the_reach(self) -> None:
        # A gateway lets through what the reach names and nothing else: an
        # origin that keeps the credential out opens no path by itself. So
        # each rest and sink route stands under a root, or a row equals it
        # whole, its variables and its query keys with it, and the rows of
        # its place name every method that plans it. What has no row yet
        # stands in NO_ROW with the reason, and leaves it with its row.
        r = reach()
        roots, rows = reach_list(r, "roots"), reach_list(r, "exact")
        methods = table().get("methods")
        assert isinstance(methods, dict)

        def words(of: object) -> dict[str, tuple[object, object]]:
            assert isinstance(of, dict)
            return {str(k): (v.get("ty"), v.get("source")) for k, v in of.items()}

        without: list[str] = []
        for route in routes_of(table()):
            op, path = text(route.get("operation")), text(route.get("path"))
            if route.get("kind") == "graphql" or any(
                x.get("origin") == route.get("origin") and under_root(path, x) for x in roots
            ):
                continue
            place = [x for x in rows if fits_exact_row(route, [x]) is not None]
            if not place:
                without.append(op)
                continue
            own = words({v.get("name"): v for v in variables_of(route)})
            self.assertIn(own, [words(x.get("vars")) for x in place], f"{op}: no row types its words as it does")
            keys = route.get("keys", [])
            assert isinstance(keys, list)
            for x in place:
                self.assertEqual(x.get("keys"), {k: ty for k, ty in keys}, f"{op}: other query keys than its row's")
            named: set[object] = set()
            for x in place:
                listed = x.get("methods")
                assert isinstance(listed, list)
                named.update(listed)
            planning = {m for m, entry in methods.items() if op in entry.get("operations", [])}
            self.assertLessEqual(planning, named, f"{op}: a method that plans it is on no row")
        self.assertEqual(without, sorted(NO_ROW), "the routes of no row are not the ones NO_ROW gives a reason for")

    def test_a_rest_read_holds_a_callers_word_never_a_write(self) -> None:
        # One word, one meaning: `instance` and `intent` the host fills,
        # `adapter` the component names and the host holds to its type,
        # and `argument` the port call in flight gives. The caller's own
        # word is a read's alone: the file read's path is the
        # component's word, the value it read first, held to its type
        # under the root (H14a). A write holds
        # none, and no locator's name is the caller's; a value the host
        # gives is never also demanded from a caller. src/routes.rs
        # refuses the whole mapping at load when this breaks; this pins
        # the committed bytes. The rows of the credential ports are the
        # exception the reach spells: the host fills every one of their
        # words, the taken ones — among them the sign-in's code and
        # callback and the setup code, taken at the entry's own pages
        # (tehas-app/tehas-plugin-github#254) — and the holder's client
        # pair, and holds every one to the row.
        rows = reach_list(reach(), "exact")
        for route in routes_of(table()):
            if route.get("kind") != "rest":
                continue
            if credential_row(route, rows) is not None:
                continue
            op = route.get("operation")
            writes = route.get("method") not in (None, "GET")
            for v in variables_of(route):
                source, name = v.get("source"), v.get("name")
                if source == "argument":
                    self.assertFalse(writes, f"{op}: {name} is demanded of a write's caller")
                    self.assertNotIn(
                        name,
                        ("owner", "name", "repo", "org", "user", "account", "login"),
                        f"{op}: {name} is a locator's name, no caller's word",
                    )
                if source == "instance":
                    self.assertIn(name, ("owner", "repo"), f"{op}: {name} names no instance word")
                if source == "intent":
                    self.assertTrue(writes, f"{op}: a read binds an intent")

    def test_a_write_under_a_root_binds_its_item_to_the_intent(self) -> None:
        # The item of a write under a root is what the call intends,
        # never a word the component picks, unless the reach's `chosen`
        # names the route: those the component reads first, a label by
        # its name and a wait taken off by its id. The one exception is
        # the carried figure of the carrier table's single path row,
        # tehas-app/tehas-plugin-github#208: the blocking figure of the
        # waiting list's remove, which the component reads first and
        # the fold in src/writes_rest.rs holds to that one reading, the
        # load in src/routes.rs admitting the source on that route and
        # variable alone. A route that is none of these is no table the
        # host loads.
        r = reach()
        roots = reach_list(r, "roots")
        rows = reach_list(r, "exact")
        chosen = {
            (text(c.get("method")), text(c.get("path"))) for c in reach_list(r, "chosen")
        }
        bound = 0
        for route in routes_of(table()):
            if route.get("kind") != "rest" or not write_route(route):
                continue
            if fits_exact_row(route, rows) is not None:
                continue
            op = text(route.get("operation"))
            path = text(route.get("path"))
            origin = route.get("origin")
            fit = [x for x in roots if x.get("origin") == origin and under_root(path, x)]
            self.assertTrue(fit, f"{op}: a write under no root")
            for v in variables_of(route):
                name = text(v.get("name"))
                if name in ("owner", "repo"):
                    continue
                bound += 1
                if (op, name, v.get("ty")) == ("issues.unwait", "issue_id", "number"):
                    self.assertEqual(
                        v.get("source"), "carried", f"{op}: {name} is not the carried figure"
                    )
                elif (text(route.get("method")), path) in chosen:
                    self.assertIn(
                        v.get("source"),
                        ("intent", "adapter"),
                        f"{op}: {name} is neither the intent's nor a chosen adapter word",
                    )
                else:
                    self.assertEqual(
                        v.get("source"), "intent", f"{op}: {name} names a word the component picks"
                    )
        self.assertGreater(bound, 0, "no write route names an item past its root")
        # The one exception, whole: a single carried figure, of the one
        # route and variable the carrier table names. A second figure
        # stands nowhere.
        carried = [
            (text(route.get("operation")), text(v.get("name")))
            for route in routes_of(table())
            for v in variables_of(route)
            if v.get("source") == "carried"
        ]
        self.assertEqual(
            carried,
            [("issues.unwait", "issue_id")],
            "a figure stands carried beside the table's one",
        )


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
        # The rows of the credential ports stand apart: their bodies
        # hold words the path never names, words the host fills from
        # the row and sends, and the equality of a route and its row
        # is held by `tests/app_setup_laws.rs`, not here.
        rows = reach_list(reach(), "exact")
        for route in routes_of(table()):
            if route.get("kind") != "rest":
                continue
            if credential_row(route, rows) is not None:
                continue
            op = route.get("operation")
            names = path_names(route)
            for v in variables_of(route):
                name, ty = text(v.get("name")), text(v.get("ty"))
                self.assertIn(name, names, f"{op}: {name} fills no path variable")
                self.assertFalse(ty.startswith("list("), f"{op}: {name} is a list the gate cannot fill")
                if v.get("source") == "adapter":
                    bare = ty.rstrip("?")
                    if (op, name) in (
                        ("contents.get", "path"),
                        ("git.ref.get", "ref"),
                        ("git.matching_refs", "ref"),
                        ("git.compare", "range"),
                    ):
                        # The whole-tail exceptions: these are the
                        # reads' tails: the file read's path, the
                        # branch the ref read takes (`heads/branch`),
                        # the ref whose standing the runs ask
                        # (`tags/name`, `heads/name`),
                        # and the compare's range (`base...head`),
                        # each a value the component read or composed
                        # first, the whole tail under the root held to
                        # its type (H14a, the comment at planned_of;
                        # tehas-app/tehas-plugin-github#304 for the
                        # two git tails).
                        self.assertEqual(
                            ty, "text(1024)", f"{op}: {name} is no longer the whole read path"
                        )
                    else:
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


# The history reads: each names the site's item types for what
# happened on a work item, by its `types` variable. The fourteen kinds
# and the site's word for each, in the table's order, as the registry
# writes them and the host's replay table carries them: the kinds are
# the caller's own kebab words and the words the site's upper form.
# The rows are closed.
HISTORY_READS = (
    "IssueEvents",
    "IssueEventsLast",
    "IssueFirstLastCounted",
    "IssueFirstWholeCounted",
    "OpenWorkEventsCounted",
    "OpenWorkEventsChangesCounted",
    "OpenWorkEventsChangesCountedMarked",
)
HISTORY_ROWS: list[dict[str, str]] = [
    {"kind": "marked", "word": "LABELED_EVENT"},
    {"kind": "unmarked", "word": "UNLABELED_EVENT"},
    {"kind": "assigned", "word": "ASSIGNED_EVENT"},
    {"kind": "unassigned", "word": "UNASSIGNED_EVENT"},
    {"kind": "targeted", "word": "MILESTONED_EVENT"},
    {"kind": "targeted", "word": "DEMILESTONED_EVENT"},
    {"kind": "retitled", "word": "RENAMED_TITLE_EVENT"},
    {"kind": "closed", "word": "CLOSED_EVENT"},
    {"kind": "reopened", "word": "REOPENED_EVENT"},
    {"kind": "kind", "word": "ISSUE_TYPE_ADDED_EVENT"},
    {"kind": "kind", "word": "ISSUE_TYPE_CHANGED_EVENT"},
    {"kind": "kind", "word": "ISSUE_TYPE_REMOVED_EVENT"},
    {"kind": "blocker-added", "word": "BLOCKED_BY_ADDED_EVENT"},
    {"kind": "blocker-removed", "word": "BLOCKED_BY_REMOVED_EVENT"},
]


class HistoryRows(unittest.TestCase):
    """(h) The history reads name the site's item types for what
    happened: each of them carries the fourteen kinds as rows of
    its `types` variable, the same rows in the same order, so the host
    turns the caller's words by them and a kind no row names leaves
    that route out of the call."""

    def test_each_history_read_carries_the_fourteen_rows(self) -> None:
        for route in routes_of(table()):
            op = text(route.get("operation"))
            if op not in HISTORY_READS:
                continue
            types = [v for v in variables_of(route) if v.get("name") == "types"]
            self.assertEqual(len(types), 1, f"{op}: not exactly one types variable")
            (types_variable,) = types
            self.assertEqual(types_variable.get("ty"), "list(text(32))", f"{op}: types is no list of words")
            self.assertEqual(types_variable.get("source"), "argument", f"{op}: types is no caller's word")
            self.assertEqual(types_variable.get("words"), HISTORY_ROWS, f"{op}: its types rows differ")
        held = {text(route.get("operation")) for route in routes_of(table()) if text(route.get("operation")) in HISTORY_READS}
        self.assertEqual(held, set(HISTORY_READS), "a history read is not in the table")

    def test_the_history_rows_are_the_closed_fourteen(self) -> None:
        # The rows the reads carry are closed: fourteen kinds, each
        # with its one word, the kinds the caller's kebab words and the
        # words the site's upper forms, and no kind or word repeats.
        self.assertEqual(len(HISTORY_ROWS), 14, "the history holds fourteen kinds")
        for row in HISTORY_ROWS:
            self.assertRegex(row["kind"], r"^[a-z][a-z-]*$", row["kind"])
            self.assertRegex(row["word"], r"^[A-Z][A-Z0-9_]*$", row["word"])
        self.assertEqual(len({row["word"] for row in HISTORY_ROWS}), 14, "a word stands twice")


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

    def test_the_copy_equals_the_pin(self) -> None:
        # A silent drift of the vendored bytes fails here: the sha256 of
        # the file's bytes read from disk is the pinned constant.
        self.assertEqual(hashlib.sha256(SCHEMA.read_bytes()).hexdigest(), SCHEMA_SHA256)

    def test_the_table_passes_the_hosts_schema(self) -> None:
        t = table()
        self.assertIn("methods", t, "the table names no methods")
        self.assertEqual(self.errors(t), [])

    def test_the_adapter_variables_of_the_table_are_exercised(self) -> None:
        # The committed table carries the reach's new words, so the
        # pass above holds them: a source of `adapter` is no dead word
        # of the copy, and the exact rows of the reach have their
        # variables here.
        adapters = [
            (text(route.get("operation")), text(variable.get("name")))
            for route in routes_of(table())
            for variable in variables_of(route)
            if variable.get("source") == "adapter"
        ]
        self.assertGreater(len(adapters), 0, "the table carries no adapter variable")

    def with_account_variable(self, variable: dict[str, object]) -> list[str]:
        """The schema's errors for the table with `variable` added to
        the account read by id, the exact row of the reach."""
        t = copy.deepcopy(table())
        for route in routes_of(t):
            if route.get("operation") == "AccountById":
                variables = route.get("variables")
                assert isinstance(variables, list)
                variables.append(variable)
        return self.errors(t)

    def test_the_schema_holds_the_new_variable_words(self) -> None:
        # `words` rows are objects: each names a kind the caller's rule
        # makes and the site's word it stands for, and the row is
        # closed: a row without its word is refused, a row carrying a
        # key the closed object does not name is refused, and the two
        # words keep their shapes: the kind the caller's kebab word,
        # the word the site's upper form. The exact rows of our shipped
        # table's history reads are the sample. The shapes are
        # enforced, not merely allowed.
        good: dict[str, object] = {
            "name": "types",
            "ty": "list(text(32))",
            "source": "argument",
            "words": copy.deepcopy(HISTORY_ROWS),
        }
        self.assertEqual(self.with_account_variable(good), [])
        broken: list[dict[str, object]] = [
            {**good, "words": [{"kind": "marked"}]},
            {**good, "words": [{"word": "LABELED_EVENT"}]},
            {**good, "words": [{"kind": "marked", "word": "LABELED_EVENT", "extra": 1}]},
            {**good, "words": [{"kind": "Marked", "word": "LABELED_EVENT"}]},
            {**good, "words": [{"kind": "marked-dup_", "word": "LABELED_EVENT"}]},
            {**good, "words": [{"kind": "marked", "word": "labeled_event"}]},
            {**good, "words": [{"kind": "marked", "word": "1EVENT"}]},
            {**good, "words": ["marked"]},
            {**good, "words": [["marked", ["LABELED_EVENT"]]]},
            {**good, "source": "host"},
            {**good, "holder": "taken"},
        ]
        for variable in broken:
            self.assertTrue(self.with_account_variable(variable), f"{variable} passes the schema")

    def test_the_schema_is_enforced_not_skipped(self) -> None:
        t = table()
        for broken in (
            {"Tickets.notes": {"credential": "factory", "writes": 0, "operations": ["tickets.notes"]}},
            {"tickets.notes": {"credential": "factory", "writes": 0, "operations": ["tickets.notes"], "intent": {}}},
            # A credential word no schema admits anywhere: the copy must
            # refuse it, so the pass above proves enforcement, not a
            # skipped schema.
            {"tickets.notes": {"credential": "guest", "writes": 0, "operations": ["tickets.notes"]}},
            {"tickets.notes": {"credential": "factory", "writes": 0, "operations": []}},
        ):
            b = copy.deepcopy(t)
            b["methods"] = broken
            self.assertTrue(self.errors(b), f"{broken} passes the schema")


if __name__ == "__main__":
    unittest.main()
