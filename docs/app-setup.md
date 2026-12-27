# Setting up the GitHub App

Kind: how-to

This page says how a person creates the GitHub App the plugin acts as,
what its permissions are, where its key goes, and how a factory behind
an industry gets its credential. Every call to GitHub runs through this
plugin, so the App that answers those calls is set up here. What the
factory does with the App once the host holds it, the tokens it mints
and the writes it makes, is the factory's own operation: its words
live in the factory's pages, named at the end of this one.

## Make the App

A factory acts on GitHub as one identity: it labels, comments, pushes
branches and opens pull requests. That identity is a **GitHub App**,
one App for everything the factory does. A machine user, a second
GitHub account with a personal access token, is not used: GitHub can
suspend a user account that automation drives hard, and then everything
the account wrote is hidden and every poll fails. That happened to
tehas-tehas on 2026-10-24.

An App is not a user. Its installation tokens last one hour, reach only
the repositories it is installed on, and its writes show as
`<slug>[bot]`. The host makes and renews the tokens itself and holds
the credential: no long-lived GitHub token ever enters the plugin. The
factory is named by one setting, `TEHAS_ADAPTER_APP_ID`. The installation
and the bot's login are looked up at GitHub and kept in
`~/tehas/state/github`; they are not settings.

The names on this page are those of tehas 2.2. A host of 2.1 may still
have the older ones: the setting `TEHAS_GITHUB_APP_ID`, the files
`github-app.pem`, `github-app.client-id` and `github-app.client-secret`
in `~/.config/tehas`, and the command `tehas github check`. 2.2 reads
each with a notice that gives the new name, and 2.3 no longer does.

### Make the App with setup

```bash
tehas setup --new-app
```

Setup prints one link. Open it in a browser signed in to the account
that should own the App: GitHub shows the App's name and permissions,
filled in. The wizard's screens and permission list come from the
host's vetted entry, the same entry that names the plugin's routes and
origins, so what GitHub offers is what the plugin asks for. The entry
also carries a `docs` address that names this page at the pinned
version of the plugin, so the page a person reads fits the plugin the
host runs. Press **Create GitHub App**. GitHub then opens a page whose
address ends in `?code=...&state=...`. Paste that address, or the code
alone, at setup's prompt. Setup turns the code into the App, writes the
key to `~/.config/tehas/adapter-app.pem` (mode 600) and the App's ID to
`instance.env` as `TEHAS_ADAPTER_APP_ID`, keeps the App's client id and
client secret beside the key for the plugins' sign-in, and prints the
install link. Install the App on the product repository. Setup waits up
to 10 minutes for that, then goes on.

`--app-owner <login>` sets the organisation or user that owns the App
(the repository's owner by default) and `--app-name <name>` its name
(`<repository>-factory` by default; the slug of the name becomes the
bot's login). The code lasts an hour and works once. Run `tehas setup`
again to start over.

To use an App you already have, give its ID and key:

```bash
tehas setup --app-id <App ID> --app-key-file <downloaded>.private-key.pem
```

The factory's setup page lists every step. Setup ends with
`tehas adapter check`.

### The client, for the plugins' sign-in

A plugin's view is served only to a person GitHub says has access to
the repository, who signs in through the App's web flow (the gate of
the views, on the factory's control page). That needs two things of
the App: a callback URL and a client secret. `tehas setup --new-app`
sets the callback in the manifest when `instance.env` has
`TEHAS_DOMAIN`, and keeps the client id and secret GitHub returns in
`~/.config/tehas/adapter-app.client-id` and `adapter-app.client-secret`,
mode 600. With `TEHAS_EDGE_ONE_LEVEL=on` the name is
`plugins-<sub>.<domain>`.

An App made before has neither. On the App's settings page, **General**:

1. Under **Callback URL**, add `https://plugins.<domain>/_auth/callback`
   and save.
2. Note the **Client ID**.
3. Under **Client secrets**, press **Generate a new client secret** and
   copy it into a file. GitHub shows it once.

Then, as the tehas user:

```bash
tehas setup --app-client-id <Client ID> --app-secret-file <file>
```

Setup checks the rest as on any run, then writes the two files,
mode 600. Remove the file you copied the secret into.

## Make the App by hand

Do this on a host that was set up before the wizard, or to see what the
wizard asks for. In the organisation (or account) that owns the product
repository: **Settings, Developer settings, GitHub Apps, New GitHub
App**.

| Field | Value |
| --- | --- |
| GitHub App name | `<product>-factory`, for example. Its slug becomes the bot's login, `<slug>[bot]` |
| Homepage URL | The product repository's URL. Nothing calls it |
| Callback URL | `https://plugins.<domain>/_auth/callback`, with the instance's `TEHAS_DOMAIN`, for the plugins' sign-in. Empty without a domain |
| Setup URL | Empty |
| Expire user authorization tokens | Leave on. tehas uses installation tokens, which always last one hour |
| Request user authorization (OAuth) during installation | Off |
| Enable Device Flow | Off |
| Webhook, Active | Off. tehas polls; it needs no public address |
| Where can this GitHub App be installed? | Only on this account |

**Repository permissions**, everything else "No access":

| Permission | Access | What tehas does with it |
| --- | --- | --- |
| Contents | Read and write | Push cycle branches, read the code and releases |
| Issues | Read and write | Labels, comments, issue edits, closing |
| Pull requests | Read and write | Open, edit and ready pull requests |
| Metadata | Read-only | Required by GitHub |
| Actions | Read-only | Read CI runs |
| Checks | Read-only | Read a pull request's checks |
| Commit statuses | Read-only | Read a pull request's statuses |

Leave **Workflows** at "No access" on purpose: with it off, no cycle can
push a change to `.github/workflows/`. No organisation or account
permissions, and subscribe to no events.

The host asks GitHub for each token with a part of these permissions, and
the plugin's manifest names each part as a grant. One of them,
`cycle-lend`, is for the host's own calls for a cycle, such as reading its
checks: Contents and Pull requests write, and Actions, Checks, Issues and
Commit statuses read. All six lie within the table above, so the App
needs no permission more for it. No container is given its token.

Create the App. On its **General** page note the **App ID**, and under
**Private keys** generate one: a `.pem` file downloads. Keep it secret;
it is the App's only credential. Install the App (**Install App**, then
**Install** next to the organisation) on the product repository.

Then give the App to the host with `tehas setup --app-id <App ID>
--app-key-file <key>`, or by hand as the tehas user:

```bash
install -m 600 <downloaded>.private-key.pem ~/.config/tehas/adapter-app.pem
```

and one line in the instance's `instance.env`:

```bash
TEHAS_ADAPTER_APP_ID=<App ID>
```

The key stays in `~/.config/tehas`, outside the instance directory, and
is never given to a cycle's container. The installation ID and the bot's
login are not written down: the first command that needs them asks
GitHub with the App's key and keeps the answers in
`~/tehas/state/github/installation` and `~/tehas/state/github/login`. If
the App is not installed on `TEHAS_REPO`, every command says which
repository and gives the install link.

Commits a cycle makes are authored as the tehas user's git identity.
`tehas setup` sets it to the App. By hand, the bot's user ID is
`gh api 'users/<slug>[bot]' --jq .id`:

```bash
git config --global user.name '<slug>[bot]'
git config --global user.email '<user id>+<slug>[bot]@users.noreply.github.com'
```

Then check it:

```bash
. ~/tehas/env.sh
tehas adapter check
```

It prints the App, the installation, the bot's login, when the token
runs out and whether the installation reaches `TEHAS_REPO`, and never
the token itself.

## The permission to read the checks

With `TEHAS_BRANCH_CHECK` set, each poll reads that check on the
branch's head commit: its check runs, the commit's statuses and the
workflow runs of GitHub Actions that the check runs belong to, in one
GraphQL question. GitHub needs these repository permissions on the App
for it:

| Permission | Access | What the poll reads with it |
| --- | --- | --- |
| Actions | Read-only | The workflow runs of the commit |
| Checks | Read-only | The check runs of the commit |
| Commit statuses | Read-only or more | The commit's statuses |

When GitHub refuses the read, the poll says so once each poll:

```text
WARN: the code host refused to say the checks of main; the factory's account may lack a permission (host/docs/adapter-app.md#the-permission-to-read-the-checks)
```

The address in the line is the factory's own page, which says the same as
this section. The check is then unreadable, never passed: the poll also says
`the check <name> on main could not be read: cycles start`.

The runs a cycle asks for, a branch's newest run and one run by its
number, need **Actions** "Read-only" too, and **Contents**, which tells a
branch from a tag. Without them the read is refused, never an empty list.
A branch's newest run is not a verdict on the branch: an outsider's
comment can start a run of the default branch. A decision names the
workflow and compares the run's commit with the branch's tip.

To add the permission to an App made before:

1. On GitHub, open the App's settings: **Settings**, **Developer
   settings**, **GitHub Apps**, then **Edit** next to the App.
2. Under **Permissions and events**, **Repository permissions**, set
   **Actions** to "Read-only" (and **Checks**, if it is not), then
   **Save changes**.
3. The owner of the installation accepts the new permission: GitHub
   asks them by mail, or on the account's **Settings**, **GitHub Apps**,
   **Configure** next to the App, **Review request**, then **Accept new
   permissions**. Until they accept, the installation keeps the old
   ones.

The next poll's token carries it; nothing on the host changes. An App
made with `tehas setup --new-app` asks for all three.

## Where the key goes

The App's private key is one file, `~/.config/tehas/adapter-app.pem`,
mode 600, outside the instance directory. The host holds it and makes
every token with it: the credential never enters the engine, and the
plugin only ever sends requests whose credential the host fills in. The
key is never given to a cycle's container. A host behind an industry
gives up its key file only after the gateway's record proves the new
road, as the next section says; the factory's pages say which commands
carry that step.

## A factory behind an industry gets its credential

An industry runs one GitHub App for the factories it hosts. The App's
permissions and screens are the tables above, and the industry's
secrets hold the App's key. A factory of that industry does not hold
the App's key on its machine. It gets its own client pair, a
credential good for its one repository, and reaches GitHub through the
industry's gateway, which holds the App's key and answers with it. The
factory gives up any key file it held before only after the gateway's
record proves the new road. A factory with an App of its own is
different: the gateway holds no key of it, the factory stays direct,
and its key stays on its machine as above. The commands and the secrets
of the industry's App are the industry's own pages.

## Moving a host that used a token

`GH_TOKEN` in `~/.config/tehas/env`, `GH_CYCLE_TOKEN` and
`TEHAS_CYCLE_LOGIN` are refused: any command stops with exit 78 and
says `<NAME> is no longer used: the factory acts as the adapter's app.` Take
them out, make or give the App as above, and run any command again.
`TEHAS_GITHUB_APP_INSTALLATION`, `TEHAS_BOT_LOGIN` and
`TEHAS_MILLWRIGHT_LOGIN` are not settings, except `TEHAS_BOT_LOGIN`
with an upstream named: then it is the bot's login, a line the
factory's manager writes and the load reads in place of
`state/github/login`. Without an upstream named the installation is
looked up and both logins are the one in `~/tehas/state/github/login`,
unless `TEHAS_MILLWRIGHT_APP` names a second App as the millwright.
Since tehas 1.0 a line that sets one with no upstream named stops every
command with exit 78; take them out too. `tehas setup --token-file` and
`--app-installation` are unknown options (exit 64).

Comments an old machine user account wrote stay where they are, but if
that account is suspended they are hidden, and the factory cannot see a
question it asked there. The factory's pages say how to bring such an
issue on again.

## Things seen on the first App

- A token's answer for a repository says `"push": false`. That field is
  a user's access and is not filled for an App; Contents write is what
  lets it push.
- GitHub names the App `<slug>[bot]` in REST answers and `<slug>` in
  GraphQL and `gh --json`. tehas drops the `[bot]` where it compares
  the two.

## Where the rest of the story lives

What the host and the factory do with the App once it is set up is not
this page's part. The tokens the host mints and renews, the narrowed
token of a cycle's container, the account of writes, the label pins and
the relay are the factory's own operation, and their words live in the
factory's adapter pages. The plugin's own pages cover the plugin's
side: `README.md` says what the plugin is, `tehas-plugin.json` names
the origins its calls may reach and holds that the credential is the
host's, and `BUILD.md` says how the component is built.
