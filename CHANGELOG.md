# Changelog

## Unreleased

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
