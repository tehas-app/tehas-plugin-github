# AGENTS.md

This repository follows tehas-standard std4 (`.tehas/tehas.toml`):
https://github.com/tehas-app/tehas-standard/tree/std4/std4

This repository is the GitHub adapter of tehas, delivered as a blessed
adapter plugin (`kind: "adapter"`, plugin standard std4 section 2a): the one
implementation of the GitHub port, called by the core on its own path,
one WebAssembly component that implements the `tehas:adapter` world. The
adapter's source moved here in one step (tehas-factory#3326); this
repository owns the component, its build and its docs, and the factory
holds no copy of the code any more (tehas-factory#3327). `wit/` carries
the world as byte copies of the factory's `adapter.wit`,
`credential.wit`, `http.wit`, `log.wit` and `blobs.wit`, with the frozen
`http` import of tehas-factory#4335. Of the operations the world added
since, `diff`, `merge-ways`, `merge-as`, `untold`, `label-names`,
`parts-since`, `work-items` and the `runs` port are served; `merge-as`
deletes no branch yet, and `set-draft` answers `Refused(Unsupported)`
until tehas-app/tehas-plugin-github#372. The
component is built here from `src/` by the one build command,
`bin/build`, to the recipe in `BUILD.md`. `dist/` is
built, never tracked: the release workflow runs `bin/build` on the
tagged commit in one job, and in another attests and ships the release
package, `<name>-<tag>.plugin.tgz`, whose index `tehas-package.sha256`
holds every file it carries.
The crate has one shape, the component; no feature selects another, and
the built-in adapter's `gh` and `curl` code is not here.

## Architecture

The rules in short (coding standard std4; the questions are in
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
- **The adapter plugin's rules** (plugin standard std4 sections 2a, 8 and
  13): `kind: "adapter"`, asks `http` and nothing else, no schedule,
  hook, view, tool or gate of its own; one component that imports only
  the adapter world's interfaces, `http` among them, and no wasi;
  rebuilt from source to the same bytes.

The departures this repository takes (their reasons are in
`docs/architecture.md` section 8):

- `tehas plugin check` is a placeholder (tehas-factory#3301).
- The tests' Python is held by `mypy --strict` in the `types` job, not
  by `py-escape`, which reads `src/` only.
- The release workflow builds and packs in one job, and attests and
  publishes in another job of the same run, which runs nothing that the
  build made, where plugin standard std4 section 3a checks for one job.
  The provenance names the repository, the tagged commit, the workflow
  and the package's sha256, and no job.
- No check library vendored (`profiles = []`); it joins with the caller
  work (tehas-factory#3325).
- The request builder, `routes::request`, and several properties of
  the value checks carry no Kani proof yet: the solver does not finish
  them (#6; docs/architecture.md, section 8). The proofs that do run
  are listed in BUILD.md, The proofs.
- The `types`, `plugin` and `package` jobs, and `bin/verify`, install
  the pinned tools of `tests/requirements.txt` from the package index,
  by hash. The `types` and `package` jobs and the release workflow
  install the pinned toolchain and fetch the locked crates, and clippy
  and the build run offline; the release workflow installs no Python
  tools. The two
  `proofs` jobs install the pinned Kani, its bundle checked by sha256,
  and fetch the locked crates, and the proofs run offline. Past its
  checkout, the release workflow makes seven calls of its own: it
  fetches every branch from GitHub to check the tag is on `main`, or an
  alpha, a beta or a patch of an older minor on the branch of its version,
  first and again before it publishes, asks GitHub who may push such a tag
  and which releases are published, and for the tag's commit right before it
  attests and once more right before it publishes, hands the package from the job that builds it to the job
  that releases it through the run's artifact service, asks GitHub
  whether a release of the tag exists, signs the build provenance with
  Sigstore's public instance and stores it with GitHub, and creates the
  release on GitHub with its one asset. The `package` job also
  downloads the pinned wasm-tools from its own release on GitHub, the
  archive checked by sha256, before the offline build, to read the component's imports back. On a pull
  request and on a push the `package` job also hands the package it
  built, with its sum, to the run's artifact service, where it is kept
  seven days under a name that says it is no release; the release's own
  call of that job uploads nothing. The types job and bin/verify also fetch, over https only and each held to
  its pinned sha256 by tools/api_check.py, GitHub's REST description
  (github/rest-api-description at a pinned commit) and GraphQL schema
  (github/docs at a pinned commit). Nothing else reaches the network.

The architecture test reads `.tehas/architecture.toml`; each count is a
ratchet.

## The gate

```
bin/verify   # the architecture test and its tests, mypy, shellcheck, the manifest and package tests
bin/build <tag> <out-dir>   # the component, dist/ and the release package
cargo kani -Z stubbing      # every proof of the #[cfg(kani)] modules (BUILD.md, The proofs)
```

The `check` workflow runs the same steps in its `architecture`, `types`
and `plugin` jobs, and its `package` job runs `bin/build` and the tests
over the `dist/` it wrote. Its `proofs` job runs `cargo kani` last, only
on a push to a branch the workflow names, and the release workflow runs
it again before a final and before a release candidate; only an alpha or a beta goes
without it (repository conventions std4 section 7), and a tag that is
not clearly one of those needs it. Run `bin/verify` before you say a
change is done.

## The tag of a release

An admin of the repository pushes the tag: `vX.Y.Z`, or with `-alpha.N`,
`-beta.N` or `-rc.N` behind it; a tag of another shape is refused. An rc and a
final stand on `main`. An alpha or a beta may stand on its minor's branch,
`vX.Y`, and `v22_riphub` for 2.0, and so may the rc and the final of a patch,
once `main` holds a tag of a later minor, an alpha too, and the patch holds the
last published final of its own minor. No tag stands on a commit that holds a
tag of a later minor. Keep the branch until the release is out: without it the
tag is refused. A final is the latest release unless a higher one is published.
Each job of a release checks that it works on the tagged commit.

**Before you approve a release run**, look yourself; green jobs do not show this:
the run is of the workflow `release`; its commit is the one meant to be tagged;
in your own clone, after a fetch, that commit is on `origin/main`, or on
`origin/vX.Y` (`origin/v22_riphub` for 2.0) for an alpha, a beta or a patch of
an older minor; `.github/workflows/release.yml` of that commit is the one you know; you read
`git log <last final>..<commit>`, and every commit in it came by a pull request
you know; the attempt is 1, or you know why not.

Before you approve a patch from `vX.Y`: the branch and the `v*` tags are
protected, and you read `git log <last final>..<commit>`; every commit in it
came by a pull request you know.

## A release that stopped

Run the failed job again, not the tag: a tag is never moved. `release` takes
the package that `build` gave in the same run, which is kept for seven days;
after that run every job again, and the same commit gives the same bytes.

Look at the tag's page first:

- The release stands with its one file: it is done, though the job is red.
  Nothing is run again.
- A draft was left: a person deletes it, then the job is run again. The
  workflow counts a draft as a release and stops.
- Nothing stands there, though the package is attested: that names its commit
  and does no harm. If the tag names another commit now, make no release of it:
  the next version is the way on.
- Nothing stands there: run the job again. That is so too when `gh` lost the
  answer to its last call and took the release it had made away; the job
  brings the same bytes again.

A release that is published is never replaced; what is wrong in it is cured
in the next version.

## Rules for every change

- **Tests first.** A behaviour change comes with its test, written first,
  at the interface.
- **Reviewed pull requests only.** `main` is the blessed branch: every
  change reaches it through a pull request a person approves, never by a
  direct push (plugin standard std4 section 11).
- **Do not edit your own gates** in a work cycle: `AGENTS.md`,
  `.github/` (the release workflow among them), `.tehas/`,
  `scripts/architecture.py`, `scripts/architecture_test.py`, `schema/`
  and `bin/verify`. Say in the pull request when one is wrong.
- **The changelog.** A change people notice gets an entry, but not in
  `CHANGELOG.md`, where two open pull requests conflict. Add
  `changelog.d/<issue>.md`, or with no issue the branch's name with each `/`
  a `-`, under `### Changes` or `### Known issues`, as in tehas-factory.
  The pull request that opens a release runs `python3 -I
  scripts/collect_changelog.py`, which moves the entries under
  `## Unreleased` and removes their files.
- **No secrets.** No token, key or credential in code, tests, logs or
  issues; the host holds the credential and it never enters the engine.
- **Style.** Prose plain, in short sentences, joined by commas, colons
  and semicolons; commit subjects a plain statement of what changed, with
  no prefix; no tool-generated trailers.
