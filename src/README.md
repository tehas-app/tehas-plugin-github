# src/

The adapter's source, the code people read. It moved here from
tehas-factory's `console/github` in one step (tehas-factory#3326), and
the crate has one shape, the component: the pure decision core,
`routes.rs` (the port mapping and the one request builder that fills
the host seam), `corpus.rs` (the persisted operations, read from the
same bytes `bin/build` ships as `dist/operations.json`) and the two
reader modules (`reads_rest.rs` and `reads_graphql.rs`, each typed
reader decoding one served read's 2xx answer into the ports' value and
answering nothing for a body that does not read);
`status.rs` (the one status table: what an answer of each status reads
as in the ports' named outcomes, and the pool word of a route);
`table.rs` (the word table: the closed set's twenty words, their GitHub
labels, and the rule a project's mark name keeps);
`transport.rs` (the typed seam to the host's `http.request`: the world's
own `Outbound`, `Answer` and `Error`, and the one table from the host's
errors to the ports' outcomes); `bindings.rs`, the world's types and
the ports' outcome in the world's words, which the core, the seam, the
shell and the export share; `wit_shell.rs`, the one module that answers
`transport::Transport` with the world's `http.request` import; and
`adapter_export.rs`, the export of the world's `site`, whose handles
tally the outcomes their calls met and drain them through
`take_reports`. No module of the
core takes anything from the shell.

The native shape that came with the move, the built-in adapter's `gh`
and `curl` effect code, the shim, the runners and the port readers
over them, is gone: nothing here called it, and the factory's own copy
is deleted too (tehas-factory#3327).
The served reads of the caller work (tehas-factory#3325) answer over
`transport::Transport`; the readers of their answers return the same
way. What answers today: every read the world names, each whole or
refused, nothing made up. `SERVED_READS` in `adapter_export.rs` names
each with the operation it asks, and `tests/replay/NOT_SERVED.md` names
the filters and asks that are refused. The component built from here,
`dist/wasm/adapter.wasm`, has the world's four imports, `outcome`, `http`, `log` and `blobs`, its two exports, `site`
and `credential`, and no wasi, as `wasm-tools component wit` reads them
back.

`routes.json` here is this repository's own route table
(`tests/test_manifest.py` pins its sha256). It began as the factory's
bytes and departs from them in two places. The plugin's own table names
its methods: a `methods` map gives each port method the plugin serves
its credential, its writes and the routes it may send, and a write its
intent, beside the rest routes those methods send, each under
`/repos/{owner}/{repo}` of the instance (`tests/test_methods.py` holds
them to the host's schema and the gate's rules). The component reads
each method's writes as the cap the writer of its calls holds: a write
past it is refused before it is sent. And on every persisted
graphql route the variable `name`, the repository's name, is an
instance word beside `owner`, so the host fills both from the instance
(the ruling of 2026-12-09 on tehas-factory#3326). Every other variable
of a graphql route stays an argument word, which the host fills from
the typed arguments of the port call in flight; the component gives no
variable of its own, and refuses at load a mapping that breaks these
words. The factory's copy moves with these bytes. The component
compiles it in, and `bin/build` copies it to `dist/routes.json`.
`operations.json` beside it is likewise the factory's bytes, the copy
of its query corpus that `tests/operations/PROVENANCE` pins by
revision and sha256; the component compiles it in, and `bin/build`
copies it to `dist/operations.json`, where the factory reads it from
the released package alone. The build recipe and its toolchain pin
are in `BUILD.md`. `dist/` is built by `bin/build`, never tracked: it
holds what the host vets and runs, the component and `routes.json`
and `operations.json` among it, and the release package carries it
with the index `tehas-package.sha256`.
