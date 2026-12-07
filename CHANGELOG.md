# Changelog

## Unreleased

- The `component` feature, which gated nothing, and `tehas-core`'s
  unused dependency on `tehas-ports` are gone, and the component is
  rebuilt without them.
- serde_json moves to 1.0.157 for RUSTSEC-2026-0649, and the component
  is rebuilt with it.
- The crate has one shape, the component. The `native` feature is gone,
  and with it every module only it built: the `gh` and `curl` effect
  code, the shim, the access and shell modules, the runners, the port
  readers over them and their tests, fakes and fixtures (`host/`,
  `tests/label_writes/`), and the two vendored `tehas-core` rules only
  they called. That shape no longer compiled here, nothing in the
  crate called it, and the factory's built-in adapter runs its own
  frozen copy until tehas-factory#3327. The port readers return with
  the caller work (tehas-factory#3325), over the typed `http.request`
  seam.
- The adapter's source moved here from tehas-factory's `console/github`
  in one step (tehas-factory#3326): the pure decision core with the
  port mapping, the request builder and the typed `http.request` seam,
  the port implementations, and the native effect modules that still
  serve the factory's built-in adapter until tehas-factory#3327. The
  manifest follows spec 2.0.0-r13 and serves the three realms of 10.1:
  `code-host`, `issues` and `tickets`. `dist/routes.json` carries the
  factory generator's bytes, pinned by sha256 in the tests, with
  `dist/HASHES` holding `dist/` against a swap; `wit/adapter.wit` is
  the world's byte copy. The component itself, and its exact toolchain
  pin, wait on the world's `tehas:adapter/http` import
  (tehas-factory#3323): `BUILD.md` says what the build will be, and the factory's
  `xtask adapter-component` refuses every component meanwhile.
- The repository follows tehas-standard v3: the pointer
  `.tehas/tehas.toml` at `v3`, the canonical architecture script and its
  tests vendored and pinned by sha256, `.tehas/architecture.toml` with
  the checks v3 requires, and `AGENTS.md` naming the standard first.
- `tehas-plugin.json` declares the GitHub adapter as an adapter plugin
  of plugin version 2: one component implementing
  `tehas:adapter@2.0.0`, asking `http` alone, with its origins and ports.
- Tests first: the manifest is read against tehas's manifest schema,
  copied byte for byte and pinned, and against the plugin standard's
  rules for an adapter.
- The `check` workflow (`architecture`, `types`, `plugin`), the `zizmor`
  workflow and `bin/verify`.
- `docs/`: the architecture description, the first decision record, and
  the review questions and the rubric from the standard.
- No adapter code yet: it moves here with tehas-factory#3326.
