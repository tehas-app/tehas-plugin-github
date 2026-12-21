# Not served at v1.0.0-rc.6

What the component does not serve at this release, one row each: the
port method, filter, ask, sample or request, why, and the issue. The
factory's harness of the port laws prints the reason of a row on the not
run line of what it names. A row reads `| subject | reason | issue |`,
the issue named in full by its repository and number.

## Writes

| subject | reason | issue |
| --- | --- | --- |
| ticket_writes.reopen | the handle answers `Refused(Unsupported)` with no request: no realm function serves it at rc.6 | tehas-app/tehas-plugin-github#56 |
| ticket_writes.set-priority | the handle answers `Refused(Unsupported)` with no request: no realm function serves it at rc.6 | tehas-app/tehas-plugin-github#56 |
| ticket_writes.remove-part | the handle answers `Refused(Unsupported)` with no request: no realm function serves it at rc.6 | tehas-app/tehas-plugin-github#56 |
| blueprint_writes.close | answers `Refused(Unsupported)` with no request, as the in-tree adapter does (port/blueprint_writes.rs:233-235) | tehas-app/tehas-plugin-github#56 |
| code_host_writes.set-status | the handle answers `Refused(Unsupported)` with no request: no realm function serves it at rc.6 | tehas-app/tehas-plugin-github#56 |
| code_host_writes.new-release | the handle answers `Refused(Unsupported)` with no request: no realm function serves it at rc.6 | tehas-app/tehas-plugin-github#56 |
| code_host_writes.upload | the handle answers `Refused(Unsupported)` with no request: no realm function serves it at rc.6 | tehas-app/tehas-plugin-github#56 |
| code_host_writes.publish-release | the handle answers `Refused(Unsupported)` with no request: no realm function serves it at rc.6 | tehas-app/tehas-plugin-github#56 |
| code_host_writes.propose, the handle's arm of no loaded mapping | the handle answers `Refused(Unsupported)` at the branch with no request, fail closed, and no law drives it: the laws of tests/writes_propose_laws.rs pass the realm its mapping whole, and that harness holds no seam to take the loaded mapping away from the handle without a change of product code | tehas-app/tehas-plugin-github#180 |
| ticket_writes.note and code_host_writes.comment-change, the settle of a comment that may have landed | the one read of the issue's comments at the place the read before counted takes the comment there as landed only where it holds the bytes sent and an App account wrote it (an account id of the type `Bot`); the component knows no account id of the factory's own, so it cannot tell the factory's comment from another App's, and a comment by any other author, or none found, leaves the comment `sent: Maybe`, never sent again | tehas-app/tehas-plugin-github#56 |
| ticket_writes.unmark, code_host_writes.unmark-change, ticket_writes.ensure-mark and a put back of a project mark whose name holds a space, a dot or a slash | the label path type takes letters, digits, `:`, `-` and `_` alone, and the host refuses a slash in a segment: `Refused(Invalid)` before any request | tehas-app/tehas-plugin-github#56 |
| ticket_writes.edit and blueprint_writes.edit-comment over a stored body with a marker on a line of text, a marker that does not read, or another item's marker | the body does not parse into the one layout, so it is `Refused(Invalid)` after the one read and never rewritten | tehas-app/tehas-plugin-github#56 |
| code_host_writes.open-change, a change that may have landed | the component knows no user id of the factory's bot, so the one settle read finds no change of its own and the open stays `sent: Maybe`, never sent again | tehas-app/tehas-plugin-github#56 |

## Reads

| subject | reason | issue |
| --- | --- | --- |
| code_host.branch-checks with no check name | `BranchChecks` requires a check name, so every check of a branch cannot be asked | tehas-app/tehas-factory#4602 |
| blueprints.comment-edits | as tickets.note-edits | tehas-app/tehas-factory#4604 |
| blueprints.comment-edits-of | as tickets.note-edits | tehas-app/tehas-factory#4604 |
| identity.account | no reader is registered at rc.6 | tehas-app/tehas-plugin-github#57 |
| identity.is-organisation | no reader is registered at rc.6 | tehas-app/tehas-plugin-github#57 |
| tickets.members | no reader is registered at rc.6 | tehas-app/tehas-plugin-github#57 |
| tickets.changed | no reader is registered at rc.6 | tehas-app/tehas-plugin-github#57 |
| code_host.compare | no reader is registered at rc.6 | tehas-app/tehas-plugin-github#57 |
| code_host.changed | no reader is registered at rc.6 | tehas-app/tehas-plugin-github#57 |
| blueprints.changed | no reader is registered at rc.6 | tehas-app/tehas-plugin-github#57 |

## Filters and asks of served reads the component refuses

A served read answers `Refused(Unsupported)`, recorded on the handle's
tally, for each filter or ask below rather than answer what it did not
ask: before any request, or on a page that says what the document
cannot read whole. Each widens when a document carries what it refuses.

| subject | reason | issue |
| --- | --- | --- |
| code_host.changes with more than ten numbers | `PullsByNumber` and `PullsByNumberViewer` ask ten aliases, `s0` to `s9`, in one question | tehas-app/tehas-plugin-github#57 |
| board.open-changes with bodies | no program asks it | tehas-app/tehas-plugin-github#145 |
| board.open-changes with more than one mark | no program asks it | tehas-app/tehas-plugin-github#145 |
| board.open-changes with a filter's closing blueprints | no program asks it | tehas-app/tehas-plugin-github#145 |
| board.open-changes with a merge or an update time | no program asks it | tehas-app/tehas-plugin-github#145 |
| board.open-changes with the asking account as author | no program asks it | tehas-app/tehas-plugin-github#145 |
| board.open-changes of every state and no numbers | no program asks it | tehas-app/tehas-plugin-github#145 |
| board.open-changes with siblings beside numbers | no program asks it | tehas-app/tehas-plugin-github#145 |
| tickets.history with an `only` of a kind no item type gives, or of no kind | `IssueEvents` asks item types, and no item type gives the priority or the unknown; an empty `$types` cannot be told apart from every type | tehas-app/tehas-plugin-github#57 |
| tickets.history, tickets.blockers, tickets.parts, tickets.several and tickets.several-with-closers by a key that is no number | the documents ask an issue by its number alone | tehas-app/tehas-plugin-github#57 |
| blueprints.comments, blueprints.blueprint and blueprints.comments-by-id with a comment the edits walk holds not, or one whose newest version is deleted or names no text | who edited a comment is a word of the edits walk alone, and these two shapes answer `Refused(Unsupported)`; an edit whose editor deleted the account is served since tehas-app/tehas-plugin-github#293, told as made by the site's account for nobody; a comment read by id answers it alone, the others of the call answered each on its own | tehas-app/tehas-plugin-github#57 |
| code_host.change with a conversation comment the edits walk holds not, or one whose newest version is deleted or names no text | the same words of the edits walk: each of these two shapes on a conversation comment refuses the read whole, as the blueprints' comments are; an edit whose editor deleted the account is served since tehas-app/tehas-plugin-github#293, told as made by the site's account for nobody | tehas-app/tehas-plugin-github#57 |
| code_host.change and code_host.changed-files of a change of 3000 files or more | GitHub lists at most 3000 files of a pull request, so a list that long may hide the rest of it | tehas-app/tehas-plugin-github#316 |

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
| `GET api /repos/acme/widget/releases?per_page=100&page=1` (scopes::read_scope_fetches_and_writes_nothing) | no recording of the releases of acme/widget exists, here or in the factory's recorded tree | tehas-app/tehas-factory#4606 |
| `IssueList`, `labels` `["epic"]` and `["tehas:running"]` (tickets::carrying_any_takes_any_of_the_marks) | no recording of the list of one mark | tehas-app/tehas-factory#4606 |
| `SearchIssues`, `q` of the project's issues by update, `first` 2, 50 and 100 (tickets::recent_is_newest_updated_first, tickets::every_digest_answers_parent_or_refuses) | the search recordings are rest search pages, not the document's answer | tehas-app/tehas-factory#4606 |
| `SearchCount`, `q` of the project's issues (tickets::count_is_the_lists_length) | no recording of the count | tehas-app/tehas-factory#4606 |
| `ClosedSince`, `since` `1970-01-01T00:00:00Z` (tickets::recently_closed_is_newest_updated_first, tickets::several_lists_merged_as_closed_since, tickets::every_digest_answers_parent_or_refuses) | no recording of the closed tickets since that time | tehas-app/tehas-factory#4606 |
| `IssueParts`, `number` 7 (tickets::a_parent_holds_its_parts, tickets::every_digest_answers_parent_or_refuses) | no recording of the parts of ticket 7 | tehas-app/tehas-factory#4606 |
| `IssuesWithClosers`, the numbers 7, 8, 17, 19, 20, 21, 25, 27, the number 7, and the number 27 (tickets::stable_ids_are_each_ones, tickets::several_carries_each_closer, tickets::several_lists_merged_as_closed_since, tickets::a_stable_id_survives_a_move, tickets::every_label_is_in_labels_in_order) | the closers recordings name their aliases by number, not `s0` to `s9` as the document does | tehas-app/tehas-factory#4606 |
| `ItemsWithState`, the numbers 7, 27, 21 (board::as_blockers_name_each_number) | the blockers recordings name their aliases by number, not `s0` to `s9` as the document does | tehas-app/tehas-factory#4606 |
| `BodiesHistory`, blueprints 7, 8 and 9999 alone and 7, 8, 9999, 7 together (blueprints::several_edits_are_each_ones) | the edits recordings hold one issue's node, not the document's aliased answer | tehas-app/tehas-factory#4606 |
| `SearchIssues`, `q` of `alpha` in titles and everywhere, and of `alpha docs` (search::first_n_by_relevance, search::titles_only_matches_titles, search::words_never_widen) | the search recordings are rest search pages, not the document's answer | tehas-app/tehas-factory#4606 |
| `PullsList`, `labels` `["tehas:refreshing"]`, every state (code_host::carrying_takes_changes_with_every_mark) | no recording of the changes of that mark at acme/widget | tehas-app/tehas-factory#4606 |

## Requests of the plugin's laws no recording answers

Each is a graphql request one of the plugin's own unit laws makes for
which no recording of the document's shape and key exists. The subject
names the instance and the body the host sends, as the replay keys it;
the recorded transport answers it as the site not reached, and fails a
law on any other request no exchange holds.

Beside these, a closed list of the plugin's unit laws
(`COMPOSING_LAWS`) answers a graphql request with an answer composed
in the test: the not found, malformed, cut and wrong node cases, and a
page that says more follow under a key with no recording, none of which
a recording holds. Any other law that composes an answer fails. The
list shrinks as recordings land under tehas-app/tehas-factory#4606.

| subject | reason | issue |
| --- | --- | --- |
| `acme/widget` `{"operationName":"PullsByNumber","variables":{"owner":"acme","name":"widget","n0":21,"use0":true,"n1":22,"use1":true,"n2":0,"use2":false,"n3":0,"use3":false,"n4":0,"use4":false,"n5":0,"use5":false,"n6":0,"use6":false,"n7":0,"use7":false,"n8":0,"use8":false,"n9":0,"use9":false}}` (adapter_export::tests::the_changes_by_number_ask_their_numbers_of_the_aliased_document) | the numbers recordings name their aliases by number (`n21`, `n22`), not `s0` to `s9` as the document does | tehas-app/tehas-factory#4606 |
| `acme/widget` `{"operationName":"PullsByNumberViewer","variables":{"owner":"acme","name":"widget","n0":21,"use0":true,"n1":22,"use1":true,"n2":0,"use2":false,"n3":0,"use3":false,"n4":0,"use4":false,"n5":0,"use5":false,"n6":0,"use6":false,"n7":0,"use7":false,"n8":0,"use8":false,"n9":0,"use9":false}}` (adapter_export::tests::the_changes_by_number_ask_their_numbers_of_the_aliased_document) | the numbers recordings name their aliases by number (`n21`, `n22`), not `s0` to `s9` as the document does | tehas-app/tehas-factory#4606 |
| `acme/twice` `{"operationName":"PullsList","variables":{"owner":"acme","name":"twice","head":null,"after":null,"states":["OPEN","MERGED","CLOSED"],"labels":null,"order":"UPDATED_AT","direction":"DESC"}}` (adapter_export::tests::a_time_filtered_changes_read_asks_the_list_updated_newest_first, merged since) | the one recording of acme/twice is its list created oldest first; no recording of the list updated newest first exists | tehas-app/tehas-factory#4606 |
| `acme/twice` `{"operationName":"PullsList","variables":{"owner":"acme","name":"twice","head":null,"after":null,"states":["OPEN"],"labels":null,"order":"UPDATED_AT","direction":"DESC"}}` (adapter_export::tests::a_time_filtered_changes_read_asks_the_list_updated_newest_first, updated since) | the one recording of acme/twice is its list created oldest first; no recording of the list updated newest first exists | tehas-app/tehas-factory#4606 |

## Cursor pages

A page past the first is asked with the cursor the first page answered.
On the walks of the open changes read, a change's files past their
first page, and a change's activity the mark is the component's own
word and the host fills none of it (tehas-app/tehas-plugin-github#145,
over the host's gate taking the adapter's words:
tehas-app/tehas-factory#4607); elsewhere it was no word the host filled
at rc.6, so no second page was asked there, and a read that needs one
answers `Unread(Cut)` or, where the component filters the list itself,
`Refused(Unsupported)`. Each row names a page whose exchange stands
nowhere: the walk's own laws compose those pages, or no law reaches
them.

| subject | reason | issue |
| --- | --- | --- |
| activity/repeated-cursor/events-whole-MQ.json (`PullEvents`) | a second page, the component's own mark: the window's laws compose it, no exchange row of the page stands | tehas-app/tehas-factory#4607 |
| activity/two-pages/events-whole-Mg.json (`PullEvents`) | a second page, the component's own mark: the window's laws compose it, no exchange row of the page stands | tehas-app/tehas-factory#4607 |
| activity/two-pages/events-last-MQ.json (`PullEventsLast`) | a second page, the component's own mark, and the last document is unregistered (tehas-app/tehas-factory#4540): the window's laws compose it, no exchange row of the page stands | tehas-app/tehas-factory#4607 |
| board/count-changes/pulls-Y3Vyc29yOnYyOpHOAAAAAQ==.json (`BoardPulls`) | a second page, the component's own mark: the board's laws compose it, no exchange row of the page stands | tehas-app/tehas-factory#4607 |
| board/repeated-cursor/pulls-Y3Vyc29yOnYyOnBhZ2V1.json (`BoardPulls`) | a second page, the component's own mark: the board's laws compose it, no exchange row of the page stands | tehas-app/tehas-factory#4607 |
| board/same-twice/pulls-Y3Vyc29yOnYyOpHOAAAAAQ==.json (`BoardPulls`) | a second page, the component's own mark: the board's laws compose it, no exchange row of the page stands | tehas-app/tehas-factory#4607 |
| busy/list-open-Y3Vyc29yOnYyOjEwMA.json (`IssueList`) | a second page: the host fills no cursor | tehas-app/tehas-factory#4607 |
| closed/since-2026-02-02-Y3Vyc29yOjI=.json (`ClosedSince`) | a second page: the host fills no cursor | tehas-app/tehas-factory#4607 |
| closed/since-2026-11-27-Y3Vyc29yOnYyOpK0MjAyNi0xMS0yN1QwODowNzo0N1rPAAAAAYvs0Gg=.json (`ClosedSince`) | a second page: the host fills no cursor | tehas-app/tehas-factory#4607 |
| code-host/looping/changes-OPEN-after=Y3Vyc29yOnYyOpHOAAAAAQ==.json (`PullsList`) | a second page: the host fills no cursor | tehas-app/tehas-factory#4607 |
| code-host/twice/changes-OPEN-after=Y3Vyc29yOnYyOpHOAAAAAg==.json (`PullsList`) | a second page: the host fills no cursor | tehas-app/tehas-factory#4607 |
| code-host/many/changes-OPEN_CLOSED_MERGED-me-after=Y3Vyc29yOnYyOpHOAAAAZA==.json (`PullsListViewer`) | a second page: the host fills no cursor | tehas-app/tehas-factory#4607 |
| issue-25/history-Y3Vyc29yOnYyOjEwMA.json (`IssueEvents`) | a second page, the component's own mark: the window's laws read it, no exchange row of the page stands | tehas-app/tehas-factory#4607 |
| issue-30/history-Y3Vyc29yOnYyOpPPAAABohwywRABqzM3NDUxMzc4Nzc4.json (`IssueEvents`) | a second page, the component's own mark: the window's laws read it, no exchange row of the page stands | tehas-app/tehas-factory#4607 |
| issue-25/history-back-Y3Vyc29yOnYyOjQ.json (`IssueEventsLast`) | a second page: the host fills no cursor, and the last document is unregistered (tehas-app/tehas-factory#4540) | tehas-app/tehas-factory#4607 |
| issue-30/history-back-Y3Vyc29yOnYyOpPPAAABohwyayABqzM3NDUxMzQ5OTI0.json (`IssueEventsLast`) | a second page: the host fills no cursor, and the last document is unregistered (tehas-app/tehas-factory#4540) | tehas-app/tehas-factory#4607 |
| releases/many/tags-after-MTAw.json (`Tags`) | a second page: the host fills no cursor | tehas-app/tehas-factory#4607 |
| vocabulary/repeated-cursor/labels-MQ.json (`LabelsWithIds`) | a second page: the host fills no cursor | tehas-app/tehas-factory#4607 |
| vocabulary/twice/labels-MQ.json (`LabelsWithIds`) | a second page: the host fills no cursor | tehas-app/tehas-factory#4607 |
| vocabulary/two-pages/labels-MTAw.json (`LabelsWithIds`) | a second page: the host fills no cursor | tehas-app/tehas-factory#4607 |
| vocabulary/repeated-cursor/types-MQ.json (`IssueTypes`) | a second page: the host fills no cursor | tehas-app/tehas-factory#4607 |
| vocabulary/twice/types-MQ.json (`IssueTypes`) | a second page: the host fills no cursor | tehas-app/tehas-factory#4607 |
| vocabulary/two-pages/types-Mg.json (`IssueTypes`) | a second page: the host fills no cursor | tehas-app/tehas-factory#4607 |
| work/count-changes/work-Y3Vyc29yOnYyOjI1.json (`OpenWork`) | a second page: the host fills no cursor | tehas-app/tehas-factory#4607 |
| work/count-settles/work-Y3Vyc29yOnYyOjI1.json (`OpenWork`) | a second page: the host fills no cursor | tehas-app/tehas-factory#4607 |
| work/count-settles/work-Y3Vyc29yOnYyOjI1.2.json (`OpenWork`) | a second page: the host fills no cursor | tehas-app/tehas-factory#4607 |
| work/same-twice/work-Y3Vyc29yOnYyOjI1.json (`OpenWork`) | a second page: the host fills no cursor | tehas-app/tehas-factory#4607 |
| work/two-pages/work-Y3Vyc29yOnYyOjI1.json (`OpenWork`) | a second page: the host fills no cursor | tehas-app/tehas-factory#4607 |
| work/queue/issue-8-parts-Y3Vyc29yOnYyOjE=.json (`IssueParts`) | a second page: the host fills no cursor | tehas-app/tehas-factory#4607 |
