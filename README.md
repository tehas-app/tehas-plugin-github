# tehas-plugin-github-adapter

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

- The rules this plugin meets: tehas-standard v3, named in
  `.tehas/tehas.toml`; the plugin standard
  [`v3/plugins.md`](https://github.com/tehas-app/tehas-standard/blob/main/v3/plugins.md):
  section 2a (adapter plugins), section 8 (one component, exact imports),
  section 13 (the conformance checklist), section 14 (hardening).
- The spike result it builds on: a 314 KiB component that imports exactly
  `tehas:adapter/{http,log,journal,ledger,notices,outcome}@2.0.0`, with 31
  checks with counter assertions, reported on the epic.
- `main` is the blessed branch: per section 11, every change to a blessed
  plugin's protected main requires a person's approving review; work lands
  by reviewed pull request only, never by direct push.
- The vetted entry (routes, credentials, origins) is the host's, not this
  repository's; the adapter sends operation names and variables, never
  documents, and never fills its own targets.

## Layout

| Path | What |
| --- | --- |
| `tehas-plugin.json` | the manifest |
| `.tehas/` | the pointer to tehas-standard v3 and the architecture test's checks |
| `scripts/` | the canonical architecture script and its tests, byte for byte |
| `schema/` | tehas's manifest schema, copied and pinned |
| `tests/` | the manifest test and the pinned Python tools |
| `src/` | the adapter's source, from tehas-factory#3326 |
| `docs/` | the architecture description, decisions, review questions, rubric |
| `bin/verify` | the gate, as the `check` workflow runs it |

## Licence

Apache-2.0, in `LICENSE` and `NOTICE`.
