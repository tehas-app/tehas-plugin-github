//! The laws of the board's closed and target lists
//! (`src/reads_board_lists.rs`): the tickets closed at or after an
//! asked time, and every ticket of a target whatever its state, read
//! page by page under the cursor the last page answered, each item
//! whole from its document's own selection. Each law drives the reader
//! over a fake `Ask` keyed by operation name, which answers from its
//! queue of recorded answers and keeps what it was asked — every
//! variable named, so a law holds the read to one ask where one
//! suffices. The answers are the recordings of
//! `tests/recorded/reads_board_lists/`, save the laws that compose
//! their answers in code, whose shapes no recording holds: the page-cap
//! law's forty pages, the page that says more and names no cursor, the
//! number a later page repeats, and the closed row the site stamps
//! with nothing. The world's records answer `Debug`
//! and not `PartialEq`, so a whole value is held by its fields.

use std::collections::{BTreeMap, VecDeque};

use github_adapter::bindings::exports::tehas::adapter::site as wit;
use github_adapter::bindings::tehas::adapter::outcome as world;
use github_adapter::reads_board_lists::{
    self, BOARD_CLOSED, BOARD_CLOSED_CLOSERS, BOARD_TARGET, BOARD_TARGET_CLOSERS,
};
use github_adapter::reads_rest::issue::{Answered, Ask};
use github_adapter::routes::{self, Call};
use serde_json::{json, Value};
use tehas_ports::{Outcome, Refusal, Unread};

/// The operations asked, with the variables each call named.
type Asked = (String, Vec<(String, String)>);

/// One list as the reader gives it: each item by its number, whole or
/// the ports' unread word for that item alone.
type List = Vec<(String, Result<wit::WorkItem, Unread>)>;

/// The fake transport keyed by operation name: each operation answers
/// from its own queue in turn, the last answer again past it, and an
/// operation with no queue is the host's refusal of a route it does not
/// hold.
#[derive(Default)]
struct Fake {
    answers: BTreeMap<String, VecDeque<Result<Answered, Outcome>>>,
    asked: Vec<Asked>,
}

impl Fake {
    /// The fake with `operation` answering `body`, status 2xx, no header.
    fn with(mut self, operation: &str, body: &'static [u8]) -> Self {
        self.answer(operation, Ok(answered(body.to_vec())));
        self
    }

    /// The fake with `operation` answering `answer`.
    fn answer(&mut self, operation: &str, answer: Result<Answered, Outcome>) {
        self.answers
            .entry(operation.to_string())
            .or_default()
            .push_back(answer);
    }

    /// The operations asked, in order.
    fn operations(&self) -> Vec<&str> {
        self.asked.iter().map(|(op, _)| op.as_str()).collect()
    }

    /// The variables of the ask `at`, counted from the front.
    fn variables(&self, at: usize) -> Vec<(String, String)> {
        self.asked
            .get(at)
            .map(|(_, variables)| variables.clone())
            .unwrap_or_default()
    }
}

/// A 2xx answer of no headers and this body.
fn answered(body: Vec<u8>) -> Answered {
    Answered {
        headers: Vec::new(),
        body,
    }
}

/// An answer of the fake: owned, so a queue can give its last again.
fn again(answer: &Result<Answered, Outcome>) -> Result<Answered, Outcome> {
    match answer {
        Ok(a) => Ok(answered(a.body.clone())),
        Err(o) => Err(o.clone()),
    }
}

impl Ask for Fake {
    fn ask(&mut self, operation: &str, call: Call) -> Result<Answered, Outcome> {
        assert!(
            call.arguments.is_empty(),
            "{operation}: a persisted route fills no template word"
        );
        assert!(
            call.query.is_empty(),
            "{operation}: no query keys of its own"
        );
        assert!(call.body.is_none(), "{operation}: a read sends no payload");
        self.asked
            .push((operation.to_string(), call.variables.clone()));
        let Some(queue) = self.answers.get_mut(operation) else {
            return Err(Outcome::Refused(Refusal::Invalid));
        };
        match queue.len() {
            0 => Err(Outcome::Refused(Refusal::Invalid)),
            1 => again(&queue[0]),
            _ => queue
                .pop_front()
                .unwrap_or(Err(Outcome::Refused(Refusal::Invalid))),
        }
    }
}

/// 2026-11-20T09:00:00Z, the asked second these laws stay inside.
const SINCE: i64 = 1_795_165_200;
/// The same second as the site writes it, the word the stamp gives.
const STAMP: &str = "2026-11-20T09:00:00Z";
/// 2026-11-20T10:00:00Z, a close at or after the asked time.
const AFTER_CLOSE: i64 = 1_795_168_800;
/// 2026-11-19T18:00:00Z, a close before the asked time.
const BEFORE_CLOSE: i64 = 1_795_111_200;
/// The cursor the first page answers and the second is asked under.
const CURSOR: &str = "Y3Vyc29yLTEw";

/// The recordings: one page of each shape the laws read.
const AT_STAMP: &[u8] = include_bytes!("recorded/counted/reads_board_lists/closed-at-stamp.json");
const KEEP_PAGE_1: &[u8] =
    include_bytes!("recorded/counted/reads_board_lists/closed-keep-page-1.json");
const KEEP_PAGE_2: &[u8] =
    include_bytes!("recorded/counted/reads_board_lists/closed-keep-page-2.json");
const MANY: &[u8] = include_bytes!("recorded/counted/reads_board_lists/closed-many.json");
const FOREIGN_CURSOR: &[u8] =
    include_bytes!("recorded/counted/reads_board_lists/closed-foreign-cursor.json");
const OPEN_ROW: &[u8] = include_bytes!("recorded/counted/reads_board_lists/closed-open-row.json");
const STRANGE_CLOSED: &[u8] =
    include_bytes!("recorded/counted/reads_board_lists/closed-strange-state.json");
const CLOSED_CLOSERS: &[u8] =
    include_bytes!("recorded/counted/reads_board_lists/closed-closers.json");
const EVERY_STATE: &[u8] =
    include_bytes!("recorded/counted/reads_board_lists/target-every-state.json");
const STRANGE_TARGET: &[u8] =
    include_bytes!("recorded/counted/reads_board_lists/target-strange-state.json");
const TARGET_CLOSERS: &[u8] =
    include_bytes!("recorded/counted/reads_board_lists/target-closers.json");
const ERRORS: &[u8] = include_bytes!("recorded/reads_board_lists/errors.json");

/// The numbers of the list, in order, each with the word of its entry:
/// `ok` for a whole item, the unread word alone otherwise.
fn entries(got: &List) -> Vec<(String, String)> {
    got.iter()
        .map(|(number, item)| {
            (
                number.clone(),
                match item {
                    Ok(_) => "ok".to_string(),
                    Err(word) => format!("{word:?}"),
                },
            )
        })
        .collect()
}

/// The whole item of `number`, or none where the entry reads alone.
fn item<'a>(
    got: &'a [(String, Result<wit::WorkItem, Unread>)],
    number: &str,
) -> Option<&'a wit::WorkItem> {
    got.iter()
        .find(|(entry, _)| entry == number)
        .and_then(|(_, value)| value.as_ref().ok())
}

/// One closed read of these laws: `since` held to `bound`, the closers
/// variant where `closers` says so.
fn closed(host: &mut Fake, since: i64, closers: bool, bound: u32) -> Result<List, Outcome> {
    reads_board_lists::closed_work(host, since, closers, bound)
}

/// One target read of these laws.
fn target(host: &mut Fake, closers: bool, bound: u32) -> Result<List, Outcome> {
    reads_board_lists::target_work(host, closers, bound)
}

/// One closed row of the composed pages, of the shape the recordings
/// give, number `number`, closed at the time these laws keep.
fn closed_row(number: u64) -> Value {
    json!({
        "number": number,
        "title": format!("Issue {number}"),
        "body": format!("Text of issue {number}"),
        "state": "CLOSED",
        "stateReason": "COMPLETED",
        "url": format!("https://github.com/acme/widget/issues/{number}"),
        "createdAt": "2026-11-19T10:00:00Z",
        "updatedAt": "2026-11-20T12:00:00Z",
        "closedAt": "2026-11-20T10:00:00Z",
        "author": null,
        "issueType": null,
        "milestone": null,
        "labels": {"totalCount": 0, "nodes": []},
        "parent": null,
        "comments": {"totalCount": 0},
        "assignees": {"totalCount": 0, "nodes": []},
        "issueDependenciesSummary": {"blockedBy": 0}, "blockedBy": {"totalCount": 0, "nodes": []},
        "subIssuesSummary": {"total": 0, "completed": 0}, "subIssues": {"totalCount": 0, "pageInfo": {"hasNextPage": false, "endCursor": null}, "nodes": []},
        "mentions": {"totalCount": 0, "nodes": []},
    })
}

/// One page answer of the closed list: `nodes` under the count it
/// stands by, the page info saying whether more follows and naming the
/// cursor to continue from, if it names one.
fn closed_page(total: u64, nodes: Vec<Value>, more: bool, cursor: Option<&str>) -> Vec<u8> {
    json!({"data": {"repository": {"databaseId": 42, "issues": {
        "totalCount": total,
        "pageInfo": {"hasNextPage": more, "endCursor": cursor},
        "nodes": nodes,
    }}}})
    .to_string()
    .into_bytes()
}

/// The closed queue is asked at the stamp, once, and answers its ticket
/// whole: the one ask names the asked second written the way the site
/// reads it and no cursor on a first page, the item answers its digest
/// closed, its blueprint not open, its closed time read, and its
/// changes as the plain document did not ask them: none, with the word
/// for more.
#[test]
fn the_closed_list_is_asked_at_the_stamp_and_answers_its_item_whole() {
    let mut host = Fake::default().with(BOARD_CLOSED, AT_STAMP);
    let got = closed(&mut host, SINCE, false, 5).expect("one closed ticket");
    assert_eq!(
        host.operations(),
        vec![BOARD_CLOSED],
        "one ask where one suffices"
    );
    assert_eq!(
        host.variables(0),
        vec![("since".to_string(), STAMP.to_string())],
        "the stamp as the word of the component's own, no cursor on the first page"
    );
    assert_eq!(entries(&got), vec![("12".to_string(), "ok".to_string())]);
    let work = item(&got, "12").expect("the item whole");
    assert!(
        matches!(work.ticket.digest.state, world::TicketState::Closed(_)),
        "{:?} is not the closed word of the recording",
        work.ticket.digest.state
    );
    assert_eq!(
        work.ticket.closed,
        Some(AFTER_CLOSE),
        "the time the site gave"
    );
    assert!(
        !work.blueprints[0].open,
        "a closed row is no open blueprint"
    );
    assert!(
        work.changes.items.is_empty() && work.changes.more,
        "the plain document asks no closers"
    );
    assert!(work.ticket.history.items.is_empty() && work.ticket.history.more);
    // The issue's notes are its blueprint's comments: not read, so
    // empty, with the issue's count of none for more.
    assert_eq!(work.blueprints[0].no, "12", "the issue's own blueprint");
    let comments = &work.blueprints[0].comments;
    assert!(comments.items.is_empty() && !comments.more);
    assert!(work.notes.items.is_empty() && !work.notes.more);
}

/// The keep rule of the closed list: a ticket the site closed before
/// the asked time is no item of the list asked and takes no entry —
/// a close counting as an update of the ticket, which is why the page
/// held it — while the tickets closed at or after it answer, in the
/// site's order, across the two pages together.
#[test]
fn the_keep_rule_leaves_out_the_ticket_closed_before_the_time() {
    let mut host = Fake::default();
    host.answer(BOARD_CLOSED, Ok(answered(KEEP_PAGE_1.to_vec())));
    host.answer(BOARD_CLOSED, Ok(answered(KEEP_PAGE_2.to_vec())));
    let got = closed(&mut host, SINCE, false, 5).expect("the list since the time");
    let numbers: Vec<String> = got.iter().map(|(number, _)| number.clone()).collect();
    assert_eq!(
        numbers,
        ["12", "10", "9"],
        "the ticket closed before the time is out, the order of the site kept"
    );
    assert!(
        !numbers.contains(&"11".to_string()),
        "the early close takes no entry at all"
    );
}

/// A second page continues under the cursor the first page answered,
/// named as the component's own word beside the stamp, and the list
/// ends where its own count says: two asks, no third.
#[test]
fn a_second_page_continues_under_the_cursor_the_last_page_answered() {
    let mut host = Fake::default();
    host.answer(BOARD_CLOSED, Ok(answered(KEEP_PAGE_1.to_vec())));
    host.answer(BOARD_CLOSED, Ok(answered(KEEP_PAGE_2.to_vec())));
    let got = closed(&mut host, SINCE, false, 5).expect("the two pages join");
    assert_eq!(
        host.operations(),
        vec![BOARD_CLOSED, BOARD_CLOSED],
        "the list ends at its count, no third ask"
    );
    assert_eq!(
        host.variables(0),
        vec![("since".to_string(), STAMP.to_string())],
        "the first page names no cursor"
    );
    assert_eq!(
        host.variables(1),
        vec![
            ("since".to_string(), STAMP.to_string()),
            ("after".to_string(), CURSOR.to_string()),
        ],
        "the second page carries the stamp and the cursor the first answered"
    );
    assert_eq!(got.len(), 3, "three kept of four read");
}

/// A target's tickets answer in every state: the open row whole with
/// its blueprint open and no closed time, the closed row whole with its
/// own closed time read, the whole list asked at the milestone of the
/// call in flight — a word the component never names — in one ask.
#[test]
fn the_target_list_answers_open_and_closed_rows_whole() {
    let mut host = Fake::default().with(BOARD_TARGET, EVERY_STATE);
    let got = target(&mut host, false, 5).expect("every state of the target");
    assert_eq!(
        host.operations(),
        vec![BOARD_TARGET],
        "one ask where one suffices"
    );
    assert!(
        host.variables(0).is_empty(),
        "the milestone is the port call's word: the component names none of its own"
    );
    let open = item(&got, "7").expect("the open row whole");
    assert!(
        matches!(open.ticket.digest.state, world::TicketState::Open),
        "{:?} is not the open word of the recording",
        open.ticket.digest.state
    );
    assert!(open.blueprints[0].open, "an open row is an open blueprint");
    assert_eq!(
        open.ticket.closed, None,
        "the open row stands no closed time"
    );
    let closed = item(&got, "6").expect("the closed row whole");
    assert!(
        matches!(closed.ticket.digest.state, world::TicketState::Closed(_)),
        "{:?} is not the closed word of the recording",
        closed.ticket.digest.state
    );
    assert_eq!(
        closed.ticket.closed,
        Some(BEFORE_CLOSE),
        "its own time, read"
    );
}

/// One item the one answer cannot vouch whole is the ports' unread
/// word for that item alone: the list keeps the items around it, each
/// still whole, and the unread one names itself.
#[test]
fn an_item_that_cannot_be_vouched_is_unread_alone_and_the_others_stay() {
    let mut host = Fake::default().with(BOARD_TARGET, EVERY_STATE);
    let got = target(&mut host, false, 5).expect("the list stands on its own items");
    assert_eq!(
        entries(&got),
        vec![
            ("7".to_string(), "ok".to_string()),
            ("6".to_string(), "ok".to_string()),
            ("5".to_string(), format!("{:?}", Unread::Malformed)),
            ("4".to_string(), "ok".to_string()),
        ],
        "the item with no web link is alone unread, the rest answer whole"
    );
    assert!(item(&got, "5").is_none());
}

/// The closed field intent of the target list, pinned beside the
/// parity reference: a row the site calls closed whose closed stamp is
/// null is no disagreement for a list that holds its rows whatever
/// their state and holds none to an asked time — the row answers whole
/// with the closed field empty, the time the site never gave standing
/// unwritten, nothing guessed.
#[test]
fn a_closed_target_row_with_no_stamp_answers_whole_with_the_field_empty() {
    let mut row = closed_row(9);
    row["closedAt"] = Value::Null;
    let mut host = Fake::default();
    host.answer(
        BOARD_TARGET,
        Ok(answered(closed_page(1, vec![row], false, None))),
    );
    let got = target(&mut host, false, 5).expect("the closed row answers whole");
    assert_eq!(
        host.operations(),
        vec![BOARD_TARGET],
        "one ask where one suffices"
    );
    assert!(
        host.variables(0).is_empty(),
        "the milestone is the port call's word: the component names none of its own"
    );
    assert_eq!(entries(&got), vec![("9".to_string(), "ok".to_string())]);
    let work = item(&got, "9").expect("the closed row whole");
    assert!(
        matches!(work.ticket.digest.state, world::TicketState::Closed(_)),
        "{:?} is not the closed word of the row",
        work.ticket.digest.state
    );
    assert_eq!(
        work.ticket.closed, None,
        "the site called the row closed and gave no stamp: the closed field stands empty"
    );
}

/// A cursor text this component never wrote is the ports'
/// `Refused(Invalid)` before the ask that would carry it: the page
/// that says more follows and names a text outside the table's rule
/// for a page cursor is refused on the spot, with nothing further
/// asked.
#[test]
fn a_cursor_this_component_never_wrote_is_refused_before_the_ask() {
    let mut host = Fake::default().with(BOARD_CLOSED, FOREIGN_CURSOR);
    let err = closed(&mut host, SINCE, false, 5).expect_err("a foreign cursor asks nothing");
    assert!(
        matches!(err, Outcome::Refused(Refusal::Invalid)),
        "{err:?} is not the ports' Refused(Invalid)"
    );
    assert_eq!(
        host.operations(),
        vec![BOARD_CLOSED],
        "the ask that would carry the cursor is never made"
    );
}

/// A page that says more follows yet names no cursor to continue from
/// is the ports' `Refused(Invalid)`, recorded for the whole read and
/// persisted as nothing: the read holds no text its next ask could
/// carry, so the ask that would continue is never made and no part of
/// the list is handed over as the whole.
#[test]
fn a_page_that_says_more_with_no_cursor_to_name_is_refused_and_persists_nothing() {
    let mut host = Fake::default();
    host.answer(
        BOARD_CLOSED,
        Ok(answered(closed_page(0, Vec::new(), true, None))),
    );
    let err = closed(&mut host, SINCE, false, 5)
        .expect_err("more follows under a cursor the page never named");
    assert!(
        matches!(err, Outcome::Refused(Refusal::Invalid)),
        "{err:?} is not the ports' Refused(Invalid)"
    );
    assert_eq!(
        host.operations(),
        vec![BOARD_CLOSED],
        "the ask that would carry the missing cursor is never made"
    );
    assert_eq!(
        host.variables(0),
        vec![("since".to_string(), STAMP.to_string())],
        "the one page asked named the stamp and no cursor"
    );
}

/// The seen-set across pages: a number a later page repeats is no
/// list, the same ticket answered twice under one count. The read is
/// `Unread(Inconsistent)` on the page that repeats it, each page it
/// walked held to its own ask: the stamp on the first, the stamp and
/// the answered cursor on the second.
#[test]
fn a_number_a_later_page_repeats_is_inconsistent() {
    let mut host = Fake::default();
    host.answer(
        BOARD_CLOSED,
        Ok(answered(closed_page(
            2,
            vec![closed_row(12)],
            true,
            Some(CURSOR),
        ))),
    );
    host.answer(
        BOARD_CLOSED,
        Ok(answered(closed_page(2, vec![closed_row(12)], false, None))),
    );
    let err = closed(&mut host, SINCE, false, 5).expect_err("a number answered twice is no list");
    assert!(
        matches!(err, Outcome::Unread(Unread::Inconsistent)),
        "{err:?} is not the ports' Inconsistent"
    );
    assert_eq!(
        host.operations(),
        vec![BOARD_CLOSED, BOARD_CLOSED],
        "the read failed on the page that repeated the number"
    );
    assert_eq!(
        host.variables(0),
        vec![("since".to_string(), STAMP.to_string())],
        "the first page named no cursor"
    );
    assert_eq!(
        host.variables(1),
        vec![
            ("since".to_string(), STAMP.to_string()),
            ("after".to_string(), CURSOR.to_string()),
        ],
        "the second page carried the stamp and the cursor the first answered"
    );
}

/// More items than the bound is `Unread(Cut)`, never a short list: the
/// item that goes over the bound fails the whole read. The same list at
/// its own bound answers whole.
#[test]
fn a_list_past_the_bound_is_cut_and_never_half_read() {
    let mut host = Fake::default().with(BOARD_CLOSED, MANY);
    let err = closed(&mut host, SINCE, false, 2).expect_err("three items past a bound of two");
    assert!(
        matches!(err, Outcome::Unread(Unread::Cut)),
        "{err:?} is not the ports' Cut"
    );
    let mut host = Fake::default().with(BOARD_CLOSED, MANY);
    let got = closed(&mut host, SINCE, false, 3).expect("the bound held, for one item it fits");
    let numbers: Vec<String> = got.iter().map(|(number, _)| number.clone()).collect();
    assert_eq!(numbers, ["12", "11", "10"]);
}

/// More pages than the cap is `Unread(Cut)`: forty pages the site says
/// more follows are the ceiling, the forty-first is never asked, and
/// the answer is the cut word with no part of the list handed over as
/// the whole.
#[test]
fn a_list_past_the_page_cap_is_cut() {
    let mut host = Fake::default();
    for page in 0..40u64 {
        let nodes: Vec<Value> = (0..25u64)
            .map(|i| {
                json!({
                    "number": page * 25 + i + 1,
                    "title": format!("Issue {}", page * 25 + i + 1),
                    "body": "Text",
                    "state": "CLOSED",
                    "stateReason": "COMPLETED",
                    "url": format!("https://github.com/acme/widget/issues/{}", page * 25 + i + 1),
                    "createdAt": "2026-11-19T10:00:00Z",
                    "updatedAt": "2026-11-20T12:00:00Z",
                    "closedAt": "2026-11-20T10:00:00Z",
                    "author": null,
                    "issueType": null,
                    "milestone": null,
                    "labels": {"totalCount": 0, "nodes": []},
                    "parent": null,
                    "comments": {"totalCount": 0},
                    "assignees": {"totalCount": 0, "nodes": []},
                    "issueDependenciesSummary": {"blockedBy": 0}, "blockedBy": {"totalCount": 0, "nodes": []},
                    "subIssuesSummary": {"total": 0, "completed": 0}, "subIssues": {"totalCount": 0, "pageInfo": {"hasNextPage": false, "endCursor": null}, "nodes": []},
                    "mentions": {"totalCount": 0, "nodes": []},
                })
            })
            .collect();
        let body = json!({"data": {"repository": {"databaseId": 42, "issues": {
            "totalCount": 1000,
            "pageInfo": {"hasNextPage": true, "endCursor": CURSOR},
            "nodes": nodes,
        }}}})
        .to_string()
        .into_bytes();
        host.answer(BOARD_CLOSED, Ok(answered(body)));
    }
    let err = closed(&mut host, SINCE, false, 2_000).expect_err("a thousand items ask on forever");
    assert!(
        matches!(err, Outcome::Unread(Unread::Cut)),
        "{err:?} is not the ports' Cut"
    );
    assert_eq!(
        host.operations().len(),
        40,
        "forty pages, never a forty-first"
    );
}

/// A body that does not decode as its document is `Unread(Malformed)`,
/// refused not guessed: no empty list answers where no answer stands.
#[test]
fn a_body_that_does_not_decode_is_malformed_not_guessed() {
    let mut host = Fake::default().with(BOARD_CLOSED, ERRORS);
    let err = closed(&mut host, SINCE, false, 5).expect_err("an error body is no answer");
    assert!(
        matches!(err, Outcome::Unread(Unread::Malformed)),
        "{err:?} is not the ports' Malformed"
    );
    assert_eq!(host.operations(), vec![BOARD_CLOSED]);
}

/// An asked time that stands no second of the site's calendar is the
/// ports' `Refused(Invalid)` with nothing asked: no stamp of it could
/// a document take, so no request leaves.
#[test]
fn an_unstamppable_time_refuses_with_nothing_asked() {
    let mut host = Fake::default().with(BOARD_CLOSED, AT_STAMP);
    let err = closed(&mut host, 253_402_300_800, false, 5)
        .expect_err("the year 10000 stands no second the site reads");
    assert!(
        matches!(err, Outcome::Refused(Refusal::Invalid)),
        "{err:?} is not the ports' Refused(Invalid)"
    );
    assert!(
        host.operations().is_empty(),
        "no ask was made with no stamp"
    );
}

/// An open row answered on the closed page is the state outside the
/// ask: the read gives it no answer, made up or otherwise, and the
/// closed item beside it still answers whole.
#[test]
fn an_open_row_of_the_closed_page_answers_nothing() {
    let mut host = Fake::default().with(BOARD_CLOSED, OPEN_ROW);
    let got = closed(&mut host, SINCE, false, 5).expect("the closed item of the page");
    let numbers: Vec<String> = got.iter().map(|(number, _)| number.clone()).collect();
    assert_eq!(
        numbers,
        ["12"],
        "the open row of the closed list takes no entry"
    );
}

/// A state word the port does not know on the closed page is an answer
/// that disagrees with the list its own filter names closed: the read
/// is `Unread(Inconsistent)`, not a part of the page guessed.
#[test]
fn a_state_word_the_closed_list_does_not_answer_is_inconsistent() {
    let mut host = Fake::default().with(BOARD_CLOSED, STRANGE_CLOSED);
    let err =
        closed(&mut host, SINCE, false, 5).expect_err("no closed list answers a strange state");
    assert!(
        matches!(err, Outcome::Unread(Unread::Inconsistent)),
        "{err:?} is not the ports' Inconsistent"
    );
}

/// A state word the port does not know on the target page is the ports'
/// word for that row alone, never a made-up answer: the row is unread
/// and the open row beside it answers whole.
#[test]
fn a_state_word_the_port_does_not_know_on_the_target_page_reads_alone() {
    let mut host = Fake::default().with(BOARD_TARGET, STRANGE_TARGET);
    let got = target(&mut host, false, 5).expect("the open row stands");
    assert_eq!(
        entries(&got),
        vec![
            ("7".to_string(), "ok".to_string()),
            ("6".to_string(), format!("{:?}", Unread::Malformed)),
        ]
    );
}

/// The closers twin answers the changes that closed each ticket, of
/// every state, whole and in the order of their numbers, with the word
/// for read standing on the list it vouched: the closed document's own
/// variant asks it beside the closed page.
#[test]
fn the_closed_closers_answer_the_changes_that_closed_the_ticket() {
    let mut host = Fake::default().with(BOARD_CLOSED_CLOSERS, CLOSED_CLOSERS);
    let got = closed(&mut host, SINCE, true, 5).expect("the closed item with its closers");
    assert_eq!(
        host.operations(),
        vec![BOARD_CLOSED_CLOSERS],
        "the twin, once"
    );
    assert_eq!(
        host.variables(0),
        vec![("since".to_string(), STAMP.to_string())],
        "the twin is asked at the stamp as its plain twin is"
    );
    let work = item(&got, "12").expect("the item whole");
    assert!(
        !work.changes.more,
        "the closers the document holds are the whole list"
    );
    let no: Vec<&str> = work
        .changes
        .items
        .iter()
        .map(|change| change.no.as_str())
        .collect();
    assert_eq!(no, ["21"]);
    match &work.changes.items[0].state {
        world::ChangeState::Merged(merged) => {
            assert_eq!(
                merged.at, 1_795_170_600,
                "the merge the recording gives, read"
            );
        }
        other => panic!("{other:?} is not the merged word of the recording"),
    }
}

/// The target's closers keep this project's changes of every state and
/// leave out the one that closes a ticket of another project; a ticket
/// the site closed by nothing answers with the list whole and empty.
#[test]
fn the_target_closers_keep_this_project_and_drop_another_projects() {
    let mut host = Fake::default().with(BOARD_TARGET_CLOSERS, TARGET_CLOSERS);
    let got = target(&mut host, true, 5).expect("the target items with their closers");
    assert_eq!(host.operations(), vec![BOARD_TARGET_CLOSERS]);
    assert!(
        host.variables(0).is_empty(),
        "the milestone stays the call's word"
    );
    let work = item(&got, "3").expect("the closed item whole");
    let no: Vec<&str> = work
        .changes
        .items
        .iter()
        .map(|change| change.no.as_str())
        .collect();
    assert_eq!(
        no,
        ["20", "21"],
        "this project's closers, every state, by number"
    );
    let other = item(&got, "2").expect("the item the site closed by nothing");
    assert!(
        other.changes.items.is_empty() && !other.changes.more,
        "empty and whole"
    );
}

// ------------------------------------------- the words of these documents

/// The mapping the component reads: the four documents among its routes.
fn table() -> routes::Mapping {
    routes::load(include_str!("../src/routes.json")).expect("the committed mapping loads")
}

/// A call that names the component's own words of a persisted read.
fn named(variables: &[(&str, &str)]) -> Call {
    Call {
        arguments: Vec::new(),
        query: Vec::new(),
        variables: variables
            .iter()
            .map(|(name, value)| (name.to_string(), value.to_string()))
            .collect(),
        body: None,
        trigger: None,
    }
}

/// The committed text of the mapping with one variable's source word
/// changed on one route.
fn with_source(operation: &str, name: &str, source: &str) -> String {
    let mut text: Value =
        serde_json::from_str(include_str!("../src/routes.json")).expect("the mapping is json");
    let route = text["routes"]
        .as_array_mut()
        .expect("the routes")
        .iter_mut()
        .find(|r| r["operation"] == operation)
        .expect("the route");
    let variable = route["variables"]
        .as_array_mut()
        .expect("the variables")
        .iter_mut()
        .find(|v| v["name"] == name)
        .expect("the variable");
    variable["source"] = Value::String(source.to_string());
    text.to_string()
}

/// The ruled standing of the four documents' words, read from the
/// committed mapping beside the documents themselves: `owner` and
/// `name` are the instance's; on the closed pair the paging cursor and
/// the closed stamp are the component's own plain words of their kinds,
/// `cursor` and `datetime`; on the target pair the cursor is the
/// component's and the milestone stays an argument of the call in
/// flight, which no word of the component may name.
#[test]
fn the_two_admitted_words_are_declared_of_their_kinds_and_nothing_else_is_the_components() {
    let m = table();
    for operation in [BOARD_CLOSED, BOARD_CLOSED_CLOSERS] {
        let route = m
            .route(operation)
            .expect("the closed document stands in the table");
        let words: Vec<(&str, &str, &str)> = route
            .variables
            .iter()
            .map(|v| (v.name.as_str(), v.ty.as_str(), v.source.as_str()))
            .collect();
        assert_eq!(
            words,
            [
                ("owner", "text(255)", "instance"),
                ("name", "text(255)", "instance"),
                ("after", "cursor", "adapter"),
                ("since", "datetime", "adapter"),
            ],
            "{operation}: the ruled words of the closed document"
        );
    }
    for operation in [BOARD_TARGET, BOARD_TARGET_CLOSERS] {
        let route = m
            .route(operation)
            .expect("the target document stands in the table");
        let words: Vec<(&str, &str, &str)> = route
            .variables
            .iter()
            .map(|v| (v.name.as_str(), v.ty.as_str(), v.source.as_str()))
            .collect();
        assert_eq!(
            words,
            [
                ("owner", "text(255)", "instance"),
                ("name", "text(255)", "instance"),
                ("after", "cursor", "adapter"),
                ("milestone", "text(255)?", "argument"),
            ],
            "{operation}: the milestone stays the call's word"
        );
    }
    // The load fails closed on a third word made the component's: the
    // milestone is text of no search key, so no mapping that hands it
    // to the component loads at all, and no request of it is built.
    assert!(
        routes::load(&with_source(BOARD_TARGET, "milestone", "adapter")).is_err(),
        "a word that is no cursor and no stamp stood as the component's"
    );
    assert!(
        routes::load(&with_source(BOARD_CLOSED, "since", "instance")).is_err(),
        "the stamp is no instance word either"
    );
}

/// The two admitted words follow the rules of the table for words of
/// their kind, held before any call by the request builder: a page
/// cursor of the table's characters and a datetime of the strict shape
/// enter the body beside the operation, and any other text of either
/// word is refused with the reason naming it, as is any word the route
/// does not give the component at all.
#[test]
fn the_admitted_words_follow_the_table_and_every_other_word_is_refused_before_the_call() {
    let m = table();
    let sent = routes::request(
        &m,
        BOARD_CLOSED,
        &named(&[("since", STAMP), ("after", CURSOR)]),
    )
    .expect("the two admitted words of their kinds");
    assert_eq!(
        serde_json::from_slice::<Value>(&sent.body.expect("a persisted call names its operation"))
            .expect("the body reads as JSON"),
        json!({"operation": BOARD_CLOSED, "variables": {"since": STAMP, "after": CURSOR}}),
        "the operation and exactly the two admitted words, no more"
    );
    let sent = routes::request(&m, BOARD_TARGET, &named(&[("after", CURSOR)]))
        .expect("the cursor of the target page");
    assert_eq!(
        serde_json::from_slice::<Value>(&sent.body.expect("a persisted call names its operation"))
            .expect("the body reads as JSON"),
        json!({"operation": BOARD_TARGET, "variables": {"after": CURSOR}}),
        "the milestone is the host's to fill: the component names it in no body"
    );
    // A text that is no cursor of the table, and one that is no
    // datetime of the site: refused before any call, by name.
    for (operation, name, value) in [
        (BOARD_CLOSED, "after", "Y3Vyc29yOmJhZA==:"),
        (BOARD_CLOSED, "after", ""),
        (BOARD_CLOSED, "since", "2026-11-20T09:00:00"),
        (BOARD_CLOSED, "since", "yesterday"),
        (BOARD_TARGET, "after", "cursor with a space"),
    ] {
        let err = routes::request(&m, operation, &named(&[(name, value)]))
            .expect_err("{name} as {value} builds nothing");
        assert!(err.contains(name), "{err} does not name the word");
    }
    // A word the route gives the component in no shape is refused by
    // name too: the milestone is no word of the closed pair, and the
    // instance words are the host's alone.
    for (operation, name) in [
        (BOARD_CLOSED, "milestone"),
        (BOARD_CLOSED, "owner"),
        (BOARD_TARGET, "since"),
        (BOARD_TARGET, "name"),
    ] {
        let err = routes::request(&m, operation, &named(&[(name, "anything")]))
            .expect_err("{operation} holds no component word {name}");
        assert!(err.contains(name), "{err} does not name the word");
    }
}

/// The closed and the target document select the project's id beside
/// their rows: an answer that names no project is no answer of them,
/// `Unread(Malformed)`, never a list whose closers check could compare
/// two missing ids as equal.
#[test]
fn a_board_list_answer_that_names_no_project_is_malformed() {
    for (name, operation, body, since) in [
        ("closed", BOARD_CLOSED, AT_STAMP, true),
        ("target", BOARD_TARGET, EVERY_STATE, false),
    ] {
        let mut answer: Value = serde_json::from_slice(body).expect("the recording is json");
        let removed = answer["data"]["repository"]
            .as_object_mut()
            .expect("a project")
            .remove("databaseId");
        assert!(removed.is_some(), "{name} names the project by its id");
        let no_id = serde_json::to_vec(&answer).expect("the answer is json");
        let mut host = Fake::default();
        host.answer(operation, Ok(answered(no_id)));
        let got = if since {
            closed(&mut host, SINCE, false, 5)
        } else {
            target(&mut host, false, 5)
        };
        assert_eq!(
            got.err(),
            Some(Outcome::Unread(Unread::Malformed)),
            "the {name} list of no project"
        );
    }
}
