# src/

The adapter's source, the code people read. It moved here from
tehas-factory's `console/github` in one step (tehas-factory#3326): the
pure decision core — `routes.rs` (the port mapping and the one request
builder that fills the host seam), `corpus.rs` and `graphql.rs` (the
persisted operations), `transport.rs` (the typed `HttpRequest` /
`HttpAnswer` seam to the host's `http.request`), and the port
implementations under `port/` — plus the shapes the core answers in.

The native effect modules the built-in adapter still runs (`gh.rs`,
`gh_shim.rs`, `gh_writes.rs`, `curl.rs`, `access.rs`, `shell.rs`, and
`port/anonymous.rs` and `port/site.rs`'s effect paths) travel with this
copy unchanged while the factory's built-in adapter still calls them
(tehas-factory#3327 removes that path). The component's own shell —
one module that answers `transport::Transport` with the world's
`http.request` import — is the piece that waits on the build, not on
the world: the world named its `tehas:adapter/http` import with
tehas-factory#4288, so the shell can be written and vetted now. Until
the first component lands, `dist/wasm/adapter.wasm` is absent and the
factory's `xtask adapter-component` has no bytes of ours to check.

The build recipe and its toolchain pin are in `BUILD.md`. `dist/`
holds what the host vets and runs, built from here and committed:
`routes.json` is the factory generator's bytes, never a hand copy
(`tests/test_manifest.py` pins its sha256), and `HASHES` holds `dist/`
against a swap.
