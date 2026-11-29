# tehas-plugin-github-adapter

The GitHub adapter, delivered as a blessed adapter plugin (`kind: "adapter"`)
implementing the `tehas:adapter@2.0.0` world — the one implementation of the
GitHub port, called by the core on its own path.

This is the landing repository for the port that the epic
[tehas-app/tehas-factory#3321](https://github.com/tehas-app/tehas-factory/issues/3321)
spiked and is porting: the pure decision core (`adapter-core`, `node:`-free,
zero WASI imports) lands first; the single `http.request` shell module and the
manifest follow as the host's adapter host matures.

- The rules this plugin meets: tehas-standard [`v3/plugins.md`](https://github.com/tehas-app/tehas-standard/blob/main/v3/plugins.md)
  — §2a (adapter plugins), §8 (one component, exact imports), §13 (the
  conformance checklist), §14 (hardening).
- The spike result it builds on: 314 KiB component, imports exactly
  `tehas:adapter/{http,log,journal,ledger,notices,outcome}@2.0.0`,
  31 checks with counter assertions — reported on the epic.
- `main` is the blessed branch: per §11, every change to a blessed plugin's
  protected main requires a person's approving review; work lands by reviewed
  pull request only, never by direct push.
- The vetted entry — routes, credentials, origins — is the host's, not this
  repository's; the adapter sends operation names and variables, never
  documents, and never fills its own targets.

## Licence

Apache-2.0, in `LICENSE` and `NOTICE`.
