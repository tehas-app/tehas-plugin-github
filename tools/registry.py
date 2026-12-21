#!/usr/bin/env python3
"""The route table and the served reads, written from one file per route
and one file per method, so a pull request that serves a method adds
files and edits no shared line.

    python3 -I tools/registry.py check    exit 1 and name each file that
                                          differs from what the specs make
    python3 -I tools/registry.py write    write them

The specs, in src/registry/:

    table.json            the table's head: "mapping" and "origins"
    routes/<op>.json      one route of src/routes.json, as it stands there,
                          and its "order"
    methods/<name>.json   one method: {"name", "order", "entry", "served"}
                          entry   its value in src/routes.json's "methods"
                                  (absent for a method the table names not)
                          served  its rows of SERVED_READS in
                                  src/adapter_export.rs, each {"port",
                                  "method", "operation", "order"} and an
                                  optional "comment" (lines put above it)

Each list is written by its items' "order", a whole number, and then by
name. Adoption numbered them 10, 20, 30, ... in the committed order; a
new item takes any number, so two pull requests that both add at the end
edit no shared line (equal numbers are kept apart by name).

What it writes:

    src/routes.json       the head, every route and every method's entry
                          by order; two spaces of indent and a newline at
                          the end
    src/adapter_export.rs the SERVED_READS rows, between the lines
                          `// @registry:begin served-reads` and
                          `// @registry:end served-reads`, by order

A route may stand with no method naming it (the table keeps the
factory's routes it does not serve yet). A method or a served row that
names a route no file holds, or a file not named for what it holds, is
refused. Standard library
only. Exit 0 done, 1 check found a difference, 2 wrong usage or a bad
spec.
"""

from __future__ import annotations

import json
import sys
from pathlib import Path
from typing import Any

Spec = dict[str, Any]

ROOT = Path(__file__).resolve().parent.parent
SPECS = ROOT / "src" / "registry"
ROUTES = ROOT / "src" / "routes.json"
EXPORT = ROOT / "src" / "adapter_export.rs"
BEGIN = "    // @registry:begin served-reads: tools/registry.py writes it from src/registry/methods\n"
END = "    // @registry:end served-reads\n"


class Bad(Exception):
    pass


def load(path: Path) -> Any:
    try:
        return json.loads(path.read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError) as e:
        raise Bad(f"{path.relative_to(ROOT)}: {e}") from e


def specs() -> tuple[Spec, dict[str, Spec], dict[str, Spec]]:
    head = load(SPECS / "table.json")
    if set(head) != {"mapping", "origins"}:
        raise Bad("src/registry/table.json: holds exactly mapping and origins")
    routes: dict[str, Spec] = {}
    for p in sorted((SPECS / "routes").glob("*.json")):
        r = load(p)
        if not isinstance(r.get("order"), int):
            raise Bad(f"{p.relative_to(ROOT)}: needs a whole number \"order\"")
        if r.get("operation") != p.stem:
            raise Bad(f"{p.relative_to(ROOT)}: its operation is {r.get('operation')!r}; the file is named for it")
        # The host's wall (console/adapter-api/src/http/grant.rs, and the
        # load of console/adapter/src/host/table.rs): every variable of a
        # rest route must stand in its path, as a brace the fill renders,
        # or name a word of its body; a variable of no place refuses the
        # table at the load. The credential ports' own rows (a taken or
        # holder figure, an App or taken credential, a credentials.*
        # operation) are left out of every plan there and stand no check.
        if r.get("kind") == "rest" and not (
            {"taken", "holder"} & {v.get("source") for v in r.get("variables", [])}
            or r.get("credential") in ("app", "taken")
            or str(r.get("operation", "")).startswith("credentials.")
        ):
            braces = {s[1:-1] for s in str(r.get("path", "")).split("/") if len(s) > 1 and s.startswith("{") and s.endswith("}")}
            bodies = {w.get("name") for w in r.get("body", []) if isinstance(w, dict)}
            for v in r.get("variables", []):
                if v.get("name") not in braces | bodies:
                    raise Bad(f"{p.relative_to(ROOT)}: {r.get('operation')}: {v.get('name')} is a source of no variable")
        routes[p.stem] = r
    methods: dict[str, Spec] = {}
    for p in sorted((SPECS / "methods").glob("*.json")):
        m = load(p)
        if m.get("name") != p.stem:
            raise Bad(f"{p.relative_to(ROOT)}: its name is {m.get('name')!r}; the file is named for it")
        if set(m) - {"name", "order", "entry", "served"} or not isinstance(m.get("order"), int):
            raise Bad(f"{p.relative_to(ROOT)}: holds name, a whole number order, and entry and served")
        for row in m.get("served", []):
            if set(row) - {"port", "method", "operation", "order", "comment"} or not {"port", "method", "operation"} <= set(row) or not isinstance(row.get("order"), int):
                raise Bad(f"{p.relative_to(ROOT)}: a served row is port, method, operation, a whole number order and an optional comment")
            if row["operation"] not in routes:
                raise Bad(f"{p.relative_to(ROOT)}: serves {row['operation']!r}, which no route file holds")
        methods[p.stem] = m
    for m in methods.values():
        for op in m.get("entry", {}).get("operations", []):
            if op not in routes:
                raise Bad(f"src/registry/methods/{m['name']}.json: names {op!r}, which no route file holds")
    return head, routes, methods


def routes_json(head: Spec, routes: dict[str, Spec], methods: dict[str, Spec]) -> str:
    table = dict(head)
    table["routes"] = [
        {k: v for k, v in r.items() if k != "order"}
        for r in sorted(routes.values(), key=lambda r: (r["order"], r["operation"]))
    ]
    table["methods"] = {
        m["name"]: m["entry"]
        for m in sorted(methods.values(), key=lambda m: (m["order"], m["name"]))
        if "entry" in m
    }
    return json.dumps(table, indent=2, ensure_ascii=False) + "\n"


def served_block(methods: dict[str, Spec]) -> str:
    out: list[str] = []
    rows = [(row["order"], m["name"], i, row) for m in methods.values() for i, row in enumerate(m.get("served", []))]
    for _, _, _, row in sorted(rows, key=lambda t: t[:3]):
        out += [f"    // {c}".rstrip() + "\n" for c in row.get("comment", [])]
        out.append(
            "    ServedRead {\n"
            f"        port: {json.dumps(row['port'])},\n"
            f"        method: {json.dumps(row['method'])},\n"
            f"        operation: {json.dumps(row['operation'])},\n"
            "    },\n"
        )
    return "".join(out)


def export_rs(text: str, methods: dict[str, Spec]) -> str:
    if text.count(BEGIN) != 1 or text.count(END) != 1:
        raise Bad("src/adapter_export.rs: needs exactly one begin and one end line of the served-reads block")
    i = text.index(BEGIN) + len(BEGIN)
    j = text.index(END)
    if j < i:
        raise Bad("src/adapter_export.rs: the end line comes before the begin line")
    return text[:i] + served_block(methods) + text[j:]


def main(argv: list[str]) -> int:
    if argv not in (["check"], ["write"]):
        print(__doc__.strip(), file=sys.stderr)
        return 2
    try:
        head, routes, methods = specs()
        want = {
            ROUTES: routes_json(head, routes, methods),
            EXPORT: export_rs(EXPORT.read_text(encoding="utf-8"), methods),
        }
    except Bad as e:
        print(f"registry.py: {e}", file=sys.stderr)
        return 2
    differ = [p for p, t in want.items() if p.read_text(encoding="utf-8") != t]
    if argv == ["write"]:
        for p in differ:
            p.write_text(want[p], encoding="utf-8")
            print(f"wrote {p.relative_to(ROOT)}")
        print(f"registry.py: {len(routes)} routes, {len(methods)} methods")
        return 0
    for p in differ:
        print(f"{p.relative_to(ROOT)}: differs from src/registry; run python3 -I tools/registry.py write")
    if not differ:
        print(f"registry.py: ok, {len(routes)} routes, {len(methods)} methods")
    return 1 if differ else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
