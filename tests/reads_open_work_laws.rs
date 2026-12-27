//! The laws of the readers of the open-work pages that ask more than the
//! plain queue page: each decodes its recorded answer into the port's
//! value, a part the one answer cannot vouch whole reads its unread
//! word, and what the document does not ask stands as a list not read.
//! The recordings live under `tests/recorded/work/`; bodies a document
//! has no recording for are composed from the document's own selection
//! shape and named so.
//!
//! The world's records carry no equality of their own, so the
//! assertions compare each field by hand, and a mark, a happening and a
//! merge state are read back as plain words.

use std::fs;

use github_adapter::bindings::exports::tehas::adapter::site::Mark;
use github_adapter::bindings::tehas::adapter::outcome::{
    Act, Happened, Mergeable, NotMergeable, RefBlueprintNo,
};
use github_adapter::reads_open_work;
use github_adapter::ticket_closers::is_note;
use serde_json::{json, Value};
use tehas_ports::Unread;

/// The bytes of a recording: the whole file, or, when it carries a
/// whole http answer (status line, headers, blank line), the bytes
/// after the blank line.
fn recorded(path: &str) -> Vec<u8> {
    let bytes = fs::read(format!(
        "{}/tests/recorded/{path}",
        env!("CARGO_MANIFEST_DIR")
    ))
    .unwrap_or_else(|e| panic!("the recording {path} is not there: {e}"));
    if !bytes.starts_with(b"HTTP/") {
        return bytes;
    }
    let text = String::from_utf8(bytes).expect("a recording is utf-8");
    let body = text
        .find("\r\n\r\n")
        .map(|i| i + 4)
        .or_else(|| text.find("\n\n").map(|i| i + 2));
    body.map_or_else(
        || text.clone().into_bytes(),
        |i| text.as_bytes()[i..].to_vec(),
    )
}

/// The port's word for a mark, spelled as the port's table holds it.
fn mark_word(mark: &Mark) -> String {
    match mark {
        Mark::Act(a) => format!("act:{}", act_word(a)),
        Mark::State(s) => format!("state:{s:?}"),
        Mark::Choice(c) => format!("choice:{c:?}"),
        Mark::Epic => "epic".to_string(),
        Mark::Project(n) => format!("project:{n}"),
        Mark::Unknown => "unknown".to_string(),
    }
}

/// The port's word for an act, spelled as the port's table holds it.
fn act_word(act: &Act) -> &'static str {
    match act {
        Act::Approve => "Approve",
        Act::Plan => "Plan",
        Act::Refine => "Refine",
        Act::Finish => "Finish",
        Act::Block => "Block",
        Act::Pause => "Pause",
        Act::Unknown => "Unknown",
    }
}

/// The port's word for a happening, with its words beside it; the kinds
/// these readers do not name at all answer one word.
fn happened_word(what: &Happened) -> String {
    match what {
        Happened::Marked(m) => format!("marked:{}", mark_word(m)),
        Happened::Unmarked(m) => format!("unmarked:{}", mark_word(m)),
        Happened::Retitled(r) => format!("retitled:{}->{}", r.from, r.to),
        _ => "other".to_string(),
    }
}

/// The port's word for a merge state.
fn merge_word(merge: &Mergeable) -> &'static str {
    match merge {
        Mergeable::Yes => "yes",
        Mergeable::No(NotMergeable::Conflict) => "conflict",
        Mergeable::No(NotMergeable::Behind) => "behind",
        Mergeable::No(NotMergeable::Blocked) => "blocked",
        Mergeable::No(NotMergeable::Draft) => "draft",
        Mergeable::No(NotMergeable::ChecksFailing) => "checks",
        Mergeable::No(NotMergeable::ReviewWanted) => "review",
        Mergeable::No(NotMergeable::Unknown) => "no",
        Mergeable::Unknown => "unknown",
    }
}

/// The answers that are no answer at all: no JSON, a non-empty errors
/// list, a null data, and a data the answer does not carry.
const UNREADABLE: [&[u8]; 4] = [
    b"this is no json at all",
    br#"{"errors":[{"type":"OOPS","message":"no"}]}"#,
    br#"{"data":null}"#,
    br#"{}"#,
];

/// Every reader of the queue page refuses every unreadable answer.
#[test]
fn reads_open_work_every_reader_refuses_an_answer_that_is_no_answer() {
    for body in UNREADABLE {
        assert!(
            reads_open_work::open_work_events(body).is_err(),
            "open_work_events"
        );
        assert!(
            reads_open_work::open_work_changes(body).is_err(),
            "open_work_changes"
        );
        assert!(
            reads_open_work::open_work_events_changes(body).is_err(),
            "open_work_events_changes"
        );
    }
}

// The composed answers, built from the selection shape the three
// documents give (no recording holds a page of its own for every part).

/// The labels connection of a composed node: each label with the id the
/// board reads.
fn labels_conn(items: &[(&str, &str)]) -> Value {
    json!({
        "totalCount": items.len(),
        "nodes": items
            .iter()
            .map(|(name, id)| json!({"id": id, "name": name}))
            .collect::<Vec<_>>(),
    })
}

/// The events connection of a composed node: the newest window of the
/// kinds asked, with the page info's word on earlier events.
fn events_conn(nodes: Vec<Value>, total: u64, has_prev: bool, start: Option<&str>) -> Value {
    json!({
        "totalCount": total,
        "pageInfo": {"hasPreviousPage": has_prev, "startCursor": start},
        "nodes": nodes,
    })
}

/// The closing-changes connection of a composed node.
fn closers_conn(nodes: Vec<Value>, total: u64) -> Value {
    json!({"totalCount": total, "nodes": nodes})
}

/// Who named a label, and when: one application event.
fn labeled(label: &str, at: &str) -> Value {
    json!({
        "__typename": "LabeledEvent",
        "createdAt": at,
        "actor": {"__typename": "User", "login": "alice", "databaseId": 101},
        "label": {"id": format!("LA_{label}"), "name": label},
    })
}

/// One event that removed a label.
fn unlabeled(label: &str, at: &str) -> Value {
    json!({
        "__typename": "UnlabeledEvent",
        "createdAt": at,
        "actor": {"__typename": "Bot", "login": "tehas-bot", "databaseId": 900},
        "label": {"id": format!("LA_{label}"), "name": label},
    })
}

/// One retitle event.
fn retitled(from: &str, to: &str, at: &str) -> Value {
    json!({
        "__typename": "RenamedTitleEvent",
        "createdAt": at,
        "actor": {"__typename": "User", "login": "dave", "databaseId": 104},
        "previousTitle": from,
        "currentTitle": to,
    })
}

/// One pull request node of the closing-changes connection, as the
/// document selects it: state, repository id and the blueprint it
/// closes decide what the read keeps and leaves out.
fn closer(number: u64, state: &str, database_id: u64, closes: u64) -> Value {
    json!({
        "number": number,
        "title": format!("Change {number}"),
        "url": format!("https://github.com/acme/widget/pull/{number}"),
        "state": state,
        "isDraft": false,
        "isCrossRepository": false,
        "headRefName": format!("feature/{number}"),
        "headRefOid": "0015a1b2c3d4e5f6a7b8c9d0e1f2a3b4c5d6e7f8",
        "baseRefName": "main",
        "baseRefOid": "a0a0a0a0a0a0a0a0a0a0a0a0a0a0a0a0a0a0a0a0",
        "mergeable": "MERGEABLE",
        "mergeStateStatus": "CLEAN",
        "createdAt": "2026-01-02T03:04:05Z",
        "updatedAt": "2026-01-02T03:05:05Z",
        "lastEditedAt": null,
        "mergedAt": null,
        "closedAt": null,
        "additions": 5,
        "deletions": 1,
        "changedFiles": 2,
        "author": null,
        "editor": null,
        "mergedBy": null,
        "mergeCommit": null,
        "renames": {"nodes": []},
        "labels": {"totalCount": 1, "nodes": [{"name": "tehas:ready"}]},
        "closingIssuesReferences": {
            "totalCount": 1,
            "nodes": [{
                "number": closes,
                "repository": {"databaseId": 7001, "nameWithOwner": "acme/widget"},
            }],
        },
        "repository": {"databaseId": database_id, "nameWithOwner": "acme/widget"},
    })
}

/// One open issue node of the composed shape: the plain queue item with
/// the events and the closing changes the richer documents ask.
fn work_node(number: u64, labels: &Value, events: &Value, closers: &Value) -> Value {
    json!({
        "number": number,
        "title": "t",
        "body": "b",
        "state": "OPEN",
        "stateReason": null,
        "url": format!("https://github.com/acme/widget/issues/{number}"),
        "createdAt": "2026-01-02T00:00:00Z",
        "updatedAt": "2026-01-03T00:00:00Z",
        "author": null,
        "issueType": null,
        "milestone": null,
        "labels": labels,
        "parent": null,
        "lastEditedAt": null,
        "editor": null,
        "comments": {"totalCount": 0},
        "assignees": {"totalCount": 0, "nodes": []},
        "issueDependenciesSummary": {"blockedBy": 0}, "blockedBy": {"totalCount": 0, "nodes": []},
        "subIssuesSummary": {"total": 0, "completed": 0}, "subIssues": {"totalCount": 0, "pageInfo": {"hasNextPage": false, "endCursor": null}, "nodes": []},
        "mentions": {"totalCount": 0, "pageInfo": {"hasNextPage": false, "endCursor": null}, "nodes": []},
        "events": events,
        "closedByPullRequestsReferences": closers,
    })
}

/// The plain parts of a composed node: no label, no event, no closer.
fn nothing() -> Value {
    json!({"totalCount": 0, "nodes": []})
}

fn no_events() -> Value {
    json!({
        "totalCount": 0,
        "pageInfo": {"hasPreviousPage": false, "startCursor": null},
        "nodes": [],
    })
}

/// One page answer of the composed nodes, with the page info's word on
/// further pages.
fn work_body(nodes: &[Value], total: u64, has_next: bool) -> Vec<u8> {
    let answer = json!({
        "data": {
            "repository": {
                "databaseId": 7001,
                "issues": {
                    "totalCount": total,
                    "pageInfo": {"hasNextPage": has_next, "endCursor": "NA"},
                    "nodes": nodes,
                },
            },
        },
    });
    answer.to_string().into_bytes()
}

/// A page of one composed item, answered whole.
fn one_item(node: &Value) -> Vec<u8> {
    work_body(std::slice::from_ref(node), 1, false)
}

/// Drop a part the document was to have asked: the answer of the reader
/// that expects it then does not parse as its document.
fn without(mut node: Value, key: &str) -> Value {
    node.as_object_mut().expect("a node").remove(key);
    node
}

/// An edit of a blueprint, and of a change beside it, whose account the site
/// no longer names is told as the ghost's, in the second of its making too.
#[test]
fn reads_open_work_an_edit_by_an_account_that_is_gone_is_the_ghosts() {
    let mut change = closer(21, "OPEN", 7001, 7);
    change["lastEditedAt"] = change["createdAt"].clone();
    let closers = json!({"totalCount": 1, "nodes": [change]});
    let mut node = work_node(7, &nothing(), &no_events(), &closers);
    node["lastEditedAt"] = node["createdAt"].clone();
    let got = reads_open_work::open_work_changes(&one_item(&node)).expect("the page");
    let item = got[0].1.as_ref().expect("the item");
    let (blueprint, change) = (&item.blueprints[0], &item.changes.items[0]);
    for (editor, edited, created) in [
        (&blueprint.editor, blueprint.edited, blueprint.created),
        (&change.editor, change.edited, change.created),
    ] {
        let editor = editor.as_ref().expect("the ghost, never no one");
        assert_eq!((editor.login.as_str(), &editor.id), ("ghost", &None));
        assert_eq!(edited, Some(created));
    }
}

/// A note that was never edited has no editor and no time of an edit, not the
/// ghost's either; its markers stand. An edit whose account the site no
/// longer names is the ghost's, and its markers do not.
#[test]
fn reads_open_work_a_note_never_edited_has_no_editor() {
    let at = "2026-01-03T01:00:00Z";
    let note = |id: u64, edited: Value| {
        json!({"databaseId": id, "createdAt": at, "lastEditedAt": edited, "editor": null,
            "body": "Done.\n\n<!-- tehas:finish issue=7 result=opened -->",
            "author": {"__typename": "Bot", "login": "dev-43[bot]", "databaseId": 43}})
    };
    let page = json!({"data": {"repository": {"issue": {"number": 7, "comments": {
        "totalCount": 2, "nodes": [note(901, Value::Null), note(902, at.into())],
        "pageInfo": {"hasPreviousPage": false, "startCursor": null}}}}}});
    let link = "https://github.com/acme/widget/issues/7";
    let got = reads_open_work::notes_page(page.to_string().as_bytes(), 7, link).expect("the notes");
    let (never, gone) = (&got.items[0], &got.items[1]);
    assert!(never.editor.is_none() && never.edited.is_none());
    assert_eq!(never.markers.len(), 1);
    let editor = gone.editor.as_ref().expect("the ghost, never no one");
    assert_eq!((editor.login.as_str(), &editor.id), ("ghost", &None));
    assert!(gone.edited.is_some() && gone.markers.is_empty());
}

/// The whole page read whole: two issues, each its own answer in the
/// site's order, the one with its marks' history read from the page's
/// events, oldest first with the retitle last, and nothing made up for
/// what the document does not ask: the closing changes stand as a list
/// not read, empty with the word for more.
#[test]
fn reads_open_work_the_events_page_reads_the_item_with_its_history() {
    let marked = work_node(
        7,
        &labels_conn(&[("bug", "LA_bug"), ("tehas:ready", "LA_ready")]),
        &events_conn(
            vec![
                labeled("bug", "2026-01-03T00:10:00Z"),
                labeled("tehas:ready", "2026-01-03T01:00:00Z"),
                retitled("Ready", "Retitled", "2026-01-03T02:00:00Z"),
            ],
            3,
            false,
            None,
        ),
        &nothing(),
    );
    let plain = work_node(3, &nothing(), &no_events(), &nothing());
    let got = reads_open_work::open_work_events(&work_body(&[marked, plain], 2, false))
        .expect("the page");
    let numbers: Vec<&str> = got.iter().map(|(n, _)| n.as_str()).collect();
    assert_eq!(numbers, ["7", "3"]);
    let seven = got[0].1.as_ref().expect("the marked issue reads whole");
    let words: Vec<String> = seven
        .ticket
        .history
        .items
        .iter()
        .map(|e| happened_word(&e.what))
        .collect();
    assert_eq!(
        words,
        [
            "marked:project:bug",
            "marked:act:Approve",
            "retitled:Ready->Retitled",
        ]
    );
    assert!(!seven.ticket.history.more, "the page vouches its history");
    let first = &seven.ticket.history.items[0];
    assert_eq!(first.by.as_ref().expect("the actor").login, "alice");
    assert_eq!(seven.ticket.history.items[2].at, Some(1_767_405_600));
    assert!(
        seven.changes.items.is_empty() && seven.changes.more,
        "the closing changes are what the document does not ask"
    );
    assert_eq!(
        seven
            .ticket
            .digest
            .marks
            .iter()
            .map(mark_word)
            .collect::<Vec<_>>(),
        ["project:bug", "act:Approve"]
    );
    assert_eq!(got[1].0, "3");
    let three = got[1].1.as_ref().expect("the plain issue reads whole");
    assert!(three.ticket.history.items.is_empty() && !three.ticket.history.more);
}

/// The same page read by the changes reader leaves the history unread
/// and reads the closers instead: the open change of this project alone,
/// whole as `open_changes` reads it, in number order and once; the
/// closed one and the one of another project are left out, and the
/// count its nodes is what vouches the list.
#[test]
fn reads_open_work_the_changes_page_reads_the_closing_changes_of_an_item() {
    let node = work_node(
        7,
        &nothing(),
        &no_events(),
        &closers_conn(
            vec![
                closer(31, "OPEN", 7001, 7),
                closer(21, "OPEN", 7001, 7),
                closer(22, "CLOSED", 7001, 7),
                closer(23, "OPEN", 9999, 7),
            ],
            4,
        ),
    );
    let got = reads_open_work::open_work_changes(&one_item(&node)).expect("the page");
    let item = got[0].1.as_ref().expect("the item reads whole");
    assert!(
        item.ticket.history.items.is_empty() && item.ticket.history.more,
        "the history is what the document does not ask"
    );
    assert!(!item.changes.more, "the page vouches its closers");
    let nos: Vec<&str> = item.changes.items.iter().map(|c| c.no.as_str()).collect();
    assert_eq!(
        nos,
        ["21", "31"],
        "open changes of this project, in number order"
    );
    let change = &item.changes.items[0];
    assert_eq!(change.title, "Change 21");
    assert_eq!(change.head, "feature/21");
    assert_eq!(change.base, "main");
    assert_eq!(
        change.head_commit,
        "0015a1b2c3d4e5f6a7b8c9d0e1f2a3b4c5d6e7f8"
    );
    assert_eq!(merge_word(&change.merge_state), "yes");
    assert!(!change.draft && !change.from_fork);
    let size = change.size.as_ref().expect("the size");
    assert_eq!((size.files, size.added, size.deleted), (2, 5, 1));
    assert_eq!(
        change.marks.iter().map(mark_word).collect::<Vec<_>>(),
        ["act:Approve"]
    );
    let RefBlueprintNo::Here(no) = &change.closes[0] else {
        panic!("the closed blueprint of this project is named here")
    };
    assert_eq!(no, "7");
}

/// The page with both, read from the recording: the plain issue holds
/// its one-event history and an empty list of closers that the page
/// vouches, and the issue whose closers pass the ten the page asked for
/// has those ten and the note that there are more, for its reader to settle.
#[test]
fn reads_open_work_the_recording_holds_the_page_with_both() {
    let got = reads_open_work::open_work_events_changes(&recorded(
        "counted/work/closing-many/work-first.json",
    ))
    .expect("the page");
    let numbers: Vec<&str> = got.iter().map(|(n, _)| n.as_str()).collect();
    assert_eq!(numbers, ["3", "7"]);
    let three = got[0].1.as_ref().expect("the plain issue reads whole");
    let words: Vec<String> = three
        .ticket
        .history
        .items
        .iter()
        .map(|e| happened_word(&e.what))
        .collect();
    assert_eq!(words, ["marked:act:Approve"]);
    assert!(three.changes.items.is_empty() && !three.changes.more);
    let seven = got[1].1.as_ref().expect("the ten of the page read whole");
    let (notes, changes): (Vec<_>, Vec<_>) = seven.changes.items.iter().partition(|c| is_note(c));
    assert_eq!((notes.len(), changes.len()), (1, 10));
}

/// An answer with a non-empty errors list is no answer at all: the
/// recordings that carry their data beside the error fail the whole page
/// for every reader, as every graphql reader here refuses them.
#[test]
fn reads_open_work_an_answer_with_errors_fails_the_whole_page() {
    for file in [
        "counted/work/errors-beside-data/work-first.json",
        "counted/work/error-elsewhere/work-first.partial.json",
    ] {
        let body = recorded(file);
        assert!(
            reads_open_work::open_work_events(&body).is_err(),
            "open_work_events of {file}"
        );
        assert!(
            reads_open_work::open_work_changes(&body).is_err(),
            "open_work_changes of {file}"
        );
        assert!(
            reads_open_work::open_work_events_changes(&body).is_err(),
            "open_work_events_changes of {file}"
        );
    }
}

/// The empty page: no issue stands open, and the page of none is whole
/// for every reader.
#[test]
fn reads_open_work_the_empty_page_reads_as_no_items() {
    let body = work_body(&[], 0, false);
    assert!(reads_open_work::open_work_events(&body)
        .expect("the page")
        .is_empty());
    assert!(reads_open_work::open_work_changes(&body)
        .expect("the page")
        .is_empty());
    assert!(reads_open_work::open_work_events_changes(&body)
        .expect("the page")
        .is_empty());
}

/// The page refusals, composed from the document's shape: a page info
/// saying more follows, a count that is not its nodes, a null node and
/// a number given twice, none of which leaves the read a whole page.
#[test]
fn reads_open_work_an_answer_that_is_no_page_fails_the_read() {
    let node = work_node(7, &nothing(), &no_events(), &nothing());
    assert!(reads_open_work::open_work_events_changes(&work_body(
        std::slice::from_ref(&node),
        1,
        true
    ))
    .is_err());
    assert!(reads_open_work::open_work_events_changes(&work_body(
        std::slice::from_ref(&node),
        2,
        false
    ))
    .is_err());
    assert!(reads_open_work::open_work_events_changes(br#"{"data":{"repository":{"databaseId":7001,"issues":{"totalCount":1,"pageInfo":{"hasNextPage":false,"endCursor":null},"nodes":[null]}}}}"#).is_err());
    assert!(
        reads_open_work::open_work_events_changes(&work_body(&[node.clone(), node], 2, false))
            .is_err()
    );
}

/// The marks the events must vouch for: from the recording, the issue
/// that carries `bug` with no event of it on the page fails its entry
/// alone, where the page counts all it holds and says no earlier event
/// stands outside; an applied label that was removed and applied again
/// vouches, oldest first; and of an application and a removal in one
/// second the removal is the newer, and the item does not read.
#[test]
fn reads_open_work_the_events_must_vouch_for_the_marks_the_item_carries() {
    let got = reads_open_work::open_work_events_changes(&recorded(
        "counted/work/marks-disagree/work-first.json",
    ))
    .expect("the page");
    assert_eq!(got[0].0, "3");
    assert!(got[0].1.is_ok(), "the vouched issue reads whole");
    assert_eq!(got[1].0, "17");
    assert_eq!(
        got[1].1.as_ref().err(),
        Some(&Unread::Inconsistent),
        "a carried label the page's events do not apply is an answer that does not add up"
    );
    let ready = labels_conn(&[("tehas:ready", "LA_ready")]);
    let applied = work_node(
        9,
        &ready,
        &events_conn(
            vec![
                labeled("tehas:ready", "2026-01-05T01:00:00Z"),
                unlabeled("tehas:ready", "2026-01-05T01:05:00Z"),
                labeled("tehas:ready", "2026-01-05T02:00:00Z"),
            ],
            3,
            false,
            None,
        ),
        &nothing(),
    );
    let got = reads_open_work::open_work_events(&one_item(&applied)).expect("the page");
    let item = got[0]
        .1
        .as_ref()
        .expect("the mark applied again after its removal vouches");
    let words: Vec<String> = item
        .ticket
        .history
        .items
        .iter()
        .map(|e| happened_word(&e.what))
        .collect();
    assert_eq!(
        words,
        [
            "marked:act:Approve",
            "unmarked:act:Approve",
            "marked:act:Approve",
        ]
    );
    let removed = work_node(
        9,
        &ready,
        &events_conn(
            vec![
                labeled("tehas:ready", "2026-01-05T01:00:00Z"),
                unlabeled("tehas:ready", "2026-01-05T01:00:00Z"),
            ],
            2,
            false,
            None,
        ),
        &nothing(),
    );
    let got = reads_open_work::open_work_events(&one_item(&removed)).expect("the page");
    assert_eq!(
        got[0].1.as_ref().err(),
        Some(&Unread::Inconsistent),
        "of two in one second the removal is the newer, and it is the newest event of the carried label"
    );
}

/// The history words, composed: the page that says an earlier event
/// stands outside it is `Cut` and names the cursor to read on from (no
/// cursor, no answer); a count that is not its nodes and a null node are
/// `Inconsistent`; and a label no mark can have is dropped from the
/// history yet still vouched by its own event.
#[test]
fn reads_open_work_a_history_the_page_cannot_vouch_reads_its_word() {
    let ready = labels_conn(&[("tehas:ready", "LA_ready")]);
    let good = labeled("tehas:ready", "2026-01-05T01:00:00Z");
    let more = work_node(
        9,
        &ready,
        &events_conn(vec![good.clone()], 1, true, Some("START")),
        &nothing(),
    );
    let got = reads_open_work::open_work_events(&one_item(&more)).expect("the page");
    assert_eq!(got[0].1.as_ref().err(), Some(&Unread::Cut));
    let no_cursor = work_node(
        9,
        &ready,
        &events_conn(vec![good.clone()], 1, true, None),
        &nothing(),
    );
    let got = reads_open_work::open_work_events(&one_item(&no_cursor)).expect("the page");
    assert_eq!(
        got[0].1.as_ref().err(),
        Some(&Unread::Malformed),
        "a page that says more follows and names no cursor is no answer"
    );
    let count_off = work_node(
        9,
        &ready,
        &events_conn(vec![good.clone()], 2, false, None),
        &nothing(),
    );
    let got = reads_open_work::open_work_events(&one_item(&count_off)).expect("the page");
    assert_eq!(
        got[0].1.as_ref().err(),
        Some(&Unread::Inconsistent),
        "the count is not its nodes"
    );
    let null = work_node(
        9,
        &ready,
        &events_conn(vec![good, Value::Null], 2, false, None),
        &nothing(),
    );
    let got = reads_open_work::open_work_events(&one_item(&null)).expect("the page");
    assert_eq!(
        got[0].1.as_ref().err(),
        Some(&Unread::Inconsistent),
        "an event the page counts and answers with nothing"
    );
    let foreign = work_node(
        9,
        &labels_conn(&[("todo!", "LA_todo")]),
        &events_conn(
            vec![labeled("todo!", "2026-01-05T01:00:00Z")],
            1,
            false,
            None,
        ),
        &nothing(),
    );
    let got = reads_open_work::open_work_events(&one_item(&foreign)).expect("the page");
    let item = got[0]
        .1
        .as_ref()
        .expect("the foreign label vouches for itself and is dropped");
    assert!(
        item.ticket.history.items.is_empty() && !item.ticket.history.more,
        "a label no mark can have names no happening"
    );
    assert!(item.ticket.digest.marks.is_empty());
}

/// The closers' words, composed: a node the page counts and answers with
/// nothing, a closer with no number, and a number given twice do not add
/// up; a closer that names no repository is no answer; and more nodes
/// than the connection asked for is no answer the document can give.
#[test]
fn reads_open_work_closers_that_do_not_add_up_read_their_word() {
    let cases: Vec<(Vec<Value>, u64, Unread, &str)> = vec![
        (
            vec![Value::Null],
            1,
            Unread::Inconsistent,
            "a link with nothing under it",
        ),
        (
            vec![{
                let mut c = closer(21, "OPEN", 7001, 7);
                c.as_object_mut().expect("a closer").remove("number");
                c
            }],
            1,
            Unread::Inconsistent,
            "a closer with no number",
        ),
        (
            vec![{
                let mut c = closer(21, "OPEN", 7001, 7);
                c.as_object_mut().expect("a closer").remove("repository");
                c
            }],
            1,
            Unread::Malformed,
            "a closer that names no repository",
        ),
        (
            vec![closer(21, "OPEN", 7001, 7), closer(21, "OPEN", 7001, 7)],
            2,
            Unread::Inconsistent,
            "the same closer twice",
        ),
    ];
    for (nodes, total, word, why) in cases {
        let node = work_node(7, &nothing(), &no_events(), &closers_conn(nodes, total));
        let got = reads_open_work::open_work_changes(&one_item(&node)).expect("the page");
        assert_eq!(got[0].1.as_ref().err(), Some(&word), "{why}");
    }
    let many: Vec<Value> = (11..=21).map(|n| closer(n, "OPEN", 7001, 7)).collect();
    let node = work_node(7, &nothing(), &no_events(), &closers_conn(many, 11));
    let got = reads_open_work::open_work_changes(&one_item(&node)).expect("the page");
    assert_eq!(
        got[0].1.as_ref().err(),
        Some(&Unread::Malformed),
        "eleven nodes under a connection that asked for ten is no answer the document can give"
    );
}

/// Each reader reads exactly the shape its document selects: the events
/// reader on an answer whose item holds no events connection is an
/// answer that does not parse as its document, as is the changes reader
/// without the closers; and each leaves what the other asks unread
/// rather than refusing it.
#[test]
fn reads_open_work_each_reader_reads_its_document_and_no_other() {
    let marked = work_node(
        9,
        &labels_conn(&[("tehas:ready", "LA_ready")]),
        &events_conn(
            vec![labeled("tehas:ready", "2026-01-05T01:00:00Z")],
            1,
            false,
            None,
        ),
        &closers_conn(vec![closer(21, "OPEN", 7001, 9)], 1),
    );
    let got = reads_open_work::open_work_events(&one_item(&without(marked.clone(), "events")))
        .expect("the page");
    assert_eq!(
        got[0].1.as_ref().err(),
        Some(&Unread::Malformed),
        "the events document must answer its events"
    );
    let got = reads_open_work::open_work_changes(&one_item(&without(
        marked.clone(),
        "closedByPullRequestsReferences",
    )))
    .expect("the page");
    assert_eq!(
        got[0].1.as_ref().err(),
        Some(&Unread::Malformed),
        "the changes document must answer its closers"
    );
    // The changes reader leaves the events unread; the events reader
    // leaves the closers unread; neither refuses what it was not asked.
    let got = reads_open_work::open_work_changes(&one_item(&marked)).expect("the page");
    let item = got[0].1.as_ref().expect("the item reads whole");
    assert!(item.ticket.history.items.is_empty() && item.ticket.history.more);
    assert_eq!(item.changes.items.len(), 1);
    let got = reads_open_work::open_work_events(&one_item(&marked)).expect("the page");
    let item = got[0].1.as_ref().expect("the item reads whole");
    assert_eq!(item.ticket.history.items.len(), 1);
    assert!(item.changes.items.is_empty() && item.changes.more);
}

/// The recording of the page where one closer's labels pass what one
/// question asks: the digest of that closer does not read whole, and it
/// is the item's own word, not the page's; the other item reads whole.
#[test]
fn reads_open_work_a_closer_past_what_one_question_asks_fails_its_item() {
    let got = reads_open_work::open_work_events_changes(&recorded(
        "counted/work/closing-big/work-first.json",
    ))
    .expect("the page");
    assert!(got[0].1.is_ok(), "the issue with no closer reads whole");
    assert_eq!(
        got[1].1.as_ref().err(),
        Some(&Unread::Inconsistent),
        "the closer whose labels are a hundred and one over the one it gives is no digest"
    );
}

/// The queue documents select the project's id beside their rows, plain
/// and with the history and the closing changes beside them: an answer
/// that names no project is no answer of them, `Unread(Malformed)`,
/// never a queue whose parts and closers could compare two missing ids
/// as equal.
#[test]
fn reads_open_work_a_page_that_names_no_project_is_malformed() {
    let body = recorded("counted/work/closing-many/work-first.json");
    let mut answer: Value = serde_json::from_slice(&body).expect("the recording is json");
    let removed = answer["data"]["repository"]
        .as_object_mut()
        .expect("a project")
        .remove("databaseId");
    assert!(
        removed.is_some(),
        "the recording names the project by its id"
    );
    let no_id = serde_json::to_vec(&answer).expect("the answer is json");
    for (what, read) in [
        (
            "events",
            reads_open_work::open_work_events as fn(&[u8]) -> _,
        ),
        ("changes", reads_open_work::open_work_changes),
        ("both", reads_open_work::open_work_events_changes),
    ] {
        assert_eq!(
            read(&no_id).err(),
            Some(Unread::Malformed),
            "the queue with {what} of no project"
        );
        assert!(
            read(&body).is_ok(),
            "the queue with {what} reads with its id"
        );
    }
}

/// The walked queue page: its total, its word that a further page
/// follows and the mark to read on from, the items each answering on
/// their own: an item whose events page says an earlier event stands
/// outside keeps the page's own word and is handed on busy, with the
/// plan of its apart read, while its page-mate answers whole.
#[test]
fn reads_open_work_the_walked_page_gives_its_mark_and_its_items_each_alone() {
    let plain = work_node(7, &nothing(), &no_events(), &nothing());
    let busy = work_node(
        8,
        &nothing(),
        &events_conn(
            vec![retitled("a", "b", "2026-01-04T00:00:00Z")],
            150,
            true,
            Some("c_back"),
        ),
        &nothing(),
    );
    let page = reads_open_work::work_page(
        &work_body(&[plain, busy], 2, true),
        reads_open_work::Events::Every,
        false,
        &[],
        false,
    )
    .expect("a page that says more follows is the walk's own shape");
    assert_eq!(page.total, 2, "the site's count of the whole list");
    assert!(page.more, "the page says a further page follows");
    assert_eq!(page.cursor.as_deref(), Some("NA"), "and names the mark");
    assert!(
        matches!(page.items[0].answer, reads_open_work::ItemAnswer::Whole(_)),
        "the page-mate answers whole"
    );
    assert!(
        matches!(
            page.items[1].answer,
            reads_open_work::ItemAnswer::Unread(Unread::Cut)
        ),
        "the busy ticket keeps the page's own word until its apart read answers: {:?}",
        page.items[1].answer
    );
    let busy_plan = page.items[1]
        .apart
        .as_ref()
        .expect("the busy ticket carries the plan of its apart read");
    assert_eq!(
        busy_plan.pages, 2,
        "one hundred events to a page of the document"
    );
    assert!(busy_plan.carried.is_empty(), "the ticket carries no mark");
}

/// The marks the ask reads no events of stand aside from the vouch: a
/// page that names no event of a carried mark named among them still
/// vouches the ticket whole, where the same page without the stand-
/// aside is an answer that does not add up.
#[test]
fn reads_open_work_a_carried_mark_named_in_marks_not_read_keeps_the_item_whole() {
    let label = github_adapter::table::label(&Mark::Epic).expect("the epic has a label");
    let node = work_node(
        7,
        &labels_conn(&[(label, "L1")]),
        &events_conn(
            vec![retitled("a", "b", "2026-01-04T00:00:00Z")],
            1,
            false,
            None,
        ),
        &nothing(),
    );
    let body = work_body(&[node], 1, false);
    let alone =
        reads_open_work::work_page(&body, reads_open_work::Events::Every, false, &[], false)
            .expect("the page reads");
    assert!(
        matches!(
            alone.items[0].answer,
            reads_open_work::ItemAnswer::Unread(Unread::Inconsistent)
        ),
        "a carried label no event of the page names vouches for nothing: {:?}",
        alone.items[0].answer
    );
    assert!(
        alone.items[0].apart.is_some(),
        "the unvouched marks stand outside the page: the ticket is busy"
    );
    let stood_aside = reads_open_work::work_page(
        &body,
        reads_open_work::Events::Every,
        false,
        &[label.to_string()],
        false,
    )
    .expect("the page reads");
    assert!(
        matches!(
            stood_aside.items[0].answer,
            reads_open_work::ItemAnswer::Whole(_)
        ),
        "the mark the ask reads no events of vouches for nothing and against nothing: {:?}",
        stood_aside.items[0].answer
    );
    assert!(
        stood_aside.items[0].apart.is_none(),
        "the ticket that vouches needs no apart read"
    );
}
