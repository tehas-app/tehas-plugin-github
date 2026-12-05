# AGENTS.md

This repository follows tehas-standard v3 (`.tehas/tehas.toml`):
https://github.com/tehas-app/tehas-standard/tree/v3/v3, the v3 line:
each run of the architecture test resolves its latest stamp. Following
it is not conformance: conformant is a label the references grant in a
clean round, shown by a date tag. The plugin standard (`plugins.md`) is
part of v3 and normative for the adapter plugin this repository holds.

## The repository

The landing repository for the GitHub adapter plugin (`kind: "adapter"`).
Nothing is built here yet: the README says what lands first and which
parts of the plugin standard the plugin meets.

- `main` is the blessed branch (plugin standard §11): every change lands
  by a reviewed pull request, never by a direct push.
- When code lands, add the checks v3 requires for it to
  `.tehas/architecture.toml` (the architecture test names any that is
  missing), at today's count, with a why for a count above 0.
- `scripts/architecture.py` is tehas-standard's, pinned by sha256 in
  `.tehas/tehas.toml`; take a new one with tehas-standard's
  `tools/dot_tehas.py sync`, never by hand.
- Check before you push: `python3 -I scripts/architecture.py`.
- Plain, short sentences; no em dashes.
