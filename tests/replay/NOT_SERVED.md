# Not served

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
| code_host_writes.set-draft | not served yet: the handle answers `Refused(Unsupported)` with no request. GitHub makes a draft, and undoes one, by two GraphQL mutations that take the change's node id, and the factory's host must first be able to carry that id | tehas-app/tehas-plugin-github#372 |
| code_host_writes.merge-as, the delete of the head's branch | the merge is served, and asked to drop the head it deletes nothing and names the branch as still there: GitHub's REST delete of a ref takes no commit to hold it to, so a branch that moved past the head would be lost, and the factory's host cannot carry the one GraphQL mutation that takes such a commit yet | tehas-app/tehas-plugin-github#372 |
| code_host_writes.propose, the handle's arm of no loaded mapping | the handle answers `Refused(Unsupported)` at the branch with no request, fail closed, and no law drives it: the laws of tests/writes_propose_laws.rs pass the realm its mapping whole, and that harness holds no seam to take the loaded mapping away from the handle without a change of product code | tehas-app/tehas-plugin-github#180 |
| ticket_writes.note and code_host_writes.comment-change, the settle of a comment that may have landed | the one read of the issue's comments at the place the read before counted takes the comment there as landed only where it holds the bytes sent and an App account wrote it (an account id of the type `Bot`); the component knows no account id of the factory's own, so it cannot tell the factory's comment from another App's, and a comment by any other author, or none found, leaves the comment `sent: Maybe`, never sent again | tehas-app/tehas-plugin-github#56 |
| ticket_writes.unmark, code_host_writes.unmark-change, ticket_writes.ensure-mark and a put back of a project mark whose name leads or trails a slash, holds two slashes together, or holds a part that is `.` or `..` | a name of letters, digits, `:`, `-`, `_`, `.`, `/` and the space, fifty bytes at most, is served since v2.0.0: the label path type takes it, and the host sends its slash and space percent encoded inside the one segment (`a_dotted_spaced_slashed_mark_goes_on_and_off_over_the_shipped_table`); a name whose slash leaves an empty part or a dot folder is no segment to the host, so the plugin's mark rule answers `Refused(Invalid)` before any request (`the_name_check_and_the_removal_refuse_the_same_bad_names`) | tehas-app/tehas-plugin-github#56 |
| ticket_writes.edit, blueprint_writes.edit and blueprint_writes.edit-comment, a hold to `since` in the write itself | GitHub has no conditional write of an issue or a comment. The plugin reads the item, compares it with `since` and then sends its `PATCH`: a change made before the read is `Conflict(Changed)` with nothing sent, and one made between the read and the `PATCH` is not seen. The `PATCH` replaces what it sends, the title, the body or both, and the answer says that the edit was made | tehas-app/tehas-plugin-github#377 |
| ticket_writes.edit and blueprint_writes.edit-comment over a stored body with a marker on a line of text, a marker of no kind the table has, or another item's marker | the body does not parse into the one layout, so it is `Refused(Invalid)` after the one read and never rewritten | tehas-app/tehas-plugin-github#56 |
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
| tickets.history with an `only` of a kind no item type gives, or of no kind | `IssueEvents` asks item types, and no item type gives the priority; an empty `$types` cannot be told apart from every type | tehas-app/tehas-plugin-github#57 |
| tickets.history, tickets.blockers, tickets.parts, tickets.several and tickets.several-with-closers by a key that is no number | the documents ask an issue by its number alone | tehas-app/tehas-plugin-github#57 |
| blueprints.comments, blueprints.blueprint and blueprints.comments-by-id with a comment the edits walk holds not, or one whose newest version is deleted or names no text | who edited a comment is a word of the edits walk alone, and these two shapes answer `Refused(Unsupported)`; an edit whose editor deleted the account is served since tehas-app/tehas-plugin-github#293, told as made by the site's account for nobody; a comment read by id answers it alone, the others of the call answered each on its own | tehas-app/tehas-plugin-github#57 |
| code_host.change with a conversation comment the edits walk holds not, or one whose newest version is deleted or names no text | the same words of the edits walk: each of these two shapes on a conversation comment refuses the read whole, as the blueprints' comments are; an edit whose editor deleted the account is served since tehas-app/tehas-plugin-github#293, told as made by the site's account for nobody | tehas-app/tehas-plugin-github#57 |
| code_host.change and code_host.changed-files of a change of 3000 files or more | GitHub lists at most 3000 files of a pull request, so a list that long may hide the rest of it | tehas-app/tehas-plugin-github#316 |

A ticket's move into the project is the kind `unknown`, and it is
answered where `only` or `history-by-kind` names that kind, by the
documents whose names end in `Moved`. A history asked for with no kinds
asks the fourteen item types of the other documents, and shows no move.

## The runs, where GitHub does not settle the answer

Each row is an answer of a served read, `Unread(Inconsistent)`: GitHub
does not say what the read must, and the component does not guess. An
error is never "no runs".

| subject | reason | issue |
| --- | --- | --- |
| runs.recent that ten pages of a hundred do not settle: a `first` past a thousand of a longer list, or a workflow's name with too few matches in the newest thousand | the plugin reads ten pages at most, and GitHub has no key for a workflow's name | tehas-app/tehas-plugin-github#373 |
| runs.recent by a branch or a commit that has read a thousand runs and found no more than `first` | GitHub's documentation ends such a list at a thousand results, so its count is not taken for the end | tehas-app/tehas-plugin-github#373 |
| runs.recent by a branch whose name the forks' branches have too | GitHub's list by branch holds the runs of forks, which the plugin leaves out after reading them: about a thousand of them, newer than the project's own, use up the ten pages | tehas-app/tehas-plugin-github#373 |
| runs.recent of more than one page while runs are added | a count that moves, or a run that comes twice, is no one list; there is no second try | tehas-app/tehas-plugin-github#373 |
| runs.recent of a page that names a next one though its count is read | the two contradict each other | tehas-app/tehas-plugin-github#373 |
| runs.recent and runs.run of a run whose event does not say branch or tag, where the project holds a branch and a tag of its name | the answer gives the bare name of the ref and never its kind; so one tag named `main` stops every list by `main` that holds a run of a push, until the tag is deleted | tehas-app/tehas-plugin-github#373 |
| runs.recent and runs.run of such a run whose ref's name holds a percent sign | the host puts no such name in a path, so the refs cannot be asked; a run whose event says what it is of, or of a fork, is answered | tehas-app/tehas-plugin-github#373 |
| runs.recent of runs that name more than twenty different refs the project must be asked about | each name costs a request, two where a tag has it | tehas-app/tehas-plugin-github#373 |
| runs.recent and runs.run of a project renamed on GitHub, asked by its old name | the answer names another project than the one asked | tehas-app/tehas-plugin-github#373 |

Two more answers of these reads are errors of another word. A commit
that is not forty lowercase hex digits is `Refused(Invalid)`, as it is
for the checks, though the world takes a shorter one. A page too large
to parse is `Unread(TooLarge)`.

A branch of the project whose name begins with `-` is no branch name in
the world. A list without a branch that answers a run of it is
unreadable, and so is that run by its number. It takes the right to push
to make one.

A list costs at most fifty requests: ten pages, and two looks at the
refs for each of twenty names. A list by branch costs at most twelve,
and one run three.

What these reads answer and do not prove: the newest run of a branch is
not a verdict on the branch. A comment or an issue by an outsider can
start a run of the default branch. A run of a tag that was deleted since
reads as a run of a branch of that name, so who may push can tag a
commit with the branch's name and delete the tag once it has run. The
name of a workflow is an outsider's text for a fork's run. Who decides
by a run names the workflow and compares the run's commit with the
branch's tip, and a merge goes by the checks of the head. A tag ruleset
on GitHub can keep the names of branches from tags.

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
| `ClosedSince`, `since` `1970-01-01T00:00:00Z` (tickets::recently_closed_is_newest_updated_first, tickets::several_lists_merged_as_closed_since, tickets::every_digest_answers_parent_or_refuses) | no recording of the closed tickets since that time | tehas-app/tehas-factory#4606 |
| `BodiesHistory`, blueprints 7, 8 and 9999 alone and 7, 8, 9999, 7 together (blueprints::several_edits_are_each_ones) | the edits recordings hold one issue's node, not the document's aliased answer | tehas-app/tehas-factory#4606 |
| `PullsList`, `labels` `["tehas:refreshing"]`, every state (code_host::carrying_takes_changes_with_every_mark) | no recording of the changes of that mark at acme/widget | tehas-app/tehas-factory#4606 |

## Documents no recording holds

A document of the list whose answer is composed in the laws that ask it,
for no recording of it stands: the request, what the project must hold
when it is recorded, and what the recording settles.

| subject | reason | issue |
| --- | --- | --- |
| `PartsSince` of a ticket linked to a parent, one linked again after a removal, one with no parent and one moved into the project after its link | no recording: it settles the shape of the two newest events beside the parent, and that GitHub keeps the link's event of a ticket that moved | tehas-app/tehas-plugin-github#372 |
| `PartsSince` and `WorkItems` of the number of an issue that moved to another project | no recording: GitHub answers that number as not found, or answers the issue at its new place. The read takes both: the first is `NotFound`, the second `Conflict(Elsewhere)`, each for that key alone | tehas-app/tehas-plugin-github#372 |
| `WorkItems` of three tickets, among them one with a closed change, one with more events than a page and one with more notes, asked with every list | no recording: it settles that `includeClosedPrs` takes its word from a variable, that the count of the changes is of those shown, and what the question costs | tehas-app/tehas-plugin-github#372 |
| `WorkItems` beside `tickets.ticket` of one ticket whose author's account is deleted, and of one with three labels | no recording: REST names the account `ghost` where GraphQL names nobody, and the order of the labels may differ between the two | tehas-app/tehas-plugin-github#372 |
| `IssueEventsMoved`, `IssueEventsLastMoved` and the four `OpenWork` documents whose names end in `Moved`, of a ticket moved into the project | no recording: it settles that the project a ticket came to shows the move to the App's token, with its time | tehas-app/tehas-plugin-github#372 |
| `LabelsWithIds` of a project with a label of a comma, one longer than fifty characters and more than a hundred labels | no recording of a second page: it settles the marks of the pages for the walk of `tickets.label-names` | tehas-app/tehas-plugin-github#372 |

## Port laws left not run

Each is a factory port law the recordings of the seeded repository
(tehas-app/tehas-plugin-github#324) leave not run, with why no
recording can make it pass.

| subject | reason | issue |
| --- | --- | --- |
| `tickets::a_renamed_mark_keeps_its_id` | a static book answers one request one way, and this law needs the same request answered before and after a step the recordings cannot make (the rename) | tehas-app/tehas-plugin-github#340 |
| `marks::a_mark_keeps_its_time_over_a_rename` | a static book answers one request one way, and this law needs the same request answered before and after a step the recordings cannot make (the rename) | tehas-app/tehas-plugin-github#340 |
| `code_host::the_sites_way_merges_and_an_unknown_one_is_refused` | a static book answers one request one way, and this law needs the same request answered before and after a step the recordings cannot make (change 20 open, then merged) | tehas-app/tehas-plugin-github#340 |
| `code_host::merge_at_a_moved_head_is_a_conflict` | a static book answers one request one way, and this law needs the same request answered before and after a step the recordings cannot make (the push that moves the head) | tehas-app/tehas-plugin-github#340 |
| `code_host::a_closed_proposal_opens_anew` | a static book answers one request one way, and this law needs the same request answered before and after a step the recordings cannot make (the proposal of bump-3 none, then open, then none) | tehas-app/tehas-plugin-github#340 |
| `code_host::takeover_by_shape` | a static book answers one request one way, and this law needs the same request answered before and after a step the recordings cannot make (the branch before and after a moving proposal) | tehas-app/tehas-plugin-github#340 |
| `blueprints::an_edit_moves_the_revision` | a static book answers one request one way, and this law needs the same request answered before and after a step the recordings cannot make (the blueprint before and after its edit) | tehas-app/tehas-plugin-github#340 |
| `blueprints::only_its_own_comment_is_edited` | a static book answers one request one way, and this law needs the same request answered before and after a step the recordings cannot make (the comment before and after its edit), and it needs a second account under the factory's login, which GitHub cannot hold | tehas-app/tehas-plugin-github#340 |
| `scopes::a_cycle_with_the_merge_grant_merges_its_own_change` | a static book answers one request one way, and this law needs the same request answered before and after a step the recordings cannot make (change 20 open, then merged, while the refused merges need it open) | tehas-app/tehas-plugin-github#340 |
| `marks::prepare_one_makes_the_mark_held` | a static book answers one request one way, and this law needs the same request answered before and after a step the recordings cannot make (the marks without the escalated mark, then with it) | tehas-app/tehas-plugin-github#340 |
| `pin::its_own_project_is_written` | a static book answers one request one way, and this law needs the same request answered before and after a step the recordings cannot make (ticket 7 with the question mark, while three other laws read it without) | tehas-app/tehas-plugin-github#340 |
| `code_host::merge_at_the_proposed_head` | a static book answers one request one way, and this law's next request would create a branch in the fixture, a step the recordings cannot make | tehas-app/tehas-plugin-github#340 |
| `code_host::two_apps_runs_of_one_name_are_both_held` | it needs check runs of a second App on the commit where the one-App law holds the same name to one App, and the test App can only read checks | tehas-app/tehas-plugin-github#341 |
| `tickets::part_takes_the_parts_of_it` | refused before any request: the host's gate refuses the issue list's route (`Rule::Route`), so no recording can answer it | tehas-app/tehas-plugin-github#342 |
| `tickets::mention_takes_the_tickets_that_mention_it` | refused before any request: the host's gate refuses the issue list's route (`Rule::Route`), so no recording can answer it | tehas-app/tehas-plugin-github#342 |
| `code_host::carrying_takes_changes_with_every_mark` | refused before any request: the host's gate refuses the pulls list's route (`Rule::Route`), so no recording can answer it | tehas-app/tehas-plugin-github#342 |
| `blueprints::several_edits_are_each_ones` | refused before any request: the host's gate refuses the body of `BodiesHistory` (`Rule::Body`), so no recording can answer it | tehas-app/tehas-plugin-github#342 |
| `tickets::blocker_takes_the_tickets_it_blocks` | refused before any request: the host's gate refuses the blocker-filtered issue list (`Rule::Route`), so no recording can answer it | tehas-app/tehas-plugin-github#342 |
| `anonymous::reads_public_releases_and_writes_nothing` | it needs a public repository read with no token, and the recorded repository is private; making a public one is the owner's call | tehas-app/tehas-plugin-github#343 |
| `markers::a_cited_marker_is_no_marker` | the plugin now posts the cite of the hold-cleared marker as a comment on blueprint 7, but the recordings hold no answer for that POST of issue 7's comments, so the law stops at a request not recorded; a capture of the post and of its read back, under tehas-app/tehas-plugin-github#347, is what it waits on | tehas-app/tehas-plugin-github#339 |
| `markers::an_unreadable_marker_is_kept` | the plugin now edits the text of the recorded blueprint 7, whose markers stand amid its text, in one PATCH of the seeded body with the line added, every marker kept where it stood; but the recordings hold no answer for that `issues.update` of issue 7, so the law stops at a request not recorded; a capture of that PATCH is what it waits on | tehas-app/tehas-plugin-github#347 |
| `blueprints::an_authors_relation_is_given` (its change half) | the change readers read an author of relation CONTRIBUTOR as Unknown, where the issue readers read the same author as Outside | tehas-app/tehas-plugin-github#345 |
| `code_host::recent_tags_and_releases_are_newest_first` | the ports law orders recent tags by the tagger's time, while the plugin's `TagsByTime` and the site order them by the tagged commit, so the seeded tags cannot hold both orders | tehas-app/tehas-plugin-github#346 |
| `history::oldest_first` (on a host that leaves out an optional argument with no value) | the history of blueprint 7 without a cursor was recorded after one more label event than its pages, so the two answers disagree by one event | tehas-app/tehas-plugin-github#347 |
| `delta::changes_page_on` | the comments of change 21 were recorded at two moments, so its pages and its whole list disagree | tehas-app/tehas-plugin-github#347 |
| `code_host::may_write_never_guesses_a_name_it_does_not_know` | it needs the site's answer for a login the site does not hold, and no such answer is recorded yet | tehas-app/tehas-plugin-github#347 |
| `identity::an_accounts_spellings_fold_to_one_login` | the account reads of the two spellings of one recorded login are not recorded yet | tehas-app/tehas-plugin-github#347 |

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
