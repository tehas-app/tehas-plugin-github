# Architecture of tehas-plugin-github

Kind: explanation

The architecture description this repository keeps under
tehas-standard std4 (`std4/repository.md` section 2.1), in arc42's sections
and numbering. It describes the repository after the move: the
adapter's source came here from tehas-factory's `console/github` in one
step (tehas-factory#3326), and each section below grows with the work.

## 1. Introduction and goals

The GitHub adapter is the one implementation of tehas's GitHub port: the
only code of the tehas system that knows GitHub's routes, fields, headers
and statuses. Delivered as a blessed adapter plugin (plugin standard std4
section 2a), it runs on the host's path only when the core calls it
through a port, and does only what that call asks.

Stakeholders: the tehas factory, whose core calls the ports; the admin of
a host, who pins it; the owner, who blesses it.

Quality goals, in order:

1. **Contained.** Its one way out is `http.request`, to the origins the
   manifest and the vetted entry both list; the host holds the
   credential and fills in the target.
2. **Vetted bytes.** The component rebuilds from `src/` to the bytes in
   the release package's `dist/`, which is built and never tracked, and
   it imports only the adapter world's interfaces, `http` among them,
   and no wasi.
3. **The same behaviour as the built-in adapter.** It passes every law of
   the ports, as the adapter inside the factory does today.

## 3. Context and scope

| Neighbour | What crosses | Its owner and document |
| --- | --- | --- |
| tehas's core, through the adapter host | the ports, as the `tehas:adapter` world: the core calls an export, the adapter answers in the ports' types | tehas-factory, its WIT in `api/` and its plugin specification, part 10 |
| GitHub, through the host's `http.request` | REST requests and persisted GraphQL operations, on the routes of the port call in flight | the host's request gate; the routes in `src/routes.json`, shipped as the package's `dist/routes.json` (with the code) |
| The host's vetting | the release package (`tehas-plugin.json`, `dist/` and its index) and the vetted entry | tehas-factory's `api/plugin-manifest.schema.json`, copied in `schema/` |

The adapter serves no page, reads no file and holds no credential.

## 5. Building block view

Container level (C4). Today the repository holds:

| Block | What it knows | Where |
| --- | --- | --- |
| The manifest | the plugin's kind, its one ask, its origins and the adapter world it implements | `tehas-plugin.json` |
| The schema copy | the host's manifest schema, pinned by sha256 | `schema/` |
| The manifest test | that the manifest fits the schema and the adapter rules | `tests/test_manifest.py` |
| The adapter's source | GitHub's routes, fields, headers and statuses; the pure decisions and, in one shell module, the effects | `src/` (R11 to R14 count here) |
| The world's copy | the `tehas:adapter@2.0.0` world, byte copies of the factory's `adapter.wit`, `http.wit`, `log.wit` and `blobs.wit` | `wit/` |
| The routes table | this repository's own method-and-shape mapping: the factory's bytes, carried unchanged; no command writes or checks it yet | `src/routes.json`, copied to `dist/routes.json` by `bin/build` |
| The vendoring rows | what each crate under `crates/` was copied from, and at which revision | `crates/PROVENANCE`, copied to `dist/PROVENANCE` by `bin/build` |
| The build command and the packer | the one build, offline, and the release package with its index and digest | `bin/build`, `tools/pack.py`, held by `tests/test_package.py` |
| The build recipe | the component build as it runs, and the one compiler and reader it pins | `BUILD.md` |

The adapter's source has one shape, the component: the pure core
(`routes.rs`, `corpus.rs`), the typed seam (`transport.rs`, the world's
own request, answer and error, and the one table from the host's errors
to the ports' outcomes), the world's bindings (`bindings.rs`, the
world's types and the outcome in its words, shared by the core, the
seam, the shell and the export), the one shell module (`wit_shell.rs`)
and the export (`adapter_export.rs`). The core and the seam take the
world from the bindings, never from the shell (R8). The
native shape that came with the move, the built-in adapter's `gh` and
`curl` effect code and the port readers over them, was removed whole:
nothing here called it, and the factory runs its own frozen copy until
tehas-factory#3327 deletes it. The port readers return with the caller
work (tehas-factory#3325), written over the typed seam.

**Knowledge map.** One owner for each piece of knowledge here:

| Knowledge | Owner | Known elsewhere |
| --- | --- | --- |
| The manifest's shape | tehas-factory, `api/plugin-manifest.schema.json` | `schema/` here, a byte copy pinned by sha256 (0 hand copies) |
| The origins GitHub is reached at: each id, host and credential flag | `tehas-plugin.json`, which the host's schema and the vetted entry read | the origins of `src/routes.json`, the factory's bytes, whose ids and hosts `tests/test_manifest.py` ties to the manifest's whole (1 tied copy); `ORIGINS` in `tests/test_manifest.py`, the pin of part 10.1's values, compared whole (1 tied copy); the vetted entry, which must name the same set with the same flags (by design). The mapping's credential word for `web` is `person` while the manifest's flag is false; the host's gate attaches a credential only where the flag is true, no route of the mapping rides `web`, and a test holds that no route names a credential on an origin whose flag is false; the factory's mapping is to say `none` for `web` (tehas-app/tehas-factory#3341), and the word stays known here until it does |
| GitHub's route table: each operation's kind, method, path template, origin, pools, typed keys and credential kind | `src/routes.json`, the factory's bytes, carried unchanged and pinned by sha256 | `dist/routes.json`, the copy `bin/build` makes (by construction); no route, origin or pool is written in the component's code (0 code copies): which operations are writes, and which is conditional, is read from the mapping (`Mapping::is_write`, its `writes` pool and `when`), and the test `the_writes_are_the_routes_on_the_writes_pool` holds it; the Kani proof of the write cap names the two writes in a stand-in for `Mapping::is_write` inside `#[cfg(kani)]` only, since a proof cannot read the file within a bound, and the same test ties that stand-in to the mapping |
| GitHub's routes, fields and statuses | this repository: `src/` and its own route table, `src/routes.json`; the factory's `console/github` copy is frozen until tehas-factory#3327 deletes it | nowhere else (the factory's architecture test counts them) |
| The adapter world's types | tehas-factory, `api/adapter` | `wit/`, byte copies; in code only through `src/bindings.rs`, which the core, the seam, the shell and the export share (0 hand copies) |
| What each host error means in the ports' words | `transport::failure`, the one table in `src/transport.rs` | nowhere else |

**Ports, adapters and fakes.** The ports and their fakes are the
factory's (`console/ports`). This repository is their GitHub adapter. The
ports it maps are listed in the manifest's `adapter.ports`.

## 8. Crosscutting concepts

The departures this repository takes, each with its reason:

| Departure | Reason | Until |
| --- | --- | --- |
| The `plugin` job builds nothing and compares no component bytes; `tehas plugin check` is a placeholder | The command to compare them does not exist yet; the bytes it would compare are in the package `bin/build` writes; the factory has no command line check for them yet | tehas-factory#3301 |
| The tests' Python is held by `mypy --strict` in the `types` job, not by `py-escape` | In a plugin `py-escape` reads `src/` only, and the tests sit outside it | a minor of the standard that says otherwise |
| No check library vendored (`profiles = []`) | The rust library's checks join with the caller work, when the factory's callers take their ports from the adapter host | tehas-factory#3325 |
| The request builder, `routes::request`, carries no proof | Kani 0.68.0 did not finish a harness of it in thirteen minutes, on a route of two short segments, with the formatter and `memchr` put aside; its laws stay held by the tests at the interface and by the replay law. The funnel's use of it is proven for a builder that builds and for one that refuses | #6 |
| Some properties of the value checks carry no proof: the shape and length of a sha, the length of a big id and of a label, a login, a ref, a tag, the shape and length of a datetime, and input that is not ASCII; and a text has no harness at all: its length cap, its control byte rule and the parse of `text(N)` | The harnesses of the first ran past twenty minutes or 24 GB and were dropped; the tests at the interface hold them all | #6 |
| No pure module has a pinned property test (std4 R13): `src/routes.rs` (the value checks, the query keys and the request builder), `src/corpus.rs` (the operation reader and the corpus), `src/transport.rs` (the host error table) and `src/bindings.rs` (the outcome in the world's words) are held by tests at the interface, the replay law and the Kani proofs above, none by a property test | std4 adds the rule; nothing in the crate runs a property test yet. The plan: pinned property tests for the value checks of `src/routes.rs` first, then for the status decoder the coming R6 work adds, each at a small number of cases on every pull request and at a larger number in the release gate | the property tests for the value checks and the status decoder land, pinned, and run at both numbers |
| The `types`, `plugin` and `package` jobs, and `bin/verify`, install the pinned tools of `tests/requirements.txt` from the package index; the `types` and `package` jobs and the release workflow install the pinned toolchain and fetch the locked crates, the `package` job installs the pinned wasm-tools by version from its lockfile, and the release workflow installs no Python tools; the two `proofs` jobs install the pinned Kani, its bundle checked by sha256, and fetch the locked crates; the standard's jobs run with no network | The Python tools (jsonschema, mypy), the pinned nightly, wasm-tools and Kani are not on the runner, and each is pinned its own way: the Python tools by version and by hash in `tests/requirements.txt`, installed with `--require-hashes` and `--no-deps`; the nightly by its dated channel in `rust-toolchain.toml`, which `rustup` installs, with no sha256 of its own written here; wasm-tools by its version, 1.264.0, through `cargo install --locked`, its crates' sums coming from the crate index and its own lockfile, with no sha256 of its own written here; Kani by its version through `cargo install --locked`, and its bundle by the sha256 the workflows name. The crates come from the lockfile with `cargo fetch --locked`, and clippy, the build, the import read-back and the proofs run offline. Past its checkout, the release workflow makes four calls of its own: it fetches `main` from GitHub to check the tag is on it, asks GitHub whether a release of the tag exists, signs the build provenance with Sigstore's public instance and stores it with GitHub, and creates the release on GitHub with its one asset. Nothing else reaches the network | a runner image that carries the tools, or a minor of the standard that says otherwise |

## 9. Architecture decisions

- [0001: the skeleton before the code](adr/0001-skeleton-before-code.md)

## 10. Quality requirements

The table of grades, appended, never rewritten (rubric:
`docs/architecture-rubric.md`).

| Date | Commit | Grade | By |
| --- | --- | --- | --- |
| | | not graded: the repository holds no code to grade; the first grade is taken when the code lands | |
| 2026-12-08 | 94254bd18bf0d5724f9314ae9485a04f5b0572f2 | R1 partial, R2 met, R3 met, R4 met, R5 mostly, R6 mostly, R7 met, R8 partial, R9 met, R10 met, R11 met (no page or view), R12 mostly, R13 met, R14 mostly; the adapter plugin's rules mostly. Adopting: passes. Conformant: not yet (R1, R6, R8, R12, R14 and the adapter plugin's rules below met) | a grader who saw only the code and the rubric; confirmed |
