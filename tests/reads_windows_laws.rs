//! The laws of the windowed last reads (`src/reads_windows.rs`): the
//! newest events of a ticket's history and of a change's activity, and
//! the newest notes of a ticket, each walked from the newest end to the
//! oldest until the window is full. Each law drives the walk over a
//! fake `Ask` keyed by operation name, which answers from its queue of
//! answers, the last again past it, and keeps every word each call
//! named — the mark of a continued page, the page number of a rest
//! page — so a law holds the walk to the asks it may make. The shaped
//! pages are the recordings of `tests/recorded/reads_windows/`; the
//! pages of the count and the cap are written by the law that needs
//! them, as the board's page-cap law writes its forty. The world's
//! records answer `Debug` and not `PartialEq`, so a kept event is held
//! by its fields.

use std::collections::{BTreeMap, VecDeque};
use std::fs;

use github_adapter::bindings::exports::tehas::adapter::site as wit;
use github_adapter::bindings::tehas::adapter::outcome as world;
use github_adapter::reads_graphql::Asked as Vouched;
use github_adapter::reads_rest::issue::{Answered, Ask};
use github_adapter::reads_windows::{
    self, ISSUE_EVENTS, ISSUE_EVENTS_LAST, PULL_EVENTS, PULL_EVENTS_LAST,
};
use github_adapter::routes::Call;
use serde_json::{json, Value};
use tehas_ports::{Outcome, Refusal, Unread};

/// One call the fake saw: the operation, and every word the call named.
#[derive(Debug)]
struct Saw {
    operation: String,
    arguments: Vec<(String, String)>,
    query: Vec<(String, String)>,
    variables: Vec<(String, String)>,
}

/// The fake transport keyed by operation name: each operation answers
/// from its own queue in turn, the last answer again past it, and an
/// operation with no queue is the host's refusal of a route it does not
/// hold.
#[derive(Default)]
struct Fake {
    answers: BTreeMap<String, VecDeque<Result<Answered, Outcome>>>,
    saw: Vec<Saw>,
}

impl Fake {
    /// The fake with `operation` answering each body in turn, the last
    /// again past the queue.
    fn with(mut self, operation: &str, bodies: Vec<Vec<u8>>) -> Self {
        for body in bodies {
            self.answer(operation, Ok(answered(body)));
        }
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
        self.saw.iter().map(|saw| saw.operation.as_str()).collect()
    }

    /// The variables of the ask `at`, counted from the front.
    fn variables(&self, at: usize) -> Vec<(String, String)> {
        self.saw
            .get(at)
            .map(|saw| saw.variables.clone())
            .unwrap_or_default()
    }

    /// The page word of the rest ask `at`, the first page counting one.
    fn page(&self, at: usize) -> String {
        self.saw
            .get(at)
            .map(|saw| {
                saw.query
                    .iter()
                    .find(|(name, _)| name == "page")
                    .map(|(_, value)| value.clone())
                    .unwrap_or_default()
            })
            .unwrap_or_default()
    }

    /// Every persisted ask named no template word, no query key and no
    /// payload: the host fills the walked document alone.
    fn persisted_asks_are_words_of_their_own(&self) {
        for saw in &self.saw {
            assert!(
                saw.arguments.is_empty() && saw.query.is_empty(),
                "{}: a persisted walk gives its number and its mark",
                saw.operation
            );
        }
    }

    /// Every rest ask named its number, the hundred-item page, and no
    /// payload.
    fn rest_asks_are_a_hundred_of_a_number(&self) {
        for saw in &self.saw {
            assert_eq!(
                saw.arguments,
                vec![("number".to_string(), NUMBER.to_string())],
                "{}: the notes page names its issue alone",
                saw.operation
            );
            assert!(
                saw.query
                    .contains(&("per_page".to_string(), "100".to_string())),
                "{}: a page of the walk holds a hundred",
                saw.operation
            );
            assert!(
                saw.variables.is_empty(),
                "{saw:?}: a rest page rides no variable"
            );
        }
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
        assert!(call.body.is_none(), "{operation}: a read sends no payload");
        self.saw.push(Saw {
            operation: operation.to_string(),
            arguments: call.arguments.clone(),
            query: call.query.clone(),
            variables: call.variables.clone(),
        });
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

/// The issue and change these walks read.
const NUMBER: u64 = 7;

/// A recorded page.
fn recorded(path: &str) -> Vec<u8> {
    fs::read(format!(
        "{}/tests/recorded/reads_windows/{path}",
        env!("CARGO_MANIFEST_DIR")
    ))
    .unwrap_or_else(|e| panic!("the recording {path} is not there: {e}"))
    .to_vec()
}

/// One timeline node of a history page, of `kind`, at the site's word
/// `at`, under the event `id`, with the node's own extra words.
fn event_node(kind: &str, at: &str, id: &str, extra: Value) -> Value {
    let mut node = json!({
        "__typename": kind,
        "actor": {"__typename": "User", "login": "octo-person", "databaseId": 11},
        "createdAt": at,
        "id": id,
    });
    if let (Some(base), Some(more)) = (node.as_object_mut(), extra.as_object()) {
        for (key, value) in more {
            base.insert(key.clone(), value.clone());
        }
    }
    node
}

/// A mark of a labeled node.
fn mark_node() -> Value {
    json!({"name": "tehas:doing", "id": "LA_1"})
}

/// The answer of one page of the walked history document: the issue
/// `number`, the page's word on earlier events, its mark where named,
/// and the nodes it gives in the site's order.
fn history_page(number: u64, earlier: bool, cursor: Option<&str>, nodes: Vec<Value>) -> Vec<u8> {
    json!({"data": {"repository": {"databaseId": 1, "issue": {
        "number": number,
        "milestone": null,
        "events": {
            "pageInfo": {"hasPreviousPage": earlier, "startCursor": cursor},
            "nodes": nodes,
        },
    }}}})
    .to_string()
    .into_bytes()
}

/// The site's word that it holds no issue of the number asked.
fn no_such_issue() -> Vec<u8> {
    json!({"data": {"repository": null}, "errors": [
        {"type": "NOT_FOUND", "message": "Could not resolve to a Repository with the name 'acme/widget'.", "path": ["repository"]}
    ]})
    .to_string()
    .into_bytes()
}

/// The events of a walk as the law holds them: item type, event id,
/// time, in the order the walk gave.
fn kept_events(got: &[(String, wit::TicketEvent)]) -> Vec<(String, Option<String>, Option<i64>)> {
    got.iter()
        .map(|(typename, event)| (typename.clone(), event.event_id.clone(), event.at))
        .collect()
}

/// The happened word of a change event, in the law's short words.
fn happened(what: &world::ChangeHappened) -> &'static str {
    match what {
        world::ChangeHappened::Pushed => "pushed",
        world::ChangeHappened::Commented => "commented",
        world::ChangeHappened::Reviewed => "reviewed",
        world::ChangeHappened::Marked(_) => "marked",
        world::ChangeHappened::Unmarked(_) => "unmarked",
        world::ChangeHappened::Merged => "merged",
        world::ChangeHappened::Closed => "closed",
        world::ChangeHappened::Reopened => "reopened",
        world::ChangeHappened::Unknown => "unknown",
    }
}

/// Every persisted ask of these documents is a word of its own: the
/// first page asks with no word at all, and only a continued page names
/// the mark.
#[test]
fn the_walk_carries_only_the_mark_the_last_page_answered() {
    let mut fake = Fake::default()
        .with(ISSUE_EVENTS_LAST, vec![recorded("events-page-1.json")])
        .with(ISSUE_EVENTS_LAST, vec![recorded("events-page-old.json")]);
    let (kept, more) = reads_windows::events_back(
        &mut fake,
        ISSUE_EVENTS_LAST,
        NUMBER,
        5,
        None,
        Vouched::Vouched(&["repository", "issue"]),
        &mut |_| true,
    )
    .expect("the walk reads the whole history");
    assert!(!more, "the walk met the history's beginning");
    assert_eq!(
        kept_events(&kept),
        vec![
            (
                "RenamedTitleEvent".to_string(),
                Some("TE_0".to_string()),
                kept[0].1.at
            ),
            (
                "LabeledEvent".to_string(),
                Some("TE_1".to_string()),
                kept[1].1.at
            ),
            (
                "ReopenedEvent".to_string(),
                Some("TE_2".to_string()),
                kept[2].1.at
            ),
        ],
        "the pages join oldest first: {kept:?}"
    );
    assert_eq!(
        fake.operations(),
        vec![ISSUE_EVENTS_LAST, ISSUE_EVENTS_LAST]
    );
    let number = || ("number".to_string(), NUMBER.to_string());
    assert_eq!(
        fake.variables(0),
        vec![number()],
        "the first page asks with the number alone"
    );
    assert_eq!(
        fake.variables(1),
        vec![number(), ("cursor".to_string(), "Y3Vyc29yLXAx".to_string())],
        "the second page carries the mark the first answered beside it"
    );
    fake.persisted_asks_are_words_of_their_own();
}

/// A walk that found more than the window asked stops there and says
/// the whole holds more: the newest of the found are kept, the older
/// ones it read beside them are not.
#[test]
fn the_walk_stops_at_the_overshoot_and_says_more() {
    let page = history_page(
        NUMBER,
        true,
        Some("Y3Vyc29yLXAx"),
        vec![
            event_node("AssignedEvent", "2026-02-02T12:00:00Z", "TE_C", json!({})),
            event_node("AssignedEvent", "2026-02-02T11:00:00Z", "TE_B", json!({})),
            event_node("AssignedEvent", "2026-02-02T10:00:00Z", "TE_A", json!({})),
        ],
    );
    let mut fake = Fake::default().with(ISSUE_EVENTS_LAST, vec![page]);
    let (kept, more) = reads_windows::events_back(
        &mut fake,
        ISSUE_EVENTS_LAST,
        NUMBER,
        2,
        None,
        Vouched::Vouched(&["repository", "issue"]),
        &mut |_| true,
    )
    .expect("one page already fills the window");
    assert!(more, "the found past the window is the site's word of more");
    assert_eq!(
        kept_events(&kept),
        vec![
            (
                "AssignedEvent".to_string(),
                Some("TE_B".to_string()),
                kept[0].1.at
            ),
            (
                "AssignedEvent".to_string(),
                Some("TE_C".to_string()),
                kept[1].1.at
            ),
        ],
        "the newest of the found are the window's"
    );
    assert_eq!(fake.operations(), vec![ISSUE_EVENTS_LAST]);
}

/// The walk orders before it cuts: an unmarking stands after the
/// markings of the same second, and a page that gives its nodes in the
/// other order is read the same.
#[test]
fn an_unmarking_stands_after_its_marking_in_one_second() {
    let page = history_page(
        NUMBER,
        false,
        None,
        vec![
            event_node(
                "UnlabeledEvent",
                "2026-02-02T10:00:00Z",
                "TE_OFF",
                json!({"label": mark_node()}),
            ),
            event_node(
                "LabeledEvent",
                "2026-02-02T10:00:00Z",
                "TE_ON",
                json!({"label": mark_node()}),
            ),
        ],
    );
    let mut fake = Fake::default().with(ISSUE_EVENTS_LAST, vec![page]);
    let (kept, more) = reads_windows::events_back(
        &mut fake,
        ISSUE_EVENTS_LAST,
        NUMBER,
        4,
        None,
        Vouched::Vouched(&["repository", "issue"]),
        &mut |_| true,
    )
    .expect("one page is the history");
    assert!(!more);
    assert_eq!(
        kept.iter()
            .map(|(_, event)| event.event_id.as_deref())
            .collect::<Vec<_>>(),
        vec![Some("TE_ON"), Some("TE_OFF")],
        "the removal stands after what it undid, whatever order the page gave: {kept:?}"
    );
}

/// The keep rule counts only what the read keeps: a window the page's
/// other kinds would fill without the rule sends the walk on.
#[test]
fn the_keep_rule_counts_only_what_the_read_keeps() {
    let page_one = history_page(
        NUMBER,
        true,
        Some("Y3Vyc29yLXAx"),
        vec![
            event_node("AssignedEvent", "2026-02-02T12:00:00Z", "TE_A2", json!({})),
            event_node(
                "LabeledEvent",
                "2026-02-02T11:00:00Z",
                "TE_L1",
                json!({"label": mark_node()}),
            ),
            event_node("AssignedEvent", "2026-02-02T10:00:00Z", "TE_A1", json!({})),
        ],
    );
    let page_two = history_page(
        NUMBER,
        false,
        None,
        vec![event_node(
            "LabeledEvent",
            "2026-02-01T09:00:00Z",
            "TE_L0",
            json!({"label": mark_node()}),
        )],
    );
    let mut fake = Fake::default()
        .with(ISSUE_EVENTS_LAST, vec![page_one])
        .with(ISSUE_EVENTS_LAST, vec![page_two]);
    let (kept, more) = reads_windows::events_back(
        &mut fake,
        ISSUE_EVENTS_LAST,
        NUMBER,
        1,
        None,
        Vouched::Vouched(&["repository", "issue"]),
        &mut |(typename, _)| typename == "LabeledEvent",
    )
    .expect("the markings walk back across the pages");
    assert_eq!(
        kept.iter()
            .map(|(_, event)| event.event_id.as_deref())
            .collect::<Vec<_>>(),
        vec![Some("TE_L1")],
        "the newest marking is the window's alone"
    );
    assert!(
        more,
        "the second marking is the overshoot the window did not ask"
    );
    assert_eq!(
        fake.operations(),
        vec![ISSUE_EVENTS_LAST, ISSUE_EVENTS_LAST],
        "the kept alone count, so one page cannot fill the window of one"
    );
}

/// A page that says earlier events exist and names no mark to read
/// back from is no answer its document gives.
#[test]
fn a_page_that_says_more_and_names_no_mark_is_malformed() {
    let page = history_page(
        NUMBER,
        true,
        None,
        vec![event_node(
            "AssignedEvent",
            "2026-02-02T10:00:00Z",
            "TE_A",
            json!({}),
        )],
    );
    let mut fake = Fake::default().with(ISSUE_EVENTS_LAST, vec![page]);
    let got = reads_windows::events_back(
        &mut fake,
        ISSUE_EVENTS_LAST,
        NUMBER,
        3,
        None,
        Vouched::Vouched(&["repository", "issue"]),
        &mut |_| true,
    );
    assert_eq!(got.err(), Some(Outcome::Unread(Unread::Malformed)));
    assert_eq!(fake.operations(), vec![ISSUE_EVENTS_LAST]);
}

/// A mark that breaks the mapping's rule for a page cursor is refused
/// before the ask that would carry it: the walk asks once, never twice.
#[test]
fn a_mark_outside_the_tables_rule_is_refused_before_the_next_ask() {
    let page = history_page(
        NUMBER,
        true,
        Some("not a cursor!"),
        vec![event_node(
            "AssignedEvent",
            "2026-02-02T10:00:00Z",
            "TE_A",
            json!({}),
        )],
    );
    let mut fake = Fake::default().with(ISSUE_EVENTS_LAST, vec![page]);
    let got = reads_windows::events_back(
        &mut fake,
        ISSUE_EVENTS_LAST,
        NUMBER,
        3,
        None,
        Vouched::Vouched(&["repository", "issue"]),
        &mut |_| true,
    );
    assert_eq!(got.err(), Some(Outcome::Refused(Refusal::Invalid)));
    assert_eq!(fake.operations(), vec![ISSUE_EVENTS_LAST]);
}

/// A list that still says earlier events exist after the hundredth
/// page hides more before than the cap read: the walk is
/// `Unread(Inconsistent)`, and it asked the cap and no further.
#[test]
fn a_walk_still_running_at_the_page_cap_is_inconsistent() {
    let page = history_page(
        NUMBER,
        true,
        Some("Y3Vyc29yLXAx"),
        vec![event_node(
            "AssignedEvent",
            "2026-02-02T10:00:00Z",
            "TE_A",
            json!({}),
        )],
    );
    let mut fake = Fake::default().with(ISSUE_EVENTS_LAST, vec![page]);
    let got = reads_windows::events_back(
        &mut fake,
        ISSUE_EVENTS_LAST,
        NUMBER,
        10_000,
        None,
        Vouched::Vouched(&["repository", "issue"]),
        &mut |_| true,
    );
    assert_eq!(got.err(), Some(Outcome::Unread(Unread::Inconsistent)));
    assert_eq!(fake.operations().len(), 100, "the cap is a hundred pages");
}

/// A page of another item than the number asked is no answer to the
/// ask: the walk holds every page to the number it asked.
#[test]
fn a_page_of_another_number_is_inconsistent() {
    let page = history_page(
        8,
        false,
        None,
        vec![event_node(
            "AssignedEvent",
            "2026-02-02T10:00:00Z",
            "TE_A",
            json!({}),
        )],
    );
    let mut fake = Fake::default().with(ISSUE_EVENTS_LAST, vec![page]);
    let got = reads_windows::events_back(
        &mut fake,
        ISSUE_EVENTS_LAST,
        NUMBER,
        3,
        None,
        Vouched::Vouched(&["repository", "issue"]),
        &mut |_| true,
    );
    assert_eq!(got.err(), Some(Outcome::Unread(Unread::Inconsistent)));
}

/// The site's word that it holds no issue of the number asked is
/// `NotFound`, the vouched null read before any page is mapped.
#[test]
fn the_walk_that_meets_no_issue_is_not_found() {
    let mut fake = Fake::default().with(ISSUE_EVENTS_LAST, vec![no_such_issue()]);
    let got = reads_windows::events_back(
        &mut fake,
        ISSUE_EVENTS_LAST,
        NUMBER,
        3,
        None,
        Vouched::Vouched(&["repository", "issue"]),
        &mut |_| true,
    );
    assert_eq!(got.err(), Some(Outcome::NotFound));
}

/// A page longer than the document's own hundred is no answer.
#[test]
fn a_page_over_its_hundred_nodes_is_malformed() {
    let nodes = (0..101)
        .map(|i| {
            event_node(
                "AssignedEvent",
                "2026-02-02T10:00:00Z",
                &format!("TE_{i}"),
                json!({}),
            )
        })
        .collect();
    let page = history_page(NUMBER, false, None, nodes);
    assert_eq!(
        reads_windows::events_page(&page).err(),
        Some(Unread::Malformed),
        "the document gives a hundred at most"
    );
}

/// A node that is neither an event nor nothing is no answer; a null
/// node is skipped, as the history skips it.
#[test]
fn a_node_neither_an_event_nor_nothing_is_no_answer() {
    let good = history_page(
        NUMBER,
        false,
        None,
        vec![
            event_node("AssignedEvent", "2026-02-02T10:00:00Z", "TE_A", json!({})),
            Value::Null,
        ],
    );
    let page = reads_windows::events_page(&good).expect("the null node is skipped");
    assert_eq!(page.events.len(), 1);
    let bad = history_page(NUMBER, false, None, vec![json!("not a node")]);
    assert_eq!(
        reads_windows::events_page(&bad).err(),
        Some(Unread::Malformed)
    );
}

/// The change's events keep the site's order across the walked pages:
/// the times never reorder the list. A review still pending is not
/// listed, an unknown kind is kept where its node carries its time, and
/// the walk hands the continued page its mark alone.
#[test]
fn the_activity_walk_keeps_the_sites_order() {
    let mut fake = Fake::default()
        .with(PULL_EVENTS_LAST, vec![recorded("pull-page-1.json")])
        .with(PULL_EVENTS_LAST, vec![recorded("pull-page-2.json")]);
    let (kept, more) = reads_windows::pull_events_back(
        &mut fake,
        PULL_EVENTS_LAST,
        5,
        10,
        Vouched::Vouched(&["repository", "pullRequest"]),
    )
    .expect("the walk reads the whole activity");
    assert!(!more, "the walk met the activity's beginning");
    assert_eq!(
        kept.iter()
            .map(|event| happened(&event.what))
            .collect::<Vec<_>>(),
        vec!["pushed", "marked", "commented", "merged", "unknown"],
        "the pages join in the site's order, the pending review left out: {kept:?}"
    );
    assert_eq!(
        kept[0].committed,
        Some(kept[0].at),
        "a push carries its commit's own time beside the event's"
    );
    assert_eq!(
        kept[4].by.as_ref().map(|account| account.login.as_str()),
        Some("octo-person"),
        "the unknown kind keeps who the node named"
    );
    assert_eq!(fake.operations(), vec![PULL_EVENTS_LAST, PULL_EVENTS_LAST]);
    assert_eq!(
        fake.variables(0),
        vec![("number".to_string(), "5".to_string())],
        "the first page asks the document by its number alone"
    );
    assert_eq!(
        fake.variables(1),
        vec![
            ("number".to_string(), "5".to_string()),
            ("cursor".to_string(), "Y3Vyc29yLXBwMQ".to_string())
        ],
        "the continued page names its number and the mark alone"
    );
    fake.persisted_asks_are_words_of_their_own();
}

/// A label no mark can have drops the event, as the ports' own hand
/// drops it.
#[test]
fn a_label_no_mark_can_have_is_dropped() {
    let body = json!({"data": {"repository": {"pullRequest": {
        "number": 5,
        "events": {
            "pageInfo": {"hasPreviousPage": false, "startCursor": null},
            "nodes": [
                {"__typename": "LabeledEvent",
                 "label": {"name": "help,wanted!", "id": "LA_2"},
                 "actor": {"__typename": "User", "login": "octo-person", "databaseId": 11},
                 "createdAt": "2026-02-01T09:00:00Z"},
                {"__typename": "MergedEvent",
                 "actor": {"__typename": "User", "login": "octo-person", "databaseId": 11},
                 "createdAt": "2026-02-01T10:00:00Z"},
            ],
        },
    }}}})
    .to_string()
    .into_bytes();
    let page = reads_windows::pull_page(&body).expect("the page reads");
    assert_eq!(
        page.events
            .iter()
            .map(|event| happened(&event.what))
            .collect::<Vec<_>>(),
        vec!["merged"]
    );
}

/// One note of a walked page, the fields the rest list reads.
fn note(id: u64) -> Value {
    json!({
        "id": id,
        "user": {"login": "octo-person", "type": "User"},
        "body": format!("note {id}"),
        "created_at": "2026-02-01T09:00:00Z",
        "updated_at": "2026-02-01T09:00:00Z",
        "html_url": format!("https://github.com/acme/widget/issues/{NUMBER}#issuecomment-{id}"),
    })
}

/// The answer of one page of the issue's notes: the notes of these ids
/// oldest first.
fn notes_body(ids: impl IntoIterator<Item = u64>) -> Vec<u8> {
    Value::Array(ids.into_iter().map(note).collect())
        .to_string()
        .into_bytes()
}

/// The ids the walk kept, oldest first.
fn kept_notes(got: &[wit::Comment]) -> Vec<u64> {
    got.iter()
        .map(|note| note.id.parse().expect("a note id"))
        .collect()
}

/// At zero asked no page is read, and `more` is the count's own word.
#[test]
fn zero_asked_reads_no_page_and_trusts_the_count() {
    let mut fake = Fake::default();
    let (notes, more) = reads_windows::notes_back(&mut fake, "tickets.notes", NUMBER, 3, 0)
        .expect("zero asks no read");
    assert!(
        notes.is_empty() && more,
        "the count says the list holds notes"
    );
    let (notes, more) = reads_windows::notes_back(&mut fake, "tickets.notes", NUMBER, 0, 0)
        .expect("zero asks no read");
    assert!(
        notes.is_empty() && !more,
        "the count says the list holds none"
    );
    assert!(
        fake.operations().is_empty(),
        "a window of zero reads no page"
    );
}

/// The issue's own count says which page to start on: the walk reads
/// from there to the first page short of a hundred, keeps the newest of
/// what it read, and says more beside what the count put before it.
#[test]
fn the_start_page_comes_from_the_count() {
    let full: Vec<u64> = (101..=200).collect();
    let last: Vec<u64> = (201..=290).collect();
    let mut fake = Fake::default()
        .with("tickets.notes", vec![notes_body(full)])
        .with("tickets.notes", vec![notes_body(last)]);
    let (notes, more) = reads_windows::notes_back(&mut fake, "tickets.notes", NUMBER, 290, 95)
        .expect("the count pages fill the window");
    assert_eq!(
        fake.operations(),
        vec!["tickets.notes", "tickets.notes"],
        "the count sent the read to the page the window opens on"
    );
    assert_eq!(
        fake.page(0),
        "2",
        "a count of 290 starts the walk on page 2"
    );
    assert_eq!(fake.page(1), "3", "the full page sends the read on");
    assert!(more, "a hundred notes stood before what the window kept");
    assert_eq!(
        kept_notes(&notes),
        (196..=290).collect::<Vec<_>>(),
        "the newest 95, oldest first"
    );
    fake.rest_asks_are_a_hundred_of_a_number();
}

/// A count that ran past the list sends the read back to the first
/// page: the pages from the count held too few, and the whole list is
/// read from its beginning.
#[test]
fn a_stale_count_restarts_the_walk_at_the_first_page() {
    // The list holds 130; the count of 250 sent the first try to its
    // second page, which answers short and far under the window. The
    // restart reads page 1 whole and page 2 again.
    let mut fake = Fake::default().with(
        "tickets.notes",
        vec![
            notes_body(101..=130),
            notes_body(1..=100),
            notes_body(101..=130),
        ],
    );
    let (notes, more) = reads_windows::notes_back(&mut fake, "tickets.notes", NUMBER, 250, 120)
        .expect("the restart fills the window");
    assert_eq!(
        fake.page(0),
        "2",
        "a count of 250 sends the first try to page 2"
    );
    assert_eq!(
        fake.operations(),
        vec!["tickets.notes", "tickets.notes", "tickets.notes"],
        "the short try restarts at the first page and runs on from there"
    );
    assert_eq!(
        [fake.page(1), fake.page(2)],
        ["1", "2"],
        "the restart reads the list whole, page after page"
    );
    assert!(more, "the read past the window is the site's word of more");
    assert_eq!(
        kept_notes(&notes),
        (11..=130).collect::<Vec<_>>(),
        "the newest 120 of the list, oldest first"
    );
    fake.rest_asks_are_a_hundred_of_a_number();
}

/// A count of zero still reads the first page: it is the count that
/// may run past the list, and the read trusts the pages alone for what
/// the list holds.
#[test]
fn the_count_zero_still_reads_the_first_page() {
    let mut fake = Fake::default().with("tickets.notes", vec![notes_body(1..=2)]);
    let (notes, more) = reads_windows::notes_back(&mut fake, "tickets.notes", NUMBER, 0, 5)
        .expect("the first page answers");
    assert_eq!(fake.page(0), "1");
    assert!(!more, "the short page is the list's end");
    assert_eq!(kept_notes(&notes), vec![1, 2]);
}

/// A short recording page is read where the count sent the walk to its
/// first page.
#[test]
fn a_short_page_ends_the_walk() {
    let mut fake = Fake::default().with("tickets.notes", vec![recorded("notes-page-few.json")]);
    let (notes, more) = reads_windows::notes_back(&mut fake, "tickets.notes", NUMBER, 2, 2)
        .expect("the recording answers");
    assert_eq!(fake.operations(), vec!["tickets.notes"]);
    assert!(!more);
    assert_eq!(kept_notes(&notes), vec![41, 42]);
    assert_eq!(notes[0].author.as_ref().unwrap().login, "octo-person");
}

/// Pages running past the cap without ending the list are a cut: the
/// walk read a hundred of a hundred pages and the list still ran on.
#[test]
fn pages_running_past_the_cap_are_cut() {
    let full: Vec<u64> = (1..=100).collect();
    let mut fake = Fake::default().with("tickets.notes", vec![notes_body(full)]);
    let got = reads_windows::notes_back(&mut fake, "tickets.notes", NUMBER, 20_000, 5);
    assert_eq!(got.err(), Some(Outcome::Unread(Unread::Cut)));
    assert_eq!(fake.operations().len(), 100, "the cap is a hundred pages");
    assert_eq!(
        fake.page(99),
        "299",
        "the count sent the first page, the cap stopped the run"
    );
}

/// The walked history document selects the project's id beside its
/// events: an answer that names no project is no answer of it,
/// `Unread(Malformed)`, never events answered beside an unknown
/// project.
#[test]
fn a_walked_history_page_that_names_no_project_is_no_answer() {
    let good = history_page(
        NUMBER,
        false,
        None,
        vec![event_node(
            "AssignedEvent",
            "2026-02-02T10:00:00Z",
            "TE_A",
            json!({}),
        )],
    );
    assert!(
        reads_windows::events_page(&good).is_ok(),
        "the page reads with its id"
    );
    let mut answer: Value = serde_json::from_slice(&good).expect("the page is json");
    let removed = answer["data"]["repository"]
        .as_object_mut()
        .expect("a project")
        .remove("databaseId");
    assert!(removed.is_some(), "the page names the project by its id");
    let no_id = serde_json::to_vec(&answer).expect("the answer is json");
    assert_eq!(
        reads_windows::events_page(&no_id).err(),
        Some(Unread::Malformed),
        "a walked page of no project"
    );
}

/// The whole window reads the recorded histories and the recorded
/// activity to their last page, each further page asked under the cursor
/// the page before gave, and answers every event of both pages in order.
/// The number of an issue stays the host's word on every page; the
/// number of a change is the component's.
#[test]
fn the_whole_window_reads_the_recorded_pages_to_the_end() {
    let page = |name: &str| recorded(&format!("../{name}"));
    let word = |name: &str, value: &str| (name.to_string(), value.to_string());
    for (number, mark) in [
        (25, "Y3Vyc29yOnYyOjEwMA"),
        (30, "Y3Vyc29yOnYyOpPPAAABohwywRABqzM3NDUxMzc4Nzc4"),
    ] {
        let pages = vec![
            page(&format!("issue-{number}/history.json")),
            page(&format!("issue-{number}/history-{mark}.json")),
        ];
        let alone: usize = pages
            .iter()
            .map(|body| {
                github_adapter::reads_graphql::history_numbered(body)
                    .and_then(|(_, page)| page)
                    .expect("a recorded page")
                    .events
                    .len()
            })
            .sum();
        assert!(alone > 100, "{number}: {alone}");
        let mut fake = Fake::default().with(ISSUE_EVENTS, pages);
        let got = reads_windows::events_whole(
            &mut fake,
            ISSUE_EVENTS,
            number,
            1000,
            None,
            Vouched::Vouched(&["repository", "issue"]),
            &mut |_| true,
        )
        .expect("the whole history");
        assert_eq!(got.len(), alone, "{number}");
        assert!(got.windows(2).all(|two| two[0].at <= two[1].at));
        assert_eq!(fake.saw.len(), 2);
        assert!(fake.variables(0).is_empty());
        assert_eq!(fake.variables(1), [word("cursor", mark)]);
        fake.persisted_asks_are_words_of_their_own();
    }

    let mut fake = Fake::default().with(
        PULL_EVENTS,
        vec![
            page("activity/two-pages/events-whole-first.json"),
            page("activity/two-pages/events-whole-Mg.json"),
        ],
    );
    let vouch = Vouched::Vouched(&["repository", "pullRequest"]);
    let got = reads_windows::pull_events_whole(&mut fake, PULL_EVENTS, 20, 1000, 10, vouch)
        .expect("the whole activity");
    assert_eq!(
        got.len(),
        5,
        "six nodes stand on the two pages, one of them a label the port \
         can hold no mark of: it is no event and is dropped"
    );
    assert_eq!(
        fake.variables(1),
        [word("number", "20"), word("cursor", "Mg")]
    );
}

/// A whole window that meets a page of another number, a cursor given
/// twice, or no such item in the middle of its walk hands over nothing.
#[test]
fn a_whole_window_broken_on_its_second_page_answers_no_part() {
    let first = || recorded("../issue-25/history.json");
    let other = || recorded("../issue-30/history.json");
    for (second, want) in [
        (first(), Outcome::Unread(Unread::Inconsistent)),
        (other(), Outcome::Unread(Unread::Inconsistent)),
        (b"no json".to_vec(), Outcome::Unread(Unread::Malformed)),
        (no_such_issue(), Outcome::NotFound),
    ] {
        let mut fake = Fake::default().with(ISSUE_EVENTS, vec![first(), second]);
        let got = reads_windows::events_whole(
            &mut fake,
            ISSUE_EVENTS,
            25,
            1000,
            None,
            Vouched::Vouched(&["repository", "issue"]),
            &mut |_| true,
        );
        assert_eq!(got.err(), Some(want));
        assert_eq!(fake.saw.len(), 2);
    }
}
