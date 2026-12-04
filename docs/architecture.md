# Architecture of tehas-plugin-github-adapter

Explanation. The architecture description this repository keeps under
tehas-standard v3 (`v3/repository.md` section 2.1), in arc42's sections
and numbering. It describes the skeleton: the adapter's code moves here
from tehas-factory's `console/github` in one step (tehas-factory#3326),
and each section below grows with it.

## 1. Introduction and goals

The GitHub adapter is the one implementation of tehas's GitHub port: the
only code of the tehas system that knows GitHub's routes, fields, headers
and statuses. Delivered as a blessed adapter plugin (plugin standard v3
section 2a), it runs on the host's path only when the core calls it
through a port, and does only what that call asks.

Stakeholders: the tehas factory, whose core calls the ports; the admin of
a host, who pins it; the owner, who blesses it.

Quality goals, in order:

1. **Contained.** Its one way out is `http.request`, to the origins the
   manifest and the vetted entry both list; the host holds the
   credential and fills in the target.
2. **Vetted bytes.** The component rebuilds from `src/` to the bytes in
   `dist/`, and its imports are exactly the adapter world's.
3. **The same behaviour as the built-in adapter.** It passes every law of
   the ports, as the adapter inside the factory does today.

## 3. Context and scope

| Neighbour | What crosses | Its owner and document |
| --- | --- | --- |
| tehas's core, through the adapter host | the ports, as the `tehas:adapter` world: the core calls an export, the adapter answers in the ports' types | tehas-factory, its WIT in `api/` and its plugin specification, part 10 |
| GitHub, through the host's `http.request` | REST requests and persisted GraphQL operations, on the routes of the port call in flight | the host's request gate; the routes in `dist/routes.json` (with the code) |
| The host's vetting | `tehas-plugin.json`, `dist/` and the vetted entry | tehas-factory's `api/plugin-manifest.schema.json`, copied in `schema/` |

The adapter serves no page, reads no file and holds no credential.

## 5. Building block view

Container level (C4). Today the repository holds:

| Block | What it knows | Where |
| --- | --- | --- |
| The manifest | the plugin's kind, its one ask, its origins and the adapter world it implements | `tehas-plugin.json` |
| The schema copy | the host's manifest schema, pinned by sha256 | `schema/` |
| The manifest test | that the manifest fits the schema and the adapter rules | `tests/test_manifest.py` |

**Knowledge map.** One owner for each piece of knowledge here:

| Knowledge | Owner | Known elsewhere |
| --- | --- | --- |
| The manifest's shape | tehas-factory, `api/plugin-manifest.schema.json` | `schema/` here, a byte copy pinned by sha256 (0 hand copies) |
| The origins GitHub is reached at | `tehas-plugin.json` | the vetted entry, which must name the same set with the same flags (by design) |
| GitHub's routes, fields and statuses | tehas-factory `console/github` today; this repository after the move | nowhere else (the factory's architecture test counts them) |

**Ports, adapters and fakes.** The ports and their fakes are the
factory's (`console/ports`). This repository is their GitHub adapter. The
ports it maps are listed in the manifest's `adapter.ports`.

## 8. Crosscutting concepts

The departures this repository takes, each with its reason:

| Departure | Reason | Until |
| --- | --- | --- |
| No adapter code, no `dist/`, no `routes.json` | The code stays in tehas-factory's `console/github` until it moves in one step, so it never lives in two places (R1) | tehas-factory#3326 |
| The `plugin` job builds nothing and compares no `dist/`; `tehas plugin check` is a placeholder | There is nothing to build yet, and the command does not exist yet | tehas-factory#3326, #3301 |
| The manifest names `dist/wasm/adapter.wasm`, which is not here | The manifest is written to the shape the code will take; nothing vets or runs this repository before the code lands | tehas-factory#3326 |
| R11 to R14's checks count only `src/README.md` | In a plugin they read `src/` only, and `src/` holds no code yet; a check whose files match nothing would hold at any count | tehas-factory#3326 |
| The tests' Python is held by `mypy --strict` in the `types` job, not by `py-escape` | In a plugin `py-escape` reads `src/` only, and the tests sit outside it | a minor of the standard that says otherwise |
| No check library vendored (`profiles = []`) | The rust library's checks would match no file yet | tehas-factory#3326 |
| No Kani proofs | No Rust code yet; the proofs start with the pure core when it moves here | tehas-factory#3326 |
| The `types` and `plugin` jobs, and `bin/verify`, install the pinned tools of `tests/requirements.txt` from the package index; the standard's jobs run with no network | The Python tools (jsonschema, mypy) are not on the runner; each is pinned by version and by hash, installed with `--require-hashes` and `--no-deps`, and nothing else reaches the network | a runner image that carries the tools, or a minor of the standard that says otherwise |

## 9. Architecture decisions

- [0001: the skeleton before the code](adr/0001-skeleton-before-code.md)

## 10. Quality requirements

The table of grades, appended, never rewritten (rubric:
`docs/architecture-rubric.md`).

| Date | Commit | Grade | By |
| --- | --- | --- | --- |
| | | not graded: the repository holds no code to grade; the first grade is taken when the code lands | |
