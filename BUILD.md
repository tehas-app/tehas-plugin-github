# Building the component

The component builds here, reproducibly, and nowhere else (plugin
specification 10.10). `wit/` holds the `tehas:adapter@3.1.0` world as
the factory's `v2.3` line has it (tehas-app/tehas-factory#5666), which
only adds to 3.0.0: five byte copies of the factory's `api/adapter/`,
`adapter.wit`, `credential.wit`, `http.wit`, `log.wit` and `blobs.wit`.
The factory's `shapes-3.0.0.txt` and `shapes-3.1.0.txt` beside them are
its own drift lists and are not copied. The world imports `outcome`, `http`, `log`
and `blobs`, and its `http` is the request of tehas-factory#4335: the
adapter names an origin id, a method, a route's path template with its
values, the query pairs, the headers and the body, and the host builds
the address. The build is `dist/wasm/adapter.wasm`, with
`rust-toolchain.toml` naming the one compiler that writes it. This file
says what that build is.

`dist/` is built, never tracked (plugin standard std4 section 3), and
`.gitignore` names it. One command writes it and the release package:
`bin/build <tag> <out-dir>`, below. The three files of `dist/` that are
data and not built have a tracked home outside it, and `bin/build`
copies them in: `src/routes.json` to `dist/routes.json`,
`src/operations.json` to `dist/operations.json`, and
`crates/PROVENANCE` to `dist/PROVENANCE`. The operations file is the
factory's persisted documents, a byte copy of its query corpus held to
one byte by `tests/operations/PROVENANCE` and the Python laws under
`tests/`: the component compiles the same bytes in, and the factory
reads the released copy by its vetted hash alone.

## The recipe

1. Toolchain: `rust-toolchain.toml` pins `nightly-2026-08-21` exactly,
   with components `rust-src`, `rustfmt` and `clippy`, and the
   `wasm32-wasip2` target. Two things here are worth saying plainly:

   - The target is `wasm32-wasip2`, not `wasm32-wasip1` with its `std`.
     A wasip1 build with `std` imports the `wasi_snapshot_preview1`
     shims (environment, fd_write, proc_exit), and componentizing those
     maps them to `wasi:cli/*` and `wasi:io/*` imports, which the host
     refuses: a component imports the world's own interfaces and no wasi
     at all (tehas-factory#4352).
   - The standard library is built from source with the nightly
   `-Z build-std`, so it carries exactly the core this world needs: the
     bytes import no wasi at all. Nightly is what offers `-Z build-std`,
     which is why the pin is a nightly and not a stable one.

2. `src/` builds as one crate, of one shape, against the world in `wit/`:
   the crate declares no feature, and `tehas-core` depends on nothing it
   does not use. The pure core links nothing; `wit_shell` is the one
   module that calls the world's `http`, `log` and `blobs` imports and the
   one answerer of `transport::Transport`, whose request and answer are
   the world's own types; `adapter_export` exports the
   world's `site` and `credential`, and answers every port method
   through one funnel that reads only the committed mapping (10.2: an
   operation not served answers as the trait says,
   `Refused(Unsupported)`). Two crates the
   adapter's core names are the factory's workspace crates and are not
   published, so they are vendored under `crates/`: `tehas-ports` whole
   and byte for byte from tehas-factory `console/ports` (its `src/` and
   `Cargo.toml`), and `tehas-core` as the one file this crate calls
   (the sum). Both come from the factory, and the world with them, at
   the revision `crates/PROVENANCE` names. The
   exact factory revision each crate was copied at is data, not prose:
   it lives in `crates/PROVENANCE`, beside the crates, the file that
   names each vendored crate's source and rev, read by the manifest
   test. `bin/build` copies it to `dist/PROVENANCE`, where the package
   index holds it. It lives beside the crates because it describes them,
   and a vendoring change touches both in one commit.

   `crates/factory.sha256` lists the sha256 of every copied file, of
   `wit/` and of the two crates, and `tests/test_factory_copies.py`
   refuses a copy that changed, was added or is missing. The two glue
   files of `tehas-core`, its manifest and its header, are ours and not
   listed. A commit that moves the copies takes each file, the schema
   too, from one commit on the factory's `main` or a `vX.Y` branch and
   names that commit in both rows of `crates/PROVENANCE`. The schema's own
   step is in `schema/README.md`, and `schema/` is one of the gates, so a
   change of it needs its approval. Then one command writes the list
   again:

   ```
   python3 -I tools/factory_copies.py
   ```

   Some tests carry the world or the names of its files by hand, and move
   with them: `WORLD` in `tests/test_manifest.py`, the versions written
   out in `tests/test_package.py`, and the names of the `wit/` files in
   `tests/test_factory_copies.py`.

   The list does not say where a file came from.
   `python3 -I tools/host_check.py --copies-only` does: it fetches the
   factory at the commit `crates/PROVENANCE` names, compiles nothing, and
   stops at a commit that is on neither the factory's `main` nor a `vX.Y`
   branch of it, at a link, and at a copy, the schema's too, that is not
   byte for byte the factory's. Without the flag it goes on to load the
   route table and the diff through the factory's host, which it builds.
   No workflow runs either, so run them by hand on every commit that
   moves the copies.

   The release profile aborts on a panic (`panic = "immediate-abort"`,
   which is why the manifest opens with its cargo-features line) and
   links without `lto`: the call edge from the funnel to the shell must
   survive as written, and the funnel's liveness is held by a fact, not
   a mood (the export registers the shell's answerer by name where the
   host always calls, the realms), so the `http.request` import is in
   the bytes whatever the optimiser makes of an empty readable set.

3. Build (from the repository root):

   ```
   cargo build --release --target wasm32-wasip2 -Z build-std
   ```

   The result is `target/wasm32-wasip2/release/github_adapter.wasm`:
   for this target the component is cargo's own (rustc writes the
   core and componentizes it against the world wit-bindgen embedded).
   `bin/build` runs this step offline (`--frozen`) and copies the result
   to `dist/wasm/adapter.wasm`.

4. Read it back with the pinned reader (`cargo install wasm-tools
   --version 1.264.0 --locked`; the build used 1.264.0):

   ```
   wasm-tools component wit dist/wasm/adapter.wasm
   ```

   The world it prints is `import tehas:adapter/outcome@3.1.0`,
   `import tehas:adapter/http@3.1.0`, `import tehas:adapter/log@3.1.0`,
   `import tehas:adapter/blobs@3.1.0`, `export tehas:adapter/site@3.1.0`
   and `export tehas:adapter/credential@3.1.0`: the world's four imports
   and its two exports, and no wasi import at all.
   `tests/test_package.py` holds these names to the component `bin/build`
   wrote.

5. The mapping is not built: it is the plugin's own table, tracked in
   `src/routes.json`, where the component compiles it in, and the
   manifest test pins its sha256. It began as the factory's bytes and
   departs from them where it names its methods, and the factory's copy
   moves with it.
   In the package they sit at `dist/routes.json`, where the factory's
   check reads them.

6. The bytes are held to the factory's world in two ways. The pinned
   reader checks every type and function of the component against it,
   from a factory checkout:

   ```
   wasm-tools component targets <factory>/api/adapter dist/wasm/adapter.wasm --world adapter
   ```

   It exits 0 when the component is of the world, and names the first
   missing or mismatched export when it is not. The factory's own task,
   `cargo xtask adapter-component --root <factory> --component
   dist/wasm/adapter.wasm`, runs the loader's import check
   (tehas-app/tehas-factory#4352): it allows `outcome`, `http`, `log`
   and `blobs` alone, needs `http` and refuses any wasi import. It asks
   exactly the world's exports, `site` and `credential`, and holds the
   functions and types of each import and export to the world's. A
   component of the world's older minor, 3.0.0, is held to the world as
   3.0.0 gave it, and passes. What is proven
   here as well: two clean builds of the same pin compare byte for
   byte, give the same archive and the same package digest, and the
   read back of step 4 shows the four imports, the two exports and no
   wasi. The `check` workflow's `package` job holds the lot: it runs
   `bin/build` twice offline and compares the two out-dirs with `diff -r`,
   and reads the imports back with the pinned reader, failing on any
   import the world of `wit/` does not name, a wasi one above all.

## The one command and the release package

`bin/build <tag> <out-dir>` is the repository's one build command
(plugin standard std4 section 3), and the release workflow's job `build`
runs it on the tagged commit. It runs steps 1 to 4 offline: `cargo build --frozen`
with the pinned toolchain, the crates from the lockfile out of cargo's
cache (filled beforehand by `cargo fetch --locked`, for the crates the
host's build step needs, and `cargo fetch --locked -Z build-std --target
wasm32-wasip2`, which fetches the standard library's crates too) and the
two vendored crates under `crates/`. It writes the machine's own
locations into the bytes as fixed words (cargo's home as `/cargo`, the
toolchain's sources as `/rustc`, the checkout as `/build`), so a build
on any host gives the same bytes, and the bytes differ from a plain
step 3 build on purpose. It writes `dist/` afresh: the
component, then the three data files copied from their tracked homes.
Then it packs. It refuses a tree whose manifest, skill files or data
differ from the commit.

The packer is `tools/pack.py`, standard library only. It writes
`<name>-<tag>.plugin.tgz` (section 3a): `tehas-plugin.json`, `dist/`
whole, the skill files the manifest names (none today), and the index
`tehas-package.sha256`, which lists every other file with its sha256.
It prints the package digest, the sha256 of the index. The archive is
written the same way every time, so two builds of one commit give the
same archive and the same digest; `tests/test_package.py` holds every
rule, and reads the `dist/` that `bin/build` wrote when there is one.

## What the component answers today

The five read realms open their handles at the opening, identity,
tickets, the code host, the blueprints and the board, and reads on a
handle answer through the one funnel. The reads that answer are the two
rest reads the committed mapping holds, `tickets.notes` and
`code_host.releases`, and thirty one graphql reads through the persisted
operations (registered with the caller work,
tehas-app/tehas-factory#3325, and the reader rounds since, realm by
realm): the identity viewer `Viewer`; the ten code host reads `Branch`,
`OneTag`, `Tags` (whole), `BranchChecks` (of a branch), `BoardMoreFiles`
(a change's files), the changes the filter takes on `PullsList`, on
`PullsListViewer` (of the handle's own author) and on `PullsByNumber`
and `PullsByNumberViewer` (of numbers), the author, closing blueprints
and times filtered by the component from a whole page alone, and
`PullEvents` (a change's timeline); the twelve ticket reads
`IssueEvents`, `IssueBlockersCounted`, `IssuePartsCounted`, `SearchIssues` (the recent
list and the search), `ClosedSince`, `IssueTypes`, `LabelsWithIds`,
`IssueList`, `SearchCount` and `IssuesWithClosers` (the aliased closers
and the batch digests); the four blueprint reads, the search on
`SearchIssues` and the body edits on `BodiesHistory`; and the four board
reads `OpenWorkCounted` (the queue page), `ItemsWithState` (the aliased
blockers), `BoardPulls` (the open changes, and their siblings from a
whole list alone) and `BoardPullsFiles` (the open changes with each
one's files). World 3.1.0 added three: `PartsSince` (since when each of
ten tickets is a part of its parent), `WorkItemsCounted` (three tickets whole
in one question) and the names of the labels, on `LabelsWithIds`. A ticket's
move into the project is a kind of its history too, on documents of their
own (`IssueEventsMoved`, `IssueEventsLastMoved` and four of the open
work), asked only where the caller names that kind. Six reads that registered before answer
`Refused(Unsupported)` until the factory's documents can answer them
whole: the edits of a note and of a comment, one and several (the
documents that asked these edits by the comments' global node ids have
left the list; the list's edit document now asks an issue or a change by
number and is not yet wired into these reads), the checks at a commit
(`BranchChecks` asks a ref by name and requires a check name), the facts
(`Repository` selects the id and the name alone) and the recent tags
(`Tags` lists refs by name, not by time).

Each entry names its route in `routes.json`, its instance words the host
fills, its listed query keys and the caller's arguments, the request is
built by `routes::request` and carried by the one `http.request`, and
the answer reads by the status table and the error table; the 2xx arm
reads into the ports' value by the typed reader of the module the
registration names (`reads_rest.rs` for the rest answers,
`reads_graphql.rs` for the graphql ones), or into the ports' unread
word: `Unread(Cut)` where more pages follow or the list is longer than
the caller's bound, `Unread(Inconsistent)` where a count disagrees with
the nodes given or a keyed read's answer names another number or name
than the one asked, and `Unread(Malformed)` only for an answer that does
not parse as its document, more nodes than its `first` among them, and
for a batch answer that names a key not asked, names one twice, leaves
an asked one out or answers a key at another alias than the one it was
asked at. A filtered read refuses, `Refused(Unsupported)`, a filter or
an ask its document cannot express, and a read of a window refuses the
window last, before any request: the changes, the board's open work and
open changes, and the branch checks of no check name among them. The
closed-since read keeps the tickets closed at or after its time, the
document's `since` taking a ticket updated since. A single keyed read
answers `NotFound` where the site's NOT_FOUND error, scoped to its asked
field, vouches for the null there. Those keyed by a number (the history,
the blockers, the parts, the changed files, the activity, the body
edits) check the key before any request, as a batch read checks each
key: a ticket named by its key text is `Refused(Unsupported)` and a
number that breaks the mapping's number rule `Refused(Invalid)`,
recorded; the notes answer a ticket named by its key text
`Refused(Invalid)`, recorded. An answer of an issue or a pull request of
another number than the one asked is `Unread(Inconsistent)`, recorded.
The changed files read checks its key alone: its document selects no
number of its change. It reads every page of 100 files, and so does the
read of a change whole, up to a bound: GitHub lists at most 3000 files of
a pull request, so a list that is that long may hide the rest of it, and
a change of 3000 files or more is `Unread(Cut)`, as one of more files
than the caller's own bound is, never a part of the list. The reads
keyed by a ref's name (the tag resolve, the branch and the branch
checks) check the name before any request, by the mapping's rule for the
document's `ref` argument, which the host fills with the name under
`refs/tags/` or `refs/heads/`: a name whose
ref breaks it is `Refused(Invalid)`, recorded; and an answer of a ref of
another name than the one asked, even one that differs in case alone, is
`Unread(Inconsistent)`, recorded. The hold comes first: no word that
another item's own nodes give (a page cut, a count that disagrees, a
node that does not read) answers for the item asked. A link read from
the site keeps the world's web link rule, or its item is
`Unread(Malformed)`. A batch read answers each asked key once, in the
order asked, a number the site holds not as `NotFound` alone. A
repository null that a NOT_FOUND scoped to the repository vouches for,
and a status 404 or 410, fail the read `NotFound`, recorded once: the
reads that answer a list give it to every key asked, and the together
read of body edits fails, as it fails on all that names no one number.
The graphql reads ask through the persisted operations: the body names
the operation, never the document text (the factory's decision 196), and
gives no variable: the host fills the owner and the name from the
instance and every other variable from the port call in flight, and a
mapping whose graphql routes do not keep those words does not load. The
history (`IssueEvents`) rests on one such host duty: the host fills the
document's `$types` from the call's `only` with the factory port's kind
table. The component maps the same table (`HISTORY_TYPES` in
`reads_graphql.rs`) to refuse an `only` no item type gives and to keep
the events of the kinds asked; it sends no `$types` of its own, so no
law reads a sent `$types`. An operation the corpus does not hold builds
nothing, before any request. Every operation outside them, read or
write, arrives as the ports' `Refused(Unsupported)`, and words a request
cannot be built from never reach the host: fail closed, never sent. The
three web words (`cite`, `link`, `new_ticket_link`) are not calls and
answer as unwired: an empty cite, no link, and for the new ticket link a
reserved link (`https://adapter.invalid/`, RFC 6761) that keeps the web
link rule and opens nothing, answered because the component knows no
owner or name to build the site's page from.

The `runs` handle opens and answers its two reads
(`src/reads_runs.rs`): the newest runs a filter takes, and one run by
its number. GitHub narrows a list by commit and branch; the component
narrows it by the workflow's name, over at most ten pages of a hundred
runs. `more` is told by GitHub's count and by one match more than was
asked, and what those pages do not settle is `Unread(Inconsistent)`; a
list by branch or commit that has read a thousand runs is never told as
whole. A run's answer gives the bare name of its ref. Where its event
does not say whether that is a branch or a tag, the project's refs are
asked by that name, for twenty names at most: a tag's run is of no
branch, and a name both a branch and a tag have is
`Unread(Inconsistent)`. A run of a tag deleted since reads as a run of a
branch of that name: GitHub gives nothing that tells it. A run of a
fork's pull request, and one that names a pull request's own ref
(`refs/pull/N/head`), is of no branch of this project, and the filter by
branch does not take it.

The newest run of a branch is not a verdict on the branch. A comment or
an issue by an outsider can start a run of the default branch. Who may
push can tag a commit with the branch's name and delete the tag once it
has run. The name of a workflow is text its author chose, an outsider
for a fork's run. Who decides by a run names the workflow and compares
the run's commit with the branch's tip; a merge goes by the checks of
the head.

The three write realms, the tickets writes, the blueprint writes and
the code host writes, open and serve the writes the methods map lists, except those
`tests/replay/NOT_SERVED.md` names, each call held to its method's
count of writes. A write the component
does not serve in this release answers `Refused(Unsupported)` with no
request; `tests/replay/NOT_SERVED.md` names each one. So does the
one method world 3.1.0 added that is not served yet
(tehas-app/tehas-plugin-github#372): the code host writes' `set-draft`.
The `untold` of a blueprints and of a code host handle
names nothing for the factory's own account, by its own token or a given
one, and for every other actor both words the world has.
The two reads that world added to the code host answer. `diff` is a sink
on the path of the pull request's own read, told apart from it by the
call in flight and the row's `accept`; GitHub's 406 for a diff past its
own bounds is no diff, and the host reads it as `Unread(Malformed)`.
`merge-ways` reads
three settings off the repository's read, and an answer that lacks any
of them is `Refused(Unsupported)`: GitHub leaves them out for an account
that may not see them. The tickets' `label-names` is for display: it
names every label that keeps the rule of a label's name and counts the
others by their reason, whole or not at all. `parts-since` and
`work-items` take up to ten tickets in one call and give each key its own
answer, in the order asked: what GitHub refuses of one ticket is that
key's alone. `parts-since` asks them in one question, and what fails it
is every key's. It asks for the newest link and the newest move of each,
with their counts: one GitHub counts and does not show makes that ticket
`Unread(Cut)`. A link or a move that GitHub neither shows nor counts is not
seen, and the time is then that of the link before it. `work-items` asks
three to a question, for tehas sends a stored question of 20480 bytes at
most, its variables included. Where the answer for three is too large, it
asks each of them alone, after the questions of the others: ten tickets
take thirteen questions at most, of the 99 requests the component sends in
one call. A ticket too large alone is `Unread(TooLarge)` for its own key.
An answer that does not read is the word of its question's keys; any other
failure of a question ends the call, and is the word of every key not read
whole yet. `work-items` reads a ticket on from its own documents where the
one answer does not hold its history or its notes whole; a ticket the call
has no request left for is `Unread(Cut)`. The tickets are held to the room
of one answer to tehas, 16,000,000 bytes: the greatest is `Unread(Cut)`
first, for its own key. `work-items` applies neither the filter nor the
control of the ask.
The links of a change past the fifty its list gives are asked for once
everything else is read, five questions to a call at most, with those for a
single change by its number that are named below, and none after eight
requests. A change that is still not whole is left out where it comes
from a fork, and its ticket says that there are more, unless open changes
alone are asked for; one whose branch is in the repository makes the ticket
`Unread(Cut)`, that ticket alone.
The changes of a ticket past the page its list gives are read before those
links (`src/ticket_closers.rs`): from the open changes of the project,
fourteen pages with the pages of the tickets and ten at most, by number for
one of the repository that the page left out, or from the ticket's own
pages, five questions to a call at most, where merged ones are asked for and
the count does not add up. A ticket that is not certain then is
`Unread(Cut)`. The five for links are shared: where the open changes and
those by number took them, a ticket whose own change has more than fifty
links is `Unread(Cut)` too.
A document keeps its name only with its text: `tests/operations/released.json`
holds the names and the sums of the last release, and a changed text
takes a new name, for a gateway knows a document by both. A document that no
read asks any more stays in the package for the same reason. A host that has
no route for one of the documents added since answers it
`Refused(Unsupported)`, never an empty list.
The writes' `merge-as` is served, but it deletes no
branch: asked to drop the head, it merges and names the branch as still
there. It is held to the branch the caller names as the base: the read
before the merge compares the head, then the base, and a change that
merges, or was merged, into another branch is `Conflict(Changed)` with
nothing merged. GitHub's merge can be held to the head and to no base, so
a base changed between that read and the merge is not excluded. A merge
whose answer was lost, and whose pull request is then found merged into
another branch, is a write that may be made, never a conflict. Its
subject goes as the `commit_title` of `merge`'s one `PUT`.
GitHub's description of that route calls `commit_title` the title for
the automatic commit message and `commit_message` extra detail to append
to it; it does not say what the commit's body is when a title comes with
no message. The component sends no `commit_message`, so the body stays
GitHub's own: of a squash it may hold the messages of the commits
squashed, whoever wrote them, and the subject does not take their place.
A subject is sent as given, an outer space with it; one that is empty or
only spaces, or holds a line end, another control character or a mark
that turns the direction of the text, is `Refused(Invalid)` with no
request. The words of a subject are not judged: GitHub closes the issues
its words name (`closes #5`) once the commit is on the default branch,
so a caller does not pass on a title an outsider wrote without reading
it. The site's
`meter` has no row; `mark_name` answers the closed set from the
committed word table (`src/table.rs`), and `marker_text` answers the
words the component writes for a marker, the empty word only for one
the table cannot write. The `blobs` import is asked for the
files of a proposed change alone.

A write whose answer was lost may be made, or may still land. The
component sends it once. Where one read can find it, the component reads
once, right after: found, the write is done; not found, it stays
`Unavailable` with `sent: Maybe`, and never becomes `sent: No`. GitHub may
make such a write a little later, or show it a little later, and it
promises no time for either. The manifest states the time this plugin
gives it, `adapter.settle_seconds`, 60: the number is ours, with a margin,
and measured by nobody. The host takes a write as not made only after a
whole read that began later than that. Past a write that stays unsettled
the component sends nothing more on the call, and a proposal names the
parts made before it. What GitHub refused is refused, never a write that
may be made.

`since`, on the edit of a ticket, of a blueprint and of its comment, is
held by a read just before the write. GitHub has no conditional write of
an issue or a comment. A change made before that read is
`Conflict(Changed)`, and nothing is sent. A change made between the read
and the `PATCH` is not seen: the `PATCH` replaces the title, the body or
both, whichever it sends, and the answer says that the edit was made.

## The proofs

The pure core carries Kani proofs (repository conventions std4 section
7), in `#[cfg(kani)]` modules at the end of the module each proves:
`transport` (the host's error table), `routes` (some of the value
checks, the write cap and the query keys), `status` (that the table
answers every status and refuses nothing raw, that each of its rows
holds, and that a spent never guesses its time; the three harnesses
stand the header reading in by a freely chosen value of the range the
reader's exhaustive test bounds it to, so each proof stays small and
the two together cover every header list) and `adapter_export` (the
funnel's one send and its refusal). `corpus` carried a proof that the
corpus is empty; the corpus of the caller work holds the persisted
documents now, so that proof left with the code it proved, and the
reading and validation of the list carries no proof yet: the solver
cannot finish a harness over the compiled-in file (the same account as
the request builder, docs/architecture.md, section 8). The header
reader carries no harness in the counted run: its own harness, kept
in the tree, needs a heap-free form of the reader to fit, as the
solver ran past the 24 GiB memory cap of a proof run over the
heap-allocated header strings at unwind 30, once over the str reader
and once over the byte reader (docs/architecture.md, section 8); it
sits behind the cfg `kani_reader_heap_free`, which no
proof run sets. The reader is proven instead by the exhaustive cargo
test `the_reader_reads_every_list_of_the_harness_domain`, which lists
all 1641 header lists of the harness's domain and asserts its three
claims. The request builder, `routes::request`, has none yet: Kani
does not finish a harness of it, nor of several value check properties
(docs/architecture.md, section 8). A plain build
does not see them, so the component's bytes and the package digest do
not change with them.

Run them from the repository root:

```
cargo kani -Z stubbing
```

The pinned Kani is 0.68.0 (`cargo install --locked kani-verifier
--version 0.68.0`, then `cargo kani setup`). It builds with its own
nightly, `nightly-2026-08-21`, the one `rust-toolchain.toml` pins, so
the proofs and the component read the same compiler.

`-Z stubbing` lets a proof put a function aside for another, and the
proofs use three. `std::fmt::format` gives an empty message: each
refusal of the core carries a message, no property reads it, and the
formatter's own code is more than the solver can follow. The standard
library's `memchr`, which the searches by a character use, is put
aside for a search one byte at a time with the same answer. The
funnel's two proofs put `routes::request` aside, one for a builder
that builds a request and one for a builder that refuses.

Each harness proves its property for every input within a bound, and
its doc comment says the bound: ASCII texts of a few bytes for the
value checks, up to three writes for the write cap, each any write of
the mapping or one operation that is no write. A failed proof
prints the input that breaks it.

## The recordings and the replay law

GitHub's recorded answers live in `tests/recorded`. They moved here
from the factory's `console/github` byte for byte. `PROVENANCE` beside
them names the source and the factory revision as data, and
`SHA256SUMS` holds each file's digest. Two recordings were left out:
they carry a person's address as author data, and neither is replayed.
`PROVENANCE` names them in its `recorded.left-out` row.
`tests/test_recorded.py` holds the copy: every file is listed and
matches its row, no reason file of the old gh runner came over, and
neither recording left out is in the copy, its sums or the replay law.

`tests/replay.rs` is the replay law. Each exchange of
`tests/replay/exchanges.json` is built by `routes::request` from
`src/routes.json` and checked field by field against the `Outbound` its
recording answers. The fake in `tests/recorded_transport` plays the
host: it fills the template with the call's values and its own owner
and repo, and answers with the recording of that request. A request it
has no recording of fails the test. The tests are not packed, and the
component's bytes do not depend on them.
