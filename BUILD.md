# Building the component

The component builds here, reproducibly, and nowhere else (plugin
specification 10.10; the factory's `xtask adapter-component` only
checks it). It is **blocked today**, on one named thing: the shipped
`tehas:adapter@2.0.0` world (`wit/adapter.wit`, byte-copy of
tehas-factory `api/adapter/adapter.wit`) names no
`tehas:adapter/http` import, so the adapter's one way out does not
exist to compile against. tehas-factory#3323 adds it; the factory's
xtask refuses every component until then, and no `dist/wasm/adapter.wasm`
is published meanwhile. This file says what the build will be when the
world carries it.

## The recipe

1. Toolchain: one exact rustup pin in `rust-toolchain.toml` at the
   commit that first builds (exact, because "the same bytes" needs one
   compiler, not a major); the `wasm32-wasip1` target with its
   `std`; no other target, no features beyond what `src/` names.
2. `src/` builds as one crate against `wit/adapter.wit`: the pure core
   links nothing; the one shell module answers `transport::Transport`
   with the world's `http.request` import and nothing else.
3. `wasm-tools component new` embeds the world's component type; the
   result goes to `dist/wasm/adapter.wasm`, and `dist/HASHES` is
   rewritten from the bytes (`sha256sum`, two spaces, sorted).
4. `dist/routes.json` is never written here: the factory's generator
   owns it (`xtask routes --out`), and the plugin test pins its sha256.
5. Check from the factory clone:
   `cargo run -p tehas-xtask -- adapter-component --dist dist --wit api/adapter/adapter.wit`
   — the imports, the exports, the routes bytes and the hashes, all
   held or refused with its exit code.
