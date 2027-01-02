# Changelog

## Unreleased

## v2.2.0-rc.1 (2027-01-02)

The first release candidate of the plugin for tehas 2.4. The open work is asked for by label, so a project with many open issues can be read, and more reads ask GitHub who last edited a comment that holds a marker. This release is published only after every Kani proof has passed on its commit. It speaks the interface between tehas and the plugin, the world `tehas:adapter@3.1.0`. This section is for a reader who comes from v2.1.0: what is new since then, and known issues.

### Changes

Coming from v2.2.0-beta.2:

- Only the version and the changelog change. The plugin does what v2.2.0-beta.2 does.

Coming from v2.1.0:

- A comment that holds a marker and is edited in the second it was made is read as edited, with its editor, in the reads of a blueprint's comments, of a comment by its number and of a pull request's conversation. GitHub gives both times of a comment only to the second, so after such an edit they are equal. In these reads the plugin now asks GitHub for the edit history of every comment that holds a marker. Where that history cannot say who wrote the text, the read is refused, and the text is never taken as its author's. A read with such a comment costs one more request (tehas-app/tehas-plugin-github#320).
- The search for a ticket by its marker asks for the edit history of every note of the factory's own that holds the marker, also where the two times of the note are equal. A note edited in its own second by an account below triage no longer marks the ticket. Each such note costs the search one more request, so a call that searched 49 tickets with such a note within its 99 requests now runs out at 48 (tehas-app/tehas-plugin-github#320).
- In the edit history of a comment by its number, a comment with a marker and equal times that the history does not hold is now refused as unsupported, where before it was told as inconsistent (tehas-app/tehas-plugin-github#320).
- A read of many comments by their numbers, each with a marker and equal times, reaches the cut sooner, at about the 50th comment, since each needs its edit history. Before, only edited comments cost that (tehas-app/tehas-plugin-github#320).
- The board's read of the open work, where it is asked for the tickets that carry any of several marks, gives those labels to GitHub in its question. GitHub answers with the issues that carry one of them, and the plugin still checks each. Before, every open issue was read, 25 to a request, and those without a label were left out afterwards: of 1000 open issues with ten to find, that took 40 requests, and now takes one. This holds where the ask takes events and open pull requests, as the factory's poll does, and names twenty labels at most. Every other ask is made as before (tehas-app/tehas-factory#6108).
- Two stored queries are new, `OpenWorkEventsChangesCountedMarked` and `OpenWorkEventsChangesNotesCountedMarked`. Behind an industry, update the industry first. A tehas that does not know them refuses a read that asks for any of several marks with events and open pull requests, so it has to take up this version itself (tehas-app/tehas-factory#6108).
- The closing words in the text of a pull request, such as `Fixes #7`, and the markers in a text are each read in one pass over it. What the plugin answers is the same as before.

### Adopter action

- **Wait for the tehas release that names this version.** There is nothing to install: the tehas that takes it up pins it itself. The GitHub App needs no new permission.
- Behind an industry, update the industry first, then the factories behind it.

### Known issues

- **A comment that somebody else edits in the second it was made can still count as its writer's own** (tehas-app/tehas-plugin-github#320). GitHub gives the times of a comment only to the second, so such an edit does not show in them. It holds for a comment with no marker of tehas in it, such as your reply to a question of the factory: a changed reply could make another choice in your name, for example that a parked issue is tried again. It holds too for a comment with a marker where tehas reads the notes of a ticket, as it does for an issue with more than a hundred comments. Only an account or an app that may edit the comments of others can do it, so one with write access to the repository. Give that access only to those you trust with the factory. If tehas acts on a reply that you did not write so, look at the edit history of that comment at GitHub.
- An ask of the open work by label that is of another shape, or names more than twenty labels, still reads every open ticket. Its answer is right (tehas-app/tehas-plugin-github#421).
- The two new stored queries were asked at GitHub with a person's sign-in, and each was answered. With the app's own sign-in GitHub has answered `OpenWorkEventsChangesCountedMarked`, which the factory's poll asks. `OpenWorkEventsChangesNotesCountedMarked` has not been asked that way yet.
- The known issues of v2.1.0 stand here too. The one on a comment that is edited in the second it was made is the first line above, as far as it still holds.

## v2.2.0-beta.2 (2027-01-01)

The second beta of the plugin line for tehas 2.4. The closing words and the markers in a text are each read in one pass over it, and what the plugin answers is the same. It speaks the interface between tehas and the plugin, the world `tehas:adapter@3.1.0`. For test hosts only.

### Changes

Coming from v2.2.0-beta.1:

- The closing words in the text of a pull request, such as `Fixes #7`, are read in one pass over the text. What the plugin answers is the same as before.
- The markers in a text are found in one pass over it. What the plugin reads and answers is the same as before.

### Adopter action

- **Wait for the tehas release that names this version.** There is nothing to install: the tehas that takes it up pins it itself. The GitHub App needs no new permission.
- Behind an industry, update the industry first, then the factories behind it.

### Known issues

- The known issues of v2.2.0-beta.1 stand here too.

## v2.2.0-beta.1 (2026-12-29)

The first beta of the plugin line for tehas 2.4. The open work is asked for by label, so a project with many open issues can be read. It speaks the interface between tehas and the plugin, the world `tehas:adapter@3.1.0`. For test hosts only.

### Changes

- A comment that holds a marker and is edited in the second it was made is read as edited, with its editor, in the reads of a blueprint's comments, of a comment by its number and of a pull request's conversation. GitHub gives both times of a comment only to the second, so after such an edit they are equal. The plugin now asks GitHub for the edit history of every comment that holds a marker. Where that history cannot say who wrote the text, the read is refused, and the text is never taken as its author's. A read with such a comment costs one more request (tehas-app/tehas-plugin-github#320).
- The search for a ticket by its marker asks for the edit history of every note of the factory's own that holds the marker, also where the two times of the note are equal. A note edited in its own second by an account below triage no longer marks the ticket. Each such note costs the search one more request, so a call that searched 49 tickets with such a note within its 99 requests now runs out at 48 (tehas-app/tehas-plugin-github#320).
- In the edit history of a comment by its number, a comment with a marker and equal times that the history does not hold is now refused as unsupported, where before it was told as inconsistent (tehas-app/tehas-plugin-github#320).
- A read of many comments by their numbers, each with a marker and equal times, reaches the cut sooner, at about the 50th comment, since each needs its edit history. Before, only edited comments cost that (tehas-app/tehas-plugin-github#320).
- The board's read of the open work, where it is asked for the tickets that carry any of several marks, gives those labels to GitHub in its question. GitHub answers with the issues that carry one of them, and the plugin still checks each. Before, every open issue was read, 25 to a request, and those without a label were left out afterwards: of 1000 open issues with ten to find, that took 40 requests, and now takes one. This holds where the ask takes events and open pull requests, as the factory's poll does, and names twenty labels at most. Every other ask is made as before (tehas-app/tehas-factory#6108).
- Two stored queries are new, `OpenWorkEventsChangesCountedMarked` and `OpenWorkEventsChangesNotesCountedMarked`. Behind an industry, update the industry first. A tehas that does not know them refuses a read that asks for any of several marks with events and open pull requests, so it has to take up this version itself (tehas-app/tehas-factory#6108).

### Adopter action

- **Wait for the tehas release that names this version.** There is nothing to install: the tehas that takes it up pins it itself. The GitHub App needs no new permission.
- Behind an industry, update the industry first, then the factories behind it.

### Known issues

- A comment with no marker that is edited in the second it was made is still read as not edited. The exception is a comment on a blueprint that may name its approval: that one was already asked before this change. No marker of the factory stands in such a text (tehas-app/tehas-plugin-github#320).
- An ask of the open work by label that is of another shape, or names more than twenty labels, still reads every open ticket. Its answer is right (tehas-app/tehas-plugin-github#421).
- The two new stored queries were asked at GitHub with a person's sign-in, and each was answered. With the app's own sign-in they have not been tried yet.
- The known issues of v2.1.0 stand here too, but for the one on a comment that is edited in the second it was made, which holds now for a comment with no marker alone.

## v2.1.0 (2026-12-28)

The release of the plugin for tehas 2.3. A factory now knows of a ticket that waits for one its app cannot see, a ticket with many pull requests can be opened, and the reads of what changed keep their place and no longer pass over an item that is touched meanwhile. The plugin also serves the diff of a pull request, the runs of GitHub Actions and a merge with a subject. This release is published only after every Kani proof has passed on its commit. It speaks the interface between tehas and the plugin, the world `tehas:adapter@3.1.0`. This section is whole for a reader who comes from v2.0.3: what is new since then, and every known issue.

### Changes

Coming from v2.1.0-rc.2:

- Only the version, the changelog and two lines of the readme change. The plugin does what v2.1.0-rc.2 does.

Coming from v2.0.3, tickets:

- A ticket that waits for an open one this app cannot see says so to the factory. The one it waits for stands in its list as open, with the name `unknown` in the project `unknown/unknown`: GitHub tells that there is one and not which. One that is closed holds nothing back. An epic with an open part this app cannot see says so in the same way. Tickets that started before may wait now, until the one they wait for is closed or taken off the ticket.
- A ticket that many pull requests are linked to is read with all of its open ones from the repository, up to ten. Those from forks take the places that are left. Merged and closed pull requests take no place from the open ones. Before, a ticket with more than 20 linked pull requests could not be opened. Such a read asks for the repository's open pull requests once, with up to ten requests, and up to ten more for single ones (tehas-app/tehas-plugin-github#319).
- Up to ten tickets can be read in one call, each with its events, its pull requests and its notes. One that GitHub does not find or does not show fails alone, and one that does not fit in the answer is told as cut, for itself (tehas-app/tehas-plugin-github#372).
- The plugin tells since when a ticket is a part of its parent, and who linked it. Where GitHub has no such link, no time is given. The history of a ticket holds its move into the project where the caller asks for that kind (tehas-app/tehas-plugin-github#372).
- The plugin tells the names of all labels of a project, for display. A name that is empty, longer than 256 characters or holds a control character is counted beside the list, not shown (tehas-app/tehas-plugin-github#372).
- The search for a ticket by its marker says that there is none only where it read its lists whole and they stood still. Where a note or a ticket left its list meanwhile, it reads once more, and says that it does not know if that happens again. Where it cannot read the notes of a ticket whole, it says that it does not know, but for the marker of a question or a park, which names its own ticket: that one is still found, or told as not there, where the unread ticket is another one.

Coming from v2.0.3, what changed since the last read:

- The reads of changed tickets, blueprints and pull requests keep the place they have reached and end in time for tehas. A read that has more to come says so, and the next one goes on from there (tehas-app/tehas-plugin-github#382).
- They no longer pass over one that is touched while its list is read. One touched in the last seconds comes with a later read, and until then the read says that more waits (tehas-app/tehas-plugin-github#400, tehas-app/tehas-plugin-github#406, tehas-app/tehas-plugin-github#408).
- The read of changed pull requests goes on past one that closes more issues than its list gives. It reads the pull requests of the repository first and those from forks after them (tehas-app/tehas-plugin-github#399).
- A changed ticket's title and text, and who last edited it, come from one answer of GitHub.

Coming from v2.0.3, pull requests, runs and tags:

- A pull request can be merged with a subject for the merge or squash commit, at the commit and into the branch the caller names. One that merges into another branch is a conflict, and nothing is merged. A subject on a rebase is refused, since a rebase makes no commit of its own (tehas-app/tehas-plugin-github#372).
- The plugin serves the diff of a pull request, as GitHub renders it, and tells which ways of merging a project's settings allow. Where GitHub gives no diff, as for a very large pull request, the call fails: a part is never handed over as the whole (tehas-app/tehas-plugin-github#372).
- The runs of GitHub Actions are read: the newest runs of the project, by commit, branch or workflow, and one run by its number. The newest run of a branch is no verdict on the branch: decide by a run only with its workflow named, and with its commit compared with the newest commit of the branch (tehas-app/tehas-plugin-github#373).
- The recent tags come in GitHub's own order, newest first by the date of the commit each names, and the read says when there are more (tehas-app/tehas-plugin-github#346).
- A change's branch is never the default branch.

Coming from v2.0.3, writes, accounts and limits:

- A write whose answer was lost is told as one that may have been made, not as one that was not. The plugin tells tehas to wait 60 seconds before a write that is not there counts as not made. GitHub names no such time; the number is the plugin's own (tehas-app/tehas-plugin-github#372).
- A merge whose answer was lost, or cannot be read, counts as done only when GitHub says the pull request was merged at the commit asked. Where another call merged it at that commit a moment before, it counts as done too (tehas-app/tehas-plugin-github#372).
- When GitHub takes no more questions for a while, the plugin says so, with the time from which GitHub answers again, also for the questions about the App itself, its token and its making. Before, many of these were told as something the App may not do.
- A sign-in that fails after its code went to GitHub always says that the code may be used up (tehas-app/tehas-plugin-github#369).
- A comment's writer is given by the number of the account in every read, but for an imported account, whose number the reads of the board do not give. An App has one login in every read of a comment, its bare name without `[bot]`. An edit whose account GitHub no longer names is told as made by `ghost` (tehas-app/tehas-plugin-github#397, tehas-app/tehas-plugin-github#401).
- The notes of a ticket name an editor only with the text and the time of that editor's edit. Where GitHub's two answers do not agree, also when asked once more, the note is given with the time of its edit and no editor (tehas-app/tehas-plugin-github#401).
- The plugin tells which parts of its reads a person's own token cannot be given whole, so that an empty field is told as not known and never as none (tehas-app/tehas-plugin-github#372).
- The plugin asks for one more grant, `cycle-lend`, for the host's own calls for a cycle: contents and pull requests write; actions, checks, issues and commit statuses read. No container is given its token (tehas-app/tehas-plugin-github#371).

Coming from v2.0.3, the plugin itself:

- Code that nothing used is gone, and code that stood there several times stands there once. No question to GitHub and no answer to tehas changes by that.
- The build guide and the guide of the sources name the reads that the plugin serves today.
- Each job of a release checks that it works on the tagged commit, and the tag is looked at once more before the package is attested and before the release is made.

### Adopter action

- You install nothing by hand. The release of tehas that carries this one pins it and checks its sum before it uses it. How to update a host stands in the notes of that release.
- This release needs tehas v2.3.0-beta.4 or later. An earlier 2.3 does not know its newest stored queries and refuses those reads. tehas 2.2 and earlier refuse its manifest: stay on the v2.0 line there.
- Behind an industry, a factory takes this version only after the industry has it.
- Your GitHub App needs no permission that v2.0.3 did not need, when it is set up as `docs/app-setup.md` says. The reads of the runs need **Actions: Read-only**, which stands in that list.
- 37 stored queries are new since v2.0.3. No stored query of v2.0.3 or of a version since is missing, and none has changed.

### Known issues

Not tried yet:

- The calls that are new since v2.0.3 were tested against recorded and composed answers. The questions for parts, several tickets, labels and runs were also asked once of GitHub itself, by hand.
- The stored queries whose names end in `Counted` were asked of GitHub with the sign-in of a test app, and each was answered. Three of them were asked there only where GitHub had nothing to list: the two for the issues of a milestone, and the one for the parts of an issue.

Tickets, blueprints and their comments:

- A comment that is edited in the second it was made is taken as not edited (tehas-app/tehas-plugin-github#320).
- A read of recent tickets can miss one, without a word, where a ticket leaves the search between two of its pages (tehas-app/tehas-plugin-github#387).
- An issue that was moved to another repository is told as unavailable, not as moved (tehas-app/tehas-plugin-github#354).
- An edit of a ticket, a blueprint or a comment is held to the text the caller read, by a look just before the edit. GitHub has no edit that holds itself to a text. So a change somebody makes in the moment between that look and the edit is replaced, and the plugin reports the edit as made (tehas-app/tehas-plugin-github#377).
- An edit that also sets again a marker of the item that stands amid its text, where the text goes in slices, is refused as unsupported. A comment edit always carries its text, so setting again such a marker on a comment is refused even when its text does not change (tehas-app/tehas-plugin-github#360).
- A read of the comments of a blueprint or a pull request in which an edited comment's own history does not agree with the comment is made once more; if the two still disagree, the read is told as inconsistent. Where that history holds no version at the comment's last edit, or only one that is deleted or empty, the read is refused as unsupported.
- The edit history of a comment edited more than 100 times, or more times than the read asks for, is refused as cut, never read in part. A read of the comment itself still names the account that last edited it.
- The search for a ticket by its marker refuses while the newest version of one of the factory's own notes is deleted, or where two accounts edited such a note within one second. It works again once the note is edited.
- A history of an issue or a pull request, or a list, longer than one read of the plugin can take is refused as cut, never read in part; the factory then leaves such an issue out of its poll.
- A ticket with more than ten open pull requests whose branch is in the repository is told as cut. An open pull request from a fork that finds no place among the ten, or that GitHub's list beside the ticket does not give, is not told. The log then names the ticket, but not where that pull request closes more than fifty issues and the ticket is not among the first fifty that GitHub gives (tehas-app/tehas-plugin-github#319).
- In a repository with more than a thousand open pull requests, a ticket that more are linked to than its list gives is told as cut. The pages of the tickets themselves count too: behind a queue of two hundred issues it is six hundred open pull requests, and a hundred where ten tickets read in one call are so large that GitHub is asked for each alone (tehas-app/tehas-plugin-github#319).
- Where several tickets are read in one call and it has made more than eight requests, a ticket with a pull request of the repository that closes more than fifty issues is told as cut, for itself (tehas-app/tehas-plugin-github#372).

What changed since the last read:

- A list of changes keeps its place before a single pull request, ticket or blueprint that GitHub does not deliver, and does not go on past it (tehas-app/tehas-plugin-github#405).
- A pull request that closes more than five hundred issues or has more than a hundred labels, and one that GitHub counts more linked issues of than it gives, is left out of the read of what changed, also where its branch is in the repository. The log names it by its number, and the comments on it are given (tehas-app/tehas-plugin-github#399).
- A pull request from a fork whose linked issues GitHub does not give in three askings is left out. Where more than twenty pull requests from forks that close more than fifty issues each wait for a later read, some are left out. Where a read's answers are full because of very long texts, and more than five such pull requests come with each of several reads in a row, some can be left out too; this was shown with a made-up site, not seen at GitHub. The log names each, and one that is left out comes again when it changes (tehas-app/tehas-plugin-github#399).
- Where GitHub's answers do not say when they were sent, a ticket or blueprint that was given and is touched again in the same second may keep its earlier state until it changes again. It was shown with a made-up site, not seen at GitHub.

Pull requests and tags:

- Draft and ready are not served: the call is refused as unsupported and sends nothing (tehas-app/tehas-plugin-github#413).
- A merge that is asked to delete the branch too deletes nothing yet: it merges and names the branch as still there. A pull request from a fork, or from the project's default branch, is then refused and not merged (tehas-app/tehas-plugin-github#413).
- GitHub cannot hold a merge to a branch. A branch that is changed between the look before the merge and the merge itself is not seen (tehas-app/tehas-plugin-github#372).
- A pull request with 3000 changed files or more cannot be read whole: GitHub lists no more than 3000.
- Recent tags come in the order of the commits they name, not in the order they were made: a tag made later on an older commit comes after one made earlier on a newer commit (tehas-app/tehas-plugin-github#346).
- The list of open pull requests refuses a few filters that no part of tehas uses (tehas-app/tehas-plugin-github#145).
- This plugin's kit still carries a `gh` (tehas-app/tehas-plugin-github#374). In the containers of cycles and planning turns tehas 2.3 puts its own `tehas-forge` in its place. The kit's `gh` still marks a cycle's pull request as ready, with the token the host gives that container, and still serves a session of `tehas dev`. Where tehas cannot use `tehas-forge`, as when the App lacks read on Actions, Checks or Commit statuses, `tehas status` says why, and a cycle opens its pull request with the kit's `gh` too (tehas-app/tehas-factory#5666).

The App, limits and refusals:

- A GitHub App installed for more than 30 accounts gets no facts at all (tehas-app/tehas-factory#5781, tehas-app/tehas-plugin-github#314).
- Setup and an update ask GitHub two questions without a sign-in: the one for the App's own account, and the one whether an owner is an organisation. GitHub allows 60 such questions in an hour from one internet address, whoever asks them (tehas-app/tehas-plugin-github#398).
- A sign-in that meets GitHub's limit while its code is exchanged says that the code may be used up, and says neither that the limit is the cause nor when it ends (tehas-app/tehas-plugin-github#404).
- Where GitHub names a used-up limit by its words alone, in no header of its answer, a refused request for the App's token is still told as something the App may not do.
- GitHub's error type of a refusal of a GraphQL answer reaches only the plugin's log, so tehas cannot say it (tehas-app/tehas-factory#5669).

Files:

- An attached file is refused when its name in its address holds a space, a percent sign, a question mark, a hash, a backslash or a letter outside plain ASCII (tehas-app/tehas-plugin-github#295).
- Pictures and attached files of an issue in a private repository are not fetched. Files of a public repository arrive as before (tehas-app/tehas-plugin-github#331, tehas-app/tehas-plugin-github#362).

## v2.1.0-rc.2 (2026-12-27)

The second release candidate of the plugin for tehas 2.3. It does what v2.1.0-rc.1 does, with code that stood there twice written once. It is published only after every Kani proof has passed on its commit. It speaks the interface between tehas and the plugin, the world `tehas:adapter@3.1.0`. Coming from v2.0.3, read the section of v2.1.0-rc.1 too: it tells what is new since then, and every known issue.

### Changes

- Readers of a whole list that only the tests still used are gone. Their tests now hold the readers the plugin uses, and some that hold a list cut short are new.
- Helpers that stood there several times stand there once.
- No question to GitHub, no answer to tehas and no stored query changes.

### Adopter action

- You install nothing by hand. The release of tehas that carries this one pins it and checks its sum before it uses it.
- This release needs tehas v2.3.0-beta.4 or later. tehas 2.2 and earlier refuse its manifest: stay on the v2.0 line there.
- Behind an industry, a factory takes this version only after the industry has it.
- Your GitHub App needs no new permission.

### Known issues

- The known issues of v2.1.0-rc.1 stand here too.

## v2.1.0-rc.1 (2026-12-27)

The first release candidate of the plugin for tehas 2.3. It does what v2.1.0-beta.5 does, with code that nothing used taken out, and this release is published only after every Kani proof has passed on its commit. It speaks the interface between tehas and the plugin, the world `tehas:adapter@3.1.0`. This section is whole for a reader who comes from v2.0.3: what is new since then, and every known issue.

### Changes

Coming from v2.1.0-beta.5:

- Functions that no call of the plugin used are gone, and some that stood there several times stand there once. No question to GitHub, no answer to tehas and no stored query changes.
- The build guide and the guide of the sources name the reads that the plugin serves today.

Coming from v2.0.3, tickets:

- A ticket that waits for an open one this app cannot see says so to the factory. The one it waits for stands in its list as open, with the name `unknown` in the project `unknown/unknown`: GitHub tells that there is one and not which. One that is closed holds nothing back. An epic with an open part this app cannot see says so in the same way. Tickets that started before may wait now, until the one they wait for is closed or taken off the ticket.
- A ticket that many pull requests are linked to is read with all of its open ones from the repository, up to ten. Those from forks take the places that are left. Merged and closed pull requests take no place from the open ones. Before, a ticket with more than 20 linked pull requests could not be opened. Such a read asks for the repository's open pull requests once, with up to ten requests, and up to ten more for single ones (tehas-app/tehas-plugin-github#319).
- Up to ten tickets can be read in one call, each with its events, its pull requests and its notes. One that GitHub does not find or does not show fails alone, and one that does not fit in the answer is told as cut, for itself (tehas-app/tehas-plugin-github#372).
- The plugin tells since when a ticket is a part of its parent, and who linked it. Where GitHub has no such link, no time is given. The history of a ticket holds its move into the project where the caller asks for that kind (tehas-app/tehas-plugin-github#372).
- The plugin tells the names of all labels of a project, for display. A name that is empty, longer than 256 characters or holds a control character is counted beside the list, not shown (tehas-app/tehas-plugin-github#372).
- The search for a ticket by its marker says that there is none only where it read its lists whole and they stood still. Where a note or a ticket left its list meanwhile, it reads once more, and says that it does not know if that happens again. Where it cannot read the notes of a ticket whole, it says that it does not know, but for the marker of a question or a park, which names its own ticket: that one is still found, or told as not there, where the unread ticket is another one.

Coming from v2.0.3, what changed since the last read:

- The reads of changed tickets, blueprints and pull requests keep the place they have reached and end in time for tehas. A read that has more to come says so, and the next one goes on from there (tehas-app/tehas-plugin-github#382).
- They no longer pass over one that is touched while its list is read. One touched in the last seconds comes with a later read, and until then the read says that more waits (tehas-app/tehas-plugin-github#400, tehas-app/tehas-plugin-github#406, tehas-app/tehas-plugin-github#408).
- The read of changed pull requests goes on past one that closes more issues than its list gives. It reads the pull requests of the repository first and those from forks after them (tehas-app/tehas-plugin-github#399).
- A changed ticket's title and text, and who last edited it, come from one answer of GitHub.

Coming from v2.0.3, pull requests, runs and tags:

- A pull request can be merged with a subject for the merge or squash commit, at the commit and into the branch the caller names. One that merges into another branch is a conflict, and nothing is merged. A subject on a rebase is refused, since a rebase makes no commit of its own (tehas-app/tehas-plugin-github#372).
- The plugin serves the diff of a pull request, as GitHub renders it, and tells which ways of merging a project's settings allow. Where GitHub gives no diff, as for a very large pull request, the call fails: a part is never handed over as the whole (tehas-app/tehas-plugin-github#372).
- The runs of GitHub Actions are read: the newest runs of the project, by commit, branch or workflow, and one run by its number. The newest run of a branch is no verdict on the branch: decide by a run only with its workflow named, and with its commit compared with the newest commit of the branch (tehas-app/tehas-plugin-github#373).
- The recent tags come in GitHub's own order, newest first by the date of the commit each names, and the read says when there are more (tehas-app/tehas-plugin-github#346).
- A change's branch is never the default branch.

Coming from v2.0.3, writes, accounts and limits:

- A write whose answer was lost is told as one that may have been made, not as one that was not. The plugin tells tehas to wait 60 seconds before a write that is not there counts as not made. GitHub names no such time; the number is the plugin's own (tehas-app/tehas-plugin-github#372).
- A merge whose answer was lost, or cannot be read, counts as done only when GitHub says the pull request was merged at the commit asked. Where another call merged it at that commit a moment before, it counts as done too (tehas-app/tehas-plugin-github#372).
- When GitHub takes no more questions for a while, the plugin says so, with the time from which GitHub answers again, also for the questions about the App itself, its token and its making. Before, many of these were told as something the App may not do.
- A sign-in that fails after its code went to GitHub always says that the code may be used up (tehas-app/tehas-plugin-github#369).
- A comment's writer is given by the number of the account in every read, but for an imported account, whose number the reads of the board do not give. An App has one login in every read of a comment, its bare name without `[bot]`. An edit whose account GitHub no longer names is told as made by `ghost` (tehas-app/tehas-plugin-github#397, tehas-app/tehas-plugin-github#401).
- The notes of a ticket name an editor only with the text and the time of that editor's edit. Where GitHub's two answers do not agree, also when asked once more, the note is given with the time of its edit and no editor (tehas-app/tehas-plugin-github#401).
- The plugin tells which parts of its reads a person's own token cannot be given whole, so that an empty field is told as not known and never as none (tehas-app/tehas-plugin-github#372).
- The plugin asks for one more grant, `cycle-lend`, for the host's own calls for a cycle: contents and pull requests write; actions, checks, issues and commit statuses read. No container is given its token (tehas-app/tehas-plugin-github#371).

### Adopter action

- You install nothing by hand. The release of tehas that carries this one pins it and checks its sum before it uses it. How to update a host stands in the notes of that release.
- This release needs tehas v2.3.0-beta.4 or later. An earlier 2.3 does not know its newest stored queries and refuses those reads. tehas 2.2 and earlier refuse its manifest: stay on the v2.0 line there.
- Behind an industry, a factory takes this version only after the industry has it.
- Your GitHub App needs no permission that v2.0.3 did not need, when it is set up as `docs/app-setup.md` says. The reads of the runs need **Actions: Read-only**, which stands in that list.
- 37 stored queries are new since v2.0.3, and none since v2.1.0-beta.5. No stored query of v2.0.3 or of a version since is missing, and none has changed.

### Known issues

Not tried yet:

- The calls that are new since v2.0.3 were tested against recorded and composed answers. The questions for parts, several tickets, labels and runs were also asked once of GitHub itself, by hand.
- The stored queries whose names end in `Counted` were asked of GitHub with the sign-in of a test app, and each was answered. Three of them were asked there only where GitHub had nothing to list: the two for the issues of a milestone, and the one for the parts of an issue.

Tickets, blueprints and their comments:

- A comment that is edited in the second it was made is taken as not edited (tehas-app/tehas-plugin-github#320).
- A read of recent tickets can miss one, without a word, where a ticket leaves the search between two of its pages (tehas-app/tehas-plugin-github#387).
- An issue that was moved to another repository is told as unavailable, not as moved (tehas-app/tehas-plugin-github#354).
- An edit of a ticket, a blueprint or a comment is held to the text the caller read, by a look just before the edit. GitHub has no edit that holds itself to a text. So a change somebody makes in the moment between that look and the edit is replaced, and the plugin reports the edit as made (tehas-app/tehas-plugin-github#377).
- An edit that also sets again a marker of the item that stands amid its text, where the text goes in slices, is refused as unsupported. A comment edit always carries its text, so setting again such a marker on a comment is refused even when its text does not change (tehas-app/tehas-plugin-github#360).
- A read of the comments of a blueprint or a pull request in which an edited comment's own history does not agree with the comment is made once more; if the two still disagree, the read is told as inconsistent. Where that history holds no version at the comment's last edit, or only one that is deleted or empty, the read is refused as unsupported.
- The edit history of a comment edited more than 100 times, or more times than the read asks for, is refused as cut, never read in part. A read of the comment itself still names the account that last edited it.
- The search for a ticket by its marker refuses while the newest version of one of the factory's own notes is deleted, or where two accounts edited such a note within one second. It works again once the note is edited.
- A history of an issue or a pull request, or a list, longer than one read of the plugin can take is refused as cut, never read in part; the factory then leaves such an issue out of its poll.
- A ticket with more than ten open pull requests whose branch is in the repository is told as cut. An open pull request from a fork that finds no place among the ten, or that GitHub's list beside the ticket does not give, is not told. The log then names the ticket, but not where that pull request closes more than fifty issues and the ticket is not among the first fifty that GitHub gives (tehas-app/tehas-plugin-github#319).
- In a repository with more than a thousand open pull requests, a ticket that more are linked to than its list gives is told as cut. The pages of the tickets themselves count too: behind a queue of two hundred issues it is six hundred open pull requests, and a hundred where ten tickets read in one call are so large that GitHub is asked for each alone (tehas-app/tehas-plugin-github#319).
- Where several tickets are read in one call and it has made more than eight requests, a ticket with a pull request of the repository that closes more than fifty issues is told as cut, for itself (tehas-app/tehas-plugin-github#372).

What changed since the last read:

- A list of changes keeps its place before a single pull request, ticket or blueprint that GitHub does not deliver, and does not go on past it (tehas-app/tehas-plugin-github#405).
- A pull request that closes more than five hundred issues or has more than a hundred labels, and one that GitHub counts more linked issues of than it gives, is left out of the read of what changed, also where its branch is in the repository. The log names it by its number, and the comments on it are given (tehas-app/tehas-plugin-github#399).
- A pull request from a fork whose linked issues GitHub does not give in three askings is left out. Where more than twenty pull requests from forks that close more than fifty issues each wait for a later read, some are left out. Where a read's answers are full because of very long texts, and more than five such pull requests come with each of several reads in a row, some can be left out too; this was shown with a made-up site, not seen at GitHub. The log names each, and one that is left out comes again when it changes (tehas-app/tehas-plugin-github#399).
- Where GitHub's answers do not say when they were sent, a ticket or blueprint that was given and is touched again in the same second may keep its earlier state until it changes again. It was shown with a made-up site, not seen at GitHub.

Pull requests:

- Draft and ready are not served: the call is refused as unsupported and sends nothing (tehas-app/tehas-plugin-github#413).
- A merge that is asked to delete the branch too deletes nothing yet: it merges and names the branch as still there. A pull request from a fork, or from the project's default branch, is then refused and not merged (tehas-app/tehas-plugin-github#413).
- GitHub cannot hold a merge to a branch. A branch that is changed between the look before the merge and the merge itself is not seen (tehas-app/tehas-plugin-github#372).
- A pull request with 3000 changed files or more cannot be read whole: GitHub lists no more than 3000.
- The list of open pull requests refuses a few filters that no part of tehas uses (tehas-app/tehas-plugin-github#145).
- The `gh` that containers use still comes with this plugin's kit (tehas-app/tehas-plugin-github#374), and the pull request of a cycle is still opened by it, with the token the host gives that container, and not through the plugin's calls (tehas-app/tehas-factory#5666).

The App, limits and refusals:

- A GitHub App installed for more than 30 accounts gets no facts at all (tehas-app/tehas-factory#5781, tehas-app/tehas-plugin-github#314).
- Setup and an update ask GitHub two questions without a sign-in: the one for the App's own account, and the one whether an owner is an organisation. GitHub allows 60 such questions in an hour from one internet address, whoever asks them (tehas-app/tehas-plugin-github#398).
- A sign-in that meets GitHub's limit while its code is exchanged says that the code may be used up, and says neither that the limit is the cause nor when it ends (tehas-app/tehas-plugin-github#404).
- Where GitHub names a used-up limit by its words alone, in no header of its answer, a refused request for the App's token is still told as something the App may not do.
- GitHub's error type of a refusal of a GraphQL answer reaches only the plugin's log, so tehas cannot say it (tehas-app/tehas-factory#5669).

Files:

- An attached file is refused when its name in its address holds a space, a percent sign, a question mark, a hash, a backslash or a letter outside plain ASCII (tehas-app/tehas-plugin-github#295).
- Pictures and attached files of an issue in a private repository are not fetched. Files of a public repository arrive as before (tehas-app/tehas-plugin-github#331, tehas-app/tehas-plugin-github#362).

## v2.1.0-beta.5 (2026-12-26)

The fifth beta of the plugin line for tehas 2.3. A ticket that waits for an open one this app cannot see says so to the factory. It speaks the interface between tehas and the plugin, the world `tehas:adapter@3.1.0`. No final release of tehas can load it. For test hosts only.

### Changes

- A ticket that waits for an open one this app cannot see now says so to the factory. The one it waits for stands in its list as open, with the name `unknown` in the project `unknown/unknown`. GitHub tells that there is one and not which. One that is closed holds nothing back.
- An epic with an open part this app cannot see says so in the same way, with no title and no link for that part.
- Tickets that started before may wait now, until the one they wait for is closed or taken off the ticket.
- A change's branch is never the default branch.

### Adopter action

- There is nothing to install. The tehas that takes up this version pins it itself.
- The stored queries that read what a ticket waits for, or its parts, have new names, the earlier ones with `Counted` at the end. A tehas that does not know them refuses these reads. The earlier queries stay in the package as they are. The GitHub App needs no new permission.
- Behind an industry, a factory takes this version only after the industry has it.

### Known issues

- The known issues of v2.1.0-beta.3 stand here too.
- The stored queries whose names end in `Counted` were asked at GitHub with a person's sign-in, and each was answered. With the app's own sign-in they have not been tried yet.

## v2.1.0-beta.4 (2026-12-26)

The fourth beta of the plugin line for tehas 2.3. Its package holds every stored query of v2.0.0 and of the versions since. It speaks the interface between tehas and the plugin, the world `tehas:adapter@3.1.0`. No final release of tehas can load it. For test hosts only.

### Changes

- The stored query `BodyEdit` is in the package again, beside `IssueText`. The plugin does not ask it; an industry that takes this version passes it on for factories of earlier versions. No stored query of v2.0.0 or a later version is missing now, and none of them has changed.

### Adopter action

- There is nothing to do. The tehas that takes up this line pins its version itself.
- This version is for a tehas 2.3 from its third beta on, as v2.1.0-beta.3 is. Behind an industry, a factory takes this version only after the industry has it.
- The GitHub App needs no new permission.

### Known issues

- The known issues of v2.1.0-beta.3 stand here too.

## v2.1.0-beta.3 (2026-12-26)

The third beta of the plugin line for tehas 2.3. The read of changed pull requests no longer passes over one that is touched while its list is read, and reads those of the repository first. The search for a ticket by its marker says that there is none only where it read its lists whole. It speaks the interface between tehas and the plugin, the world `tehas:adapter@3.1.0`. No final release of tehas can load it. For test hosts only.

### Changes

- The read of changed pull requests no longer passes over one that is touched while or right after its list is read. A pull request touched in the last seconds comes with a later read, and until then the read says that more waits (tehas-app/tehas-plugin-github#408).
- The read of changed pull requests reads those of the repository first, and those from forks follow. One from a fork that closes more than fifty issues comes with the same read or a later one, whole, and until then the read says that more waits. Up to twenty wait at a time. Where more than twenty wait, some are left out, and the log names each.
- The recent tags come in GitHub's own order, newest first by the date of the commit each names. A tag with no time of its own stands by its commit like the rest, not after all others, and the read says that there are more tags where the list was cut short (tehas-app/tehas-plugin-github#346).
- The search for a ticket by its marker says that there is none only where the lists it read stood still. Where a note or a ticket left its list meanwhile, it reads once more, and says that it does not know if that happens again. A ticket that always counts more notes than GitHub lists is no such case once its last change is more than a minute old: what GitHub lists is the answer, and where the notes are more than one page, once two readings give the same.
- A ticket whose notes the search cannot read whole no longer stops the search for a question or a park, whose marker names its ticket by the number: where that is another ticket, the marker is found there, or told as not there. For every other marker, and for one that names that very ticket, the search says that it does not know, also where the marker stands on another ticket: what it gives is every ticket there is with the marker. It says so too where it has no requests left before it read every ticket that could hold the marker, or before it found one.
- Each job of a release checks that it works on the tagged commit, and the tag is looked at once more before the package is attested and before the release is made.

### Adopter action

- There is nothing to install. The tehas that takes up this line pins its version itself.
- This version is for a tehas 2.3 from its third beta on, as v2.1.0-beta.2 is.
- No stored query is new, and the GitHub App needs no new permission.

### Known issues

- The known issues of v2.1.0-beta.2 stand here too, but for the one on a pull request that is touched right after the list of changed ones was read.
- Where more than twenty pull requests from forks that close more than fifty issues each wait for a later read, some are left out. The log names each, and one that is left out comes again when it changes.
- Where a read's answers are full because of very long texts, and more than five such pull requests from forks come with each of several reads in a row, some of them can be left out too. The log names each. It was shown with a made-up site, not seen at GitHub.

## v2.1.0-beta.2 (2026-12-26)

The second beta of the plugin line for tehas 2.3. Its reads of changed tickets and blueprints no longer pass over an issue that is touched while its list is read, and a ticket's text and its last edit are of one moment. It speaks the interface between tehas and the plugin, the world `tehas:adapter@3.1.0`. No final release of tehas can load it. For test hosts only.

### Changes

- The reads of changed tickets and blueprints no longer pass over an issue that is touched while its list is read. An issue touched in the last seconds comes with a later read, and until then the read says that more waits (tehas-app/tehas-plugin-github#406).
- A changed ticket's title and text, and who last edited it, come from one answer of GitHub.
- An edit whose account GitHub no longer names is told as made by `ghost` in every read.
- The notes of a ticket name an editor with that edit's own time. Where no version of an edit shows its text, no editor is named. Where the notes or their edits are asked for once more and there is no answer, the first answer stands.

### Adopter action

- There is nothing to install. The tehas that takes up this line pins its version itself.
- This version is for a tehas 2.3 from its third beta on. An earlier one does not know the stored query that it reads a ticket's text by, and refuses to read a ticket that has changed.
- One stored query is new, `IssueText`, in the place of `BodyEdit`. The GitHub App needs no new permission.

### Known issues

- The known issues of v2.1.0-beta.1 stand here too, but for the one on a changed ticket or blueprint that is passed over.
- Where GitHub's answers do not say when they were sent, a ticket or blueprint that was given and is touched again in the same second may keep its earlier state until it changes again. It was shown with a made-up site, not seen at GitHub.
- A pull request that is touched right after the list of changed ones was read may be passed over, and then comes only when it changes again. This can happen where GitHub takes two seconds or more to answer. It was shown with made-up answers, not seen at GitHub (tehas-app/tehas-plugin-github#408).
- The search for a marked ticket refuses while the newest version of one of the factory's own notes is deleted, or where two accounts edited such a note within one second. It works again once the note is edited.

## v2.1.0-beta.1 (2026-12-26)

The first beta of the plugin line for tehas 2.3. Its read of what changed among the pull requests goes on past one whose linked issues GitHub does not give, and says that more waits as long as one is still to come. It speaks the new interface between tehas and the plugin, the world `tehas:adapter@3.1.0`. No final release of tehas can load it. For test hosts only.

### Changes

- The read of what changed among the pull requests goes on past one of the repository that GitHub counts more linked issues of than it gives: the log names it, and the comments on it are given (tehas-app/tehas-plugin-github#399).
- A pull request from a fork whose linked issues GitHub does not give when it is asked for them holds others back for one read at most. It is asked for up to twice more, by reads that reach the end of their lists, and until then the read says that more waits (tehas-app/tehas-plugin-github#399).
- A read that keeps back a pull request changed in its second says that more waits, also where nothing else is new, until the read that gives it (tehas-app/tehas-plugin-github#400).
- A comment's writer is given by the number of the account in every read, but for an imported account, whose number the reads of the board do not give (tehas-app/tehas-plugin-github#401).
- The notes of a ticket name an editor only with the text of that editor's edit. Where the two answers of GitHub do not agree, also when asked once more, the note is given with the time of its edit and no editor (tehas-app/tehas-plugin-github#401).

### Adopter action

- There is nothing to install. The tehas that takes up this line pins its version itself.
- It needs tehas v2.3.0-alpha.4 or a later one of the 2.3 line. Earlier alphas and tehas 2.2 and earlier refuse this version's manifest: stay on the v2.0 line there.
- No stored query is new since v2.1.0-alpha.5, and none of that version changes. The read of what changed among the pull requests now also asks for one pull request by its number, with a stored query that both versions have.

### Known issues

- The known issues of v2.1.0-alpha.4 stand here too, but for its last one, on a list that keeps its place: the next line takes its place.
- A list of changes keeps its place before a single pull request, ticket or blueprint that GitHub does not deliver, and does not go on past it (tehas-app/tehas-plugin-github#405).
- A changed ticket or blueprint may be passed over by the read of what changed, and then comes only when it changes again. This can happen where it changes in the same second as the last one on a page of GitHub's list, while tehas is between that page and the next. It was shown with a made-up site, not seen at GitHub (tehas-app/tehas-plugin-github#406).
- A pull request that closes more than five hundred issues or has more than a hundred labels is left out of the read of what changed, also where its branch is in the repository. The log names it by its number, and the comments on it are given (tehas-app/tehas-plugin-github#399).
- A pull request that GitHub counts more linked issues of than it gives is left out of the read of what changed, also where its branch is in the repository. The log names it by its number, the comments on it are given, and it comes again when it changes (tehas-app/tehas-plugin-github#399).
- A pull request from a fork whose linked issues GitHub does not give in three askings is left out of the read of what changed. So is one that a read has no place left to remember. The log names it, and it comes again when it changes (tehas-app/tehas-plugin-github#399).

## v2.1.0-alpha.5 (2026-12-25)

The fifth alpha of the plugin line for tehas 2.3. Its read of what changed among the pull requests goes on past one that closes many issues, and one that changes in the second of a read comes with a later read. It is an early build for trying the new interface between tehas and the plugin, the world `tehas:adapter@3.1.0`, which can still change. No final release of tehas can load it. For test hosts only.

### Changes

- The read of what changed among the pull requests goes on past one that closes more issues than its list gives: the plugin asks for those issues in its place in the list, before the comments, or ends the read before it and goes on there the next time (tehas-app/tehas-plugin-github#399).
- A pull request that changes in the second in which its list is read comes with a later read, wherever GitHub lists it: what changed in that second or the one before it is given once the second is over (tehas-app/tehas-plugin-github#400).

### Adopter action

- There is nothing to install. The tehas that takes up this line pins its version itself.
- It needs tehas v2.3.0-alpha.4 or a later one of the 2.3 line. Earlier alphas and tehas 2.2 and earlier refuse this version's manifest: stay on the v2.0 line there.
- No stored query is new since v2.1.0-alpha.4, and none of that version changes.

### Known issues

- The known issues of v2.1.0-alpha.4 stand here too. The next two lines name the pull requests that the list of changes does go on past.
- A pull request that closes more than five hundred issues or has more than a hundred labels is left out of the read of what changed, also where its branch is in the repository. The log names it by its number, and the comments on it are given (tehas-app/tehas-plugin-github#399).
- A pull request from a fork that closes more issues than its list gives is left out of the read of what changed where GitHub does not give those issues when it is asked for them. The log names it, and it comes again when it changes (tehas-app/tehas-plugin-github#399).
- Where nothing else is new, a read that keeps back a pull request changed in its second does not say that one waits. Until the read that gives it, a time "up to which all is read" that is taken from the answers can lie a moment past it (tehas-app/tehas-plugin-github#400).

## v2.1.0-alpha.4 (2026-12-25)

The fourth alpha of the plugin line for tehas 2.3. Its lists of what changed keep the place they have reached and end in time, an App has one login in every read of a comment, and a sign-in that fails after its code went out says so. It is an early build for trying the new interface between tehas and the plugin, the world `tehas:adapter@3.1.0`, which can still change. No final release of tehas can load it. For test hosts only.

### Changes

- A sign-in that fails after its code went to GitHub always says that the code may be used up, also where only the read of the person failed (tehas-app/tehas-plugin-github#369).
- The lists of changed pull requests, tickets and blueprints keep the place they have reached, and end in time for tehas. A read that has more to come says so, and the next one goes on from that place (tehas-app/tehas-plugin-github#382).
- An App that wrote or edited a comment has one login in every read of it, its bare name without `[bot]` (tehas-app/tehas-plugin-github#397).

### Adopter action

- There is nothing to install. The tehas that takes up this line pins its version itself.
- It needs tehas v2.3.0-alpha.4 or a later one of the 2.3 line. Earlier alphas and tehas 2.2 and earlier refuse this version's manifest: stay on the v2.0 line there.
- Two stored queries are new since v2.1.0-alpha.3: `DeltaIssuesPage` and `DeltaPullsOldestPage`. No stored query of that version changes. A tehas that does not hold them yet still reads the lists by their full page, and tells a page that is too large as that.

### Known issues

- The known issues of v2.1.0-alpha.3 stand here too, but for the one of v2.1.0-alpha.1 on the list of changed pull requests and the one of changed blueprints where about 90 issues got comments. The line below takes its place.
- A list of changes keeps its place before a single pull request, ticket or blueprint that GitHub does not deliver, and does not go on past it (tehas-app/tehas-plugin-github#382).

## v2.1.0-alpha.3 (2026-12-25)

The third alpha of the plugin line for tehas 2.3. It reads a ticket with all of its pull requests, also where GitHub's first page does not hold them, and tells a used-up limit of GitHub as a limit in the questions about the App too. It is an early build for trying the new interface between tehas and the plugin, the world `tehas:adapter@3.1.0`, which can still change. No released tehas uses it or can load it. For test hosts only.

### Changes

- A ticket that many pull requests are linked to is read past GitHub's first page. Where the list beside a ticket does not give all of them, the plugin reads the open pull requests of the repository once for the whole read, a hundred to a page, with their numbers, their origins and the issues they close. From that it knows every open pull request of the repository that closes the ticket, and asks for one that the list did not give by its number. Where merged ones are asked for and the count does not add up, it reads the ticket's own pull requests page by page. This holds for the open work, for one ticket, for several tickets in one call and for the lists of closed tickets (tehas-app/tehas-plugin-github#319).
- A ticket gives ten open pull requests at most: those whose branch is in the repository first, and those from forks in the places that are left, by their number. An open pull request from a fork that finds no place there, or that GitHub's list beside the ticket does not give, as behind many merged ones, is not told; the log then names the ticket, but not where that pull request closes more than fifty issues and the ticket is not among the first fifty that GitHub gives. Merged and closed pull requests take no place from the open ones (tehas-app/tehas-plugin-github#319).
- A ticket whose pull requests cannot all be read is told as cut, and the log says why. The others stand, but one with a pull request of the repository that closes more than fifty issues can be cut as well, where the call has no question left for those (tehas-app/tehas-plugin-github#319).
- A read whose lists give every linked pull request costs no request more. One that needs the open pull requests costs up to ten requests for them, and up to ten more for single pull requests, their links and the pages of single tickets. Two stored queries are new, `OpenPulls` and `TicketClosers`; your GitHub App needs no new permission (tehas-app/tehas-plugin-github#319).
- When GitHub takes no more questions for a while, the plugin now tells tehas so, with the time from which GitHub answers again, also for the questions about the App itself, its token and its making. Before, it reported many of these answers as something the App may not do, though the App's permissions were right. It is met most easily in `tehas setup`: three of its questions go to GitHub without a sign-in, the one for the App's own account, the one whether an owner is an organisation and the one that makes a new App, and GitHub allows 60 such questions in an hour from one internet address. Where GitHub names no time, the plugin reports that GitHub failed for now. A sign-in that meets the limit while its code is exchanged still reports that the code may be spent.

### Adopter action

- There is nothing to install. The tehas that takes up this line pins its version itself.
- It needs a tehas of the 2.3 line newer than v2.3.0-alpha.3. That alpha and tehas 2.2 and earlier refuse this version's manifest: stay on the v2.0 line there.
- Two stored queries are new since v2.1.0-alpha.2: `OpenPulls` and `TicketClosers`. No stored query of that version changes.

### Known issues

- The known issues of v2.1.0-alpha.2 stand here too, but for the one of v2.0.3 on tickets that more than 20 pull requests are linked to.
- Where GitHub names a used-up limit by its words alone, in no header of its answer, a refused request for the App's token is still told as something the App may not do. tehas shows the plugin no words of that answer.
- In a repository with more than a thousand open pull requests, a ticket that more are linked to than its list gives is told as cut. The pages of the tickets themselves count too: behind a queue of two hundred issues it is six hundred open pull requests, and a hundred where ten tickets read in one call are so large that GitHub is asked for each alone (tehas-app/tehas-plugin-github#319).
- A ticket with more than ten open pull requests whose branch is in the repository is told as cut. The known issue of v2.0.3 on tickets that more than 20 pull requests are linked to, and that of the versions before it, does not hold for this version: these lines take its place (tehas-app/tehas-plugin-github#319).

## v2.1.0-alpha.2 (2026-12-25)

The second alpha of the plugin line for tehas 2.3. It takes in v2.0.3 of the 2.0 line whole and reads several tickets in one call in smaller parts where they are large. It is an early build for trying the new interface between tehas and the plugin, the world `tehas:adapter@3.1.0`, which can still change. No released tehas uses it or can load it. For test hosts only.

### Changes

- It holds everything v2.0.3 changed. Those changes stand under v2.0.3 below.
- Several tickets read in one call: where GitHub's answer for three of them is too large, each is asked for alone, and a ticket that is too large alone is told so for itself. Where the tickets together are more than one answer to tehas can carry, or need more requests than one call may send, the ones that do not fit are told as cut, each for itself (tehas-app/tehas-plugin-github#372).
- A pull request that closes more than fifty issues is read in parts there too, as in v2.0.3, where the call has made eight requests at most before. After more than eight, a ticket with such a pull request from the repository is told as cut, for itself (tehas-app/tehas-plugin-github#372).

### Adopter action

- There is nothing to install. The tehas that takes up this line pins its version itself.
- It needs a tehas of the 2.3 line newer than v2.3.0-alpha.3. That alpha and tehas 2.2 and earlier refuse this version's manifest: stay on the v2.0 line there.

### Known issues

- The known issues of v2.0.3 stand here too, and those of v2.1.0-alpha.1 but for its first two lines, which name the version of the 2.0 line it held.

## v2.1.0-alpha.1 (2026-12-24)

The first alpha of the plugin line for tehas 2.3. It is an early build for trying the new interface between tehas and the plugin, the world `tehas:adapter@3.1.0`, which can still change. No released tehas uses it or can load it. For test hosts only.

### Changes

- This version is for tehas 2.3. It is built for the world `tehas:adapter@3.1.0`, which only adds to 3.0.0. Of the calls that world adds, one is refused as unsupported and sends nothing: draft and ready (tehas-app/tehas-plugin-github#372, tehas-app/tehas-factory#5666).
- The plugin serves the diff of a pull request, as GitHub renders it. GitHub gives no diff of a very large pull request, and the call then fails: it never hands over a part of the diff as the whole (tehas-app/tehas-plugin-github#372).
- The plugin tells which ways of merging a project's settings allow: a merge commit, a squash and a rebase. Where GitHub does not show the settings to the account that asks, the answer is that it cannot tell, never that a way is off (tehas-app/tehas-plugin-github#372).
- The plugin tells the names of all labels of a project, for display. A name that is empty, longer than 256 characters or holds a control character is counted beside the list, not shown. If GitHub holds more labels than were asked for, the call fails rather than give a part of the list (tehas-app/tehas-plugin-github#372).
- The plugin tells since when a ticket is a part of its parent, and who linked it: from the newest link to that parent, or from a later move into the project. Where GitHub has no such link, no time is given. Where GitHub counts a link or a move but does not show it, that ticket fails alone. A link or a move that GitHub neither shows nor counts is not seen, and the time is then that of the link before it; what GitHub shows of a moved ticket has not been recorded yet. Up to ten tickets go in one question (tehas-app/tehas-plugin-github#372).
- Several tickets can be read in one call, up to ten, each with its events, its pull requests and its notes. GitHub is asked for three of them at a time. A ticket that GitHub does not find or does not show fails alone. Where GitHub cannot be reached, nothing more is asked, and every ticket not read yet is told so (tehas-app/tehas-plugin-github#372).
- The history of a ticket holds its move into the project where the caller asks for that kind. A history asked for with no kinds does not show the move (tehas-app/tehas-plugin-github#372).
- A pull request can be merged with a subject for the merge or squash commit, at the commit the caller names and into the branch the caller names. A pull request that merges into another branch is a conflict, and nothing is merged; GitHub cannot hold a merge to a branch, so a branch changed between the look before the merge and the merge itself is not seen. If the answer to a merge is lost and the pull request then turns out to be merged into another branch, the plugin says that the merge may have been made, not that it was not. A subject on a rebase is refused, since a rebase makes no commit of its own, and so is a subject that is empty or holds a line end, another control character or a mark that turns the direction of the text. Asked to delete the branch too, the merge deletes nothing yet: it merges and names the branch as still there. A pull request from a fork, or from the project's default branch, is then refused and not merged (tehas-app/tehas-plugin-github#372).
- A merge whose answer was lost counts as done only when GitHub says the pull request was merged at the commit asked. Before, one merged at another commit counted too. An answer to the merge that cannot be read is looked up the same way. Before, the merge was reported as unread though it may have been made; now it is reported so only where GitHub does not say the pull request was merged at the commit asked. And where GitHub refuses the merge because another call merged the pull request at that commit a moment before, the merge counts as done; before, it was reported as not mergeable or as a moved head (tehas-app/tehas-plugin-github#372).
- The plugin asks for one more grant, `cycle-lend`: contents and pull requests write; actions, checks, issues and commit statuses read. It is for the host's own calls for a cycle, and no container is given its token. Your GitHub App already holds all six permissions when it is set up as `docs/app-setup.md` says, so you change nothing in it. A tehas older than 2.3 refuses a plugin that asks for this grant (tehas-app/tehas-plugin-github#371).
- A write whose answer was lost is no longer reported as not made because GitHub does not show it a moment later: it is reported as one that may have been made. The plugin tells tehas how long to wait before a write that is not there counts as not made, 60 seconds. GitHub names no such time; the number is the plugin's own, with a margin (tehas-app/tehas-plugin-github#372).
- The manifest has a field, `settle_seconds`, that tehas v2.3.0-alpha.3 and earlier refuse (tehas-app/tehas-plugin-github#372).
- The plugin tells which parts of its reads a person's own token cannot be given whole, so that an empty field is told as not known and never as none. The host refuses such reads (tehas-app/tehas-plugin-github#372).
- The runs of GitHub Actions are read: the newest runs of the project, by commit, branch or workflow, and one run by its number. A list says when there are more runs than were asked for, and is an error where that cannot be told. A run of a tag, and a run of a fork's pull request, is of no branch, though GitHub's own list by branch shows them. The App needs **Actions: Read-only**, as `docs/app-setup.md` says (tehas-app/tehas-plugin-github#373).
- The newest run of a branch does not say that the branch is good. Anyone who can comment on your project or open an issue can start a run of its default branch, if a workflow runs on that. Anyone who may push can tag a commit of their own with the branch's name, let it run and delete the tag, and the run then reads as the branch's. The name of a workflow is chosen by whoever wrote it, an outsider for a fork's run. So decide by a run only with the workflow named and the run's commit compared with the newest commit of the branch, and merge by the checks of the pull request's own commit. A tag ruleset on GitHub can keep your branches' names from being used as tags (tehas-app/tehas-plugin-github#373).

### Adopter action

- There is nothing to install. The tehas that takes up this line pins its version itself.
- It needs a tehas of the 2.3 line newer than v2.3.0-alpha.3. That alpha names the world `tehas:adapter@3.1.0` too, but an earlier form of it, and refuses this version's manifest. tehas 2.2 and earlier refuse it too: stay on the v2.0 line there.

### Known issues

- It holds the 2.0 line up to v2.0.2. What a later version of that line brings comes in with a later alpha.
- The known issues of v2.0.2 stand here too.
- The calls this version adds were run against recorded and composed answers. The questions for parts, several tickets, labels and runs were also asked once of GitHub itself, by hand. No tehas has yet made any of these calls to GitHub through the plugin.
- The list of changed pull requests, and the one of changed blueprints, end in an error and do not go on where about 90 different issues got comments since the last read. The index of tickets for the MCP server reads them. No issue is started, approved or merged by them (tehas-app/tehas-plugin-github#382).
- The `gh` that containers use still comes with this plugin's kit (tehas-app/tehas-plugin-github#374).
- An edit of a ticket, a blueprint or a comment is held to the text the caller read, by a look just before the edit. GitHub has no edit that holds itself to a text. So a change somebody makes between that look and the edit, a moment, is replaced, and the plugin reports the edit as made (tehas-app/tehas-plugin-github#377).

## v2.0.3 (2026-12-25)

A patch of v2.0.2 for tehas 2.2. It asks for smaller pages of the lists that carry texts, and of the pull requests where GitHub gives no answer to a full page; it holds the open work and the edit histories to what one answer to tehas can carry; and it reads all check suites of a branch's head, up to 1000. This release is published only after every Kani proof has passed on its commit. The interface between tehas and the plugin is that of v2.0.0-beta.1, unchanged.

### Changes

- The plugin asks for smaller pages of the lists that carry texts: where an answer is too large it asks again from the same place with a smaller page, and goes on to the end of the list. This holds for the open pull requests with their bodies, the open issues, and the comments with their edit histories. The first question is the one asked before, so an ordinary project costs no request more. A list of pull requests is still read up to a thousand.
- A page of pull requests that GitHub answers with a 502 or a 504, or refuses for its resource limits, is asked again with a smaller page. In a list without bodies, the pull requests read from there on say that their merge state is not known and give no size, because GitHub works out both for each pull request as it is asked. A pull request asked by its number always has both.
- The count of pull requests may change between two smaller pages of a list, and the list is read on.
- The open work and the edit histories of several bodies are held to what one answer to tehas can carry. An issue or a history that does not fit is told as cut for its own item, and the others are answered whole.
- The edit histories of several bodies are asked for one by one where one answer of GitHub cannot hold them all.
- The text of an issue in the open work stands once whole with its markers and once without them. The copy beside its ticket is left out. A read of one ticket gives its text as before.
- The check of a branch's head reads all check suites of that head, up to 1000, with those that come while it reads. It read the first hundred and told a head with more as cut. A head with up to a hundred suites is still read with one request; one with more is read page by page, and one with more than 1000 is told as cut.
- A pull request that closes many issues is read in parts. A list gives fifty of the issues each pull request closes. The plugin asks for the rest after the list is read, a hundred at a time and up to five hundred, with five requests to a call at most. A pull request from a fork that is still not whole is left out of the list, and the log names it by its number and says why. One whose branch is in the repository, or one asked for by its number, is never left out: the list, or the ticket it belongs to, then says that it is incomplete, and does not pass for a whole one.

### Adopter action

- You install nothing by hand. The release of tehas that carries this one checks its sum before it uses it. How to update a host stands in the notes of that release.
- This release needs tehas v2.2.3 or later.
- The tehas that carries this release pins its whole new entry. What moves is `dist_sha256`, the sum of the component, the sum of the route table and the sums of the operations; that tehas vets and pins them. The manifest and its reach are those of v2.0.2, byte for byte.
- Nine stored queries are new: `PullsListPage`, `PullsListViewerPage`, `PullsListBodiesPage`, `PullsListViewerBodiesPage`, `PullByNumber`, `IssueCommentEditsPage`, `BodyHistory`, `BranchChecksPage` and `ChangeCloses`. No stored query of v2.0.2 changes.
- Your GitHub App needs no permission that v2.0.2 did not need.

### Known issues

- An issue that was moved to another repository is told as unavailable, not as moved (tehas-app/tehas-plugin-github#354).
- Recent tags come in the order of the commits they name, not in the order they were made: a tag made later on an older commit comes after one made earlier on a newer commit (tehas-app/tehas-plugin-github#346).
- GitHub's error type of a refusal of a GraphQL answer reaches only the plugin's log. The interface between tehas and the plugin has no place for it in a refusal, so tehas cannot say it (tehas-app/tehas-factory#5669).
- When GitHub asks for a pause while calls are left, the pause is read as a limit, by the answer's date. Behind an industry older than v2.2.0-beta.5, the date is the gateway's and not GitHub's, so the pause can end early; from that release the gateway passes GitHub's date (tehas-app/tehas-industry#3146).
- A pull request with 3000 changed files or more cannot be read whole: GitHub lists no more than 3000.
- A history of an issue or a pull request, or a list, longer than one read of the plugin can take is refused as cut, never read in part; the factory then leaves such an issue out of its poll.
- A ticket that more than 20 pull requests are linked to, open, merged or closed, cannot be opened on the ticket page of the workshop (tehas-app/tehas-plugin-github#319).
- A GitHub App installed for more than 30 accounts gets no facts at all. Reading its installations past the first page needs the tehas adapter host to take query keys on a credential read, planned for tehas 2.3 (tehas-app/tehas-factory#5781, tehas-app/tehas-plugin-github#314).
- A comment that is edited in the second it was made is taken as not edited (tehas-app/tehas-plugin-github#320).
- A read of the comments of an issue or a pull request in which an edited comment's own history, as GitHub gives it, does not hold the comment's text, or names another editor than the comment does, is made once more; if the two still disagree, the read is told as inconsistent (`Unread(Inconsistent)`). Where that history holds no version at the comment's last edit, or only one that is deleted or empty, the read is refused as unsupported.
- The edit history of a comment edited more than 100 times, or more times than the read asks for, is refused as cut, never read in part. A read of the comment itself still names the account that last edited it.
- The pull request of a cycle is still opened by `gh` in its container, the `gh` that comes with this plugin's kit, with the token the host gives that container, and not through the plugin's calls (tehas-app/tehas-factory#5666).
- An attached file is refused when its name in its address holds a space, a percent sign, a question mark, a hash, a backslash or a letter outside plain ASCII (tehas-app/tehas-plugin-github#295).
- The list of open pull requests refuses a few filters that no part of tehas uses (tehas-app/tehas-plugin-github#145).
- Pictures and attached files of an issue in a private repository are not fetched. GitHub gives a picture of a private repository to an App only through its own render of the issue's body, as a short-lived signed link, and this release does not use that render. GitHub names no way for an App's token to fetch an attached file. The sources are GitHub's page on attaching files, https://docs.github.com/en/get-started/writing-on-github/working-with-advanced-formatting/attaching-files, which says only people with access to a private repository can view its files, and GitHub's answers in https://github.com/orgs/community/discussions/54551, which say a token made by Actions, the installation token of an App, has no such access and name the render of the body as the way to a picture. A way through that render is planned for tehas 2.3 (tehas-app/tehas-plugin-github#362); files of a public repository arrive as before. A factory that starts a cycle without such a picture or file, leaving it out with the reason, is tehas-app/tehas-factory#5775 (tehas-app/tehas-plugin-github#331).
- An edit that also sets again a marker of the item that stands amid its text, where the text goes in slices, is refused as unsupported, as in v2.0.1. A comment edit always carries its text, so setting again such a marker on a comment is refused even when its text does not change (tehas-app/tehas-plugin-github#360).

## v2.0.2 (2026-12-23)

A patch of v2.0.1 for tehas 2.2. It fetches an attached file in the own folder of a project named like `.github` or `x.lock`; it lets the text of a blueprint, a ticket or a comment be edited where its markers stand amid the text, each marker kept where it stood; and it reads what an issue waits on past GitHub's first page, so an issue that waits on more than 30 others can be given a wait or have one taken away. This release is published only after every Kani proof has passed on its commit. The interface between tehas and the plugin is that of v2.0.0-beta.1, unchanged.

### Changes

- What an issue waits on is read past GitHub's first page. Each read asks a hundred to a page, by `per_page` and `page`, and walks on while GitHub's Link promises a next page. An issue that waits on more than 30 others can now be given a wait or have one taken away. A list that still promises more past ten pages, a thousand, is refused as cut, as before. The route `issues.blocked_by` lists the two query keys, both numbers; its method, path, credential and permissions stay the same (tehas-app/tehas-plugin-github#314).
- An attached file in the own folder of a project whose name begins with a dot, as `.github`, or ends in `.lock`, as `x.lock`, through its `assets` or `files` link, is fetched. It was refused before any request (tehas-app/tehas-plugin-github#351).
- The text of a blueprint, a ticket or a comment whose body holds markers of its own between lines of its text, as on a body with markers amid its paragraphs, can now be edited. It was refused as unsupported before, and nothing was written. Each marker keeps its bytes where it stood, a marker that cannot be read too, and the new text goes around the markers: a marker beside lines the edit leaves alone stays beside them, and the markers inside the lines the edit changes go, in their order, to the start of the change. Adding a line to such a text sends the old body with that line added and nothing else moved. The plugin sends a person's text in slices cut only at its line ends, with nothing between them but the item's own bytes and line ends; its writer checks that the slices join to the person's text whole, each byte once and in order, before anything is sent. A new text with marker syntax in it is still refused as invalid, and a call that sets a marker that cannot be read is still refused (tehas-app/tehas-plugin-github#353).

### Adopter action

- You install nothing by hand. The release of tehas that carries this one checks its sum before it uses it. How to update a host stands in the notes of that release.
- The tehas that carries this release pins its whole new entry: the manifest's reach, `manifest_sha256`, `dist_sha256` and the sum of the component. The sum of the route table moves too: the route `issues.blocked_by` lists the paging keys `per_page` and `page` (tehas-app/tehas-plugin-github#314); that tehas vets and pins it.
- This release needs tehas v2.2.0-beta.1 or later, as v2.0.1 did: the world and the manifest are unchanged.
- Your GitHub App needs no permission that v2.0.1 did not need, and no stored query of the plugin changes.

### Known issues

- With a tehas that does not yet hold the fix of tehas-app/tehas-factory#5729, as v2.2.0-rc.1 and earlier, a list of issues that names no milestone asks GitHub for the issues with no milestone, so every issue that has a milestone is left out of it. The status lists, the shipped mark and the cleanup of closed running issues then miss such issues (tehas-app/tehas-factory#5729).
- An issue that was moved to another repository is told as unavailable, not as moved (tehas-app/tehas-plugin-github#354).
- Recent tags come in the order of the commits they name, not in the order they were made: a tag made later on an older commit comes after one made earlier on a newer commit (tehas-app/tehas-plugin-github#346).
- GitHub's error type of a refusal of a GraphQL answer reaches only the plugin's log. The interface between tehas and the plugin has no place for it in a refusal, so tehas cannot say it (tehas-app/tehas-factory#5669).
- When GitHub asks for a pause while calls are left, the pause is read as a limit only where tehas passes the plugin the answer's date, as tehas v2.2.0-beta.3 and later do; on v2.2.0-beta.1 and beta.2 it is read as a server error that passes. Behind an industry older than v2.2.0-beta.5, the date is the gateway's and not GitHub's, so the pause can end early; from that release the gateway passes GitHub's date (tehas-app/tehas-industry#3146).
- A pull request with 3000 changed files or more cannot be read whole: GitHub lists no more than 3000.
- A history of an issue or a pull request, or a list, longer than one read of the plugin can take is refused as cut, never read in part; the factory then leaves such an issue out of its poll.
- A ticket that more than 20 pull requests are linked to, open, merged or closed, cannot be opened on the ticket page of the workshop (tehas-app/tehas-plugin-github#319).
- A GitHub App installed for more than 30 accounts gets no facts at all. Reading its installations past the first page needs the tehas adapter host to take query keys on a credential read, planned for tehas 2.3 (tehas-app/tehas-factory#5781, tehas-app/tehas-plugin-github#314).
- A comment that is edited in the second it was made is taken as not edited (tehas-app/tehas-plugin-github#320).
- A read of the comments of an issue or a pull request in which an edited comment's own history, as GitHub gives it, does not hold the comment's text, or names another editor than the comment does, is made once more; if the two still disagree, the read is told as inconsistent (`Unread(Inconsistent)`). Where that history holds no version at the comment's last edit, or only one that is deleted or empty, the read is refused as unsupported.
- The edit history of a comment edited more than 100 times, or more times than the read asks for, is refused as cut, never read in part. A read of the comment itself still names the account that last edited it.
- The pull request of a cycle is still opened by `gh` in its container, the `gh` that comes with this plugin's kit, with the token the host gives that container, and not through the plugin's calls (tehas-app/tehas-factory#5666).
- An attached file is refused when its name in its address holds a space, a percent sign, a question mark, a hash, a backslash or a letter outside plain ASCII (tehas-app/tehas-plugin-github#295).
- The list of open pull requests refuses a few filters that no part of tehas uses (tehas-app/tehas-plugin-github#145).
- Pictures and attached files of an issue in a private repository are not fetched. GitHub gives a picture of a private repository to an App only through its own render of the issue's body, as a short-lived signed link, and this release does not use that render. GitHub names no way for an App's token to fetch an attached file. The sources are GitHub's page on attaching files, https://docs.github.com/en/get-started/writing-on-github/working-with-advanced-formatting/attaching-files, which says only people with access to a private repository can view its files, and GitHub's answers in https://github.com/orgs/community/discussions/54551, which say a token made by Actions, the installation token of an App, has no such access and name the render of the body as the way to a picture. A way through that render is planned for tehas 2.3 (tehas-app/tehas-plugin-github#362); files of a public repository arrive as before. A factory that starts a cycle without such a picture or file, leaving it out with the reason, is tehas-app/tehas-factory#5775 (tehas-app/tehas-plugin-github#331).
- An edit that also sets again a marker of the item that stands amid its text, where the text goes in slices, is refused as unsupported, as in v2.0.1. A comment edit always carries its text, so setting again such a marker on a comment is refused even when its text does not change (tehas-app/tehas-plugin-github#360).

## v2.0.1 (2026-12-22)

A patch of v2.0.0 for tehas 2.2. It lets the text of a blueprint or a ticket be edited where its markers stood in the way, and a comment quote a marker as tehas cites one; it reads a contributor as an outside author everywhere and keeps a branch's checks when a check suite's App is gone; it gives a token to a project named like `.github` or `x.lock`; and it lets the edit and the close of a change go through on a token that holds issues write but not pull requests write. This release is published only after every Kani proof has passed on its commit. The interface between tehas and the plugin is that of v2.0.0-beta.1, unchanged.

### Changes

- A project whose name begins with a dot, as `.github`, or ends in `.lock` gets a token, so a factory can work on it. Five routes put the project's name into their path: the App's installation of the project, the standing permission of an account on it, the two reads of its own attached files and its source archive. Their variable `name` changes its type from `tag` to `filename`. A tag holds git's rules for a ref, which refuse both names; a filename takes them and still refuses `.`, `..` and a name with a slash. The method, the path and the permissions each route asks stay the same; the sha256 of the route table moves, so the factory pins the new table (tehas-app/tehas-plugin-github#310). One place stays as it was: the attachment fetch still refuses a link to the attachments in the own folder of such a project (its `assets` and `files` forms) before any request, by the plugin's own ruled rule for the project word.
- An edit of a blueprint or a ticket whose body holds only its own markers is no longer refused as invalid when the new text ends in a line end or starts with a blank line. The text goes as it was given, and the markers stay where they stood. A text that still cannot be placed is refused as unsupported (tehas-app/tehas-plugin-github#328).
- An edit that drops a marker standing alone between two paragraphs, with a blank line on each side, now goes through and leaves the two paragraphs with one blank line between them, in either line ending, as the factory does since tehas-app/tehas-factory#5597. It was refused as unsupported before, and the marker stayed on the item. Blank lines the text already held keep their bytes, and any other change to the item's own text is still refused (tehas-app/tehas-plugin-github#332).
- A comment, a note or a text that quotes a marker in a code span, as tehas itself does when it cites one, or that holds a marker in fenced code, is no longer refused as invalid: such a marker is the text's words, and the plugin reads it back as no marker. A body that already holds such a quote can be edited too. A marker or a wrapper outside code, one in a code span that does not close, one between two code spans and one in a quote are still refused as invalid, and nothing is written (tehas-app/tehas-plugin-github#339).
- The text of a blueprint, a ticket or a comment whose body holds a marker of its own that cannot be read, such as a blocked marker that names no issue, can now be edited where that marker stands alone on its line. Each such marker stays as the bytes GitHub holds, where it stood; no edit writes one. Where any marker of the item stands between lines of its text, as on a body with markers amid its paragraphs, the edit is still refused as unsupported, and no longer as invalid (tehas-app/tehas-plugin-github#344).
- An author whom GitHub calls a contributor, a first-time contributor, a first timer, none or a mannequin is read as an outside author everywhere: on a pull request, in the lists of changes and of tickets, and when one issue is read. Before, only one issue's read did so, and the other reads gave every such word but none as unknown. A word GitHub does not use is still unknown, and an answer that gives no word still gives no relation (tehas-app/tehas-plugin-github#345).
- The edit and the close of a change work when the token holds issues write but not pull requests write. They still send `pulls.update` first. When GitHub refuses it with its 403 "Resource not accessible by integration" (to an App's token) or "Resource not accessible by personal access token" (to a fine-grained personal access token), they send the same fields once by `issues.update`, which takes a pull request's number too, and read its answer as an issue of the same repository and number. The same words beside a sign of a limit (`x-ratelimit-remaining: 0` or a `retry-after`) are the limit, as before. A write that may have landed is settled by one read of the change, never sent again. A close whose issue answer says the pull request was merged meanwhile is refused as the close of a merged pull request is, `Refused(Invalid)`. Any other refusal of `pulls.update` is answered as before, and the open, the merge and the proposal stay on the pull requests' routes. The method entries `code-host-writes.edit_change` and `code-host-writes.close_change` now name the new route `issues.update` after `pulls.update`, and their writes go from 1 to 2, the most one call can send; the host's vetting of the entries must take both (tehas-app/tehas-factory#5661, tehas-app/tehas-plugin-github#350).
- The edit and the close now each reserve two writes, the number of writes the port call allows: a host that holds them out of the pass's budget before the call refuses them as spent, before the first byte leaves, in a pass with one write left, where it took them before (tehas-app/tehas-factory#5661, tehas-app/tehas-plugin-github#350).
- A check suite whose GitHub App no longer exists (GitHub answers `"app": null`) no longer makes a branch's checks unreadable. Its runs are kept, apart from the runs of every App that still stands, and the other suites, runs and statuses of the branch are read as before (tehas-app/tehas-plugin-github#352).

### Adopter action

- You install nothing by hand. The release of tehas that carries this one checks its sum before it uses it. How to update a host stands in the notes of that release.
- The tehas that carries this release pins its whole new entry: the manifest's reach, `manifest_sha256`, `dist_sha256` and the sum of the component. The sum of the route table moves too: five routes type the project's name as a filename (tehas-app/tehas-plugin-github#310), and two write entries name a second route (tehas-app/tehas-plugin-github#350).
- That tehas vets the two write entries `code-host-writes.edit_change` and `code-host-writes.close_change`, which now name `issues.update` after `pulls.update`, with writes 2: a host that holds a call's writes out of the pass's budget before the call holds two for each edit and close of a change, so a pass with one write left refuses them as spent.
- This release needs tehas v2.2.0-beta.1 or later, as v2.0.0 did.
- Your GitHub App needs no permission that v2.0.0 did not need, and no stored query of the plugin changes.

### Known issues

- With a tehas that does not yet hold the fix of tehas-app/tehas-factory#5729, as v2.2.0-rc.1 and earlier, a list of issues that names no milestone asks GitHub for the issues with no milestone, so every issue that has a milestone is left out of it. The status lists, the shipped mark and the cleanup of closed running issues then miss such issues (tehas-app/tehas-factory#5729).
- An attached file in the own folder of a project whose name begins with a dot or ends in `.lock`, through its `assets` or `files` link, is refused before any request (tehas-app/tehas-plugin-github#351).
- An issue that was moved to another repository is told as unavailable, not as moved (tehas-app/tehas-plugin-github#354).
- Recent tags come in the order of the commits they name, not in the order they were made: a tag made later on an older commit comes after one made earlier on a newer commit (tehas-app/tehas-plugin-github#346).
- GitHub's error type of a refusal of a GraphQL answer reaches only the plugin's log. The interface between tehas and the plugin has no place for it in a refusal, so tehas cannot say it (tehas-app/tehas-factory#5669).
- When GitHub asks for a pause while calls are left, the pause is read as a limit only where tehas passes the plugin the answer's date, as tehas v2.2.0-beta.3 and later do; on v2.2.0-beta.1 and beta.2 it is read as a server error that passes. Behind an industry older than v2.2.0-beta.5, the date is the gateway's and not GitHub's, so the pause can end early; from that release the gateway passes GitHub's date (tehas-app/tehas-industry#3146).
- A pull request with 3000 changed files or more cannot be read whole: GitHub lists no more than 3000.
- A history of an issue or a pull request, or a list, longer than one read of the plugin can take is refused as cut, never read in part; the factory then leaves such an issue out of its poll.
- A ticket that more than 20 pull requests are linked to, open, merged or closed, cannot be opened on the ticket page of the workshop (tehas-app/tehas-plugin-github#319).
- An issue that already waits for more than 30 others cannot be given a wait or have one taken away. A GitHub App installed for more than 30 accounts gets no facts at all (tehas-app/tehas-plugin-github#314).
- A comment that is edited in the second it was made is taken as not edited (tehas-app/tehas-plugin-github#320).
- A read of the comments of an issue or a pull request in which an edited comment's own history, as GitHub gives it, does not hold the comment's text, or names another editor than the comment does, is made once more; if the two still disagree, the read is told as inconsistent (`Unread(Inconsistent)`). Where that history holds no version at the comment's last edit, or only one that is deleted or empty, the read is refused as unsupported.
- The edit history of a comment edited more than 100 times, or more times than the read asks for, is refused as cut, never read in part. A read of the comment itself still names the account that last edited it.
- The pull request of a cycle is still opened by `gh` in its container, the `gh` that comes with this plugin's kit, with the token the host gives that container, and not through the plugin's calls (tehas-app/tehas-factory#5666).
- An attached file is refused when its name in its address holds a space, a percent sign, a question mark, a hash, a backslash or a letter outside plain ASCII (tehas-app/tehas-plugin-github#295).
- The list of open pull requests refuses a few filters that no part of tehas uses (tehas-app/tehas-plugin-github#145).
- Pictures and attached files of an issue in a private repository are not fetched (tehas-app/tehas-plugin-github#331).
- The text of a blueprint or a ticket whose markers stand between lines of its text, such as a body with a marker that cannot be read amid its paragraphs, cannot be edited: the edit is refused as unsupported, and nothing is written (tehas-app/tehas-plugin-github#353).

## v2.0.0 (2026-12-22)

The release of the plugin for tehas 2.2. Over v2.0.0-rc.2, it reads each pull request of the changes delta with its body and the issues it closes, it reads a marker a person writes in a comment on an issue, and it reads the source archive of a commit, which GitHub refused before. Its tests now replay what GitHub answered for a repository seeded for the factory's port laws, and each of those laws that no recording can make pass is named with its ticket. This release is published only after every Kani proof has passed on its commit. The interface between tehas and the plugin is that of v2.0.0-beta.1, unchanged.

For an adopter of v1.0.0: that release was the package tehas 2.1 carries, where the path through this plugin is off by default and every factory uses the GitHub code built into tehas. In tehas 2.2 what a factory reads and writes on GitHub goes through this plugin; the notes of tehas 2.2 name the calls that still reach GitHub another way: the cycle's own gh (under Known issues here), the checks and tokens of tehas setup and tehas adapter check, and git's fetches and pushes. The plugin names each request alone while tehas fills in the token and keeps every key and the tokens of the plugin's requests to itself. This release pairs with tehas 2.2, from v2.2.0-beta.1 on, and your GitHub App needs no permission that the setup guide of 2.1 did not name. You install nothing by hand: the release of tehas 2.2 that carries it brings it to your host. The changes below are the step from v2.0.0-rc.2, the last release candidate.

### Changes

Coming from v2.0.0-rc.2:

- The replay book holds recordings of a private repository seeded for the factory's port laws, taken with an installation token of the test App and restated to acme/widget and tehas-app/tehas-rec-releases, owner, name, logins, ids and URLs alike. The keys made-up files answered before point at them, so the laws that read one list against another read one world. The port laws no recording can make pass are listed as not run in tests/replay/NOT_SERVED.md, each with its reason (tehas-app/tehas-plugin-github#324).
- The changes delta reads each pull request with its body, without the change's own markers, and with the issues that body says it closes. A pull request's closing reference to an issue of the same repository is named as that repository's, not as one of another project (tehas-app/tehas-plugin-github#333).
- An issue's notes, as the board reads them, are the comments of the issue's own blueprint, and the work item's notes stay empty, as the ports' contract says for a ticket that is one item with its blueprint. A marker a person writes in a comment on an issue, such as a blocked marker naming its blockers, is now seen by every reader of the ticket's comments (tehas-app/tehas-plugin-github#335).
- The source archive of a commit asks GitHub's tarball endpoint with `application/vnd.github+json`, the media type GitHub's REST reference gives it. It asked with `application/octet-stream`, which GitHub answers with 415, so no archive was read. The endpoint answers with a redirect to the code store, and the hop keeps the same accept (tehas-app/tehas-plugin-github#336).

### Adopter action

- You install nothing by hand. The release of tehas that carries this one checks its sum before it uses it. How to update a host stands in the notes of that release.
- This release needs tehas v2.2.0-beta.1 or later, as v2.0.0-rc.2 did.
- Your GitHub App needs no permission that v2.0.0-rc.2 did not need.
- A host that still has the names of 2.1, such as `TEHAS_GITHUB_APP_ID` and `github-app.pem`, is read by tehas 2.2, which gives a notice with the new name of each. Rename them before 2.3, which no longer reads them. The setup guide lists both names of each.

### Known issues

- With a tehas that does not yet hold the fix of tehas-app/tehas-factory#5729, as v2.2.0-rc.1 and earlier, a list of issues that names no milestone asks GitHub for the issues with no milestone, so every issue that has a milestone is left out of it. The status lists, the shipped mark and the cleanup of closed running issues then miss such issues (tehas-app/tehas-factory#5729).
- A comment that quotes a marker as code, in the form tehas itself gives when it cites one, is refused as invalid and not posted (tehas-app/tehas-plugin-github#339).
- The text of a blueprint, a ticket or a comment whose body holds a marker that cannot be read, such as a blocked marker that names no issue, cannot be edited: the edit is refused as invalid, and nothing is written (tehas-app/tehas-plugin-github#344).
- An author whom GitHub calls a contributor, one with commits in the repository and no other tie to it, is read as unknown on a pull request and in the lists of tickets, and as an outside author when one issue is read (tehas-app/tehas-plugin-github#345).
- Recent tags come in the order of the commits they name, not in the order they were made: a tag made later on an older commit comes after one made earlier on a newer commit (tehas-app/tehas-plugin-github#346).
- GitHub's error type of a refusal of a GraphQL answer reaches only the plugin's log. The interface between tehas and the plugin has no place for it in a refusal, so tehas cannot say it (tehas-app/tehas-factory#5669).
- An edit of a blueprint or a ticket whose body holds only its own markers is refused as invalid when the new text ends in a line end or starts with a blank line (tehas-app/tehas-plugin-github#328).
- When GitHub asks for a pause while calls are left, the pause is read as a limit only where tehas passes the plugin the answer's date, as tehas v2.2.0-beta.3 and later do; on v2.2.0-beta.1 and beta.2 it is read as a server error that passes. Behind an industry older than v2.2.0-beta.5, the date is the gateway's and not GitHub's, so the pause can end early; from that release the gateway passes GitHub's date (tehas-app/tehas-industry#3146).
- A pull request with 3000 changed files or more cannot be read whole: GitHub lists no more than 3000.
- A history of an issue or a pull request, or a list, longer than one read of the plugin can take is refused as cut, never read in part; the factory then leaves such an issue out of its poll (tehas-app/tehas-plugin-github#301).
- A ticket that more than 20 pull requests are linked to, open, merged or closed, cannot be opened on the ticket page of the workshop (tehas-app/tehas-plugin-github#319).
- An issue that already waits for more than 30 others cannot be given a wait or have one taken away. A GitHub App installed for more than 30 accounts gets no facts at all (tehas-app/tehas-plugin-github#314).
- An issue that was moved to another repository is told as unavailable, not as moved (tehas-app/tehas-plugin-github#314).
- A project whose name begins with a dot, as `.github`, or ends in `.lock` gets no token, so a factory cannot work on it (tehas-app/tehas-plugin-github#310).
- A comment that is edited in the second it was made is taken as not edited (tehas-app/tehas-plugin-github#320).
- The pull request of a cycle is still opened by `gh` in its container, the `gh` that comes with this plugin's kit, with the token the host gives that container, and not through the plugin's calls (tehas-app/tehas-factory#5666).
- An attached file is refused when its name in its address holds a space, a percent sign, a question mark, a hash, a backslash or a letter outside plain ASCII (tehas-app/tehas-plugin-github#295).
- The list of open pull requests refuses a few filters that no part of tehas uses (tehas-app/tehas-plugin-github#145).
- Pictures and attached files of an issue in a private repository are not fetched (tehas-app/tehas-plugin-github#331).

## v2.0.0-rc.2 (2026-12-21)

The second release candidate of the plugin for tehas 2.2. It tells a GraphQL answer in which GitHub ran nothing as GitHub's refusal, and it lets a blueprint's body be read and given back. This release is published only after every Kani proof has passed on its commit. The interface between tehas and the plugin is that of v2.0.0-beta.1.

### Changes

Coming from v2.0.0-rc.1:

- A GraphQL answer in which GitHub ran nothing and said why, with errors and no data, is told as a refusal and not as an answer that cannot be read. A page or a cost past GitHub's limits, such as `EXCESSIVE_PAGINATION`, is refused as invalid, any other error as an unknown refusal. The plugin's log names the operation and GitHub's error type, never the error's message (tehas-app/tehas-plugin-github#323).
- In the open work, an issue whose own read was refused, by GitHub or by the host, answers that refusal. Before, it was told as cut, as if its answer were longer than its bound. The other issues still answer, and the refusal is recorded once for the read (tehas-app/tehas-plugin-github#323).
- A blueprint's body, read and given back with a change, is edited and not refused, unless a marker of the blueprint stands amid its text, between lines of the text: such a body is still refused as unsupported after the read. Otherwise the markers the stored body holds are kept where they stood, and the marker of another item the read gave as text is taken back. A marker of ours the read did not give is still refused as invalid, before any request, or after the read alone for another item's marker the stored body does not hold as often. An edit over a stored body that holds marker syntax the edit could not give back, such as a marker in code or another item's marker left open, is refused as unsupported after the read, with nothing written. Where another item's marker stands in the body, a line end at the end of the text or a blank line at its start is not refused (tehas-app/tehas-plugin-github#325).

### Adopter action

- You install nothing by hand. The release of tehas that carries this one checks its sum before it uses it. How to update a host stands in the notes of that release.
- This release needs tehas v2.2.0-beta.1 or later, as v2.0.0-rc.1 did.
- Your GitHub App needs no permission that v2.0.0-rc.1 did not need.
- A host that still has the names of 2.1, such as `TEHAS_GITHUB_APP_ID` and `github-app.pem`, is read by tehas 2.2, which gives a notice with the new name of each. Rename them before 2.3, which no longer reads them. The setup guide lists both names of each.

### Known issues

- GitHub's error type of such a refusal reaches only the plugin's log. The interface between tehas and the plugin has no place for it in a refusal, so tehas cannot say it (tehas-app/tehas-factory#5669).
- An edit of a blueprint or a ticket whose body holds only its own markers is refused as invalid when the new text ends in a line end or starts with a blank line (tehas-app/tehas-plugin-github#328).
- When GitHub asks for a pause while calls are left, the pause is read as a limit only where tehas passes the plugin the answer's date, as tehas v2.2.0-beta.3 and later do; on v2.2.0-beta.1 and beta.2 it is read as a server error that passes. Behind an industry, the date is the gateway's and not GitHub's, so the pause can end early (tehas-app/tehas-industry#3146).
- A pull request with 3000 changed files or more cannot be read whole: GitHub lists no more than 3000.
- A history of an issue or a pull request, or a list, longer than one read of the plugin can take is refused as cut, never read in part; the factory then leaves such an issue out of its poll (tehas-app/tehas-plugin-github#301).
- A ticket that more than 20 pull requests are linked to, open, merged or closed, cannot be opened on the ticket page of the workshop (tehas-app/tehas-plugin-github#319).
- An issue that already waits for more than 30 others cannot be given a wait or have one taken away. A GitHub App installed for more than 30 accounts gets no facts at all (tehas-app/tehas-plugin-github#314).
- An issue that was moved to another repository is told as unavailable, not as moved (tehas-app/tehas-plugin-github#314).
- A project whose name begins with a dot, as `.github`, or ends in `.lock` gets no token, so a factory cannot work on it (tehas-app/tehas-plugin-github#310).
- A comment that is edited in the second it was made is taken as not edited (tehas-app/tehas-plugin-github#320).
- The pull request of a cycle is still opened by `gh` in its container, with the token the host gives that container, and not through the plugin's calls (tehas-app/tehas-factory#5181, tehas-app/tehas-factory#5666).
- An attached file is refused when its name in its address holds a space, a percent sign, a question mark, a hash, a backslash or a letter outside plain ASCII (tehas-app/tehas-plugin-github#295).
- The list of open pull requests refuses a few filters that no part of tehas uses (tehas-app/tehas-plugin-github#145).
- Pictures and attached files of an issue in a private repository are not fetched.

## v2.0.0-rc.1 (2026-12-21)

The first release candidate of the plugin for tehas 2.2. Its code is that of v2.0.0-beta.3, and this release is published only after every Kani proof has passed on its commit. The interface between tehas and the plugin is that of v2.0.0-beta.1.

### Changes

Coming from v2.0.0-beta.3:

- The plugin's version is 2.0.0-rc.1. Nothing else changes.

### Adopter action

- You install nothing by hand. The release of tehas that carries this one checks its sum before it uses it. How to update a host stands in the notes of that release.
- This release needs tehas v2.2.0-beta.1 or later, as v2.0.0-beta.3 did.
- Your GitHub App needs no permission that v2.0.0-beta.3 did not need.
- A host that still has the names of 2.1, such as `TEHAS_GITHUB_APP_ID` and `github-app.pem`, is read by tehas 2.2, which gives a notice with the new name of each. Rename them before 2.3, which no longer reads them. The setup guide lists both names of each.

### Known issues

- When GitHub asks for a pause while calls are left, the pause is read as a limit only where tehas passes the plugin the answer's date, as tehas v2.2.0-beta.3 and later do; on v2.2.0-beta.1 and beta.2 it is read as a server error that passes. Behind an industry, the date is the gateway's and not GitHub's, so the pause can end early (tehas-app/tehas-industry#3146).
- A pull request with 3000 changed files or more cannot be read whole: GitHub lists no more than 3000.
- A history of an issue or a pull request, or a list, longer than one read of the plugin can take is refused as cut, never read in part; the factory then leaves such an issue out of its poll (tehas-app/tehas-plugin-github#301).
- A ticket that more than 20 pull requests are linked to, open, merged or closed, cannot be opened on the ticket page of the workshop (tehas-app/tehas-plugin-github#319).
- An issue that already waits for more than 30 others cannot be given a wait or have one taken away. A GitHub App installed for more than 30 accounts gets no facts at all (tehas-app/tehas-plugin-github#314).
- An issue that was moved to another repository is told as unavailable, not as moved (tehas-app/tehas-plugin-github#314).
- A project whose name begins with a dot, as `.github`, or ends in `.lock` gets no token, so a factory cannot work on it (tehas-app/tehas-plugin-github#310).
- A comment that is edited in the second it was made is taken as not edited (tehas-app/tehas-plugin-github#320).
- The pull request of a cycle is still opened by `gh` in its container, with the token the host gives that container, and not through the plugin's calls (tehas-app/tehas-factory#5181).
- An attached file is refused when its name in its address holds a space, a percent sign, a question mark, a hash, a backslash or a letter outside plain ASCII (tehas-app/tehas-plugin-github#295).
- The list of open pull requests refuses a few filters that no part of tehas uses (tehas-app/tehas-plugin-github#145).
- Pictures and attached files of an issue in a private repository are not fetched.

## v2.0.0-beta.3 (2026-12-20)

The third beta of the plugin for tehas 2.2. Lists that held one odd entry are read, a long history is read whole, searches and lists take more, and the waits, parts and labels of a ticket are held as GitHub gives them. The interface between tehas and the plugin is that of v2.0.0-beta.1. For test hosts only.

### Changes

Coming from v2.0.0-beta.2:

- A request that GitHub refuses for its content, with 422 Validation Failed or 400 Bad Request, is told as a refusal of its content, no longer as an answer that cannot be read
- A check run whose App no longer exists is kept as a run of no App the project uses, and the list of checks beside it is read; before, it made the whole list unread
- An issue closed by a project board, or with no one named as its closer, is read as closed by someone unknown, no longer left unread
- A comment last edited by an account that was deleted is read as edited by GitHub's ghost account, and the list of who edited the comments of that issue is read with it
- An installation of the GitHub App that belongs to an enterprise, or that names no account, is left out, and the App's other installations are read; before, it made the facts of the App unread
- The App's installations past GitHub's first page of 30 are told as a list that is cut, no longer as if the first 30 were all of them (tehas-app/tehas-plugin-github#314)
- When a wait is added or taken away, and GitHub says the issue waits for more than the 30 it answers, the change is refused as cut and nothing is sent; before, the first 30 were taken as all (tehas-app/tehas-plugin-github#314)
- A wait or a parent in another repository is compared by its owner, its name and its number, no longer by its number alone, so it is never taken for the issue of the same number in this one
- An archived label of the factory no longer counts as there: the plugin brings it back, and with it the label is no longer archived
- An account name of a member of an enterprise with managed users, which holds an underscore as in `handle_shortcode`, is taken
- A recent list or a count narrowed to a milestone searches by the milestone's title, which is what GitHub's search takes, so the issues of the milestone are found. A milestone the project does not have is told as not found before the search
- `tickets.delta` gives each issue its sub-issues with their titles and links. There, and in `tickets.recent` and `tickets.search`, a parent in the same repository is named as one of this project; before, it was named as one of another project. The other reads that give sub-issues give their titles and links too
- The whole history of an issue, and the whole activity of a pull request, are read past 100 events, page by page, up to the number asked for. Before, such a read was refused as cut. More events than asked for, or more than one call can read, are still refused as cut (tehas-app/tehas-plugin-github#301)
- A search takes titles with accented letters, apostrophes and square or curly brackets, and a title too long for GitHub's search is looked for by its first words. Both were refused before. Round brackets were taken before and still are. A search by fewer words can find more than the one title
- `tickets.list` reads up to 5000 issues where it filters by any of several labels; it stopped at 1000
- `tickets.recent` with many labels works in a repository with a long name. It asks GitHub in several searches and answers with one list
- A delta of pull requests or of issues never says that more waits when it holds nothing
- `tickets.marks` says when each label was made

### Adopter action

- You install nothing by hand. The release of tehas that carries this one checks its sum before it uses it. How to update a host stands in the notes of that release.
- This release needs tehas v2.2.0-beta.1 or later, as v2.0.0-beta.2 did.
- Your GitHub App needs no permission that v2.0.0-beta.2 did not need.
- A host that still has the names of 2.1, such as `TEHAS_GITHUB_APP_ID` and `github-app.pem`, is read by tehas 2.2, which gives a notice with the new name of each. Rename them before 2.3, which no longer reads them. The setup guide lists both names of each.

### Known issues

- The proofs of `src/status.rs` under Kani, the model checker, were not run for this beta.
- When GitHub asks for a pause while calls are left, the pause is read as a server error that passes, not as a limit that ends with the pause. The plugin reads the pause only once tehas passes it the `date` of an answer, which no release of tehas does yet.
- A pull request with 3000 changed files or more cannot be read whole: GitHub lists no more than 3000 (tehas-app/tehas-plugin-github#316).
- A ticket that more than 20 pull requests are linked to, open, merged or closed, cannot be opened on the ticket page of the workshop (tehas-app/tehas-plugin-github#312).
- An issue that already waits for more than 30 others cannot be given a wait or have one taken away. A GitHub App installed for more than 30 accounts gets no facts at all (tehas-app/tehas-plugin-github#314).
- An issue that was moved to another repository is told as unavailable, not as moved (tehas-app/tehas-plugin-github#314).
- A project whose name begins with a dot, as `.github`, or ends in `.lock` gets no token, so a factory cannot work on it (tehas-app/tehas-plugin-github#310).
- A comment that is edited in the second it was made is taken as not edited (tehas-app/tehas-plugin-github#293).
- The pull request of a cycle is still opened by `gh` in its container, with the token the host gives that container, and not through the plugin's calls (tehas-app/tehas-factory#5181).
- An attached file is refused when its name in its address holds a space, a percent sign, a question mark, a hash or a letter outside plain ASCII (tehas-app/tehas-plugin-github#295).
- The list of open pull requests refuses a few filters that no part of tehas uses (tehas-app/tehas-plugin-github#145).

## v2.0.0-beta.2 (2026-12-20)

The second beta of the plugin for tehas 2.2. The open work of the board is answered when issues have a long history, a pull request with many files is read whole, an attached file keeps the name the person gave it, and the `gh` of the containers runs more reads on a read-only instance. The interface between tehas and the plugin is that of v2.0.0-beta.1. For test hosts only.

### Changes

Coming from v2.0.0-beta.1:

- The open work of the board reads an open issue with a long history of marks and titles: its events and its notes are read in documents of their own after the queue's last page. What is read for one issue, and for all such issues in one read, has a limit. An issue past it is given as unread, never as whole, and every other issue of the queue is still answered
- When the open issues with a long history are more than one read of the board has room for, those that carry a mark of the factory (`tehas:ready`, `tehas:running`, `epic` and the others) are read first, and after them the ones with the shortest history. A label of the project's own does not change the order
- A part of one issue that is refused, or that the time or the rate limit of the read leaves no room for, leaves that issue unread, and the rest of the open work is answered beside it. The reason is in the reports of the read. A refusal of the queue's own document still ends the read, and so does GitHub's answer that the App is signed out or denied. When a denial comes to the read of a single issue, the log names the issue
- The newest events of one ticket, asked by `tickets.history` and by the ticket read with a window of history, are read with the issue's number on every page
- A 403 that carries `retry-after`, or GitHub's earlier words for a secondary limit, is read as a rate limit, not as a denied access
- A pull request with more than 100 changed files is read whole, page by page. GitHub lists at most 3000 files of a pull request, so one with 3000 files or more is refused as cut, and is never shown in part as if it were whole (tehas-app/tehas-plugin-github#316)
- The plugin gives an attached file the name the person gave it, as the words of its link hold it; tehas does not show it yet: `two words.txt`, where the address on GitHub says `two.words.txt`. A character that cannot stand in a file name is a `_`. The name in the address is taken where the link has no words, and where the words end in another way than that name, as in `[see the log](.../log.txt)`
- On a read-only instance `gh api` reads a project, a branch, a check or a search of any name, when the name stands in the path or is given as a field. A name with the letters "mutation" in it, as in a branch `fix-mutation`, made the guard take the read for a write, and the read was not run. A graphql query that is no mutation and has the word in its own text is not run and ends with exit 64 and a line that says why: give such a name as a field, `-F name=...`. So do a graphql query sent with `-X GET`, the bare word `mutation` as the whole endpoint, and, when `operationName` is given, a document that holds a mutation and does not begin with it
- On a read-only instance a graphql query that is no mutation runs with `-X POST` too, which is what `gh` sends for it anyway
- The setup guide of the GitHub App names the settings, the files and the commands as tehas 2.2 has them: `TEHAS_ADAPTER_APP_ID`, `adapter-app.pem` and `tehas adapter check`. A host of 2.1 may keep its older names until 2.3, and the guide lists them

### Adopter action

- You install nothing by hand. The release of tehas that carries this one checks its sum before it uses it. How to update a host stands in the notes of that release.
- This release needs tehas v2.2.0-beta.1 or later, as v2.0.0-beta.1 did.
- Your GitHub App needs no permission that v2.0.0-beta.1 did not need.
- A host that still has the names of 2.1, such as `TEHAS_GITHUB_APP_ID` and `github-app.pem`, is read by tehas 2.2, which gives a notice with the new name of each. Rename them before 2.3, which no longer reads them. The setup guide lists both names of each.

### Known issues

- The proofs of `src/status.rs` under Kani, the model checker, were not run for this beta.
- The whole history of one issue, asked by itself, is refused as cut when it has more than 100 events. The newest events of it are read, and so is the open work of the board (tehas-app/tehas-plugin-github#301).
- A pull request with 3000 changed files or more cannot be read whole: GitHub lists no more than 3000 (tehas-app/tehas-plugin-github#316).
- A ticket that more than 20 pull requests are linked to, open, merged or closed, cannot be opened on the ticket page of the workshop (tehas-app/tehas-plugin-github#312).
- One odd entry can make a whole list unreadable: an issue closed by a project board, an App installation of an enterprise, a check whose App no longer exists. A comment last edited by a deleted account is read, but the list of who edited the comments of that issue is not (tehas-app/tehas-plugin-github#314).
- When a wait is added or taken away, what the issue waits for already is read to the first 30. The list of the projects an App is installed for is read to the first 30 too (tehas-app/tehas-plugin-github#314).
- A search for the issues of a milestone asks with the number of the milestone, and GitHub's search takes its title, so it can miss them (tehas-app/tehas-plugin-github#314).
- An issue that was moved to another project, and a request that GitHub refuses for its content, are told as an answer that cannot be read (tehas-app/tehas-plugin-github#314).
- A sub-issue, or an issue that another one waits for, that lies in another repository is compared by its number alone, so it can be taken for the issue of the same number in this one (tehas-app/tehas-plugin-github#314).
- A label that was archived counts as one that can be used (tehas-app/tehas-plugin-github#314).
- An account name with an underscore, as a company's managed accounts have, is refused (tehas-app/tehas-plugin-github#314).
- A project whose name begins with a dot, as `.github`, or ends in `.lock` gets no token, so a factory cannot work on it (tehas-app/tehas-plugin-github#310).
- A comment that is edited in the second it was made is taken as not edited (tehas-app/tehas-plugin-github#293).
- The pull request of a cycle is still opened by `gh` in its container, with the token the host gives that container, and not through the plugin's calls (tehas-app/tehas-factory#5181).
- An attached file is refused when its name in its address holds a space, a percent sign, a question mark, a hash or a letter outside plain ASCII (tehas-app/tehas-plugin-github#295).
- The list of open pull requests refuses a few filters that no part of tehas uses (tehas-app/tehas-plugin-github#145).

## v2.0.0-beta.1 (2026-12-20)

The first beta of the plugin for tehas 2.2. In 2.1 the plugin came with tehas but was switched off by default. In 2.2 tehas itself has no GitHub code any more: what it reads and writes there goes through this plugin, with one exception under Known issues. From here on the interface only grows: nothing that a factory uses is taken away or renamed before v2.0.0. For test hosts only.

### Changes

Coming from v1.0.0, the plugin of tehas 2.1:

- The plugin does the work now. It reads and writes issues, pull requests, labels, milestones, releases and files. v1.0.0 refused many of these (tehas-app/tehas-factory#5102, tehas-app/tehas-factory#5103, tehas-app/tehas-factory#5104)
- Tokens, sign in and the making of a GitHub App go through the plugin. It names the request alone; tehas fills in the values and keeps every token, key and code to itself (tehas-app/tehas-plugin-github#120)
- What an account may do on a project is read by tehas itself. The word of the plugin cannot raise it (tehas-app/tehas-factory#5243)
- Long lists are read page by page: open issues, releases, tags, labels, milestones and the notes of an issue. A list that is too long is refused or says that it was cut, and is never shown in part as if it were whole (tehas-app/tehas-plugin-github#300, tehas-app/tehas-plugin-github#301)
- The plugin says who edited a comment, and refuses to name anybody when the text and its history do not agree (tehas-app/tehas-plugin-github#133)
- Files and pictures attached to an issue are fetched by their real name, `Cargo.lock` and `.env.example` too. A link into the files of another project is refused (tehas-app/tehas-plugin-github#144, tehas-app/tehas-plugin-github#295)
- The holds and marks that an industry leaves in issues are read and written as in 2.1 (tehas-app/tehas-plugin-github#299)
- The plugin brings the `gh` program for the containers of a factory. It files, edits and comments on issues through the host. What the host cannot do is refused in one line that names `tehas-ask` (tehas-app/tehas-plugin-github#125)

Coming from v2.0.0-alpha.16, every route and every stored query was held against the API descriptions that GitHub publishes:

- The notes that reviewers leave on the files of a pull request are read. They were asked at an address that GitHub does not have, in v1.0.0 too (tehas-app/tehas-plugin-github#312)
- The search for recent issues, which the daily tidy uses, is answered past its first page. GitHub refused it for a word that a search does not have (tehas-app/tehas-plugin-github#312)
- The read of the issues that block another one no longer asks for one name in two meanings (tehas-app/tehas-plugin-github#312)
- Making an issue a part of another, making it wait for another, and ending that wait are told as done when GitHub has done them. Before, the plugin told of an answer it could not read (tehas-app/tehas-plugin-github#313)
- A merge by the project's own default way is refused at once as not supported. A merge, a squash or a rebase asked by name works as before (tehas-app/tehas-plugin-github#313)
- What happened on a pull request is read when a review was asked for, its branch was deleted or another issue mentions it. One such event made the whole list fail. The list tells nine kinds of event: a commit, a forced push, a comment, a review, a label put on or taken off, a merge, a close and a reopen (tehas-app/tehas-plugin-github#312)
- A list of tags is read when one of them was made outside UTC, or names a file or a folder instead of a commit. One such tag made the whole list fail (tehas-app/tehas-plugin-github#312)
- A ticket is read with the pull requests that close it in any state, as the ticket page of the workshop asks it (tehas-app/tehas-plugin-github#300)
- On a read-only instance `gh api` with a header reads again. It gave an empty answer and said it had worked. A header that the guard cannot vouch for is refused with a line that says so, and the arguments of `gh api` are read more strictly. It takes `--hostname` again. A call that the guard cannot account for ends with a failure and a line that says why, never with an empty answer and a status of success (tehas-app/tehas-plugin-github#312)
- Behind the gateway of an industry, a file of a release and the source archive of a commit can be fetched. The plugin did not name the stores where GitHub keeps them, so the gateway refused both (tehas-app/tehas-plugin-github#312)

### Adopter action

- You install nothing by hand. tehas v2.2.0-beta.1, which comes after this release, carries it and checks its sum before it uses it. How to update a host stands in the notes of that release.
- Your GitHub App needs no permission that the setup guide of 2.1 did not name. After the update `tehas adapter check` says whether the App's token is good and reaches your project.

### Known issues

- This release has not yet carried a factory through a whole piece of work on GitHub itself. The list of releases was read from GitHub; the other long lists were run against recorded answers alone.
- This release needs tehas v2.2.0-beta.1. An older factory refuses it.
- When an issue has more than 100 events of one kind, such as a label put on and off, only the newest part of them is read, and the list says that it was cut (tehas-app/tehas-plugin-github#301).
- A pull request with more than 100 changed files cannot be read whole, so work that needs all of it stops there.
- A ticket that more than 20 pull requests are linked to, open, merged or closed, cannot be opened on the ticket page of the workshop (tehas-app/tehas-plugin-github#312).
- One odd entry can make a whole list unreadable: an issue closed by a project board, a comment last edited by a deleted account, an App installation of an enterprise, a check whose App no longer exists. And what an issue waits for is read to the first 30 (tehas-app/tehas-plugin-github#314).
- A project whose name begins with a dot, as `.github`, or ends in `.lock` gets no token, so a factory cannot work on it (tehas-app/tehas-plugin-github#310).
- A comment that is edited in the second it was made is taken as not edited (tehas-app/tehas-plugin-github#293).
- The pull request of a cycle is still opened by `gh` in its container, with the token the host gives that container, and not through the plugin's calls (tehas-app/tehas-factory#5181).
- An attached file is refused when its name holds a space, a percent sign, a question mark, a hash or a letter outside plain ASCII (tehas-app/tehas-plugin-github#295).
- The list of open pull requests refuses a few filters that no part of tehas uses (tehas-app/tehas-plugin-github#145).

## v2.0.0-alpha.16 (2026-12-20)

The sixteenth and last alpha of the plugin line for the 2.2 cores. A project of any size is read to its end, a pull request can be opened with its files, and the marks that an industry leaves in issues are read and written. The first beta is made on these interfaces. For test hosts only.

### Changes

- Long lists are read to their end: releases, tags, labels, milestones, the notes and the parts of an issue, and the open issues of a large project. Before, a list over a hundred was cut or refused, and a project with more than 25 open issues was not read at all (tehas-app/tehas-plugin-github#300, tehas-app/tehas-plugin-github#301)
- An issue with a long history is read whole. A part of it that fails is told at the issue it belongs to, and the others are still read (tehas-app/tehas-plugin-github#300)
- The board tells which pull requests close an issue or have closed it, the merged ones too. It answered for the open ones alone before and refused every other question (tehas-app/tehas-plugin-github#300)
- An answer that is too large is refused by its size, with a line that says so, before the plugin opens it (tehas-app/tehas-plugin-github#300)
- A pull request can be opened with its files. The adapter host refused that before (tehas-app/tehas-plugin-github#304)
- The marks of an industry in the text of an issue are read and written again, as the factory counts them. A queue behind an industry, and a hold set in the workshop, need them (tehas-app/tehas-plugin-github#299)
- A mark quoted between backticks stays a quotation, also when a paragraph holds two of them (tehas-app/tehas-plugin-github#299)
- A person can be asked whose token they brought, with that token alone (tehas-app/tehas-plugin-github#296)
- Some reads sent a word that the list of allowed calls did not name, and the adapter host refused them. The plugin now finds such a word in its own checks (tehas-app/tehas-plugin-github#305)

### Known issues

- This release needs tehas v2.2.0-beta.1. An older factory refuses it.
- The list of releases was read from GitHub itself. The other long lists were run against recorded answers alone.
- A comment that is edited in the second it was made is taken as not edited (tehas-app/tehas-plugin-github#293).
- A project whose name begins with a dot, as `.github`, gets no token.

## v2.0.0-alpha.15 (2026-12-20)

The fifteenth alpha of the plugin line for the 2.2 cores. What a person may do on a project is now read by the factory itself, and an attached file is fetched by its real name. For test hosts only: interfaces may still change between alphas.

### Changes

- What an account may do on the project is asked with the factory's own token, and the factory reads the answer itself. Before, it took the plugin's word for it. An answer about another account is refused (tehas-app/tehas-factory#5243)
- A custom role on a project counts as read access, never as more (tehas-app/tehas-factory#5243)
- An attached file with a name like `Cargo.lock`, `.env.example` or `report..txt` can be fetched. The name was held to the rules of a git tag, which refuse such names (tehas-app/tehas-plugin-github#295)
- An answer that does not name the project it is about is no answer: the list, the history, the queue of open work and the board say so instead of reading on (tehas-app/tehas-plugin-github#61)
- A filter for a closing number or an author's id that is no number is refused before anything goes out. Numbers are compared by their value, so one written with a zero in front finds the same change or account (tehas-app/tehas-plugin-github#61)
- An edit is judged by its bytes. Text that differs only in the line endings GitHub keeps is not sent again, and a lone carriage return in the text is sent and settles as done when it landed (tehas-app/tehas-plugin-github#64)
- A call that meets its limit of writes after it has written something answers that the write may have landed, so the factory reads again. It said before that nothing had happened (tehas-app/tehas-plugin-github#64)
- A failed write is reported under the port it belongs to, tickets, blueprints or code host, and not as unknown (tehas-app/tehas-plugin-github#45)

### Known issues

- This release needs the factory that comes with it, tehas v2.2.0-alpha.16: an older one refuses it.
- Nothing can be done as a person yet: the question who a person is, asked with their own token, is not served (tehas-app/tehas-plugin-github#296).
- A comment that is edited in the second it was made is taken as not edited (tehas-app/tehas-plugin-github#293).
- A project whose name begins with a dot, as `.github`, gets no token.

## v2.0.0-alpha.14 (2026-12-19)

The fourteenth alpha of the plugin line for the 2.2 cores. An issue with an edited comment can be read, the list of open changes answers everything the industry asks of it, and the release carries its kit for the containers. For test hosts only: interfaces may still change between alphas.

### Changes

- An edited comment no longer refuses the read of its issue: the plugin asks who made the last edit and says so. It names an editor only when the newest version of the comment is, byte for byte, the text it read, with the markers in it, so a text is never told under the name of somebody who did not write it (tehas-app/tehas-plugin-github#133)
- A comment whose last editor deleted the account is read too: the edit is told as made by an account that stands for nobody and is never trusted (tehas-app/tehas-plugin-github#293)
- An issue without an edited comment costs no request more than before (tehas-app/tehas-plugin-github#133)
- The list of open changes takes the filters for author, closed tickets and activity, and reads the files of a change past the first page. It stops itself before the hundredth request of a call and says that it did (tehas-app/tehas-plugin-github#145)
- A change that GitHub no longer has is left out of that list, and the rest is read. When the project itself does not answer either, the read is refused: lost access never looks like an empty list (tehas-app/tehas-plugin-github#145)
- A web address in a text is named whole, with its `https://`. The name began behind it, so a program that asked what a whole link is got no answer (tehas-app/tehas-plugin-github#292)
- The release carries a kit for the containers of a factory: the program `gh` that a cycle calls, and the pinned GitHub command line under the name `gh-cli` (tehas-app/tehas-plugin-github#125)
- The `gh` of the kit files, edits and comments on issues through the host, as that of the factory does. What the host cannot carry is refused in one line that names `tehas-ask` (tehas-app/tehas-plugin-github#125)

### Known issues

- No factory installs the kit yet (tehas-app/tehas-factory#5531).
- A comment that is edited in the second it was made is taken as not edited (tehas-app/tehas-plugin-github#293).
- A project whose name begins with a dot, as `.github`, gets no token.

## v2.0.0-alpha.13 (2026-12-18)

The thirteenth alpha of the plugin line for the 2.2 cores. The plugin finds the tickets an account filed, and a report that a maintainer has mended is found again and not filed twice. It is made for the same tehas-factory alpha as v2.0.0-alpha.12. For test hosts only: interfaces may still change between alphas.

### Changes

- A report that carries a marker is found again after somebody edited it. The edit counts when a bot made it, or an account that may triage the project or more. When GitHub does not say who edited it, the whole search is refused, so that no report is filed a second time. It refused every edited report before (tehas-app/tehas-plugin-github#196)
- The search for the tickets an account filed asks GitHub by login. It asked with the number of the account before, which GitHub does not know there, so it found none. An account that is gone is refused and never told as an empty list (tehas-app/tehas-plugin-github#104)
- When GitHub will not let one ticket wait on another, or will not take such a wait away, the plugin says refused. It said before that the answer could not be read (tehas-app/tehas-plugin-github#290)

### Known issues

- Signing in and the other credential calls need the tehas-factory alpha that follows v2.2.0-alpha.13. An earlier host refuses them (tehas-app/tehas-factory#5533).
- The list of open changes refuses the filters for author, closed tickets and activity. The review loop of tehas-industry and two of its checks ask for them and get no answer (tehas-app/tehas-plugin-github#145).
- Who edited a comment is not told yet (tehas-app/tehas-plugin-github#133).
- The release carries no kit for the containers yet (tehas-app/tehas-plugin-github#125).
- No download arrives yet, neither a release file nor an attachment: the host's part is tehas-app/tehas-factory#5557 and tehas-app/tehas-factory#5526.
- A project whose name begins with a dot, as `.github`, gets no token.

## v2.0.0-alpha.12 (2026-12-18)

The twelfth alpha of the plugin line for the 2.2 cores. The plugin answers the five credential calls: it asks for a token, reads the App and its groups, completes a sign in and takes over a new App. It is made for the tehas-factory alpha that follows v2.2.0-alpha.13, whose host fills these requests. For test hosts only: interfaces may still change between alphas.

### Changes

- The five credential calls ask GitHub. Until now each of them refused before it sent anything. The plugin names the row alone; the host fills every value and keeps every token, key and code to itself (tehas-app/tehas-plugin-github#120)
- The plugin refuses its route table when a row, a variable or the table itself holds a key it does not know. A misspelt key was ignored before (tehas-app/tehas-plugin-github#185)
- A file that GitHub answers as a blob is read when that answer names no size. Its bytes are held to the size of the first answer, as before (tehas-app/tehas-plugin-github#194)
- The row that mints a token names its one project in a list of one, and reads the project back from that list. Before, the request named no project in words GitHub reads (tehas-app/tehas-factory#5533)
- The row that reads the installation takes the grant and its permissions alone. It took the account of the owner as well, which would have stood in the place of the bot's account, and it refused an installation that covers all repositories (tehas-app/tehas-factory#5533)
- The row that reads the App takes its login alone, and the row that asks for the bot takes the account. Both took the account before, so the id of the App stood where the id of the bot belongs until the second answer came (tehas-app/tehas-factory#5533)

### Known issues

- Signing in and the other credential calls need the tehas-factory alpha that follows v2.2.0-alpha.13. An earlier host refuses them (tehas-app/tehas-factory#5533).
- The search for the tickets an account filed finds none: it asks GitHub with the number of the account where a login belongs (tehas-app/tehas-plugin-github#104).
- The release carries no kit for the containers yet (tehas-app/tehas-plugin-github#125).
- No download arrives yet, neither a release file nor an attachment: the host's part is tehas-app/tehas-factory#5557 and tehas-app/tehas-factory#5526.
- A project whose name begins with a dot, as `.github`, gets no token.

## v2.0.0-alpha.11 (2026-12-18)

The eleventh alpha of the plugin line for the 2.2 cores. The plugin reads the attachments of a text, names the addresses GitHub really sends a download on to, and works for projects with a dot in their name. It is made for tehas-factory v2.2.0-alpha.12. For test hosts only: interfaces may still change between alphas.

### Changes

- The plugin reads the files and pictures that a text links to: five shapes of link on GitHub's own stores, each asked with a read of its own. A link with more parts than its shape is refused (tehas-app/tehas-plugin-github#144)
- A link into the folder of another project is refused. 2.1 fetched it (tehas-app/tehas-plugin-github#144)
- The route table names the stores that GitHub redirects a download to: `release-assets.githubusercontent.com` for a release file, `codeload.github.com` for the archive of a commit, which is a new origin of the manifest, and the two stores of attachments. Each call lists the store it ends at (tehas-app/tehas-plugin-github#278)
- The name of an attachment goes to the host decoded. A name that holds a slash, a space, a question mark, a hash, a percent sign or a control character, or begins with a dot, is refused before any request (tehas-app/tehas-plugin-github#278, tehas-app/tehas-plugin-github#97)
- A project with a dot in its name, or an owner that begins with a digit, gets its token and its sign in. The manifest refused both (tehas-app/tehas-plugin-github#97)
- The copy of the factory's port crate is the one of today, which checks each value by its declared type (tehas-app/tehas-plugin-github#97)

### Known issues

- Signing in and every other credential call are refused by the host: tehas-app/tehas-factory#5533.
- No download arrives yet, neither a release file nor an attachment: the host's part is tehas-app/tehas-factory#5515 and tehas-app/tehas-factory#5526.
- A project whose name begins with a dot, as `.github`, gets no token.

## v2.0.0-alpha.10 (2026-12-18)

The tenth alpha of the plugin line for the 2.2 cores. A factory's containers reach the same GitHub hosts again as in 2.1, and long lists of changes are read to their end. It is made for tehas-factory v2.2.0-alpha.10. For test hosts only: interfaces may still change between alphas.

### Changes

- The list of changes is read page by page, up to ten pages, so a filter by author, closing issue, merge time, update time or several marks answers for a busy project too, where it refused before (tehas-app/tehas-plugin-github#145)
- The manifest names `codeload.github.com` and `objects.githubusercontent.com` among the hosts a container may reach, as 2.1 did. Without them a container could not fetch an archive of a repository (tehas-app/tehas-factory#5070)

### Known issues

- Signing in and every other credential call are refused.

## v2.0.0-alpha.9 (2026-12-18)

The ninth alpha of the plugin line for the 2.2 cores. The plugin answers five questions about the site that it refused before, and tells what changed since a moment instead of reading everything again. For test hosts only: interfaces may still change between alphas. It is made for tehas-factory v2.2.0-alpha.10; no earlier factory alpha runs on it.

### Changes

- The plugin answers which items a text names, which project a remote belongs to, the address of a page of the project, whether a text holds a marker, and the address to write a commit author from (tehas-app/tehas-plugin-github#142)
- The reads of what changed since a moment answer for tickets, blueprints and changes, oldest first, and go on from where the last read stopped (tehas-app/tehas-plugin-github#143)
- The manifest says which figure a call to take an issue out of a waiting list carries, and which read gives it, so the host can check the call (tehas-app/tehas-factory#5177)
- The question whether a name is a group is asked with no credential, for it is a public one (tehas-app/tehas-factory#5177)
- The manifest names the fields the host takes from the two reads of a person's permission and account, so the host reads them itself and the plugin never holds them (tehas-app/tehas-factory#5177)
- The manifest names the fields that say which project an answer belongs to: its repository, and the head and base repository of a change (tehas-app/tehas-factory#5177)

### Known issues

- Signing in and every other credential call are refused.

## v2.0.0-alpha.8 (2026-12-18)

The eighth alpha of the plugin line for the 2.2 cores. It speaks the adapter interface as the factory has it after the credential and the site changes, carries the rules for the five credential calls, and moves the item type rows into the shipped table. For test hosts only: interfaces may still change between alphas. No factory runs on it before tehas-factory v2.2.0-alpha.10.

### Changes

- The credential port stands in the plugin's interface, and the plugin refuses each of its calls (tehas-app/tehas-plugin-github#119)
- One module answers the five credential calls from their rows; it is not wired to them yet (tehas-app/tehas-plugin-github#120)
- The five new answers of the site stand in the interface, each refused, and the four new fields of the ticket reads are empty (tehas-app/tehas-plugin-github#141)
- The shipped table carries the item type rows beside the caller's words, and the plugin's copy of the route table's schema is the factory's file whole (tehas-app/tehas-plugin-github#230)

### Known issues

- Signing in and every other credential call are refused; the links, names and commit emails the new answers would give are not there yet.

## v2.0.0-alpha.7 (2026-12-18)

The seventh alpha of the plugin line for the 2.2 cores. It refreshes the
vendored factory ports, brings the credential rows, their routes and the
loader that reads them, adds the three standing rows with the registry,
publishes release pages from the changelog section of the tag, and moves the
standing read onto the new standing operation. Do not run a factory on it yet.

- The vendored copy of the factory ports crate is refreshed (tehas-app/tehas-plugin-github#240)
- The credential rows, their routes and the loader that reads them (tehas-app/tehas-plugin-github#242)
- The three standing rows arrive with the registry: the standing permission read of the taken account's own word, the group read beside it, and the standing entry's carve-out as its own named law (tehas-app/tehas-plugin-github#238)
- The release runs publish their notes from the changelog section of the tag, so a release page carries the plugin's own words (tehas-app/tehas-plugin-github#239)
- The standing read moves to the new standing operation (tehas-app/tehas-plugin-github#244)

## v2.0.0-alpha.6 (2026-12-17)

The sixth alpha of the plugin line for the 2.2 cores. It serves the last
windows from walked pages, the open board and the work item with notes,
history and closers, the filtered ticket reads from walked pages, the
container kit with its neutral client and pack rules, and carries the
factory's manifest schema anew so manifests may name the identity value
types. Do not run a factory on it yet.

- The last windows answer from walked pages (tehas-app/tehas-plugin-github#221)
- The board answers open work and the work item with notes, history and closers (tehas-app/tehas-plugin-github#224)
- The board list laws close their untested arms and the closed field intent stands (tehas-app/tehas-plugin-github#227)
- The filtered ticket reads answer from walked pages (tehas-app/tehas-plugin-github#228)
- The container kit arrives: the command line, its neutral client, and the pack rules (tehas-app/tehas-plugin-github#232)
- The plugin carries the factory's manifest schema anew, so manifests may name the identity value types (tehas-app/tehas-plugin-github#234)

## v2.0.0-alpha.5 (2026-12-17)

The fifth alpha of the plugin line for the 2.2 cores. It serves more of
the port methods landed for them, the closed and target board lists
page by page, the newest tags whole on their own page, the comment
editors page by page, two further ticket writes and the blueprint
comment edit, and still refuses the rest, named in the not served
list. Do not run a factory on it yet.

- The board answers its closed work and its target work page by page (tehas-app/tehas-plugin-github#204)
- The newest tags answer whole on the time-ordered document's own page (tehas-app/tehas-plugin-github#206)
- Ticket writes: the wait begun (tehas-app/tehas-plugin-github#209)
- Ticket writes: the reach cross check and the part answer hold (tehas-app/tehas-plugin-github#211)
- The notes page answers who edited each comment, page by page (tehas-app/tehas-plugin-github#214)
- Registry tidy: the milestone routes carry orders of their own (tehas-app/tehas-plugin-github#215)
- Ticket writes: the waiting list remove (tehas-app/tehas-plugin-github#217)
- Blueprint writes: the comment edit served (tehas-app/tehas-plugin-github#219)

## v2.0.0-alpha.4 (2026-12-16)

The fourth alpha of the plugin line for the 2.2 cores. It carries the
persisted corpus whole and serves more of the port methods landed for
them, and still refuses the rest, named in the not served list. Do not
run a factory on it yet.

- The proposal laws hold their own weight (tehas-app/tehas-plugin-github#184)
- The corpus moves: the deltas, the board lists, the edits by number, the tags by time (tehas-app/tehas-plugin-github#186)
- Chain pass A in the plugin: the copies after the interface pass, the gone methods' glue out (tehas-app/tehas-plugin-github#188)
- Ticket writes: the kind and the target, and the milestones (tehas-app/tehas-plugin-github#191)
- The contents of one file at one revision answer at the port (tehas-app/tehas-plugin-github#193)
- Ticket writes: the assign and the part (tehas-app/tehas-plugin-github#197)
- The write permission answer of the code host realm serves at the port (tehas-app/tehas-plugin-github#199)
- The marked ticket read serves at the port of the tickets realm (tehas-app/tehas-plugin-github#201)

The persisted corpus moved in one unit. The issues delta, the closed
and target board lists each with and without its nested closers, the
comment edits of an issue or a change by number, and the tags by time
joined; the five reads that asked by node id left, and no document now
takes an id-typed variable at all. The parts and the board lists gained
titles and links on their nodes, the labels gained a coming time, the
search hits and the closed marked read gained the repository each item
names, and the readers of those documents read the new fields for their
shape where the site gives them. The route table followed the corpus,
the provenance digest retakes to the plugin's own bytes, and the replay
record follows with it.

## v2.0.0-alpha.3 (2026-12-16)

The third alpha of the plugin line for the 2.2 cores. It serves more
of the port methods landed for them, now judges its own corpus on its
own words, and still refuses the rest, named in the not served list.
Do not run a factory on it yet.

## v2.0.0-alpha.2 (2026-12-16)

The second alpha of the plugin line for the 2.2 cores. It serves more
of the port methods landed for them and still refuses the rest, named
in the not served list. Do not run a factory on it yet.

## v2.0.0-alpha.1 (2026-12-16)

The first alpha of the plugin line for the 2.2 cores. It serves the
port methods landed for them and still refuses the rest, named in the
not served list. Do not run a factory on it yet.

- The App setup documentation moved here from the factory, where the
  GitHub calls ran before this plugin served the port. `docs/app-setup.md`
  says how a person creates the GitHub App, what its permissions are,
  where its key goes, and how a factory behind an industry gets its
  credential. The factory's own operation, the tokens it mints and the
  writes it makes with the App, keeps its words in the factory's pages.

## v1.0.0 (2026-12-15)

The first final release of the GitHub plugin. It fixes the package that
tehas 2.1 carries. The code is the code of v1.0.0-rc.10.

- You install nothing by hand. A release of tehas names the one release
  of the plugin it carries, and checks its sha256 before it uses it.
- Do not run a factory on it yet. In tehas 2.1 the path through this
  plugin is off by default and still being built: a factory that uses it
  finds no work (tehas-app/tehas-factory#5102,
  tehas-app/tehas-factory#5103, tehas-app/tehas-factory#5104). Every
  factory uses the GitHub code built into tehas.
- A factory that runs on the plugin comes with tehas 2.2.
- What the plugin does not serve is named in
  `tests/replay/NOT_SERVED.md`.

## v1.0.0-rc.3 to v1.0.0-rc.10 (2026-12-09 to 2026-12-15)

- The recorded operations follow the factory's current questions: the
  plugin's pinned copy is the factory's corpus at the revision its copy pin
  names, the operations now fifty nine with the two delta pulls documents
  served, newest first and oldest first, each paginated by cursor over
  the open, merged and closed work. The route table carries their rows,
  each naming exactly the variables its own document declares, and the
  manifest's table pin, the copy pin and the asking-set law follow the
  same copy (tehas-app/tehas-plugin-github#83).

- The change's reads open their handles: the targets, the reviews,
  the review notes, the conversation and the change whole answer. The
  targets read the repository's milestones with both states asked for, so
  a closed target answers with its counts. A change reads its pull,
  its talk, its files, its reviews, its notes and the edit question
  last, in the factory's order, and asks again when the pull moves
  under it; talk written after it was posted is refused whole, as the
  blueprints' comments are, and files that run to a second page are cut.
  The three list reads answer whole pages, each comment and note with
  its edit time kept and no editor named, which is what GitHub's rest
  answers give. What is not served of them is named in
  `tests/replay/NOT_SERVED.md` (tehas-app/tehas-plugin-github#57).

- The releases singles, their files, the tarball and the board's work
  item are served (tehas-app/tehas-plugin-github#57). The one release
  of a tag reads the tag's rest document and is held to the tag asked
  for: a document of another tag is `Refused(Inconsistent)`. The site's
  latest release tells a site without a release (`None`, after the
  repository's rest read says the site stands) from a site that is not
  there (`Refused(NotFound)`). The releases page takes its first page
  under the page cap and answers `more` from the link header. A
  download reads the release, holds each file to its own words (its own
  id, its own repository), answers the asset request of the named file
  by link only, and carries no bytes itself; a second file of the same
  name is `Refused(Inconsistent)`. A sink's size word is a decimal the
  component checks whole, and one past the sink route's own byte limit
  is `Refused(Invalid)` before any request; the gate holds the route's
  limit too, and follows the site's redirect only to a host its grant
  of the route table's origins holds. The tarball answers for a whole
  object id, forty or sixty four lowercase hex bytes, the two formats a
  site hands out, and a short commit id is `Refused(Invalid)` before
  any request, wanting the whole of it. The board's work item is the ticket read, with
  the queue page's own shape beside it: notes, history and changes
  empty with `more`, and one blueprint of the ticket's own number.
  What is not served is named in `tests/replay/NOT_SERVED.md`.
- The writes are served (tehas-app/tehas-plugin-github#56). The three
  write handles open bound to the actor the host names, and every write
  leaves by one path, which holds it to the call's words: each body
  value and each path value is one of them, whole, a word of the code's
  own, a marker the one render makes of the call's typed markers, or
  bytes kept from the item the call read, which reach only that item's
  update; anything else is `Refused(Invalid)` before the send. The
  rules every write keeps, stated once: a call text that holds our
  marker syntax is `Refused(Invalid)` before any request; a failed read
  before a write is its outcome, with nothing sent; a write is sent
  once, and one that may have landed (a time limit, a server's error,
  no answer after the send) is `sent: Maybe`, settled by exactly one
  read where the method can tell, `sent: No` only where that read shows
  nothing landed, and never sent again; a call makes at most the writes
  its method's entry of the methods map names, a conditional one
  counted, and a write past that is `Refused(Unsupported)` before it is
  sent; the statuses besides a 2xx a write reads itself are a 422,
  after which a label made is put back by one update and a change
  opened is told apart by one read of its head, and a 404 on taking off
  a mark, which is done.
  What is not served is named in `tests/replay/NOT_SERVED.md`.
- The marks writes: a mark put on and taken off a ticket or a change,
  a mark made or put back, and the factory's marks prepared. A mark is
  its label as the word table spells it, or a project's own name; a
  ticket's mark reads nothing first, a change's reads its pull request
  and goes to its number, a closed change takes none. Taking off an
  absent mark is done. A mark made whose name the label path cannot
  carry (a space, a dot or a slash) is `Refused(Invalid)` before any
  request. The factory's label colours and texts live in
  the word table, held to the factory's labels file, and prepare names
  each label it may put back as a word of the call.
- The tickets writes: a close reads the issue and sends one `PATCH` of
  its state and reason, or nothing when it is closed already, and
  answers its `closed_at`. A note sends one `POST`, its markers
  rendered from the call's typed markers, and answers the comment's
  REST id and link; one that may have landed is done where the one
  read of the issue's comments finds the bytes sent at the place the
  read before counted, written by an App account, and stays
  `sent: Maybe` where another author wrote them. An edit holds the
  issue to its revision and sends
  one `PATCH` of what changes, its body rendered again from the parsed
  layout and the call's text, byte equal to the factory's edit of the
  same body: CRLF, a lone CR and text on the line before or after a
  marker are kept as the factory keeps them. A marker edit without text
  keeps the issue's own text and markers, which go back only to that
  issue's update. A stored body that does not render back to its own
  bytes is refused, never rewritten. An edit that changes only the
  carriage returns of the body leaves the revision as it is, and sends
  nothing.
- The blueprint writes: a blueprint opened, a comment on one, and a
  blueprint edited, as the in-tree adapter does them, each answer held
  to its own repository and issue; an edit that changes only carriage
  returns sends nothing. The comment edit is built behind one switch
  and answers `Refused(Unsupported)` with no request in this release:
  the reads refuse a comment edited since it was written, since who
  edited it is no word of the rest answer, so a served edit would make
  its own comment and its blueprint's comment page unreadable. It stays
  refused behind its switch, and the read of a comment's editor is what a
  later release must serve before it lifts. As built, it edits through a
  handle of `ours`
  alone, holds the comment to `since` by the sum of its body, the
  revision both comment reads give, and renders its body through the
  same render as a ticket's edit; every refusal of its marker guard
  comes before any request.
- The change writes: an open reads the repository once, for the
  head's owner and the full name every pull request is held to, then
  the head's open pull requests; one already open is `Refused(Exists)`
  with nothing sent. It sends one `POST` of the title, head, base,
  draft and body, with a closing line per blueprint GitHub does not
  already read as said; a 422 is `Refused(Exists)` where one read of
  the head finds a change, else `Refused(Invalid)`. Every pull request
  an answer holds must be of the head and the repository. A comment on
  a change reads the pull request, sends one `POST`, and answers the
  comment's REST id and link; markers are refused before any request.
  One that may have landed is settled as a note is, by the bytes sent
  and an App account's authorship.
- One marker module renders, checks and lays out every body with
  markers, and the tickets and blueprints writes call it; the live
  text a change's closing lines are read through is the reader's.
  `site.marker-text` answers the words the component writes for a
  marker, the one render's bytes, and `""` for one the table cannot
  write.
- A comment read gives its REST number as its id, the number the
  comment writes take; a node id given to a write is `NotFound` with
  no request. The comments by id are served: one `comments.get` each,
  in the order asked, each with its own answer, held to the comment
  asked and to an issue of the repository its own API link names. One
  call asks at most 100, one page of a blueprint's comments: past that,
  each id answers `Refused(Invalid)` and nothing is asked.
- The route table names its methods: a `methods` map gives each port
  method the plugin serves, by the shim's entry name, the factory's
  credential, the most writes one call may make, a conditional one
  counted, which the component holds each call to as well, and every
  route it may send, its reads before and after a
  write included; a write method carries its intent. Thirteen rest
  routes join the table, each under `/repos/{owner}/{repo}` of the
  instance: six reads (`repos.get`, `issues.get`, `comments.get`,
  `labels.get`, `pulls.get`, `pulls.by_head`) and seven writes
  (`issues.create`, `issues.update`, `issues.comment`,
  `comments.update`, `issue_labels.add`, `issue_labels.remove`,
  `pulls.create`). A comment's edit binds the comment's id to the
  call's intent, so the host sends it to that comment alone. No
  graphql route is added and `operations.json` is unchanged: no route
  is a mutation. The table departs from the factory's bytes here;
  `tests/test_methods.py` holds the map to the host's schema and the
  gate's rules. The write routes an issue shares with blueprints and
  changes (an issue's update and comment, a label put on and taken off)
  bind their issue as the call's own `no`, so the host fills it and
  refuses another (tehas-app/tehas-factory#4684). Each served method's
  entry names every route its code sends and no other, a law driving
  each write method holds it so: a change opened names the
  repository's read, the comments by id name `comments.get`, and a
  note and a comment on a change
  name `tickets.notes`, the one read that settles either where it may
  have landed.
- The reads of one repository and one issue are served over GitHub's
  rest API, as the factory's port reads them: the facts, all six words,
  and the remote, the https clone link the answer gives, on the
  repository's read (`repos.get`); the blueprint (`issues.get`, the
  body's last edit on `BodyEdit` where it changed, and the comments the
  depth takes on `tickets.notes`), its comments (one page, `Unread(Cut)`
  past it or past the bound), and the ticket at depth cut (`issues.get`
  and `IssueFirst`). A pull request's number is `NotFound`; a window of
  a ticket's history, and a comment edited since it was written, are
  refused, `Refused(Unsupported)`. A ticket's 404 reads the repository
  once, as the factory's does: `NotFound` where the repository answers,
  `Forbidden` where it is absent too. The changes read serves bodies, on
  the Bodies twin of each pulls document, each with the blueprints its
  text says it closes, read by the factory's closing words.
- A graphql call names its persisted operation under the key the host's
  gate reads: the bytes it hands the `http` import parse to exactly
  `{"operation": <name>, "variables": {}}`, the name of the document
  and no variable, the host filling every variable before it sends.
- The recorded graphql reads are keyed by the body the host sends once
  it fills the persisted operation's variables: its `operationName` and
  its `variables`, compared as JSON, every variable of the route present
  and null where the port call gives none, the document's text no part
  of the key (`tests/replay/README.md`). `tests/replay/exchanges.json`
  gains one exchange for each graphql request the factory's port laws
  make of a served read that a recording answers, and the plugin's own
  unit laws replay each one through its handle, failing on a request no
  exchange holds.
- The changes read serves the filters it refused before, on the
  documents the mapping already names: an author of the handle's own
  on `PullsListViewer`, numbers on `PullsByNumber` (and
  `PullsByNumberViewer` beside an author of the handle's own), up to
  ten, each node held to the number asked; another account, closing
  blueprints of this project, a merge time and an update time filtered
  by the component on the fields the list selects, as the factory's
  port filters them. A list the component filters itself is answered
  from a whole page alone: a page that says more follows is refused,
  `Refused(Unsupported)`, never a part of the list filtered. Bodies and
  more than one mark are still refused before any request.
- The board's open changes serve files and siblings: files on
  `BoardPullsFiles`, each change's first page, more than the ask's
  bound `Unread(Cut)` and files that run to a second page
  `Refused(Unsupported)`; siblings read from the list itself beside
  every open change alone (any other filter refused before any
  request), and refused, `Refused(Unsupported)`, where the page says
  more follows.
- `tests/replay/NOT_SERVED.md` names every port method, sample and
  request the component does not serve at this release, one row each
  with its reason and its issue: the three write realms, the facts and
  the checks, the windows of the last n (tehas-app/tehas-factory#4540),
  the ticket and blueprint reads with no route for the issue's own read,
  the reads with no reader yet, the ten sample files
  (tehas-app/tehas-factory#4598), the requests of the port laws no
  recording answers, and every cursor page, since the host fills no
  cursor. A law holds each row to a reason and an issue, and each cursor
  page to a recording no exchange names.
- No served read ignores a filter, an ask or a window it cannot honour:
  each refuses it, `Refused(Unsupported)` recorded on the handle's
  tally, before any request. The changes read (`PullsList`) carries the
  states, the head and one mark, and refuses bodies and more than one
  mark (the list's labels take a change carrying any of several); the
  filters it serves past them are named above. The board's open work
  (`OpenWork`) refuses a filter that names a mark, a kind or a target,
  and an ask the document cannot fill: a depth other than a cut of no
  note, a history window, a window kept per kind of happening, the
  closing changes and a control ticket; it reads each ticket cut, with
  no note, history or closing change, and the marks not read narrow
  nothing it reads. The history (`IssueEvents`) keeps its `only`: each
  kind maps onto the item types of the document's `$types`, which the
  host fills, and the read keeps the events of the kinds asked: an event
  of an asked item type that reads as unknown is not answered; an `only`
  that names the priority or the unknown, which no item type gives, or
  no kind at all, is refused; with no `only` the read answers every
  event, the unknown among them. The board's open changes (`BoardPulls`)
  carry the states and the head alone, and refuse a filter past them and
  an ask of closing blueprints or activity (their files and siblings are
  named above), and they are ordered by number as a number. The branch
  checks (`BranchChecks` requires a check name) refuse every check of a
  branch, a call with no name; the factory change is an optional check
  name. Each of these reads widens when a factory document carries what
  it refuses. The closed-since read keeps the tickets closed at or after
  its time: the document's `since` takes a ticket updated since. A
  single keyed read (the history, the blockers, the parts, the changed
  files, the activity, the body edits) answers `NotFound` where the
  site's NOT_FOUND error, scoped to its asked field, vouches for the
  null there, or where a NOT_FOUND scoped to the repository vouches for
  a repository null, and the tag resolve read where the site answers its
  ref null; every other error stays `Unread(Malformed)`. Those keyed by
  a number check the key before any request, as the batch reads check
  each key: a ticket named by its key text is `Refused(Unsupported)`,
  and a number that breaks the mapping's number rule is
  `Refused(Invalid)`; an answer of an issue or a pull request of another
  number than the one asked is `Unread(Inconsistent)`, but for the
  changed files, whose document selects no number of its change. The
  reads keyed by a ref's name (the tag resolve, the branch and the
  branch checks) check the name before any request, by the mapping's
  rule for the document's `ref` argument, the name under `refs/tags/` or
  `refs/heads/`: a name whose ref breaks it is `Refused(Invalid)`; an
  answer of a ref of another name than the one asked, even one that
  differs in case alone, is `Unread(Inconsistent)`. Each is recorded.
  The hold comes first: no word that another item's own nodes give (a
  page cut, a count that disagrees, a node that does not read) answers
  for the item asked. The aliased batch reads (the several digests, with
  closers or not, the body edits of several numbers, alone or together,
  and the blockers of several numbers) read a repository null that a
  NOT_FOUND scoped to the repository vouches for as a `NotFound` of the
  read, recorded once, as they read a status 404 or 410: the reads that
  answer a list give it to every key asked, and the together read of
  body edits fails `NotFound`. The together read fails only on what
  names no one number, and keeps each number's own `Unread` with it. A
  link read from the site keeps the world's web link rule or its item is
  `Unread(Malformed)`; the search reads count their raw nodes against
  the call's `first` before dropping any; and the batch comment edits,
  still unregistered, are keyed by the ids asked. The new ticket link,
  which the component cannot build (the host fills the owner and the
  name and never tells them), answers `https://adapter.invalid/`, a
  reserved link (RFC 6761) that keeps the web link rule and opens
  nothing, in place of an empty text that kept no rule.
- The served reads fail closed where their documents cannot answer
  whole. Six reads registered earlier in this cycle leave the served set
  and answer `Refused(Unsupported)`, each until a factory document
  change: the edits of a note, the edits of a comment and of several
  comments (`CommentsHistory` asks by a global id that names no
  repository; the change: select the comment's `repository { id }`, and
  the reader, ready now, holds each node to the instance's project); the
  checks at a commit (`BranchChecks` asks a ref by name and requires a
  check name; the change: a document keyed by the commit,
  `object(oid:)`, with an optional check name); the facts (`Repository`
  selects the id and the name alone; the change: select `isPrivate`,
  `hasIssuesEnabled`, `isArchived` and `defaultBranchRef { name }`); and
  the recent tags (`Tags` lists refs by name; the change: a document
  that orders tags by time and selects each tag's time). The recent and
  search reads refuse an answer in which a hit names a parent, for
  `SearchIssues` selects no repository of a hit (the change: select each
  hit's `repository { databaseId }`). The count, list, recent and
  closed-since reads keep their filter and refuse, before any request, a
  filter their document cannot express. The history, the activity and
  the notes answer the window whole in one page and refuse the window
  last; a page that says more follows, a Link that names a next page, or
  a list longer than the caller's bound reads `Unread(Cut)`, the
  releases among them, and no page size of zero is asked. A count that
  disagrees with its nodes, and a keyed read's answer of another number
  or name than the one asked, read `Unread(Inconsistent)`, and only an
  answer that does not parse reads `Unread(Malformed)`, more nodes than
  a document's `first` among them, and so does a batch answer that names
  a key not asked, names one twice, leaves an asked one out or answers a
  key at another alias than the one it was asked at. The batch reads
  answer each asked key once, in the order asked: a number the site
  holds not is `NotFound` alone, more than ten keys are refused, and
  none is dropped or made up. The mapping gives back the factory's
  argument words on every graphql route but the owner and the name, and
  the component holds those words when it loads the mapping.
  `src/operations.json`, the persisted operations, ships in the release
  package as `dist/operations.json`.
- The read realms ship their typed readers, realm by realm. Twenty five
  reads register beside the ten served since the caller work, each on
  its typed reader, its laws written first (RED then GREEN), and one
  registration row in the served set: the ticket realm's history,
  blockers, parts, recent list, search, closed since, kinds, marks with
  stable ids, list, count, the aliased closers and the batch digests,
  the last two on the one aliased document; the blueprint realm's own
  search and its body edits; the board's queue page, aliased blockers
  and open changes, with a change's files answered on the code host; and
  the code host's changes page and a change's timeline. Every variable
  of every one of them is the host's: the body names the operation and
  gives no variable of the component's own, and a read whose answer does
  not decode reads the ports' `Unread(Malformed)`, nothing made up. The
  reads the committed mapping holds no route for (the single ticket, the
  single blueprint, the compare and the file, the release lookups, the
  write probes and the changed and delta reads) and the reads the corpus
  holds no document for (the targets, the members, the filed and marked
  finds, the reviews, the review comments and the conversation) stay
  refused as they were: a read registers only when it answers whole. The
  note edits and the comment edits registered here too and are withdrawn
  since, as the entry on the reads that fail closed says.
- The persisted reads answer. The repository name of every persisted
  graphql route is an instance word beside the owner, so the host fills
  both from the instance; every other variable of a graphql route stays
  an argument word, as the factory's bytes have it, which the host fills
  from the typed arguments of the port call in flight. That is the
  mapping's one departure from the factory's bytes, the ruling of
  2026-12-09 on tehas-app/tehas-factory#3326: no route, operation, path,
  origin or pool departs. The component gives no word on a persisted
  route: a graphql body names its operation and gives no variable, a
  mapping whose graphql routes do not keep those source words does not
  load, so every operation then refuses before any request, and no route
  lets the caller choose the repository's owner or name (the laws go
  first, RED then GREEN; `tests/test_manifest.py` pins the mapping bytes
  and their one departure, which joins the factory's bytes again with
  the caller work, tehas-app/tehas-factory#3325). Persisted code host
  reads register beside the two rest reads and the viewer, each through
  its typed reader from the last round: the head of a branch, the commit
  a tag peels to, the tag list whole and the checks of a branch. The tag
  list by page, the checks of a commit and the repository's facts
  registered here too and are withdrawn since, as the entry on the reads
  that fail closed says. A host that holds no persisted route yet
  answers these requests with its own refusal; the reads build, send
  once, and fail closed like every other answer. The per repository
  reads of the other realms still wait for their typed readers: a read
  registers only when it answers whole.
- The served reads answer values, not unread words. The persisted
  operations join the release: `src/operations.json` is a byte copy of
  the factory's query corpus, pinned by `tests/operations/PROVENANCE`
  and checked by the Python laws under `tests/` (a document that
  differs by one byte fails the build and the tests, and at run time a
  list that fails its validation serves no document: every graphql read
  then refuses before any request). A graphql body names its operation
  and its typed variables, never the document text, and an operation the
  corpus does not hold builds nothing. Typed readers decode the answers
  now, in `src/reads_rest.rs` and `src/reads_graphql.rs`: the comment
  page and the release list of the two served rest reads, and the
  graphql tranche the corpus covers (the viewer's account, the head of
  a branch, the commit a tag names, the tag list whole and by page, the
  checks of a commit and of a branch, the repository's facts). A
  malformed answer reads as nothing, which the funnel names as the
  ports' `Unread(Malformed)`; a list this one answer cannot vouch whole
  is no whole answer. The served set grows by the graphql viewer read:
  its document names no variable, so the component can answer it
  itself, while the per-repository graphql reads wait for the caller
  work to give their routes the repository word the host holds.
- The five read realms open their handles: identity, tickets, the
  code host, the blueprints and the board. The served reads the
  caller work registers, `tickets.notes` and `code_host.releases`,
  carry their caller's words to the funnel and answer over the one
  `http.request`: the instance words the host fills, the route from
  `routes.json`, and the caller's number and page size as words of
  their own. The 2xx body reads as the ports' `Unread` until a typed
  reader joins, and every operation outside the served reads, read or
  write, stays `Refused(Unsupported)`: fail closed, never sent. The
  three write realms, the tickets writes, the blueprint writes and
  the code host writes, still refuse at the opening.
- The plugin's own tests hold the new state by laws: each read realm
  opens, each write realm still refuses, an operation outside the
  served set refuses, and a served read whose answer does not decode
  fails closed rather than guessing. The laws of the closed state are
  gone with the state.
- The build notes no longer say the mark's name answers the empty
  word: `mark_name` reads the closed set from the committed word table
  (`src/table.rs`).
- The build notes name the factory change that froze the adapter world,
  tehas-app/tehas-factory#4527, as the source of `wit/`. Notes only.
- The world's doc lines now read in the world's own words: `wit/` is
  recopied byte for byte from the factory's frozen adapter world. No
  type, function or shape changed: the world's imports, its types and
  its exports are the ones the component already implements.
- The two writes the Kani proof of the write cap names have one home:
  `WRITE_SET` in `src/routes.rs`, behind `#[cfg(any(test, kani))]`,
  which the proof's stand-in for `Mapping::is_write` and the test
  `the_writes_are_the_routes_on_the_writes_pool` both read. The test
  had written the two names again on its own, so a rename in the
  stand-in left every test green while the proof held for a write set
  the mapping does not have; now a rename turns the test red. The
  component and its routes do not change: the list is built for tests
  and proofs only, and the mapping stays the only owner of the writes.
- A handle's tally has one writing place: `Handle::answered_by` asks
  the funnel over a transport it is given and records the outcome it
  met, production's `answered` keeps the gates and answers through it
  with the shell, and the interface test drives it with a fake host.
  The recorder built only for tests and proofs is gone, so the test
  holds the code that runs, and a call is counted nowhere else. What
  is tallied and how the host reads it are unchanged.
- The comments, the readme and the build notes no longer use the em
  dash as punctuation; the plugin manifest schema keeps its own text.
- The route table now answers every variable of a graphql route with
  the type its document declares, so the host fills each with the shape
  the document reads; the four `ids` variables of the comments reads,
  each an `[ID!]!` of its document, keep the committed scalar word
  `bigid` until the host has an id type of its own
  (tehas-app/tehas-factory#4604). A new routes law holds each variable
  word to its document.
- The recorded transport fills each graphql variable from the type its
  route names, as the host does: a number as a JSON number, a boolean as
  a JSON boolean, every other word as a string. A route whose type
  disagrees with its document now fails the replay instead of being
  masked, and a law holds it.
- The changes read by number and the changes read by a merge or an
  update time are asked through the recorded transport like every other
  replayed read, and their replayed laws rewrite no answer. Their
  requests have no recording of the right shape, so each is a row of
  tests/replay/NOT_SERVED.md (tehas-app/tehas-factory#4606) and answers
  as the site not reached. Every unit law is held where it asks: a
  graphql request with no exchange and no row fails it, and the answer
  side cases are held only by the closed list of composing laws, the
  laws that compose an answer no recording holds; that list shrinks as
  recordings land under tehas-app/tehas-factory#4606.
- tests/replay/NOT_SERVED.md names every filter and ask of a served read
  the component still refuses, each with its reason and
  tehas-app/tehas-plugin-github#57: bodies, more than one mark and more
  than ten numbers of the changes read, the board open changes with
  closing blueprints, activity or a filter past the states and the head,
  and the others the component answers Refused(Unsupported). A law asks
  each refusal and holds it to its row.
- The replay key is written once, in tests/replay/README.md: a graphql
  exchange is keyed by its body, and the claim that a reader keying on
  the rest fields alone still reads the file is gone, since every
  graphql exchange shares them. exchanges.json and the transport point
  to it, and a law holds that no two exchanges share a key unless both
  are graphql with bodies that differ.
- Every issue placeholder of tests/replay/NOT_SERVED.md is replaced by
  its filed issue, in full: the writes tehas-app/tehas-plugin-github#56,
  the reads with no reader tehas-app/tehas-plugin-github#57, the unwired
  answers tehas-app/tehas-plugin-github#58, the facts
  tehas-app/tehas-factory#4601, the checks tehas-app/tehas-factory#4602,
  the issue read tehas-app/tehas-factory#4603, the comment edits
  tehas-app/tehas-factory#4604, the recent tags
  tehas-app/tehas-factory#4605, the law recordings
  tehas-app/tehas-factory#4606 and the cursor pages
  tehas-app/tehas-factory#4607. The issue law takes a full issue
  reference alone.
- The changes read by number takes a change by the value of its number:
  a number word with a leading zero, asked as its value, takes the
  change the site answers for it.
- A law reads the changes by number through their answer, in the
  document's own alias shape: a slot of another number is
  `Unread(Inconsistent)`, a slot of a number not asked and an author of
  the handle's own with no account id are `Unread(Malformed)`. It joins
  the closed list of laws that compose an answer.
- The changes by number answer a number the site holds not as no change
  taken, where a NOT_FOUND scoped to its alias vouches for the null; any
  other error still fails the read, where before one missing number
  failed it whole.
- The changes read the site filters and the board's open changes, with
  their files or their siblings or neither, hold each change to the
  states, the head and the mark asked: a list that names another is
  `Unread(Inconsistent)`, never a change handed back as one asked.
- The changes reads and the board's open changes require the
  repository's id their documents select: an answer without it, or with
  it null, is `Unread(Malformed)`, never a list that reads every closing
  reference as of another project.
- A law holds that the changes read by a merge or an update time refuses
  a page that says more follow, `Refused(Unsupported)`, asked once; the
  rows of tests/replay/NOT_SERVED.md for those requests stay as they are.
- A law holds the board's siblings bound, the change itself counted, and
  tests/replay/README.md says what the factory's replay law checks today
  (tehas-app/tehas-factory#4569) and what its port laws are to read
  later (tehas-app/tehas-factory#3326).
- The what reads are served (tehas-app/tehas-plugin-github#57). What a
  number names where tickets and changes share one number space, and
  what each of several numbers names, answer on the factory's one
  aliased question `Items`: the host fills each alias's number from the
  numbers asked, alias the number beside its used word. Each asked
  number answers the ticket or the change the site names at its alias,
  the number word taken by its value; a number the site holds not, a
  null its own NOT_FOUND scoped to the alias vouches for, is `NotFound`
  for that number alone; a node of a type the ports carry not is that
  number's `Unread(Inconsistent)` alone; and what names no one number
  fails the read whole: a node naming another number than the one asked
  at its alias, a node naming no number, an asked alias the answer
  leaves out, an alias past the numbers asked, a null no error vouches
  for, and any error that is no NOT_FOUND of an alias. More numbers than
  the document's ten aliases, a number word that is no number, and no
  numbers at all ask no host. `what-is` is the one question of the one
  number.
- The web words answer (tehas-app/tehas-plugin-github#58). The site gains
  one configuration: the host names the repository this copy serves, by
  `configure-instance`, and from those words the component builds the
  cite (the site's word for a ticket, a blueprint, a change or an
  account, and the marker or the mark quoted from the word table), the
  page of a cited item, the page that files a ticket with its title and
  text filled in, the files a text links to on the site's own store, the
  one the manifest grants, and the meter, which counts one call and one
  point for each request the component makes, under the caller, port and
  pool the host meters such calls by.
  A naming the ports' rule does not hold as one repository names no
  project and changes nothing, and the first naming that holds is the
  one that holds. Until a naming arrives, every one of these answers as
  unwired, as it did before: an empty cite, no link, no file named, the
  reserved link on the page that would file a ticket, and a meter of no
  rows.

## v1.0.0-rc.2 (2026-12-08)

- An answer of a status now reads through a pure status table
  (`src/status.rs`) on the send path, and comes back as the ports'
  named outcomes: `SignedOut`, `Forbidden`, `NotFound`, `Spent` until
  the reset GitHub itself gave, `Unavailable{Server, Maybe}` where no
  reset reads, and every other status failing closed as
  `Unread(Malformed)`. No raw status passes up. The headers are read
  whatever their case, the body's words of a limit are read, and
  nothing is guessed.
- The reader of the rate-limit headers reads bytes by ASCII steps: a
  byte trim for the room, an ASCII fold for the names, and a digit
  fold by hand in place of a parse. Every ASCII value reads as before;
  the one difference is a value ringed by a non-ASCII Unicode space,
  which no longer trims: such a reset reads as none, and such a zero
  as budget kept. GitHub answers in ASCII, and a test over the whole
  proved domain holds the reading on every header list.
- The header reader is proved by that test, not by Kani: the exhaustive
  test `the_reader_reads_every_list_of_the_harness_domain` lists all
  1641 header lists of the harness's domain and asserts its three
  claims. The reader's own harness ran past the 24 GiB memory cap of a
  proof run over the heap-allocated header strings at unwind 30, once
  as a str reader and once as a byte reader, so it stays in the tree
  out of the counted run, behind a configuration the proof runs never
  set, until a heap-free form of the reader fits the solver
  (docs/architecture.md, section 8).
- The host's `spent` error reads as `Unread(Cut)`, the read cut short,
  as the host reads its own budget; it read as
  `Unavailable{Unreachable, No}` before.
- A handle tallies the outcomes its calls met, one row per port and
  outcome counted once each, and `take_reports` drains the rows; the
  host now reads what stopped the calls.
- `mark_name` answers the closed set from the word table
  (`src/table.rs`): the twenty labels for the acts, the states, the
  choices and the epic, a project's own name for a valid mark name,
  and `""` for a mark that is no word.
- Section 8 now holds a "Failures" concept: both tables with their
  reasons, the no-clock limit on `Spent`, the reports tally, the words,
  and the floor the decode is proven at the funnel; the code comments
  that duplicated it are trimmed.
- The grading harness for a `tehas plugin check --json` answer is
  `tools/plugin_check.py`: the check is met when the answer carries no
  refusal and leaves nothing but the line that the plugin's own tests
  pass. Its fixtures under `tests/plugin_check/` pin the `left` and
  `refusals` arrays of the factory's review samples, and the four-line
  left of `dist.rs`, the shape before tehas-factory#3301 shrinks it,
  fails the harness, so an answer of an old binary goes red and not
  silently. It exits 1 for an answer that fails the grade and 2 when
  there is nothing to grade (not UTF-8, not JSON, nested too deep, a key
  given twice, a missing key or a wrong type), with the reason always on
  one line.

## v1.0.0-rc.1 (2026-12-08)

- GitHub's recorded answers move here from the factory's
  `console/github`, byte for byte, under `tests/recorded`, with their
  provenance and digests as data. The replay law, `tests/replay.rs`,
  builds each listed exchange on today's seam and answers it from its
  recording through a fake host. The reason files of the old gh runner
  did not move. Two recordings did not move either: they carry a
  person's address as author data, and neither is replayed.
  `tests/recorded/PROVENANCE` names them, and the recordings law holds
  them out.
- The crate's version is 1.0.0, the version every pre-release of
  v1.0.0 and the final build from; the tag names only the package. The
  version enters the compiler's metadata, so the component's bytes and
  the package digest change once with it.
- The pure core carries Kani proofs, in `#[cfg(kani)]` modules. The
  `check` workflow runs them on a push to main, and the release
  workflow runs them before a final and before a release candidate;
  only an alpha or a beta goes without, as std4 asks. The request
  builder and some properties of the value checks are not proven yet
  (docs/architecture.md, section 8).
- clippy runs with warnings denied, for the host and for the
  component, in the `types` job.
- The adapter's world and the vendored crates are refreshed to the
  factory's main of tehas-app/tehas-factory#4403: `wit/` carries four
  byte copies, `blobs.wit` the new one, and `crates/tehas-ports` is
  copied whole again. The new operations, the tickets and code host
  writes, the blueprints, the board and the code host's download,
  archive and remote, answer `Refused(Unsupported)` until
  tehas-app/tehas-factory#3325. The component's bytes and the package
  digest change with the world.
- The repository follows tehas-standard std4, the line with no stamp:
  `.tehas/tehas.toml` names it, and `scripts/architecture.py` and its
  tests are the standard's copies, each pinned by sha256, taken with the
  standard's `tools/dot_tehas.py sync`. The architecture test reads the
  line's head at each run. The review page carries std4's questions, and
  each page under `docs/` names its kind.
- The route table lives in `src/routes.json` alone: the table built in
  code, and the functions that only it served, are gone. The manifest
  owns the origins; tests tie the mapping's ids and hosts to it in full,
  hold that no route carries a credential to an origin the manifest
  grants none, and hold that every value a route names is a closed typed
  word, never one of the host's composites.
- The world's bindings have a module of their own, and the pure core no
  longer reaches the shell; the architecture test counts it.
- The `package` job reads the component's imports back and fails on
  any outside the adapter world.
- The missing property tests are listed as a departure.
- The pages name std4's rules. The component's bytes and the package
  digest change.

## v1.0.0-alpha.1 (2026-12-07)

- The one build command writes the machine's own locations into the
  component as fixed words, so a build on any host gives the same
  bytes. The release bytes differ from the earlier tracked ones for
  that reason alone.
- The release package: `bin/build <tag> <out-dir>` is the one build
  command. It builds the component offline from the lockfile with the
  pinned toolchain, writes `dist/` afresh, and packs
  `<name>-<tag>.plugin.tgz` with `tools/pack.py` as plugin standard v3
  section 3a says, printing the package digest. Two builds give the same
  archive and the same digest. `tests/test_package.py` holds the
  package's rules. The packer, its laws and the command come from the
  earlier local package work.
- `dist/` is no longer tracked, and `.gitignore` names it. The factory's
  mapping moves to `src/routes.json`, where the component compiles it
  in, and the vendoring rows to `crates/PROVENANCE`, beside the crates;
  `bin/build` copies both into `dist/`, and the mapping stays at
  `dist/routes.json` in the package. `dist/HASHES` goes: the package
  index `tehas-package.sha256` replaces it. The move itself changed no
  byte of the component; the release bytes change with the fixed words
  of the first entry.
- The world is copied again from the factory's `main`: `wit/` holds
  `adapter.wit`, `http.wit` and `log.wit` byte for byte, and the old
  copy's own `http` interface is gone. The shell takes the frozen http
  shape of tehas-factory#4335: the request names an origin id, a method,
  a route's path template with its values unencoded, the query pairs, the
  headers and the body, and the host builds the address. The request
  builder gives the template and its values, never a filled path, and no
  host, pool or request id. Each host error reads as its named outcome
  with the host's rule kept apart, a status of any kind is an answer, and
  the adapter never asks again on its own. The plugin's own bad input is
  refused as invalid. The old request and answer shapes and the stop
  answer go with their tests, and the component is rebuilt: it imports
  `outcome` and `http`, and no wasi.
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
  `dist/HASHES` holding `dist/` against a swap; `wit/adapter.wit` copies
  the world as tehas-factory#4288 named its http import. `BUILD.md` says
  how the component is built.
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
