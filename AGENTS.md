# AGENTS.md

This repository follows tehas-standard v3 (`.tehas/tehas.toml`):
<<<<<<< HEAD
https://github.com/tehas-app/tehas-standard/tree/main/v3. v3 is a draft,
so the link names `main`; it moves to v3's date tag once v3 is stamped.

This repository is the GitHub adapter of tehas, delivered as a blessed
adapter plugin (`kind: "adapter"`, plugin standard v3 section 2a): the one
implementation of the GitHub port, called by the core on its own path,
one WebAssembly component that implements the `tehas:adapter` world. It
holds no adapter code yet. The code lives in tehas-factory's
`console/github` until it moves here in one step (tehas-factory#3326);
until then this repository is the skeleton the code lands in.

## Architecture

The rules in short (coding standard v3; the questions are in
`docs/architecture-review.md`):

- **R1 to R10.** One owner for each piece of knowledge; GitHub's routes,
  fields and statuses known here and nowhere else in tehas; a pure core
  with the effects at the edge; typed seams; deep modules; GitHub's
  failures absorbed here and reported as the port's named outcomes;
  tests at the interface, with fakes; dependencies inward; expand, then
  contract; small steps.
- **R12, typed sources.** Rust under `cargo clippy -- -D warnings`; the
  repository's Python under `mypy --strict`. No escape hatches.
- **R13, a pure core.** Decisions in pure modules; every
  `http.request` call in one shell module.
- **R14, the host's surfaces.** The only way out is `http.request` to the
  origins the manifest and the vetted entry both list; the host holds the
  credential and fills in the target. The manifest is read against the
  host's schema in this repository's own tests.
- **The adapter plugin's rules** (plugin standard v3 sections 2a, 8 and
  13): `kind: "adapter"`, asks `http` and nothing else, no schedule,
  hook, view, tool or gate of its own; one component whose imports are
  exactly the adapter world's; rebuilt from source to the same bytes.

The departures this repository takes (their reasons are in
`docs/architecture.md` section 8):

- No adapter code, no `dist/` and no `routes.json` until the code moves
  here (tehas-factory#3326); the manifest already names
  `dist/wasm/adapter.wasm`.
- The `plugin` job builds nothing and compares no `dist/`;
  `tehas plugin check` is a placeholder (tehas-factory#3301, #3326).
- R11 to R14's checks count only `src/README.md` until the source is
  here (tehas-factory#3326).
- The tests' Python is held by `mypy --strict` in the `types` job, not
  by `py-escape`, which reads `src/` only.
- No check library vendored (`profiles = []`) and no Kani proofs while
  there is no Rust (tehas-factory#3326).
- The `types` and `plugin` jobs, and `bin/verify`, install the pinned
  tools of `tests/requirements.txt` from the package index, by hash;
  nothing else reaches the network.

The architecture test reads `.tehas/architecture.toml`; each count is a
ratchet.

## The gate

```
bin/verify   # the architecture test and its tests, mypy, shellcheck, the manifest test
```

The `check` workflow runs the same steps in its `architecture`, `types`
and `plugin` jobs. Run `bin/verify` before you say a change is done.

## Rules for every change

- **Tests first.** A behaviour change comes with its test, written first,
  at the interface.
- **Reviewed pull requests only.** `main` is the blessed branch: every
  change reaches it through a pull request a person approves, never by a
  direct push (plugin standard v3 section 11).
- **Do not edit your own gates** in a work cycle: `AGENTS.md`,
  `.github/`, `.tehas/`, `scripts/architecture.py`,
  `scripts/architecture_test.py`, `schema/` and `bin/verify`. Say in the
  pull request when one is wrong.
- **No secrets.** No token, key or credential in code, tests, logs or
  issues; the host holds the credential and it never enters the engine.
- **Style.** Prose plain, in short sentences, joined by commas, colons
  and semicolons; commit subjects a plain statement of what changed, with
  no prefix; no tool-generated trailers.
=======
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
>>>>>>> origin/main
