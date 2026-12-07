# src/

The adapter's source, the code people read. It moved here from
tehas-factory's `console/github` in one step (tehas-factory#3326), and
the crate has one shape, the component: the pure decision core,
`routes.rs` (the port mapping and the one request builder that fills
the host seam) and `corpus.rs` (the persisted operations);
`transport.rs` (the typed `HttpRequest` / `HttpAnswer` seam to the
host's `http.request`); `wit_shell.rs`, the one module that answers
`transport::Transport` with the world's `http.request` import; and
`adapter_export.rs`, the export of the world's `site`.

The native shape that came with the move, the built-in adapter's `gh`
and `curl` effect code, the shim, the runners and the port readers
over them, is gone: nothing here called it, and the factory's built-in
adapter runs its own frozen copy until tehas-factory#3327 deletes it.
The port readers return with the caller work (tehas-factory#3325),
written over `transport::Transport`. `dist/wasm/adapter.wasm` holds the
component's bytes, the world's two imports and its `site` export whole
and no wasi among them, and the factory's `xtask adapter-component`
checks them.

The build recipe and its toolchain pin are in `BUILD.md`. `dist/`
holds what the host vets and runs, built from here and committed:
`routes.json` is the factory generator's bytes, never a hand copy
(`tests/test_manifest.py` pins its sha256), and `HASHES` holds `dist/`
against a swap.
