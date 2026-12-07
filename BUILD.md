# Building the component

The component builds here, reproducibly, and nowhere else (plugin
specification 10.10; the factory's `xtask adapter-component` only checks
it). The shipped `tehas:adapter@2.0.0` world (`wit/adapter.wit`,
byte-copy of tehas-factory `api/adapter/adapter.wit`) names its
`tehas:adapter/http` import (tehas-factory#4288), and the first build
has landed: `dist/wasm/adapter.wasm`, with `rust-toolchain.toml` naming
the one compiler that writes it. This file says what that build is.

## The recipe

1. Toolchain: `rust-toolchain.toml` pins `nightly-2026-08-21` exactly,
   with components `rust-src`, `rustfmt` and `clippy`, and the
   `wasm32-wasip2` target. Two things here are worth saying plainly:

   - The target is `wasm32-wasip2`, not `wasm32-wasip1` with its `std`.
     A wasip1 build with `std` imports the `wasi_snapshot_preview1`
     shims (environment, fd_write, proc_exit), and componentizing those
     maps them to `wasi:cli/*` and `wasi:io/*` imports — which the
     factory's check refuses: the component may import the world's two
     interfaces and, at most, `wasi:random/*` and `wasi:clocks/*`.
   - The standard library is built from source with the nightly
   `-Z build-std`, so it carries exactly the core this world needs: the
     bytes import no wasi at all. Nightly is what offers `-Z build-std`,
     which is why the pin is a nightly and not a stable one.

2. `src/` builds as one crate, of one shape, against `wit/adapter.wit`:
   no feature selects another shape. The `component` feature is on by
   default and gates nothing: cargo folds the enabled features, and a
   crate's dependencies, into its symbol names, so it stays, with
   `tehas-core`'s unused line on `tehas-ports`, until the next build of
   new bytes (tehas-factory#3325). The pure core
   links nothing; `wit_shell` is the one module that names the world's
   `tehas:adapter/http` import and the one answerer of
   `transport::Transport`; `adapter_export` exports the world's `site`,
   and answers every port method through one funnel that reads only the
   committed mapping (10.2: an operation not served answers as the
   trait says, `Refused(Unsupported)`). Two crates the adapter's core
   names are the factory's workspace crates and are not published, so
   they are vendored under `crates/`: `tehas-ports` byte-for-byte from
   tehas-factory `console/ports`, and `tehas-core` as the one helper
   this crate calls (the sum). The exact
   factory revision each was copied at is data, not prose: it lives in
   `dist/PROVENANCE`, the file beside `HASHES` that names each vendored
   crate's source and rev, read by the manifest test and held by the
   digest lines.
   The release profile aborts on a panic (`panic = "immediate-abort"`,
   which is why the manifest opens with its cargo-features line) and
   links without `lto`: the call edge from the funnel to the shell must
   survive as written, and the funnel's liveness is held by a fact, not
   a mood — the export registers the shell's answerer by name where the
   host always calls (the realms), so the `http.request` import is in
   the bytes whatever the optimiser makes of an empty readable set.

3. Build (from the repository root):

   ```
   cargo build --release --target wasm32-wasip2 -Z build-std
   ```

   The result is `target/wasm32-wasip2/release/github_adapter.wasm`:
   for this target the component is cargo's own — rustc writes the
   core and componentizes it against the world wit-bindgen embedded.
   Copy it to `dist/wasm/adapter.wasm`.

4. Read it back with the pinned reader (`cargo install wasm-tools
   --version 1.264.0 --locked`; the build used 1.264.0):

   ```
   wasm-tools component wit dist/wasm/adapter.wasm
   ```

   The world it prints is `import tehas:adapter/outcome@2.0.0`,
   `import tehas:adapter/http@2.0.0` and `export tehas:adapter/site@2.0.0`
   — the world's two imports whole and no wasi import at all. The digest
   lines beside the bytes are rewritten from them with `sha256sum`
   (relative names, two spaces, sorted).

5. `dist/routes.json` is never written here: the factory's generator
   owns it (`xtask routes --out`), and the plugin test pins its sha256.

6. Check from the factory clone (its workspace root is `console/`):

   ```
   cd console && cargo run -p tehas-xtask -- adapter-component \
     --dist <abs>/dist --wit <abs>/api/adapter/adapter.wit
   ```

   — the imports, the exports, the routes bytes and the digests, all
   held or refused with its exit code. The check passed at exit 0 for
   the bytes now in `dist/`, and two builds of the same pin compare
   byte for byte.

## What the component answers today

Three realms, in the order the manifest names them. Everything else
arrives as the ports' `Refused(Unsupported)` — no resource opens, no
term answers, no request leaves — because the caller work
(tehas-factory#3325) has not yet registered an operation as readable:
until it names an operation's instance words, query keys and decoder,
the component answers nothing over `http.request`. The three web words
(`cite`, `link`, `new_ticket_link`) are not calls and answer as unwired:
an empty cite, no link, an empty new-ticket page.
