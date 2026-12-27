"""Every document an arm of a method can ask stands in the method's
list of operations, for every method of the route table.

The host's gate lets a call send only the operations its method's entry
of `src/routes.json` lists. A document that one arm asks and the list
does not hold is refused there, whatever the laws with a fake host say,
for a fake answers what it was told to. So this law does not drive the
arms: it reads them. From each method of the export's eight resources
(`impl wit_site::Guest... for ...`) it follows every call the source
names, through the modules of `src/`, and gathers every operation the
functions on the way name:

- a text that is a route's operation, in place or through a constant;
- a text that is the method word of a served read (`SERVED_READS`),
  which the gates turn into that row's operation. The row is the one of
  the port named at the ask itself, whichever port the method is of.

A port or a method word that cannot be read at the ask falls the law: it
is never passed over. So does a gate handed on by name, and a table of
the served rows named outside the functions that look a name up in it.

An operation is asked by its whole name (a law below holds the source to
it), so an arm that asks one more names one more, here, in some function
it can reach. The reading takes
every path for possible: it knows no values, so a function that asks one
of two documents by what it was told counts as asking both. Where that
is more than the method asks, `NOT_ASKED` says so and why, for that one
function alone: the same name in any other function falls the law. The
law holds the other way too: an operation the list holds and no arm
names falls it, so a reading that went blind falls as well.

Its limits: a name put together at run time is seen only where a piece
of it stands in a `format!` or a `concat!`, not where every piece is a
value or is pushed or joined to another; a method word held as a value
is taken for every word of that port the function and the ones it calls
name, so one more from elsewhere beside them is not seen; and a function
taken in under another name (`use ... as ...`), or called by a macro of
the source's own, is not followed.

Standard library only, like the architecture script. Run from the
repository root:

    python3 -I -m unittest discover -s tests
"""

from __future__ import annotations

import json
import re
import unittest
from dataclasses import dataclass, field
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SRC = ROOT / "src"

# The resources of the export, by the trait each implements, and the
# prefix of the resource's methods in the table.
RESOURCES = {
    "GuestIdentity": "identity",
    "GuestTickets": "tickets",
    "GuestCodeHost": "code-host",
    "GuestBlueprints": "blueprints",
    "GuestBoard": "board",
    "GuestRuns": "runs",
    "GuestTicketWrites": "ticket-writes",
    "GuestBlueprintWrites": "blueprint-writes",
    "GuestCodeHostWrites": "code-host-writes",
}

# The one method whose name in the source is not its entry's: `open` is
# the resource's own opening there.
RENAMED = {"blueprint-writes.open_blueprint": "blueprint-writes.open"}

# The modules that hold the mapping and the documents: they build a
# request for the name they are handed and send nothing (a law below
# holds them to it), and their tables name every route.
HOLDERS = ("routes.rs", "corpus.rs")

# The tables that say which rows stand or which bytes a write keeps. An
# asker looks a name up in them; none of them is asked.
TABLES = ("SERVED_READS", "NOTES_DOCUMENTS", "CHANGES_SERVED", "ADDED", "KEPT")

# The functions that look a name up in a table: the only ones that may
# name one, so that no name is taken out of a table and asked unseen.
LOOKUPS = {
    "SERVED_READS": {"adapter_export.rs:readable", "adapter_export.rs:serving", "adapter_export.rs:ask_told"},
    "NOTES_DOCUMENTS": {"adapter_export/board.rs:ask"},
    "CHANGES_SERVED": {"adapter_export/board.rs:ask"},
    "ADDED": {"adapter_export.rs:not_carried"},
    "KEPT": {"writes_rest.rs:same_item"},
}

# What an entry lists and no arm names: the store paths the host follows
# on its own (`followed` of tests/methods/), and the standing read's
# account route, which the host puts in the place of the shared one.
SWAPPED = {"identity.standing": {"identity.user_by_id": "identity.standing_account"}}

# (method, the function that names it, the operation): why the method
# never asks it there.
_ONE_ITEM = "the item is the method's own: a ticket settles on its issue, a change on its pull request"
_OWN_HALF = "the delta walks the one list of its own half"
NOT_ASKED: dict[tuple[str, str, str], str] = {
    **{
        ("blueprints.attachments", place, operation): "the depth is of no notes, so no page of them is asked"
        for place, operation in (
            ("reads_issue.rs:notes_page_once", "tickets.notes"),
            ("reads_issue.rs:ask_comment_edits", "IssueCommentEdits"),
            ("reads_issue.rs:ask_comment_edits", "IssueCommentEditsPage"),
        )
    },
    ("blueprints.delta", "adapter_export/tickets.rs:delta_words", "DeltaPullsOldest"): _OWN_HALF,
    ("blueprints.delta", "adapter_export/tickets.rs:delta_words", "DeltaPullsOldestPage"): _OWN_HALF,
    ("tickets.delta", "adapter_export/tickets.rs:delta_words", "DeltaPullsOldest"): _OWN_HALF,
    ("tickets.delta", "adapter_export/tickets.rs:delta_words", "DeltaPullsOldestPage"): _OWN_HALF,
    ("code-host.delta", "adapter_export/tickets.rs:delta_words", "DeltaIssuesCounted"): _OWN_HALF,
    ("code-host.delta", "adapter_export/tickets.rs:delta_words", "DeltaIssuesPageCounted"): _OWN_HALF,
    ("blueprints.delta", "reads_delta.rs:probe", "pulls.get"): _OWN_HALF,
    ("code-host.delta", "reads_delta.rs:probe", "issues.get"): _OWN_HALF,
    **{
        (f"ticket-writes.{name}", "writes_marks.rs:settle_mark", "pulls.get"): _ONE_ITEM
        for name in ("apply", "mark", "unmark")
    },
    **{
        (f"code-host-writes.{name}", "writes_marks.rs:settle_mark", "issues.get"): _ONE_ITEM
        for name in ("mark_change", "unmark_change")
    },
    (
        "board.open_work",
        "ticket_closers.rs:ticket_closers",
        "TicketClosers",
    ): "the queue is asked for open changes alone, and the list of them settles each ticket",
    **{
        (
            f"tickets.{name}",
            "ticket_closers.rs:change_alone",
            "PullByNumber",
        ): "the merged changes of a ticket are read from its own pages, none by its number"
        for name in ("closed_since", "several_with_closers")
    },
    (
        "ticket-writes.ensure_mark",
        "writes_marks.rs:settle_label",
        "labels.get",
    ): "the mark is made with no settling read",
    **{
        (
            "tickets.find_marked",
            "reads_identity.rs:standing_once",
            operation,
        ): "the reader of the permission has a value of the name `standing`, and calls no function of it"
        for operation in ("identity.standing_permission", "identity.user_by_id")
    },
}

TOKEN = re.compile(
    r"//[^\n]*|/\*.*?\*/"
    r'|b?r(?P<hashes>\#*)".*?"(?P=hashes)'
    r'|b?"(?:[^"\\]|\\.)*"'
    r"|b?'(?:[^'\\]|\\.[^']*)'"
    r"|'[A-Za-z_]\w*|[A-Za-z_]\w*|\d\w*|::|->|=>|\s+|.",
    re.S,
)
NAME = re.compile(r"[A-Za-z_]\w*\Z")
SERVED_ROW = re.compile(r'port:\s*"([^"]+)",\s*method:\s*"([^"]+)",\s*operation:\s*"([^"]+)"')


def tokens(text: str) -> list[str]:
    """The tokens of Rust source, its comments and spaces left out."""
    found = (m.group() for m in TOKEN.finditer(text))
    return [t for t in found if not t.isspace() and not t.startswith(("//", "/*"))]


def closing(t: list[str], i: int) -> int:
    """The place of the bracket that closes the one at `i`."""
    depth = 0
    for j in range(i, len(t)):
        if t[j] in ("(", "[", "{"):
            depth += 1
        elif t[j] in (")", "]", "}"):
            depth -= 1
            if depth == 0:
                return j
    raise AssertionError("a bracket that nothing closes")


def arguments(t: tuple[str, ...], i: int) -> list[tuple[int, int]]:
    """Where each argument of the bracket at `i` begins and ends."""
    end, found, j = closing(list(t), i), [], i + 1
    start = j
    while j < end:
        if t[j] == ",":
            found.append((start, j))
            start = j + 1
        j = closing(list(t), j) + 1 if t[j] in ("(", "[", "{") else j + 1
    return [*found, (start, end)] if start < end else found


@dataclass(frozen=True)
class Function:
    """One function of the source: its file, the `impl` or `trait` it
    stands in (empty for a free one), its name and its tokens."""

    file: str
    owner: str
    name: str
    head: tuple[str, ...] = field(compare=False)
    body: tuple[str, ...] = field(compare=False)

    @property
    def place(self) -> str:
        return f"{self.file}:{self.name}"

    @property
    def type(self) -> str:
        """The type the owner is of: the name behind `for`, its
        parameters left out."""
        named = self.owner.split(" for ")[-1].split(" where ")[0]
        bare = re.sub(r"^< .*? > ", "", named).split(" <")[0].split()
        return bare[-1] if bare else ""

    @property
    def takes(self) -> int:
        """How many arguments the function takes beside `self`."""
        start = self.head.index("(")
        # A type parameter's own bracket stands before the list.
        depth = 0
        for start, t in enumerate(self.head):
            depth += (t == "<") - (t == ">")
            if t == "(" and depth == 0:
                break
        end = closing(list(self.head), start)
        count, depth, i = int(end > start + 1), 0, start + 1
        while i < end:
            if self.head[i] in ("(", "[", "{"):
                i = closing(list(self.head), i)
            depth += (self.head[i] == "<") - (self.head[i] == ">")
            if self.head[i] == "," and depth == 0 and i + 1 < end:
                count += 1
            i += 1
        return count - ("self" in self.head[start + 1 : start + 5])

    def bound(self) -> set[str]:
        """The names the function binds for itself: such a name standing
        alone is a value, never the function of the same name."""
        return set(self.head) | self.rebound()

    def rebound(self) -> set[str]:
        """The names the function's body binds."""
        names: set[str] = set()
        t, start = self.body, -1
        for i, x in enumerate(t):
            if x in ("let", "for"):
                start = i
            elif x in ("=", "in") and start >= 0:
                names.update(t[start:i])
                start = -1
            elif x == "=>":
                # The pattern of an arm, back to what stands before it.
                depth, j = 0, i - 1
                while j > 0 and (depth or t[j] not in (";", ",", "=>", "{", "(", "[")):
                    depth += (t[j] in (")", "]", "}")) - (t[j] in ("(", "[", "{"))
                    j -= 1
                names.update(t[j:i])
            elif x == "|":
                end = next((j for j in range(i + 1, min(i + 40, len(t))) if t[j] == "|"), i)
                names.update(t[i:end])
        return names


class Source:
    """The functions and constants of `src/`, its tests and proofs left
    out, and what each function names and calls."""

    def __init__(self, files: dict[str, str], table: dict[str, object]) -> None:
        routes = table["routes"]
        assert isinstance(routes, list)
        self.operations = {str(r["operation"]) for r in routes}
        self.rows = {(p, m): o for p, m, o in SERVED_ROW.findall(files["adapter_export.rs"])}
        self.functions: dict[str, list[Function]] = {}
        self.constants: dict[str, list[tuple[str, tuple[str, ...]]]] = {}
        self.used: dict[str, set[str]] = {}
        for file, text in sorted(files.items()):
            t = tokens(text)
            self.used[file] = set()
            if file not in HOLDERS:
                self._scan(file, t, "", 0, len(t))
        port_and_method = ("port", ":", "&", "str", ",", "method", ":", "&", "str")
        # The gates: every function that takes a served read by its port
        # and its method word.
        self.gates = {
            g.name
            for pool in self.functions.values()
            for g in pool
            if any(g.head[i : i + 9] == port_and_method for i in range(len(g.head)))
        }
        self.ports = {p for p, _ in self.rows}
        every = {f for pool in self.functions.values() for f in pool}
        # The askers: the types that ask a gate by a port of their own.
        self.askers = {
            f.type
            for f in every
            for i, x in enumerate(f.body)
            if x in self.gates and f.body[i + 1 : i + 6] == ("(", "self", ".", "port", ",")
        }
        # What each function asks of the gates, and what of it cannot be
        # read.
        self.served: dict[Function, tuple[set[str], set[int]]] = {}
        self.unread: list[str] = []
        for f in sorted(every, key=lambda f: (f.place, f.owner)):
            self.served[f] = self._served(f)
            for x, places in LOOKUPS.items():
                if x in f.body and f.place not in places:
                    self.unread.append(f"{f.place}: names the table {x}")
        for name, constants in sorted(self.constants.items()):
            for file, body in constants:
                for x in sorted(set(body[2:]) & set(TABLES)):
                    self.unread.append(f"{file}:{name}: names the table {x}")

    def _scan(self, file: str, t: list[str], owner: str, i: int, end: int) -> None:
        """The items of `t` from `i` to `end`."""
        skip = False
        while i < end:
            x = t[i]
            if x == "#" and t[i + 1] in ("[", "!"):
                last = closing(t, i + 1 + (t[i + 1] == "!"))
                said = t[i:last]
                skip = skip or ("cfg" in said and "not" not in said and bool({"test", "kani"} & set(said)))
                i = last + 1
                continue
            if x in ("const", "static") and t[i + 1] != "fn":
                last = i
                while t[last] != ";":
                    last = closing(t, last) + 1 if t[last] in ("(", "[", "{") else last + 1
                if not skip:
                    self.constants.setdefault(t[i + 1], []).append((file, tuple(t[i:last])))
                skip, i = False, last + 1
                continue
            if x in ("fn", "impl", "trait", "mod", "struct", "enum", "use", "type", "macro_rules"):
                start = i
                while t[start] not in ("{", ";"):
                    start = closing(t, start) + 1 if t[start] in ("(", "[") else start + 1
                last = closing(t, start) if t[start] == "{" else start
                if x == "use":
                    while t[last] != ";":
                        last += 1
                    self.used[file].update(t[i:last])
                elif x == "fn" and t[start] == "{" and not skip:
                    f = Function(file, owner, t[i + 1], tuple(t[i + 2 : start]), tuple(t[start : last + 1]))
                    self.functions.setdefault(f.name, []).append(f)
                elif x in ("impl", "trait") and not skip:
                    self._scan(file, t, " ".join(t[i + 1 : start]), start + 1, last)
                elif x == "mod" and t[start] == "{" and not skip:
                    self._scan(file, t, owner, start + 1, last)
                skip, i = False, last + 1
                continue
            i = closing(t, i) + 1 if t[i] in ("(", "[", "{") else i + 1

    def _near(self, file: str, at: str, pool: list[str]) -> set[str]:
        """The files of `pool` that a name written in `file` under the
        module `at` (empty for none) can stand in: the module named, the
        file itself, a module it takes names from, or, where none of
        them holds it, every one."""
        stems = {f: re.sub(r"^reads_", "", Path(f).stem) for f in pool}
        if at and at not in ("crate", "super", "self", "Self"):
            named = {f for f in pool if at in (stems[f], Path(f).stem)}
            if named:
                return named
        if file in pool and at != "super":
            return {file}
        taken = {f for f in pool if stems[f] in self.used[file] or Path(f).stem in self.used[file]}
        return taken or {f for f in pool if f == "adapter_export.rs"} or set(pool)

    def _word(self, f: Function, said: tuple[str, ...]) -> str | None:
        """The text an argument of `f` is, in place or by a constant, or
        none where it is anything else."""
        if len(said) == 1 and said[0].startswith('"'):
            return said[0][1:-1]
        if not said or said[-1] not in self.constants or set(said[1::2]) - {"::"}:
            return None
        pool = self.constants[said[-1]]
        near = self._near(f.file, said[-3] if len(said) > 2 else "", [p for p, _ in pool])
        texts = [[x for x in body if x.startswith('"')] for p, body in pool if p in near]
        return texts[0][0][1:-1] if len(texts) == 1 and len(texts[0]) == 1 else None

    def _served(self, f: Function) -> tuple[set[str], set[int]]:
        """The operations `f` asks by a port and a method word, each the
        row of the port named at that ask, and the places of the method
        words read so. What cannot be read there goes to `unread`."""
        found: set[str] = set()
        spent: set[int] = set()
        t = f.body
        handed = f.rebound() if f.name in self.gates else {"port", "method"}
        for i, x in enumerate(t[:-1]):
            if x in self.askers and t[i + 1] == "{" and t[i - 1] not in ("impl", "for", "->"):
                fields = [t[a:b] for a, b in arguments(t, i + 1)]
                said = next((a[2:] for a in fields if a[:2] == ("port", ":")), ())
                if self._word(f, said) not in self.ports:
                    self.unread.append(f"{f.place}: the port of {x} cannot be read")
            if x not in self.gates or t[i - 1] == "fn":
                continue
            at = i + 1
            if t[at : at + 2] == ("::", "<"):
                depth = 0
                for at in range(i + 2, len(t)):
                    depth += (t[at] == "<") - (t[at] == ">")
                    if depth == 0:
                        break
                at += 1
            if t[at] != "(":
                if t[i - 1] == "::" or (t[i - 1] != "." and x not in f.bound()):
                    self.unread.append(f"{f.place}: hands on {x} by name")
                continue
            places = arguments(t, at)
            # A method called by its path takes its handle first.
            if t[i - 1] != "." and any("self" in g.head for g in self.functions[x]):
                places = places[1:]
            if len(places) < 2:
                self.unread.append(f"{f.place}: the port of {x} cannot be read")
                continue
            (a, b), (c, d) = places[:2]
            passed = t[a:b] == ("port",) and "port" not in handed
            if passed and t[c:d] == ("method",) and "method" not in handed:
                continue
            looks = any(y in LOOKUPS and f.place in LOOKUPS[y] for y in t)
            word = self._word(f, t[c:d])
            if t[a:b] == ("self", ".", "port") and looks and word is None:
                continue
            port = self._word(f, t[a:b])
            if port is None or port not in self.ports:
                self.unread.append(f"{f.place}: the port of {x} cannot be read")
            elif word is not None:
                spent.update(range(c, d))
                found.update(o for row, o in self.rows.items() if row == (port, word))
            elif not looks:
                # The word is a value: it is one of those the function
                # names, or one it calls for it.
                near = {w[1:-1] for w in t if w.startswith('"')}
                near |= {w[1:-1] for g in self.calls(f) for w in g.body if w.startswith('"') and "-" in w}
                rows = {o for (p, m), o in self.rows.items() if p == port and m in near}
                found |= rows
                if not rows:
                    self.unread.append(f"{f.place}: the method word of {x} cannot be read")
        return found, spent

    def names(self, f: Function, port: str) -> set[str]:
        """The operations `f` names, in place or through a constant, for
        a method of `port`: a method word that stands at no ask counts
        as a word of that port."""
        served, spent = self.served[f]
        found = set(served)
        seen: set[str] = set()
        # A method word of one plain word ("search") is a word of many
        # things: it is the gates' where the function goes through them.
        gated = not self.gates.isdisjoint(f.body)
        left = [(f.file, f.body)]
        while left:
            file, body = left.pop()
            for i, x in enumerate(body):
                if body is f.body and i in spent:
                    continue
                if x.startswith('"'):
                    word = x[1:-1]
                    if word in self.operations:
                        found.add(word)
                    if (port, word) in self.rows and ("-" in word or gated):
                        found.add(self.rows[(port, word)])
                elif x in self.constants and x not in TABLES and x not in seen:
                    seen.add(x)
                    pool = self.constants[x]
                    at = body[i - 2] if i > 1 and body[i - 1] == "::" else ""
                    near = self._near(file, at, [p for p, _ in pool])
                    left.extend((p, b) for p, b in pool if p in near)
        return found

    def calls(self, f: Function) -> set[Function]:
        """The functions `f` may call: each one it calls or hands on by
        name. A call on a value whose type the reading does not know is a
        call of every method of the name that takes as much."""
        found: set[Function] = set()
        bound = f.bound()
        t = f.body
        for i, x in enumerate(t[:-1]):
            if x not in self.functions or t[i - 1] == "fn":
                continue
            pool = self.functions[x]
            called = t[i + 1] == "(" or (t[i + 1] == "::" and t[i + 2] == "<")
            if t[i - 1] == ".":
                if not called:
                    continue
                if t[i - 2] == "self" and t[i - 3] != ".":
                    own = [g for g in pool if g.owner and g.type == f.type]
                    found.update(own or [g for g in pool if g.owner])
                else:
                    bare = t[i + 1 : i + 3] == ("(", ")")
                    found.update(g for g in pool if g.owner and (g.takes == 0) == bare)
                continue
            at = t[i - 2] if t[i - 1] == "::" else ""
            if not at and not called and (x in bound or t[i + 1] == ":"):
                continue
            if at[:1].isupper():
                owner = f.type if at == "Self" else at
                found.update(g for g in pool if owner in g.owner.split())
                continue
            free = [g for g in pool if not g.owner]
            near = self._near(f.file, at, [g.file for g in free])
            found.update(g for g in free if g.file in near)
        return found

    def methods(self) -> dict[str, Function]:
        """The export's methods, each by its entry's name."""
        arms: dict[str, Function] = {}
        for pool in self.functions.values():
            for f in pool:
                for guest, prefix in RESOURCES.items():
                    if f.owner.startswith(f"wit_site :: {guest} for "):
                        name = f"{prefix}.{f.name}"
                        arms[RENAMED.get(name, name)] = f
        return arms

    def asked(self, method: str, arm: Function) -> dict[str, set[str]]:
        """The operations `method` can ask, each with the functions that
        name it."""
        port = method.split(".")[0].replace("-", "_")
        found: dict[str, set[str]] = {}
        seen, left = {arm}, [arm]
        while left:
            f = left.pop()
            for operation in self.names(f, port):
                found.setdefault(operation, set()).add(f.place)
            fresh = self.calls(f) - seen
            seen |= fresh
            left.extend(fresh)
        return found


def files() -> dict[str, str]:
    """The component's own source, its unit laws left out."""
    every = {p.relative_to(SRC).as_posix(): p for p in SRC.rglob("*.rs")}
    return {
        name: p.read_text(encoding="utf-8")
        for name, p in every.items()
        if not re.search(r"(^|/)tests(/|\.rs$)|_tests\.rs$", name)
    }


def table() -> dict[str, object]:
    value: object = json.loads((SRC / "routes.json").read_text(encoding="utf-8"))
    assert isinstance(value, dict)
    return value


def listed(t: dict[str, object]) -> dict[str, set[str]]:
    """Each method's operations, as the table lists them."""
    methods = t["methods"]
    assert isinstance(methods, dict)
    return {str(name): {str(o) for o in m["operations"]} for name, m in methods.items()}


def followed(method: str) -> set[str]:
    value = json.loads((ROOT / "tests" / "methods" / f"{method}.json").read_text(encoding="utf-8"))
    return set(value.get("followed", []))


def gaps(source: Source, lists: dict[str, set[str]]) -> list[str]:
    """Each operation a method can ask and its list does not hold, with
    the functions that name it; a method of the export that asks and has
    no entry is one gap for each it asks. What the source asks and the
    reading cannot tell is a gap too."""
    found = list(source.unread)
    for method, arm in sorted(source.methods().items()):
        swapped = SWAPPED.get(method, {})
        for operation, places in sorted(source.asked(method, arm).items()):
            if swapped.get(operation, operation) in lists.get(method, set()):
                continue
            left = sorted(p for p in places if (method, p, operation) not in NOT_ASKED)
            found.extend(f"{method}: {operation}, named in {p}" for p in left)
    return found


def put_together(said: tuple[str, ...] | list[str], operations: set[str]) -> list[str]:
    """The operations a piece of which stands in the texts of `said`,
    the arguments of a `format!` or a `concat!`."""
    pieces = {p for x in said if x.startswith('"') for p in re.split(r"\{[^}]*\}", x[1:-1]) if len(p) > 2}
    return sorted(o for o in operations if any(p in o for p in pieces))


class Asks(unittest.TestCase):
    """The lists of the table held to the arms of the source."""

    source: Source
    lists: dict[str, set[str]]

    @classmethod
    def setUpClass(cls) -> None:
        cls.source = Source(files(), table())
        cls.lists = listed(table())

    def test_every_document_an_arm_can_ask_stands_in_its_methods_list(self) -> None:
        found = gaps(self.source, self.lists)
        self.assertEqual(found, [], "asked and not listed:\n" + "\n".join(found))

    def test_every_listed_document_is_asked_by_an_arm_of_its_method(self) -> None:
        arms = self.source.methods()
        self.assertEqual(sorted(set(self.lists) - set(arms)), [], "an entry no method of the export answers")
        for method, operations in self.lists.items():
            swapped = SWAPPED.get(method, {})
            asked = {swapped.get(o, o) for o in self.source.asked(method, arms[method])}
            left = operations - asked - followed(method)
            self.assertEqual(sorted(left), [], f"{method}: listed and asked by no arm")

    def test_every_reason_still_stands(self) -> None:
        arms = self.source.methods()
        for (method, place, operation), why in NOT_ASKED.items():
            self.assertTrue(why, f"{method}: {operation} in {place} gives no reason")
            self.assertNotIn(operation, self.lists[method], f"{method}: {operation} is listed")
            asked = self.source.asked(method, arms[method])
            self.assertIn(place, asked.get(operation, set()), f"{method}: {place} names no {operation} now")

    def test_the_holders_of_the_mapping_send_nothing(self) -> None:
        for name in HOLDERS:
            t = tokens(files()[name])
            sends = [x for i, x in enumerate(t) if x == "Transport" or (t[i - 1] == "." and x in ("ask", "request"))]
            self.assertEqual(sends, [], f"{name}: sends a request")

    def test_no_name_of_a_document_is_put_together(self) -> None:
        for name, text in files().items():
            t = tokens(text)
            for i, x in enumerate(t[:-3]):
                if x in ("format", "concat") and t[i + 1] == "!":
                    of = put_together(t[i + 2 : closing(t, i + 2)], self.source.operations)
                    self.assertEqual(of, [], f"{name}: a piece of the name of a document is put together")


class Planted(unittest.TestCase):
    """The law sees an ask that is added to an arm, wherever it stands
    and however it is named: each case here adds one to the source as it
    is and finds that one gap more, and no other."""

    before: list[str]

    @classmethod
    def setUpClass(cls) -> None:
        cls.before = gaps(Source(files(), table()), listed(table()))

    def found(self, file: str, signature: str, line: str) -> list[str]:
        """The gaps more with `line` put first in the body of the one
        function of `file` that `signature` begins."""
        every = files()
        text = every[file]
        self.assertEqual(text.count(signature), 1, f"{file}: {signature} is not the one place")
        body = text.index("{\n", text.index(signature)) + 2
        every[file] = text[:body] + line + text[body:]
        return [g for g in gaps(Source(every, table()), listed(table())) if g not in self.before]

    def test_an_ask_in_the_arm_itself(self) -> None:
        line = 'let _ = host.ask("BoardOnePull", no_words());\n'
        self.assertEqual(
            self.found("adapter_export/board.rs", "    fn closed_work(", line),
            ["board.closed_work: BoardOnePull, named in adapter_export/board.rs:closed_work"],
        )

    def test_an_ask_by_a_constant_in_a_function_far_below_the_arm(self) -> None:
        line = "let _ = host.ask(LATEST_RELEASE, question());\n"
        found = self.found("reads_issue.rs", "fn last_comments<A: Ask>(", line)
        self.assertIn(
            "blueprints.blueprint: code_host.latest_release, named in reads_issue.rs:last_comments", found
        )
        self.assertTrue(all("reads_issue.rs:last_comments" in g for g in found), found)

    def test_an_ask_by_a_constant_of_another_module(self) -> None:
        line = "let _ = host.ask(crate::reads_windows::PULL_EVENTS_LAST, no_words());\n"
        self.assertEqual(
            self.found("adapter_export/board.rs", "fn twin_page(", line),
            [
                f"board.{name}: PullEventsLast, named in adapter_export/board.rs:twin_page"
                for name in ("open_work", "work_item", "work_items")
            ],
        )

    def test_an_ask_by_the_row_of_another_method(self) -> None:
        line = 'let _ = self.read_words("tickets", "blockers", no_words(), read_kinds);\n'
        self.assertEqual(
            self.found("adapter_export/tickets.rs", "    fn kinds(", line),
            ["tickets.kinds: IssueBlockersCounted, named in adapter_export/tickets.rs:kinds"],
        )

    def test_an_ask_by_the_row_of_another_port(self) -> None:
        line = 'let _ = self.read_words("tickets", "kinds", no_words(), read_kinds);\n'
        self.assertEqual(
            self.found("adapter_export/board.rs", "    fn closed_work(", line),
            ["board.closed_work: IssueTypes, named in adapter_export/board.rs:closed_work"],
        )

    def test_an_ask_of_the_gates_for_another_port(self) -> None:
        line = 'let _ = serving("code_host", "latest-release");\n'
        self.assertEqual(
            self.found("adapter_export/board.rs", "fn apart_walk(", line),
            [
                f"board.{name}: code_host.latest_release, named in adapter_export/board.rs:apart_walk"
                for name in ("open_work", "work_item", "work_items")
            ],
        )

    def test_an_ask_of_another_port_by_the_path_of_the_gate(self) -> None:
        line = 'let _ = Handle::read_words::<Vec<(u8, u8)>>(self, "tickets", "kinds", no_words(), read_kinds);\n'
        self.assertEqual(
            self.found("adapter_export/board.rs", "    fn closed_work(", line),
            ["board.closed_work: IssueTypes, named in adapter_export/board.rs:closed_work"],
        )

    def test_an_ask_of_another_port_by_a_word_held_as_a_value(self) -> None:
        line = 'let word = "kinds";\nlet _ = self.read_words("tickets", word, no_words(), read_kinds);\n'
        self.assertEqual(
            self.found("adapter_export/board.rs", "    fn closed_work(", line),
            ["board.closed_work: IssueTypes, named in adapter_export/board.rs:closed_work"],
        )

    def test_a_word_that_cannot_be_read_at_the_ask(self) -> None:
        place = "adapter_export/board.rs:closed_work"
        for line, said in (
            (
                'let port = "tickets";\nlet _ = self.read_words(port, "kinds", no_words(), read_kinds);\n',
                "the port of read_words cannot be read",
            ),
            ('let _ = serving("code_host", given.word);\n', "the method word of serving cannot be read"),
            ('let gate = serving;\nlet _ = gate("code_host", "latest-release");\n', "hands on serving by name"),
            ("let _ = IssueAsk { port: given.port, caller: None };\n", "the port of IssueAsk cannot be read"),
            ("let _ = IssueAsk { port, caller: None };\n", "the port of IssueAsk cannot be read"),
        ):
            with self.subTest(line):
                found = self.found("adapter_export/board.rs", "    fn closed_work(", line)
                self.assertEqual(found, [f"{place}: {said}"])

    def test_a_gate_that_asks_by_another_port_than_it_was_told(self) -> None:
        self.assertEqual(
            self.found("adapter_export.rs", "    fn answered_words(", 'let port = "tickets";\n'),
            ["adapter_export.rs:answered_words: the port of serving cannot be read"],
        )

    def test_a_name_taken_out_of_a_table(self) -> None:
        for line, name in (
            ("let _ = host.ask(CHANGES_SERVED[0].0, no_words());\n", "CHANGES_SERVED"),
            ("for (name, _) in NOTES_DOCUMENTS { let _ = host.ask(name, no_words()); }\n", "NOTES_DOCUMENTS"),
        ):
            with self.subTest(line):
                self.assertEqual(
                    self.found("adapter_export/board.rs", "    fn closed_work(", line),
                    [f"adapter_export/board.rs:closed_work: names the table {name}"],
                )

    def test_a_name_put_together_from_its_end(self) -> None:
        operations = Source(files(), table()).operations
        for said in ('("{kind}EventsLast")', '("{}{}", "Issue", "Blockers")'):
            self.assertNotEqual(put_together(tokens(said), operations), [], said)
        self.assertEqual(put_together(tokens('("{owner}/{name}")'), operations), [])

    def test_a_document_no_list_holds_is_found_by_the_list(self) -> None:
        lists = listed(table())
        lists["tickets.history"] -= {"IssueEventsLast"}
        self.assertEqual(
            gaps(Source(files(), table()), lists),
            [
                *gaps(Source(files(), table()), listed(table())),
                "tickets.history: IssueEventsLast, named in adapter_export/tickets.rs:history",
            ],
        )


if __name__ == "__main__":
    unittest.main()
