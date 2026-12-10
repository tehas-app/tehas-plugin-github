# Not served at v1.0.0-rc.5

What the component does not serve at this release, one row each: the
port method, filter, ask, sample or request, why, and the issue. The
factory's harness of the port laws prints the reason of a row on the
not run line of what it names. A row reads `| subject | reason | issue |`;
an issue not yet filed is named by its placeholder (`ISSUE-...`), which
its number replaces before the release is pushed.

## Writes

| subject | reason | issue |
| --- | --- | --- |
| ticket_writes (every method) | the realm refuses at the opening, `Refused(Unsupported)`: no write is served at rc.5 | ISSUE-WRITES |
| blueprint_writes (every method) | the realm refuses at the opening, `Refused(Unsupported)`: no write is served at rc.5 | ISSUE-WRITES |
| code_host_writes (every method) | the realm refuses at the opening, `Refused(Unsupported)`: no write is served at rc.5 | ISSUE-WRITES |

## Reads

| subject | reason | issue |
| --- | --- | --- |
| code_host.facts | no document or route answers the facts whole: `Repository` selects the id and the name alone | ISSUE-FACTS |
| code_host.checks | no document or route asks the checks at a commit: `BranchChecks` asks a ref by its name and requires a check name | ISSUE-CHECKS |
| code_host.branch-checks with no check name | `BranchChecks` requires a check name, so every check of a branch cannot be asked | ISSUE-CHECKS |
| tickets.history with a window of the last n | the last document stays unregistered until the factory change lands | tehas-app/tehas-factory#4540 |
| code_host.activity with a window of the last n | the last document stays unregistered until the factory change lands | tehas-app/tehas-factory#4540 |
| tickets.ticket | the issue documents (`IssueFirst`, `IssueFirstLast`, `IssueFirstWhole`) select no digest, text or assignees, and the mapping holds no route for the issue's own read, `GET /repos/{owner}/{repo}/issues/{number}`, so no ticket answers whole | ISSUE-ISSUE-READ |
| blueprints.blueprint | the mapping holds no route for the issue's own read, `GET /repos/{owner}/{repo}/issues/{number}` | ISSUE-ISSUE-READ |
| blueprints.several | the mapping holds no route for the issue's own read, `GET /repos/{owner}/{repo}/issues/{number}` | ISSUE-ISSUE-READ |
| tickets.note-edits | `CommentsHistory` asks by a global id that names no repository and selects none of the comment's, so no answer can be held to the instance's project | ISSUE-COMMENT-EDITS |
| blueprints.comment-edits | as tickets.note-edits | ISSUE-COMMENT-EDITS |
| blueprints.comment-edits-of | as tickets.note-edits | ISSUE-COMMENT-EDITS |
| code_host.recent-tags | `Tags` lists refs by name, not by time, so the newest cannot be told | ISSUE-RECENT-TAGS |
| identity.standing | no reader is registered at rc.5 | ISSUE-READS |
| identity.account | no reader is registered at rc.5 | ISSUE-READS |
| identity.account-by-login | no reader is registered at rc.5 | ISSUE-READS |
| identity.is-organisation | no reader is registered at rc.5 | ISSUE-READS |
| identity.assignable | no reader is registered at rc.5 | ISSUE-READS |
| identity.sign-in-link | no reader is registered at rc.5 | ISSUE-READS |
| tickets.what-is | no reader is registered at rc.5 | ISSUE-READS |
| tickets.what-are | no reader is registered at rc.5 | ISSUE-READS |
| tickets.recently-closed | no reader is registered at rc.5 | ISSUE-READS |
| tickets.filed-by | no reader is registered at rc.5 | ISSUE-READS |
| tickets.find-marked | no reader is registered at rc.5 | ISSUE-READS |
| tickets.targets | no reader is registered at rc.5 | ISSUE-READS |
| tickets.members | no reader is registered at rc.5 | ISSUE-READS |
| tickets.changed | no reader is registered at rc.5 | ISSUE-READS |
| tickets.delta | no reader is registered at rc.5 | ISSUE-READS |
| code_host.compare | no reader is registered at rc.5 | ISSUE-READS |
| code_host.file | no reader is registered at rc.5 | ISSUE-READS |
| code_host.change | no reader is registered at rc.5 | ISSUE-READS |
| code_host.reviews | no reader is registered at rc.5 | ISSUE-READS |
| code_host.review-comments | no reader is registered at rc.5 | ISSUE-READS |
| code_host.conversation | no reader is registered at rc.5 | ISSUE-READS |
| code_host.may-write | no reader is registered at rc.5 | ISSUE-READS |
| code_host.recent-releases | no reader is registered at rc.5 | ISSUE-READS |
| code_host.latest-release | no reader is registered at rc.5 | ISSUE-READS |
| code_host.release | no reader is registered at rc.5 | ISSUE-READS |
| code_host.changed | no reader is registered at rc.5 | ISSUE-READS |
| code_host.delta | no reader is registered at rc.5 | ISSUE-READS |
| code_host.download | no reader is registered at rc.5 | ISSUE-READS |
| code_host.archive | no reader is registered at rc.5 | ISSUE-READS |
| code_host.remote | no reader is registered at rc.5 | ISSUE-READS |
| blueprints.comments | no reader is registered at rc.5 | ISSUE-READS |
| blueprints.comments-by-id | no reader is registered at rc.5 | ISSUE-READS |
| blueprints.attachments | no reader is registered at rc.5 | ISSUE-READS |
| blueprints.fetch | no reader is registered at rc.5 | ISSUE-READS |
| blueprints.changed | no reader is registered at rc.5 | ISSUE-READS |
| blueprints.delta | no reader is registered at rc.5 | ISSUE-READS |
| board.work-item | no reader is registered at rc.5 | ISSUE-READS |
| board.closed-work | no reader is registered at rc.5 | ISSUE-READS |
| board.target-work | no reader is registered at rc.5 | ISSUE-READS |
| tickets.cite, code_host.cite, blueprints.cite | answered unwired, an empty cite: no configuration of the instance reaches the component | ISSUE-UNWIRED |
| tickets.link, code_host.link, blueprints.link | answered unwired, no link: no configuration of the instance reaches the component | ISSUE-UNWIRED |
| tickets.new-ticket-link | answered unwired, the reserved link `https://adapter.invalid/` | ISSUE-UNWIRED |
| blueprints.attachments-in | answered unwired, no attachment | ISSUE-UNWIRED |
| site.marker-text | answered unwired, `""` for every marker: the component writes no marker | ISSUE-UNWIRED |
| site.meter | answered unwired, no row | ISSUE-UNWIRED |

## Filters and asks of served reads the component refuses

A served read answers `Refused(Unsupported)`, recorded on the handle's
tally, for each filter or ask below rather than answer what it did not
ask: before any request, or on a page that says what the document
cannot read whole. Each widens when a document carries what it refuses.

| subject | reason | issue |
| --- | --- | --- |
| code_host.changes with bodies | no pulls document selects a change's body | tehas-app/tehas-plugin-github#57 |
| code_host.changes carrying more than one mark | `PullsList` takes the labels of a change carrying any of several, where the filter means every one, so it carries one mark alone | tehas-app/tehas-plugin-github#57 |
| code_host.changes with more than ten numbers | `PullsByNumber` and `PullsByNumberViewer` ask ten aliases, `s0` to `s9`, in one question | tehas-app/tehas-plugin-github#57 |
| code_host.changes with an author, closing blueprints, a merge time or an update time, on a page that says more follows | the component filters such a list itself, from a whole page alone; the next page's cursor is no word the host fills, so a part of the list is never answered as the whole | tehas-app/tehas-plugin-github#57 |
| board.open-changes with closing blueprints | `BoardPulls` and `BoardPullsFiles` select no closing blueprints | tehas-app/tehas-plugin-github#57 |
| board.open-changes with activity | `BoardPulls` and `BoardPullsFiles` select no activity | tehas-app/tehas-plugin-github#57 |
| board.open-changes with a filter past the states and the head | `BoardPulls` and `BoardPullsFiles` carry the states and the head alone: no body, mark, author, closing blueprints, merge or update time, or numbers | tehas-app/tehas-plugin-github#57 |
| board.open-changes with siblings of any list but every open change | siblings are read from the list itself, as the factory's board reads them, so a narrowed list holds not every sibling | tehas-app/tehas-plugin-github#57 |
| board.open-changes with siblings, on a page that says more follows | siblings are read from the whole list alone; the next page's cursor is no word the host fills | tehas-app/tehas-plugin-github#57 |
| board.open-changes with files that run to a second page | `BoardMoreFiles` asks the next page by its cursor, which is no word the host fills | tehas-app/tehas-plugin-github#57 |
| board.open-work with a mark, a kind or a target | `OpenWork` carries no mark, kind or target | tehas-app/tehas-plugin-github#57 |
| board.open-work with notes, a history, a history by kind, the closing changes or a control ticket | `OpenWork` reads each open ticket cut, with no note, no history, no closing change and no control ticket beside them | tehas-app/tehas-plugin-github#57 |
| tickets.list with any of several marks, a kind or more than one mark | `IssueList` takes the labels of a ticket carrying any of several, so it carries one mark of every one alone, and no kind | tehas-app/tehas-plugin-github#57 |
| tickets.recent with any of several marks, a kind or a target | the search query of `SearchIssues` carries open or closed and every mark, and no kind, target or any of several marks | tehas-app/tehas-plugin-github#57 |
| tickets.count with any of several marks, a kind or a target | the search query of `SearchCount` carries open or closed and every mark, and no kind, target or any of several marks | tehas-app/tehas-plugin-github#57 |
| tickets.closed-since with a mark, a kind or a target | `ClosedSince` carries no mark, kind or target | tehas-app/tehas-plugin-github#57 |
| tickets.history with an `only` of a kind no item type gives, or of no kind | `IssueEvents` asks item types, and no item type gives the priority or the unknown; an empty `$types` cannot be told apart from every type | tehas-app/tehas-plugin-github#57 |
| tickets.recent and tickets.search with a hit that names a parent | `SearchIssues` selects no repository of a hit, so a parent of this project cannot be told from one of another | tehas-app/tehas-plugin-github#57 |
| tickets.history, tickets.blockers, tickets.parts, tickets.several and tickets.several-with-closers by a key that is no number | the documents ask an issue by its number alone | tehas-app/tehas-plugin-github#57 |

## Samples

Their fixture projects have no recordings in this repository.

| subject | reason | issue |
| --- | --- | --- |
| samples/blueprints-search.json | no recording of its fixture projects | tehas-app/tehas-factory#4598 |
| samples/board-open-changes.json | no recording of its fixture projects | tehas-app/tehas-factory#4598 |
| samples/code-host-activity.json | no recording of its fixture projects | tehas-app/tehas-factory#4598 |
| samples/code-host-branch.json | no recording of its fixture projects | tehas-app/tehas-factory#4598 |
| samples/code-host-changes.json | no recording of its fixture projects | tehas-app/tehas-factory#4598 |
| samples/code-host-checks.json | no recording of its fixture projects | tehas-app/tehas-factory#4598 |
| samples/code-host-facts.json | no recording of its fixture projects | tehas-app/tehas-factory#4598 |
| samples/tickets-history.json | no recording of its fixture projects | tehas-app/tehas-factory#4598 |
| samples/tickets-labels.json | no recording of its fixture projects | tehas-app/tehas-factory#4598 |
| samples/tickets-marks.json | no recording of its fixture projects | tehas-app/tehas-factory#4598 |

## Requests of the port laws no recording answers

Each is a request a factory port law makes of a served read at
`acme/widget` for which no recording of the document's own shape
exists; the replay answers it as the site not reached. A recording of
another shape (other aliases, a rest search) is not pointed at.

| subject | reason | issue |
| --- | --- | --- |
| `GET api /repos/acme/widget/releases?per_page=100&page=1` (scopes::read_scope_fetches_and_writes_nothing) | no recording of the releases of acme/widget exists, here or in the factory's recorded tree | ISSUE-LAW-RECORDINGS |
| `IssueList`, `labels` `["epic"]` and `["tehas:running"]` (tickets::carrying_any_takes_any_of_the_marks) | no recording of the list of one mark | ISSUE-LAW-RECORDINGS |
| `SearchIssues`, `q` of the project's issues by update, `first` 2, 50 and 100 (tickets::recent_is_newest_updated_first, tickets::every_digest_answers_parent_or_refuses) | the search recordings are rest search pages, not the document's answer | ISSUE-LAW-RECORDINGS |
| `SearchCount`, `q` of the project's issues (tickets::count_is_the_lists_length) | no recording of the count | ISSUE-LAW-RECORDINGS |
| `ClosedSince`, `since` `1970-01-01T00:00:00Z` (tickets::recently_closed_is_newest_updated_first, tickets::several_lists_merged_as_closed_since, tickets::every_digest_answers_parent_or_refuses) | no recording of the closed tickets since that time | ISSUE-LAW-RECORDINGS |
| `IssueParts`, `number` 7 (tickets::a_parent_holds_its_parts, tickets::every_digest_answers_parent_or_refuses) | no recording of the parts of ticket 7 | ISSUE-LAW-RECORDINGS |
| `IssuesWithClosers`, the numbers 7, 8, 17, 19, 20, 21, 25, 27, the number 7, and the number 27 (tickets::stable_ids_are_each_ones, tickets::several_carries_each_closer, tickets::several_lists_merged_as_closed_since, tickets::a_stable_id_survives_a_move, tickets::every_label_is_in_labels_in_order) | the closers recordings name their aliases by number, not `s0` to `s9` as the document does | ISSUE-LAW-RECORDINGS |
| `ItemsWithState`, the numbers 7, 27, 21 (board::as_blockers_name_each_number) | the blockers recordings name their aliases by number, not `s0` to `s9` as the document does | ISSUE-LAW-RECORDINGS |
| `BodiesHistory`, blueprints 7, 8 and 9999 alone and 7, 8, 9999, 7 together (blueprints::several_edits_are_each_ones) | the edits recordings hold one issue's node, not the document's aliased answer | ISSUE-LAW-RECORDINGS |
| `SearchIssues`, `q` of `alpha` in titles and everywhere, and of `alpha docs` (search::first_n_by_relevance, search::titles_only_matches_titles, search::words_never_widen) | the search recordings are rest search pages, not the document's answer | ISSUE-LAW-RECORDINGS |
| `PullsList`, `labels` `["tehas:refreshing"]`, every state (code_host::carrying_takes_changes_with_every_mark) | no recording of the changes of that mark at acme/widget | ISSUE-LAW-RECORDINGS |

## Requests of the plugin's laws no recording answers

Each is a graphql request one of the plugin's own unit laws makes for
which no recording of the document's shape and key exists. The subject
names the instance and the body the host sends, as the replay keys it;
the recorded transport answers it as the site not reached, and fails a
law on any other request no exchange holds.

| subject | reason | issue |
| --- | --- | --- |
| `acme/widget` `{"operationName":"PullsByNumber","variables":{"owner":"acme","name":"widget","n0":21,"use0":true,"n1":22,"use1":true,"n2":0,"use2":false,"n3":0,"use3":false,"n4":0,"use4":false,"n5":0,"use5":false,"n6":0,"use6":false,"n7":0,"use7":false,"n8":0,"use8":false,"n9":0,"use9":false}}` (adapter_export::tests::the_changes_by_number_ask_their_numbers_of_the_aliased_document) | the numbers recordings name their aliases by number (`n21`, `n22`), not `s0` to `s9` as the document does | tehas-app/tehas-factory#4606 |
| `acme/widget` `{"operationName":"PullsByNumberViewer","variables":{"owner":"acme","name":"widget","n0":21,"use0":true,"n1":22,"use1":true,"n2":0,"use2":false,"n3":0,"use3":false,"n4":0,"use4":false,"n5":0,"use5":false,"n6":0,"use6":false,"n7":0,"use7":false,"n8":0,"use8":false,"n9":0,"use9":false}}` (adapter_export::tests::the_changes_by_number_ask_their_numbers_of_the_aliased_document) | the numbers recordings name their aliases by number (`n21`, `n22`), not `s0` to `s9` as the document does | tehas-app/tehas-factory#4606 |
| `acme/twice` `{"operationName":"PullsList","variables":{"owner":"acme","name":"twice","head":null,"after":null,"states":["OPEN","MERGED","CLOSED"],"labels":null,"order":"UPDATED_AT","direction":"DESC"}}` (adapter_export::tests::a_time_filtered_changes_read_asks_the_list_updated_newest_first, merged since) | the one recording of acme/twice is its list created oldest first; no recording of the list updated newest first exists | tehas-app/tehas-factory#4606 |
| `acme/twice` `{"operationName":"PullsList","variables":{"owner":"acme","name":"twice","head":null,"after":null,"states":["OPEN"],"labels":null,"order":"UPDATED_AT","direction":"DESC"}}` (adapter_export::tests::a_time_filtered_changes_read_asks_the_list_updated_newest_first, updated since) | the one recording of acme/twice is its list created oldest first; no recording of the list updated newest first exists | tehas-app/tehas-factory#4606 |

## Cursor pages

A page past the first is asked with the cursor the first page answered.
The host fills no cursor today: a variable the adapter would give is
refused by the host's gate, so no second page is asked at rc.5, and a
read that needs one answers `Unread(Cut)` or, where the component
filters the list itself, `Refused(Unsupported)`.

| subject | reason | issue |
| --- | --- | --- |
| activity/repeated-cursor/events-whole-MQ.json (`PullEvents`) | a second page: the host fills no cursor | ISSUE-CURSORS |
| activity/two-pages/events-whole-Mg.json (`PullEvents`) | a second page: the host fills no cursor | ISSUE-CURSORS |
| activity/two-pages/events-last-MQ.json (`PullEventsLast`) | a second page: the host fills no cursor, and the last document is unregistered (tehas-app/tehas-factory#4540) | ISSUE-CURSORS |
| board/count-changes/pulls-Y3Vyc29yOnYyOpHOAAAAAQ==.json (`BoardPulls`) | a second page: the host fills no cursor | ISSUE-CURSORS |
| board/repeated-cursor/pulls-Y3Vyc29yOnYyOnBhZ2V1.json (`BoardPulls`) | a second page: the host fills no cursor | ISSUE-CURSORS |
| board/same-twice/pulls-Y3Vyc29yOnYyOpHOAAAAAQ==.json (`BoardPulls`) | a second page: the host fills no cursor | ISSUE-CURSORS |
| board/two-pages/pulls-Y3Vyc29yOnYyOnBhZ2V1.json (`BoardPulls`) | a second page: the host fills no cursor | ISSUE-CURSORS |
| board/files-paged/files-40-Y3Vyc29yOnYyOpHOAAAAZA==.json (`BoardMoreFiles`) | a second page of a change's files: the host fills no cursor | ISSUE-CURSORS |
| busy/list-open-Y3Vyc29yOnYyOjEwMA.json (`IssueList`) | a second page: the host fills no cursor | ISSUE-CURSORS |
| closed/since-2026-02-02-Y3Vyc29yOjI=.json (`ClosedSince`) | a second page: the host fills no cursor | ISSUE-CURSORS |
| closed/since-2026-11-27-Y3Vyc29yOnYyOpK0MjAyNi0xMS0yN1QwODowNzo0N1rPAAAAAYvs0Gg=.json (`ClosedSince`) | a second page: the host fills no cursor | ISSUE-CURSORS |
| code-host/looping/changes-OPEN-after=Y3Vyc29yOnYyOpHOAAAAAQ==.json (`PullsList`) | a second page: the host fills no cursor | ISSUE-CURSORS |
| code-host/twice/changes-OPEN-after=Y3Vyc29yOnYyOpHOAAAAAg==.json (`PullsList`) | a second page: the host fills no cursor | ISSUE-CURSORS |
| code-host/many/changes-OPEN_CLOSED_MERGED-me-after=Y3Vyc29yOnYyOpHOAAAAZA==.json (`PullsListViewer`) | a second page: the host fills no cursor | ISSUE-CURSORS |
| issue-25/history-Y3Vyc29yOnYyOjEwMA.json (`IssueEvents`) | a second page: the host fills no cursor | ISSUE-CURSORS |
| issue-30/history-Y3Vyc29yOnYyOpPPAAABohwywRABqzM3NDUxMzc4Nzc4.json (`IssueEvents`) | a second page: the host fills no cursor | ISSUE-CURSORS |
| issue-25/history-back-Y3Vyc29yOnYyOjQ.json (`IssueEventsLast`) | a second page: the host fills no cursor, and the last document is unregistered (tehas-app/tehas-factory#4540) | ISSUE-CURSORS |
| issue-30/history-back-Y3Vyc29yOnYyOpPPAAABohwyayABqzM3NDUxMzQ5OTI0.json (`IssueEventsLast`) | a second page: the host fills no cursor, and the last document is unregistered (tehas-app/tehas-factory#4540) | ISSUE-CURSORS |
| releases/many/tags-after-MTAw.json (`Tags`) | a second page: the host fills no cursor | ISSUE-CURSORS |
| vocabulary/repeated-cursor/labels-MQ.json (`LabelsWithIds`) | a second page: the host fills no cursor | ISSUE-CURSORS |
| vocabulary/twice/labels-MQ.json (`LabelsWithIds`) | a second page: the host fills no cursor | ISSUE-CURSORS |
| vocabulary/two-pages/labels-MTAw.json (`LabelsWithIds`) | a second page: the host fills no cursor | ISSUE-CURSORS |
| vocabulary/repeated-cursor/types-MQ.json (`IssueTypes`) | a second page: the host fills no cursor | ISSUE-CURSORS |
| vocabulary/twice/types-MQ.json (`IssueTypes`) | a second page: the host fills no cursor | ISSUE-CURSORS |
| vocabulary/two-pages/types-Mg.json (`IssueTypes`) | a second page: the host fills no cursor | ISSUE-CURSORS |
| work/count-changes/work-Y3Vyc29yOnYyOjI1.json (`OpenWork`) | a second page: the host fills no cursor | ISSUE-CURSORS |
| work/count-settles/work-Y3Vyc29yOnYyOjI1.json (`OpenWork`) | a second page: the host fills no cursor | ISSUE-CURSORS |
| work/count-settles/work-Y3Vyc29yOnYyOjI1.2.json (`OpenWork`) | a second page: the host fills no cursor | ISSUE-CURSORS |
| work/same-twice/work-Y3Vyc29yOnYyOjI1.json (`OpenWork`) | a second page: the host fills no cursor | ISSUE-CURSORS |
| work/two-pages/work-Y3Vyc29yOnYyOjI1.json (`OpenWork`) | a second page: the host fills no cursor | ISSUE-CURSORS |
| work/queue/issue-8-parts-Y3Vyc29yOnYyOjE=.json (`IssueParts`) | a second page: the host fills no cursor | ISSUE-CURSORS |
