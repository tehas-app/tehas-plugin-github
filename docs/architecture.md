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
| The world's copy | the `tehas:adapter@3.1.0` world, byte copies of the factory's `adapter.wit`, `credential.wit`, `http.wit`, `log.wit` and `blobs.wit` | `wit/` |
| The routes table | this repository's own method-and-shape mapping: it began as the factory's bytes and names its methods, the `methods` map and the rest routes they send; the factory's copy moves with it | `src/routes.json`, copied to `dist/routes.json` by `bin/build` |
| The vendoring rows | what each crate under `crates/` was copied from, and at which revision | `crates/PROVENANCE`, copied to `dist/PROVENANCE` by `bin/build` |
| The copies' sums | the sha256 of every file copied from the factory into `wit/` and `crates/` | `crates/factory.sha256`, written by `tools/factory_copies.py`, held by `tests/test_factory_copies.py` |
| The build command and the packer | the one build, offline, and the release package with its index and digest | `bin/build`, `tools/pack.py`, held by `tests/test_package.py` |
| The build recipe | the component build as it runs, and the one compiler and reader it pins | `BUILD.md` |

The adapter's source has one shape, the component: the pure core
(`routes.rs`, `corpus.rs`), the status table (`status.rs`, what an
answer of each status reads as in the ports' named outcomes), the word
table (`table.rs`, the closed set's twenty words and the rule a mark
name keeps), the typed seam (`transport.rs`, the world's
own request, answer and error, and the one table from the host's errors
to the ports' outcomes), the world's bindings (`bindings.rs`, the
world's types and the outcome in its words, shared by the core, the
seam, the shell and the export), the one shell module (`wit_shell.rs`)
and the export (`adapter_export.rs`, whose handles tally the outcomes
their calls met). The core and the seam take the
world from the bindings, never from the shell (R8). The
native shape that came with the move, the built-in adapter's `gh` and
`curl` effect code and the port readers over them, was removed whole:
nothing here called it, and the factory's own copy is deleted too
(tehas-factory#3327). The served reads of the caller work
(tehas-factory#3325) answer over the typed seam; the readers of their
answers return the same way.

**Knowledge map.** One owner for each piece of knowledge here:

| Knowledge | Owner | Known elsewhere |
| --- | --- | --- |
| The manifest's shape | tehas-factory, `api/plugin-manifest.schema.json` | `schema/` here, a byte copy pinned by sha256 (0 hand copies) |
| The origins GitHub is reached at: each id, host and credential flag | `tehas-plugin.json`, which the host's schema and the vetted entry read | the origins of `src/routes.json`, the plugin's own table, whose ids and hosts `tests/test_manifest.py` ties to the manifest's whole (1 tied copy); `ORIGINS` in `tests/test_manifest.py`, the pin of part 10.1's values, compared whole (1 tied copy); the vetted entry, which must name the same set with the same flags (by design). The mapping's credential word for `web` is `person` while the manifest's flag is false; the host's gate attaches a credential only where the flag is true, no route of the mapping rides `web`, and a test holds that no route names a credential on an origin whose flag is false; the factory's mapping is to say `none` for `web` (tehas-app/tehas-factory#3341), and the word stays known here until it does |
| GitHub's route table: each operation's kind, method, path template, origin, pools, typed keys and credential kind, and each port method's credential, writes, routes and intent | `src/routes.json`, the plugin's own table, pinned by sha256 | `dist/routes.json`, the copy `bin/build` makes (by construction); no route, origin or pool is written in the component's code (0 code copies): which operations are writes, and which is conditional, is read from the mapping (`Mapping::is_write`, its `writes` pool and `when`), and the most writes of each method from its `methods` map (`Mapping::writes_of`), the cap the writer of each write call holds; the test `the_writes_are_the_routes_on_the_writes_pool` holds it; the writes the Kani proof of the write cap names, since a proof cannot read the file within a bound, have one home: `WRITE_SET` in `src/routes.rs` behind `#[cfg(any(test, kani))]`, which the stand-in for `Mapping::is_write` the proof uses and that same test both read (1 tied copy), so a rename in the list turns the test red |
| GitHub's routes, fields and statuses | this repository: `src/` and its own route table, `src/routes.json` | nowhere else (the factory's architecture test counts them) |
| The adapter world's types | tehas-factory, `api/adapter` | `wit/`, byte copies; in code only through `src/bindings.rs`, which the core, the seam, the shell and the export share (0 hand copies) |
| What each host error means in the ports' words | `transport::failure`, the one table in `src/transport.rs` | nowhere else |
| What each status of the site reads as in the ports' words, and the limit words | `status::decode` in `src/status.rs`, the one table, section 8 | nowhere else in this repository: the funnel calls it and no other module reads a status; the host reads a status for its sink alone, in its own table, whose own comment says the adapter maps a status itself everywhere else |
| The closed set's twenty words and their GitHub labels, and the rule a project's mark name keeps | `src/table.rs`, the plugin its one owner (decision 178) | the host inverts the words at the site open |
| The reports a handle tallies | `Reports` in `src/adapter_export.rs`, drained by `take_reports` | nowhere else; the row shape is the world's `report` record |

**Ports, adapters and fakes.** The ports and their fakes are the
factory's (`console/ports`). This repository is their GitHub adapter. The
ports it maps are listed in the manifest's `adapter.ports`.

## 8. Crosscutting concepts

### Failures

One reading for each kind of failure, so a port call always answers a
named outcome and no raw status or host text passes up. The tables and
their reasons live here; the code keeps the rule, not the reasons.

The status table is `status::decode` in `src/status.rs`, the one owner;
the funnel reads every answer through it. The host reads a status only
where an answer reaches it alone, its sink, and says of every other path
that the adapter maps the status itself.

| Status | Outcome |
| --- | --- |
| 2xx | passes to the body arm, which reads as `Unread(Malformed)` until a reader is served (tehas-app/tehas-factory#3325); no failure status reads as that arm but the 405 of the writes pool |
| 401 | `SignedOut` |
| 403, not a limit | `Forbidden` |
| 404, 410 | `NotFound` |
| 405, the writes pool | passes to the write's own reader, as a 2xx does: no read asks on that pool, and that 405 is an answer the write reads itself, the merge's `Refused(NotMergeable)` beside its 409; a 405 of every other pool fails closed as an unread answer, and a 404 of the writes pool is still `NotFound` |
| 429, or 403 with `x-ratelimit-remaining: 0`, a `retry-after` or GitHub's words of a limit in the body, with a readable time | `Spent{pool, until}`: the pool is the first pool the route names, and `until` is the `x-ratelimit-reset` as GitHub gave it; where the answer names a `retry-after` and calls are left, `until` is that wait counted from the answer's own `date`, for the reset is then the end of a budget that is not spent |
| the same, with no readable time | `Unavailable{Server, Maybe}` |
| 500 to 599 | `Unavailable{Server, Maybe}` |
| any other status | `Unread(Malformed)` |

A reset is readable when the header holds a decimal of digits and
nothing else; nothing is ever guessed. The header is read whatever case
it came through in. The reader reads bytes by ASCII steps: the room is
ASCII space, and a value ringed by a non-ASCII Unicode space is no
room: such a reset reads as none, and such a zero as budget kept;
GitHub answers in ASCII. The host's answer allow-list carries six header
names by default, so the rate-limit headers may be absent: a limit then
reads by the body's words, GitHub's own words of a limit plain or
secondary, and with no readable reset it reads as
`Unavailable{Server, Maybe}`. The manifest asks for the two rate-limit
headers and for `date`. The grant of the extra rate-limit headers
joins with the default vetted entry (tehas-app/tehas-factory#3345).

The five credential calls read their statuses in `src/credential.rs`, for
a row there can say more than the table does, as whether a code is spent.
A limit reads by this table there too, so a limit that is used up is
not told as a right the App lacks. There are two exceptions. The exchange
of a sign-in answers `Unavailable{Server, Maybe}`, since `Spent` does not
say that the code may be spent. And of a token's answer the host shows the
plugin no words, so a limit that GitHub names there by its words alone, in
no header, still reads as `Forbidden`.

The host's errors read through `transport::failure`, one table, the rule
a refusal names kept beside the outcome and never folded into it:

| Host error | Outcome | Reason |
| --- | --- | --- |
| refused | `Refused(Invalid)` | nothing left the host: the request broke a rule of the host, as an input that does not keep its rule |
| refused-after-send | `Unavailable{Server, Maybe}` | the request went out and the host refused its answer: a write may have happened, the host never sends again on its own, and the caller decides |
| timeout, unavailable | `Unavailable` keeping the host's `sent` | the host's own word of the passing, and of whether a request went out |
| too-large | `Unread(TooLarge)` | an answer too large to give whole |
| cut | `Unread(Cut)` | the paging limit: more than the bound |
| spent | `Unread(Cut)` | the host's own budget of requests for the pass: a read cut short, which is how the host itself reads it |

No clock. 2.0.0 rules `now` out, so a `Spent` carries the time GitHub
gave, uncapped: no one-hour cap and no one-minute floor, which the
native rules of the built-in adapter could only read with a clock. When
no reset is readable the row answers `Unavailable{Server, Maybe}`,
never a made-up time. The cap and the floor join with a clock import,
ruled out of 2.0.0 and later as an add-only import.

The floor of the decode: no operation is served until the adapter host
serves the component (tehas-app/tehas-factory#3339), so the funnel's
answer arm is reached at runtime only once it does. The decode is
proven at the funnel by the named tests
(`a_status_answer_decodes_to_its_named_outcome`,
`a_rate_limit_is_spent_until_the_reset_github_gave`,
`a_rate_limit_with_no_reset_is_a_passing_failure`,
`a_403_that_is_no_limit_is_forbidden` and
`an_answer_header_is_read_whatever_its_case` in
`src/adapter_export.rs`), held in the pure module's own tests and Kani
proofs (`src/status.rs`): the table's totality, its rows and its
no-guessing by its three harnesses, which drive the table at a read
pool, so the writes pool's 405 row is held by the module's own test
(`the_405_passes_only_on_the_writes_pool`), and the header reader by the
exhaustive test `the_reader_reads_every_list_of_the_harness_domain`,
which lists all 1641 header lists of the reader harness's domain and
asserts its three claims; run by `cargo test` and the proofs jobs on
every landing.

The reports. Each resource keeps a `Reports` tally: one row per port
and outcome its calls met, in the order the outcomes were first met,
with how many calls met it, the count saturating and never wrapping.
A failed write reports on the port of the realm it writes, under the
port word the host spells for that realm's reads: ticket writes on
`tickets`, blueprint writes on `blueprints` and code host writes on
`code_host` (the export's `port_word` carries the three write ports to
those words), so a person reading a handle's tally sees the same port
for a failed write as for a failed read of that realm.
Every method that answers an outcome records it on the handle, and
`take_reports` drains the rows, so the host reads each call once. The
read realms open their handles, so the host can ask there and the
tally answers from the first call; while a write realm's `open`
refuses, no handle of it exists, so the host cannot ask and the empty
list is vacuous, not a lie.

The words. `Site::mark_name` answers from `src/table.rs`, the closed
set's one owner: each act, state and choice names the label of the
twenty words, the epic names `epic`, a project names its own name when
that keeps the world's `mark-name` rule, and a mark that is no word
names `""`, which is never written. The host reads the words at the site
open and inverts them; the plugin adds no decoder of its own.

The departures this repository takes, each with its reason:

| Departure | Reason | Until |
| --- | --- | --- |
| The `plugin` job builds nothing and compares no component bytes; `tehas plugin check` is a placeholder | The command to compare them does not exist yet; the bytes it would compare are in the package `bin/build` writes; the factory has no command line check for them yet | tehas-factory#3301 |
| The tests' Python is held by `mypy --strict` in the `types` job, not by `py-escape` | In a plugin `py-escape` reads `src/` only, and the tests sit outside it | a minor of the standard that says otherwise |
| The release workflow builds and packs in one job, `build`, and attests and publishes in another, `release`; plugin standard std4 section 3a checks for one job | The job that may write, sign and publish builds nothing and runs nothing that the build made: it takes the one package by its name and by the sum the build gave as its output, and weighs its own copy before it attests it. Both jobs are of one run of one workflow file at the tagged commit, on hosted runners. The provenance names the repository, the commit, the workflow, the run and the package's sha256, and no job, so what it says holds for both forms, and who checks it asks the same as before | the standard's check names one run in place of one job |
| A patch of an older minor may be tagged on its minor's branch; the standard has a candidate and a final, patches too, tagged on the default branch (std5 `repository.md`, "Where a tag stands") | Here a patch of an older minor may be tagged on that minor's branch, named `vX.Y`, once the default branch holds a tag of a later minor, an alpha too. A fix for the older minor then has no other place to stand. The patch has the last published final of its minor among its ancestors, and its fixes are on the default branch too where they apply. The branch is protected as the default branch is: changes by reviewed pull request, no force push, no deletion. No patch is released from a branch that is not protected in this way. The release workflow checks the place from the tags, the published releases and the history. It cannot check the protection of the branch and of the `v*` tags, which are rules on the code host, nor that a fix is on the default branch as well. The person who approves the release does: they read `git log <last final>..<commit>`, and every commit in it came by a pull request they know. The branch of 2.0 is named `v22_riphub` | an edition of the standard that allows this place |
| No check library vendored (`profiles = []`) | The rust library's checks join with the caller work, when the factory's callers take their ports from the adapter host | tehas-factory#3325 |
| The request builder, `routes::request`, carries no proof | Kani 0.68.0 did not finish a harness of it in thirteen minutes, on a route of two short segments, with the formatter and `memchr` put aside; its laws stay held by the tests at the interface and by the replay law. The funnel's use of it is proven for a builder that builds and for one that refuses | #6 |
| Some properties of the value checks carry no proof: the shape and length of a sha, the length of a big id and of a label, a login, a ref, a tag, the shape and length of a datetime, and input that is not ASCII; and a text has no harness at all: its length cap, its control byte rule and the parse of `text(N)` | The harnesses of the first ran past twenty minutes or 24 GB and were dropped; the tests at the interface hold them all | #6 |
| The header reader carries no harness in the counted run: it is proven by the exhaustive test, not by Kani | Kani 0.68.0 did not finish its harness: over the heap-allocated header strings at unwind 30 the solver ran past the 24 GiB memory cap of a proof run, once over the str reader and once over the byte reader, and died in propositional reduction with no failed check. The exhaustive test `the_reader_reads_every_list_of_the_harness_domain` lists all 1641 header lists of the harness's domain and asserts its three claims; the harness stays in the tree behind the cfg `kani_reader_heap_free`, which no proof run sets, so the domain cannot shrink without the test's count line failing | a heap-free form of the reader that fits the solver (tehas-app/tehas-plugin-github#6) |
| No pure module has a pinned property test (std4 R13): `src/routes.rs` (the value checks, the query keys and the request builder), `src/corpus.rs` (the operation reader and the corpus), `src/transport.rs` (the host error table), `src/status.rs` (the status table), `src/table.rs` (the word table) and `src/bindings.rs` (the outcome in the world's words) are held by tests at the interface, the replay law and the Kani proofs above, none by a property test | std4 adds the rule; nothing in the crate runs a property test yet, and the crate index and the lockfile hold no property crate: adding one is a lockfile change and a fetch, which this repository does not take unasked. The plan: pinned property tests for the value checks of `src/routes.rs` first, then for the status table of `src/status.rs`, each at a small number of cases on every pull request and at a larger number in the release gate | the property tests for the value checks and the status table land, pinned, and run at both numbers |
| The `types`, `plugin` and `package` jobs, and `bin/verify`, install the pinned tools of `tests/requirements.txt` from the package index; the `types` and `package` jobs and the release workflow install the pinned toolchain and fetch the locked crates, the `package` job downloads the pinned wasm-tools from its own release on GitHub, the archive checked by sha256, and the release workflow installs no Python tools; the two `proofs` jobs install the pinned Kani, its bundle checked by sha256, and fetch the locked crates; the standard's jobs run with no network | The Python tools (jsonschema, mypy), the pinned nightly, wasm-tools and Kani are not on the runner, and each is pinned its own way: the Python tools by version and by hash in `tests/requirements.txt`, installed with `--require-hashes` and `--no-deps`; the nightly by its dated channel in `rust-toolchain.toml`, which `rustup` installs, with no sha256 of its own written here; wasm-tools by its version, 1.264.0, and by the sha256 of its release archive, both named in `check.yml`; Kani by its version through `cargo install --locked`, and its bundle by the sha256 the workflows name. The crates come from the lockfile with `cargo fetch --locked`, and clippy, the build, the import read-back and the proofs run offline. Past its checkout, the release workflow makes five calls of its own: it fetches every branch from GitHub to check the tag is on `main`, or an alpha or a beta on the branch of its version, first and again before it publishes, hands the package from the job that builds it to the job that releases it through the run's artifact service, asks GitHub whether a release of the tag exists, signs the build provenance with Sigstore's public instance and stores it with GitHub, and creates the release on GitHub with its one asset. Nothing else reaches the network | a runner image that carries the tools, or a minor of the standard that says otherwise |

## 9. Architecture decisions

- [0001: the skeleton before the code](adr/0001-skeleton-before-code.md)

## 10. Quality requirements

The table of grades, appended, never rewritten (rubric:
`docs/architecture-rubric.md`).

| Date | Commit | Grade | By |
| --- | --- | --- | --- |
| | | not graded: the repository holds no code to grade; the first grade is taken when the code lands | |
| 2026-12-08 | 94254bd18bf0d5724f9314ae9485a04f5b0572f2 | R1 partial, R2 met, R3 met, R4 met, R5 mostly, R6 mostly, R7 met, R8 partial, R9 met, R10 met, R11 met (no page or view), R12 mostly, R13 met, R14 mostly; the adapter plugin's rules mostly. Adopting: passes. Conformant: not yet (R1, R6, R8, R12, R14 and the adapter plugin's rules below met) | a grader who saw only the code and the rubric; confirmed |
