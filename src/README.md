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
`http.request` import — is the piece that waits: the shipped
`tehas:adapter@2.0.0` world names no `tehas:adapter/http` yet
(tehas-factory#3323), so the import cannot be written or vetted. Until
it lands, no component exists to vet and `dist/wasm/adapter.wasm` is
absent; `xtask adapter-component` in the factory refuses every
component for exactly that reason and says so.

The build recipe and its toolchain pin are in `BUILD.md`. `dist/`
holds what the host vets and runs, built from here and committed:
`routes.json` is the factory generator's bytes, never a hand copy
(`tests/test_manifest.py` pins its sha256), and `HASHES` holds `dist/`
against a swap.
