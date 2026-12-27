# GitHub Plugin (tehas-plugin-github)

GitHub Plugin: the GitHub adapter of tehas, delivered as a blessed adapter plugin
(`kind: "adapter"`) that implements the `tehas:adapter@3.1.0` world: the
one implementation of the GitHub port, called by the core on its own
path.

The code came here from tehas-factory, from the port that the epic
[tehas-app/tehas-factory#3321](https://github.com/tehas-app/tehas-factory/issues/3321)
spiked, in one step with tehas-factory#3326. The factory holds no copy
of it any more.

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

## Limits

In a list, the plugin reads up to five hundred of the issues one pull
request closes, and up to a hundred of its labels. A very long list, a
ticket with a very long history or very many comments, and a read that
asks for each closed issue too, take no more than fifty of the issues.
The read of a single pull request takes up to a hundred.

A pull request from a fork whose list of closed issues or of labels
cannot be read whole is left out of the lists. The log names it by its
number and says why, each time a list is read: the first five numbers
for each reason, and the rest as a count. Only the read of what changed,
below, names every one that waited. A pull request whose branch
is in the repository is never left out: the list, or the ticket it
belongs to, then says that it is incomplete, and does not pass for a
whole one.

The read of what changed among the pull requests since the last one
leaves out a pull request of the repository too, where it closes more
than five hundred issues or has more than a hundred labels: the log
names it, and the comments on it are given. So it does with one that
GitHub counts more closed issues of than it gives. Pull requests of the
repository are read first. Those from forks that close more than fifty
issues follow, with the requests a read has left: up to twenty of them wait
for a later read, which gives each whole. Where more wait, or where a hundred
reads had no request left for one, or where three reads did not get its closed
issues, as GitHub did not give them or the read had no time left for them, it
is left out, and the log names every one. One that is left out comes again
when it changes.

An issue closed by a pull request that is left out may miss its shipped
label, where GitHub does not name that pull request as what closed the
issue. Where the issue still carried one of the factory's state labels,
the factory's log says that the label was not added.

A ticket gives up to ten open pull requests: those whose branch is in
the repository first, then those from forks, by their number. An open
pull request from a fork that finds no place there, or that GitHub's list
beside the ticket does not give, as behind many merged ones, is not told;
the log then names the ticket. It does not where that pull request closes
more than fifty issues and the ticket is not among the first fifty that
GitHub gives. More than ten of the repository's own are too many, and the
ticket is told as cut.

Where more pull requests are linked to a ticket than its list gives, the
plugin reads the open pull requests of the repository, up to a thousand,
and fewer behind a long queue. A ticket whose pull requests cannot all
be read is told as cut, and the log says why. The others stand, but one with
a pull request of the repository that closes more than fifty issues can be
cut as well, where the call has no question left for those.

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
