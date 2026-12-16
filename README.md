# tehas-plugin-github

The GitHub adapter of tehas, delivered as a blessed adapter plugin
(`kind: "adapter"`) that implements the `tehas:adapter@2.0.0` world: the
one implementation of the GitHub port, called by the core on its own
path.

This is the landing repository for the port that the epic
[tehas-app/tehas-factory#3321](https://github.com/tehas-app/tehas-factory/issues/3321)
spiked and is porting. It holds the skeleton today: the manifest, the
architecture test and the gate. The code stays in tehas-factory's
`console/github` while it is split into a pure decision core and one
`http.request` shell module there, and moves here in one step with
tehas-factory#3326.

- The rules this plugin meets are tehas-standard [`std4/plugins.md`](https://github.com/tehas-app/tehas-standard/blob/std4/std4/plugins.md):
  §2a (adapter plugins), §8 (one component, exact imports), §13 (the
  conformance checklist), §14 (hardening).
- The spike result it builds on: 314 KiB component, imports exactly
  `tehas:adapter/{http,log,journal,ledger,notices,outcome}@2.0.0`,
  31 checks with counter assertions, reported on the epic.
- `main` is the blessed branch: per §11, every change to a blessed plugin's
  protected main requires a person's approving review; work lands by reviewed
  pull request only, never by direct push.
- The vetted entry (routes, credentials, origins) is the host's, not this
  repository's; the adapter sends operation names and variables, never
  documents, and never fills its own targets.
- The GitHub App the factory acts as is created and filled in in
  [`docs/app-setup.md`](docs/app-setup.md): its permissions, where its
  key goes, and how a factory behind an industry gets its credential.

## Layout

| Path | What |
| --- | --- |
| `tehas-plugin.json` | the manifest |
| `.tehas/` | the pointer to tehas-standard std4 and the architecture test's checks |
| `scripts/` | the canonical architecture script and its tests, byte for byte |
| `schema/` | tehas's manifest schema, copied and pinned |
| `tests/` | the manifest test and the pinned Python tools |
| `src/` | the adapter's source, from tehas-factory#3326 |
| `docs/` | the architecture description, decisions, review questions, rubric, and the App setup guide, `docs/app-setup.md` |
| `bin/verify` | the gate, as the `check` workflow runs it |

## Licence

Apache-2.0, in `LICENSE` and `NOTICE`.
