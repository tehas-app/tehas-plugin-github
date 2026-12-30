//! The laws of the filtered walks (`src/reads_lists.rs`): the narrowed
//! list, the recent search walk, the site's own count, and the
//! closed-since walk. Each law drives the reader over a fake `Ask`
//! keyed by operation name, which answers from its queue and keeps
//! what it was asked — every variable named, so a law holds the read
//! to the asked sequence exactly. The walked documents carry their own
//! count: the pages of one walk must stand by one count, a number
//! answered twice is the inconsistent word, and a kept list past its
//! bound is the cut word with no page more asked. The search string
//! words are the component's: every mark repeats the mark's qualifier
//! word, any of several joins its values with commas inside one
//! qualifier word, the state word and the kind word ride beside, and
//! no boolean word is ever asked.

use std::collections::{BTreeMap, VecDeque};

mod real_table;

use github_adapter::bindings::exports::tehas::adapter::site as wit;
use github_adapter::bindings::tehas::adapter::outcome::State;
use github_adapter::reads_lists::{
    self, CLOSED_SINCE, CLOSED_SINCE_MARKED, ISSUE_LIST, ISSUE_LIST_MARKED, LABELS_WITH_IDS,
    SEARCH_COUNT, SEARCH_ISSUES, SEARCH_ISSUES_PAGE, TARGETS,
};
use github_adapter::reads_rest::issue::{Answered, Ask};
use github_adapter::routes::Call;
use serde_json::{json, Value};
use tehas_ports::{Outcome, Refusal, Unread};

/// The operations asked, with the variables each call named.
type Asked = (String, Vec<(String, String)>);

/// The project the walks ask of, as the search words spell it.
const PROJECT: &str = "acme/widget";
/// The stable id of that project, the one the answers answer.
const HERE: u64 = 7;
/// The page mark a walked page answers and the next is asked under.
const MARK: &str = "Y3Vyc29yLW9uZQ";
/// 2026-11-20T09:00:00Z, the asked second the closed laws stand at.
const SINCE: i64 = 1_795_165_200;
/// The same second as the site writes it, the word the stamp gives.
const STAMP: &str = "2026-11-20T09:00:00Z";

/// The fake transport keyed by operation name: each operation answers
/// from its own queue in turn, the last answer again past it, and an
/// operation with no queue is the host's refusal of a route it does
/// not hold.
#[derive(Default)]
struct Fake {
    answers: BTreeMap<String, VecDeque<Result<Answered, Outcome>>>,
    asked: Vec<Asked>,
}

impl Fake {
    /// The fake with `operation` answering `body`, status 2xx, no header.
    fn with(mut self, operation: &str, body: Value) -> Self {
        self.answer(operation, Ok(answered(serde_json::to_vec(&body).unwrap())));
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

    /// How many asks were made.
    fn asked_count(&self) -> usize {
        self.asked.len()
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
            call.query.is_empty() || operation == TARGETS,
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

/// A filter of the given words: the two lists are the every-marks and
/// the any-marks, then the kind and the target.
fn filter(
    open: Option<bool>,
    carrying: Vec<wit::Mark>,
    carrying_any: Vec<wit::Mark>,
    kind: Option<wit::Kind>,
    target: Option<&str>,
) -> wit::Filter {
    wit::Filter {
        open,
        carrying,
        carrying_any,
        kind,
        target: target.map(str::to_string),
        blocker: None,
        part: None,
        mention: None,
    }
}

/// A project mark of the given label word.
fn mark(name: &str) -> wit::Mark {
    wit::Mark::Project(name.to_string())
}

/// The milestones list as the site answers it: one page that says no
/// more, each entry its number, its title, and the counts it stands by.
fn milestones(items: &[(u64, &str)]) -> Value {
    json!(items
        .iter()
        .map(|(number, title)| json!({
            "number": number,
            "title": title,
            "due_on": null,
            "created_at": STAMP,
            "state": "open",
            "open_issues": 1,
            "closed_issues": 2,
        }))
        .collect::<Vec<Value>>())
}

/// The seconds the site's clock stands at, three hours apart.
fn at(hour: u64) -> String {
    format!("2026-11-20T{hour:02}:00:00Z")
}

/// One issue node of an answer: open or closed, with its marks, its
/// type, and its target, and its parent of no project named.
fn node(number: u64, state: &str, created: &str, updated: &str, marks: &[&str]) -> Value {
    node_of(number, state, created, updated, marks, Spec::default())
}

/// The extras a node may carry beyond its words: its type, its target,
/// and its parent held to the project named.
#[derive(Default)]
struct Spec {
    kind: Option<&'static str>,
    target: Option<u64>,
    parent: Option<(Option<u64>, &'static str, u64)>,
}

/// The same with its extras.
fn node_of(
    number: u64,
    state: &str,
    created: &str,
    updated: &str,
    marks: &[&str],
    spec: Spec,
) -> Value {
    let Spec {
        kind,
        target,
        parent,
    } = spec;
    json!({
        "number": number,
        "title": format!("Issue {number}"),
        "body": "the text",
        "state": state,
        "stateReason": "COMPLETED",
        "url": format!("https://github.com/{PROJECT}/issues/{number}"),
        "createdAt": created,
        "updatedAt": updated,
        "author": null,
        "issueType": kind.map(|k| json!({ "name": k })),
        "milestone": target.map(|m| json!({ "number": m, "title": "the target" })),
        "labels": {
            "totalCount": marks.len(),
            "nodes": marks.iter().map(|m| json!({ "name": m, "id": format!("L-{m}") })).collect::<Vec<_>>(),
        },
        "parent": parent.map(|(id, project, parent_number)| json!({
            "number": parent_number,
            "repository": { "databaseId": id, "nameWithOwner": project },
        })),
    })
}

/// The same node closed at the given time, with the closings and the
/// parts the closed document selects.
fn closed_node(
    number: u64,
    created: &str,
    updated: &str,
    closed_at: &str,
    marks: &[&str],
) -> Value {
    let mut n = node(number, "CLOSED", created, updated, marks);
    n["closedAt"] = json!(closed_at);
    n["closes"] = json!({ "nodes": [] });
    n["subIssues"] = json!({ "totalCount": 0 });
    n["closedByPullRequestsReferences"] = json!({ "totalCount": 0, "nodes": [] });
    n
}

/// One page of the narrowed list: the count it stands by, the page
/// words, and the nodes.
fn list_page(total: Option<u64>, more: bool, cursor: Option<&str>, nodes: Vec<Value>) -> Value {
    let issues = json!({
        "totalCount": total,
        "pageInfo": { "hasNextPage": more, "endCursor": cursor },
        "nodes": nodes,
    });
    json!({ "data": { "repository": { "databaseId": HERE, "issues": issues } } })
}

/// One page of the closed walk, of the same shape under `issues`.
fn closed_page(total: Option<u64>, more: bool, cursor: Option<&str>, nodes: Vec<Value>) -> Value {
    list_page(total, more, cursor, nodes)
}

/// One page of the walked search: the count, the page words, and the
/// hits, each held to the project named.
fn search_page(total: Option<u64>, more: bool, cursor: Option<&str>, hits: Vec<Value>) -> Value {
    let search = json!({
        "issueCount": total,
        "pageInfo": { "hasNextPage": more, "endCursor": cursor },
        "nodes": hits,
    });
    json!({ "data": { "search": search } })
}

/// One hit of the walked search: a node beside the project it stands
/// in.
fn hit(number: u64, updated: &str, marks: &[&str]) -> Value {
    hit_of(number, updated, marks, HERE, PROJECT, None)
}

/// The same held to another project, or with a parent.
fn hit_of(
    number: u64,
    updated: &str,
    marks: &[&str],
    repo_id: u64,
    repo_name: &str,
    parent: Option<(Option<u64>, &'static str, u64)>,
) -> Value {
    let mut n = node_of(
        number,
        "OPEN",
        &at(8),
        updated,
        marks,
        Spec {
            kind: None,
            target: None,
            parent,
        },
    );
    n["repository"] = json!({ "databaseId": repo_id, "nameWithOwner": repo_name });
    n
}

/// One page of the one-page search document: the hits and the word of
/// whether more stands.
fn first_page(more: bool, hits: Vec<Value>) -> Value {
    let search = json!({ "pageInfo": { "hasNextPage": more }, "nodes": hits });
    json!({ "data": { "search": search } })
}

/// The count answer of the site, its own number.
fn count_answer(count: u64) -> Value {
    json!({ "data": { "search": { "issueCount": count } } })
}

/// The narrowed list asks the one document page by page, and no page
/// names a variable beside the cursor the last page answered.
#[test]
fn the_narrowed_list_walks_under_the_cursor_the_last_page_answered() {
    let mut host = Fake::default()
        .with(
            ISSUE_LIST,
            list_page(
                Some(3),
                true,
                Some(MARK),
                vec![node(21, "OPEN", &at(1), &at(2), &[])],
            ),
        )
        .with(
            ISSUE_LIST,
            list_page(
                Some(3),
                false,
                None,
                vec![
                    node(22, "OPEN", &at(2), &at(3), &[]),
                    node(23, "OPEN", &at(3), &at(4), &[]),
                ],
            ),
        );
    let whole = reads_lists::narrowed_list(
        &mut host,
        &filter(None, Vec::new(), Vec::new(), None, None),
        50,
    )
    .expect("the whole list");
    assert_eq!(whole.len(), 3);
    assert_eq!(host.operations(), [ISSUE_LIST, ISSUE_LIST]);
    assert!(
        host.variables(0).is_empty(),
        "the first page carries no mark"
    );
    assert_eq!(
        host.variables(1),
        vec![("cursor".to_string(), MARK.to_string())]
    );
}

/// The count of every page agrees with the count of the walked
/// connection: a page that stands by another count is no answer.
#[test]
fn a_walked_page_that_disagrees_with_the_count_is_inconsistent() {
    let mut host = Fake::default()
        .with(
            ISSUE_LIST,
            list_page(
                Some(3),
                true,
                Some(MARK),
                vec![node(21, "OPEN", &at(1), &at(2), &[])],
            ),
        )
        .with(
            ISSUE_LIST,
            list_page(
                Some(4),
                false,
                None,
                vec![
                    node(22, "OPEN", &at(2), &at(3), &[]),
                    node(23, "OPEN", &at(3), &at(4), &[]),
                ],
            ),
        );
    let outcome = reads_lists::narrowed_list(
        &mut host,
        &filter(None, Vec::new(), Vec::new(), None, None),
        50,
    );
    assert_eq!(
        outcome.err(),
        Some(Outcome::Unread(Unread::Inconsistent)),
        "the pages do not stand by one count"
    );
    assert_eq!(host.asked_count(), 2, "the disagreement stops the walk");
}

/// A list that ends short of the count every page stands by is the
/// inconsistent word, never the short list.
#[test]
fn a_walked_list_that_ends_short_of_its_count_is_inconsistent() {
    let mut host = Fake::default();
    for (number, mark) in [(21, Some(MARK)), (22, None)] {
        let nodes = vec![node(number, "OPEN", &at(1), &at(2), &[])];
        host = host.with(ISSUE_LIST, list_page(Some(3), mark.is_some(), mark, nodes));
    }
    let outcome = reads_lists::narrowed_list(
        &mut host,
        &filter(None, Vec::new(), Vec::new(), None, None),
        50,
    );
    assert_eq!(outcome.err(), Some(Outcome::Unread(Unread::Inconsistent)));
    assert_eq!(host.asked_count(), 2, "both pages are read");
}

/// A number answered twice is the inconsistent word, and no further
/// page is asked past it.
#[test]
fn a_number_answered_twice_is_inconsistent() {
    let mut host = Fake::default()
        .with(
            ISSUE_LIST,
            list_page(
                Some(4),
                true,
                Some(MARK),
                vec![
                    node(21, "OPEN", &at(1), &at(2), &[]),
                    node(22, "OPEN", &at(2), &at(2), &[]),
                ],
            ),
        )
        .with(
            ISSUE_LIST,
            list_page(
                Some(4),
                false,
                None,
                vec![node(22, "OPEN", &at(2), &at(2), &[])],
            ),
        );
    let outcome = reads_lists::narrowed_list(
        &mut host,
        &filter(None, Vec::new(), Vec::new(), None, None),
        50,
    );
    assert_eq!(outcome.err(), Some(Outcome::Unread(Unread::Inconsistent)));
    assert_eq!(host.asked_count(), 2, "the walk stops at the repeat");
}

/// Past the bound it is the cut word with no page more asked, and a
/// page kept whole past the bound never reads on.
#[test]
fn a_list_past_its_bound_is_cut_with_no_further_page() {
    let mut host = Fake::default()
        .with(
            ISSUE_LIST,
            list_page(
                Some(9),
                true,
                Some(MARK),
                vec![
                    node(21, "OPEN", &at(1), &at(2), &[]),
                    node(22, "OPEN", &at(2), &at(2), &[]),
                ],
            ),
        )
        .with(ISSUE_LIST, list_page(Some(9), false, None, Vec::new()));
    let outcome = reads_lists::narrowed_list(
        &mut host,
        &filter(None, Vec::new(), Vec::new(), None, None),
        1,
    );
    assert_eq!(outcome.err(), Some(Outcome::Unread(Unread::Cut)));
    assert_eq!(host.asked_count(), 1, "the cut page asks no further page");
}

/// A page that says more follows and names no mark to continue from
/// is the cut word: no walk can read on from it.
#[test]
fn a_page_that_says_more_and_names_no_mark_is_cut() {
    let mut host = Fake::default().with(
        ISSUE_LIST,
        list_page(
            Some(2),
            true,
            None,
            vec![node(21, "OPEN", &at(1), &at(2), &[])],
        ),
    );
    let outcome = reads_lists::narrowed_list(
        &mut host,
        &filter(None, Vec::new(), Vec::new(), None, None),
        50,
    );
    assert_eq!(outcome.err(), Some(Outcome::Unread(Unread::Cut)));
    assert_eq!(host.asked_count(), 1);
}

/// A page mark that breaks the rule for the word is the invalid word
/// before the ask that would carry it: no further request.
#[test]
fn a_page_mark_that_breaks_the_rule_refuses_before_the_next_ask() {
    let mut host = Fake::default().with(
        ISSUE_LIST,
        list_page(
            Some(4),
            true,
            Some("not a mark!"),
            vec![node(21, "OPEN", &at(1), &at(2), &[])],
        ),
    );
    let outcome = reads_lists::narrowed_list(
        &mut host,
        &filter(None, Vec::new(), Vec::new(), None, None),
        50,
    );
    assert_eq!(outcome.err(), Some(Outcome::Refused(Refusal::Invalid)));
    assert_eq!(
        host.asked_count(),
        1,
        "the bad mark is never carried into a request"
    );
}

/// A project of more than a thousand open issues still gives the few
/// that carry any of the marks asked, though the site narrows the list
/// by none of them.
#[test]
fn a_marked_issue_past_the_first_thousand_is_found() {
    let mut host = Fake::default();
    for page in 0..20u64 {
        let nodes = (1..=100)
            .map(|n| {
                let number = page * 100 + n;
                let marks: &[&str] = if number == 1950 { &[RUNNING] } else { &[] };
                node(number, "OPEN", &at(1), &at(2), marks)
            })
            .collect();
        host = host.with(
            ISSUE_LIST,
            list_page(Some(2000), page < 19, Some(MARK), nodes),
        );
    }
    let asked = filter(Some(true), Vec::new(), both(), None, None);
    let whole = reads_lists::narrowed_list(&mut host, &asked, 200).expect("the marked issue");
    assert_eq!(whole.len(), 1);
    assert_eq!(host.asked_count(), 20);
}

/// Past its page cap it is the cut word, never a short list.
#[test]
fn the_walk_past_the_fiftieth_page_is_cut() {
    let mut host = Fake::default();
    for page in 0..50u64 {
        host = host.with(
            ISSUE_LIST,
            list_page(
                Some(51),
                true,
                Some(MARK),
                vec![node(20 + page, "OPEN", &at(1), &at(2), &[])],
            ),
        );
    }
    let outcome = reads_lists::narrowed_list(
        &mut host,
        &filter(None, Vec::new(), Vec::new(), None, None),
        50,
    );
    assert_eq!(outcome.err(), Some(Outcome::Unread(Unread::Cut)));
    assert_eq!(host.asked_count(), 50, "the cap holds the walk");
}

/// The whole answers ordered created, then number.
#[test]
fn the_whole_list_answers_ordered_created_then_number() {
    let mut host = Fake::default().with(
        ISSUE_LIST,
        list_page(
            Some(3),
            false,
            None,
            vec![
                node(30, "OPEN", &at(1), &at(5), &[]),
                node(21, "OPEN", &at(2), &at(9), &[]),
                node(20, "OPEN", &at(2), &at(7), &[]),
            ],
        ),
    );
    let whole = reads_lists::narrowed_list(
        &mut host,
        &filter(None, Vec::new(), Vec::new(), None, None),
        50,
    )
    .expect("the whole list");
    let keys: Vec<String> = whole
        .iter()
        .map(|digest| match &digest.key {
            wit::TicketKey::Number(word) => word.clone(),
            wit::TicketKey::Key(word) => word.clone(),
        })
        .collect();
    assert_eq!(keys, ["30", "20", "21"], "created first, the number beside");
}

/// The component keeps what the filter takes from every page it read:
/// a second mark and a kind the document cannot narrow are kept here,
/// never asked away and never lost on a later page. The walk rides its
/// marked twin under the one name and the plain one else, so both
/// answer the same pages.
#[test]
fn the_walk_keeps_the_filter_from_every_page_it_read() {
    let mut page_one = node(21, "OPEN", &at(1), &at(2), &["acme:triage"]);
    page_one["issueType"] = json!({ "name": "Story" });
    let mut both = node(22, "OPEN", &at(2), &at(3), &["acme:triage", "acme:ready"]);
    both["issueType"] = json!({ "name": "Bug" });
    let mut last = node(23, "OPEN", &at(3), &at(4), &["acme:triage", "acme:ready"]);
    last["issueType"] = json!({ "name": "Bug" });
    let mut host = Fake::default();
    for operation in [ISSUE_LIST, ISSUE_LIST_MARKED] {
        host = host
            .with(
                operation,
                list_page(Some(3), true, Some(MARK), vec![page_one.clone()]),
            )
            .with(
                operation,
                list_page(Some(3), false, None, vec![both.clone(), last.clone()]),
            );
    }
    let asked = filter(
        Some(true),
        vec![mark("acme:triage"), mark("acme:ready")],
        Vec::new(),
        Some(wit::Kind::Bug),
        None,
    );
    let whole = reads_lists::narrowed_list(&mut host, &asked, 50).expect("the kept list");
    assert_eq!(
        whole.len(),
        2,
        "the two carrying both marks and of the kind"
    );
    assert_eq!(host.asked_count(), 2, "the kept filter asks no extra page");
}

// -------------------------------------------- the marked roads' one label

const RUNNING: &str = "tehas:running";
const SHIPPED: &str = "tehas:shipped";
const RUNNED: [&str; 1] = [RUNNING];
const BOTH: [&str; 2] = [RUNNING, SHIPPED];
type Marks = Vec<wit::Mark>;
type Words = (String, String);
type Case = (&'static str, Marks, Marks, Option<&'static str>, usize);

/// The mark's label as the one word the marked road's variable asks.
fn label_word(name: &str) -> (String, String) {
    ("label".to_string(), name.to_string())
}

fn running() -> wit::Mark {
    wit::Mark::State(State::Running)
}

fn shipped() -> wit::Mark {
    wit::Mark::State(State::Shipped)
}

fn both() -> Marks {
    vec![running(), shipped()]
}

fn judge_send(table: &Value, method: &str, op: &str, words: &[Words]) -> Result<(), String> {
    let send = real_table::Send {
        arguments: &[],
        query: &[],
        variables: words,
    };
    real_table::judge(table, method, op, &send)
}

/// The shapes both walked reads answer alike: filter words, the one
/// label the marked twin must carry (None asks the plain twin, with no
/// label word at all), tickets kept.
fn cases() -> Vec<Case> {
    vec![
        // The dispatcher's poll (`tickets.list`, open false, carrying
        // the running mark) asks the marked twin under exactly the one
        // label that mark is named by; before this word the send was
        // refused, the host knowing no label names of the site.
        ("running", vec![running()], vec![], Some(RUNNING), 2),
        // Two marks of carrying ask the marked twin under one label, the
        // first's: the second is narrowed by the takes from the answer,
        // so one name is enough and never wrong.
        ("both marks", both(), vec![], Some(RUNNING), 1),
        // Any of several asks the plain twin with no label word at all,
        // any of exactly one asks the marked twin under that one mark's
        // name, and no marks the plain twin: never an empty word.
        ("any of several", vec![], both(), None, 2),
        ("any one", vec![], vec![shipped()], Some(SHIPPED), 1),
        ("no marks", vec![], vec![], None, 2),
    ]
}

/// The road one list walk reads, either twin answering under its own
/// count: the first page says more and names its mark, the second
/// closes the walk.
fn list_pages() -> Fake {
    let n = |num: u64, marks: &[&str]| node(num, "CLOSED", &at(1), &at(10), marks);
    let mut host = Fake::default();
    for operation in [ISSUE_LIST, ISSUE_LIST_MARKED] {
        host = host
            .with(
                operation,
                list_page(Some(2), true, Some(MARK), vec![n(21, &RUNNED)]),
            )
            .with(
                operation,
                list_page(Some(2), false, None, vec![n(22, &BOTH)]),
            );
    }
    host
}

/// The walked list asks its marked twin when the marks name one label,
/// and the plain one when they name none: the marked ask carries the
/// name alone, beside the cursor, on the first ask and every page after;
/// the takes keep from the answer what one name cannot say.
#[test]
fn the_walked_list_carries_the_one_label_its_marks_name() {
    for (name, carrying, any, label, kept) in cases() {
        let asked = filter(Some(false), carrying, any, None, None);
        let mut host = list_pages();
        let whole = reads_lists::narrowed_list(&mut host, &asked, 50).expect("the walked list");
        assert_eq!(whole.len(), kept, "{name}");
        let (twin, want) = match label {
            Some(word) => (ISSUE_LIST_MARKED, vec![label_word(word)]),
            None => (ISSUE_LIST, Vec::new()),
        };
        assert_eq!(host.operations(), vec![twin; 2], "{name}: the twin asked");
        assert_eq!(host.variables(0), want, "{name}: the first ask");
        let mut later = want.clone();
        later.push(("cursor".to_string(), MARK.to_string()));
        assert_eq!(host.variables(1), later, "{name}: every page after");
    }
}

/// The closed walk over its pair: the marked twin asked under the name
/// beside the component's stamp, the plain twin asked with no label word
/// where the list leaves it out too.
#[test]
fn the_closed_walk_carries_the_label_whole_as_the_list_does() {
    for (name, carrying, any, label, kept) in cases() {
        let asked = filter(None, carrying, any, None, None);
        let n = |num: u64, marks: &[&str]| closed_node(num, &at(1), &at(10), &at(10), marks);
        let page = || closed_page(Some(2), false, None, vec![n(21, &RUNNED), n(22, &BOTH)]);
        let mut host = Fake::default()
            .with(CLOSED_SINCE, page())
            .with(CLOSED_SINCE_MARKED, page());
        let whole = reads_lists::closed_since(&mut host, &asked, SINCE, 50).expect("closed");
        assert_eq!(whole.len(), kept, "{name}");
        let stamp = ("since".to_string(), STAMP.to_string());
        let (twin, first) = match label {
            Some(word) => (CLOSED_SINCE_MARKED, vec![stamp, label_word(word)]),
            None => (CLOSED_SINCE, vec![stamp]),
        };
        assert_eq!(host.operations(), vec![twin], "{name}: the twin asked");
        assert_eq!(host.variables(0), first, "{name}: beside the stamp");
    }
}

/// The first page of the recent read, given raw past the `first` the
/// host filled, is malformed: the call took fewer than it gave.
#[test]
fn a_recent_first_page_given_past_the_first_is_malformed() {
    let mut host = Fake::default().with(
        SEARCH_ISSUES,
        first_page(
            false,
            vec![
                hit(21, &at(2), &[]),
                hit(22, &at(1), &[]),
                hit(23, &at(0), &[]),
            ],
        ),
    );
    let outcome = reads_lists::recent_took(
        &mut host,
        Some(PROJECT),
        &filter(None, Vec::new(), Vec::new(), None, None),
        2,
    );
    assert_eq!(outcome.err(), Some(Outcome::Unread(Unread::Malformed)));
    assert_eq!(
        host.asked_count(),
        1,
        "the walk never begins from a false first page"
    );
}

/// The recent walk rides the page document with the search string
/// words and the carried cursor, and nothing else; after more than one
/// page the first page is read again.
#[test]
fn the_recent_walk_carries_the_string_the_cursor_and_rereads_the_front() {
    let mut host = Fake::default()
        .with(
            SEARCH_ISSUES,
            first_page(true, vec![hit(21, &at(5), &[]), hit(22, &at(4), &[])]),
        )
        .with(
            SEARCH_ISSUES_PAGE,
            search_page(
                Some(3),
                true,
                Some(MARK),
                vec![hit(21, &at(5), &[]), hit(22, &at(4), &[])],
            ),
        )
        .with(
            SEARCH_ISSUES_PAGE,
            search_page(Some(3), false, None, vec![hit(23, &at(3), &[])]),
        )
        .with(
            SEARCH_ISSUES,
            first_page(true, vec![hit(21, &at(5), &[]), hit(22, &at(4), &[])]),
        );
    let took = reads_lists::recent_took(
        &mut host,
        Some(PROJECT),
        &filter(Some(true), Vec::new(), Vec::new(), None, None),
        2,
    )
    .expect("the took");
    assert!(took.more, "one more than the wanted were kept");
    assert_eq!(took.items.len(), 2, "the answer is truncated to the wanted");
    assert_eq!(
        host.operations(),
        [
            SEARCH_ISSUES,
            SEARCH_ISSUES_PAGE,
            SEARCH_ISSUES_PAGE,
            SEARCH_ISSUES
        ],
        "the first page, the walked pages, and the first page again"
    );
    let words = format!("repo:{PROJECT} is:issue is:open sort:updated");
    assert_eq!(
        host.variables(1),
        vec![("q".to_string(), words.clone())],
        "the walked first page carries the string and no mark"
    );
    assert_eq!(
        host.variables(2),
        vec![
            ("q".to_string(), words),
            ("cursor".to_string(), MARK.to_string())
        ],
        "the next page carries the mark the last answered"
    );
}

/// The front of a walked search that moved between the reads is the
/// inconsistent word: a standing list does not reorder under the walk.
#[test]
fn a_walked_search_front_that_moved_is_inconsistent() {
    let mut moved = hit(21, &at(5), &[]);
    moved["updatedAt"] = json!(at(1));
    let mut host = Fake::default()
        .with(
            SEARCH_ISSUES,
            first_page(true, vec![hit(21, &at(5), &[]), hit(22, &at(4), &[])]),
        )
        .with(
            SEARCH_ISSUES_PAGE,
            search_page(
                Some(4),
                false,
                None,
                vec![
                    hit(21, &at(5), &[]),
                    hit(22, &at(4), &[]),
                    hit(23, &at(3), &[]),
                ],
            ),
        )
        .with(
            SEARCH_ISSUES,
            first_page(true, vec![moved, hit(22, &at(4), &[])]),
        );
    let outcome = reads_lists::recent_took(
        &mut host,
        Some(PROJECT),
        &filter(None, Vec::new(), Vec::new(), None, None),
        2,
    );
    assert_eq!(outcome.err(), Some(Outcome::Unread(Unread::Inconsistent)));
    assert_eq!(
        host.asked_count(),
        3,
        "the moved front asks no further page"
    );
}

/// The pages of one walked search stand by one count: a page that counts
/// otherwise than the page before is no page of the same list.
#[test]
fn a_walked_search_whose_count_moved_between_its_pages_is_inconsistent() {
    let mut host = Fake::default()
        .with(SEARCH_ISSUES, first_page(true, vec![hit(21, &at(5), &[])]))
        .with(
            SEARCH_ISSUES_PAGE,
            search_page(Some(2), true, Some(MARK), vec![hit(21, &at(5), &[])]),
        )
        .with(
            SEARCH_ISSUES_PAGE,
            search_page(Some(3), false, None, vec![hit(22, &at(4), &[])]),
        );
    let outcome = reads_lists::recent_took(
        &mut host,
        Some(PROJECT),
        &filter(None, Vec::new(), Vec::new(), None, None),
        5,
    );
    assert_eq!(outcome.err(), Some(Outcome::Unread(Unread::Inconsistent)));
    assert_eq!(host.asked_count(), 3, "the walk ends at the moved count");
}

/// A hit that leaves the search between pages can move the next page's
/// edge past an unseen hit. The count then disagrees with the hits the
/// walk actually read, so the answer is not whole.
#[test]
fn a_recent_walk_that_skips_a_page_edge_hit_is_inconsistent() {
    let first = first_page(true, vec![hit(21, &at(5), &[]), hit(22, &at(4), &[])]);
    let mut host = Fake::default()
        .with(SEARCH_ISSUES, first.clone())
        .with(
            SEARCH_ISSUES_PAGE,
            search_page(
                Some(4),
                false,
                None,
                vec![hit(22, &at(4), &[]), hit(23, &at(3), &[])],
            ),
        )
        .with(SEARCH_ISSUES, first);
    let outcome = reads_lists::recent_took(
        &mut host,
        Some(PROJECT),
        &filter(None, Vec::new(), Vec::new(), None, None),
        5,
    );
    assert_eq!(
        outcome.err(),
        Some(Outcome::Unread(Unread::Inconsistent)),
        "the unseen edge hit makes the read inconsistent"
    );
}

/// `more` is told from kept past the wanted, never from a page word
/// alone: pages that end short of the wanted answer without more.
#[test]
fn the_recent_more_is_told_from_kept_past_wanted_never_a_page_word() {
    let mut host = Fake::default()
        .with(SEARCH_ISSUES, first_page(true, vec![hit(21, &at(5), &[])]))
        .with(
            SEARCH_ISSUES_PAGE,
            search_page(
                Some(2),
                false,
                None,
                vec![hit(21, &at(5), &[]), hit(22, &at(4), &[])],
            ),
        )
        .with(SEARCH_ISSUES, first_page(true, vec![hit(21, &at(5), &[])]));
    let took = reads_lists::recent_took(
        &mut host,
        Some(PROJECT),
        &filter(None, Vec::new(), Vec::new(), None, None),
        5,
    )
    .expect("the took");
    assert!(!took.more, "the pages ended short of the wanted");
    assert_eq!(took.items.len(), 2);
}

/// A hit of the walked search of another project than the instance's
/// is the inconsistent word: the search string named one repository.
#[test]
fn a_walked_search_hit_of_another_project_is_inconsistent() {
    let foreign = hit_of(23, &at(3), &[], 9, "other/thing", None);
    let mut host = Fake::default()
        .with(SEARCH_ISSUES, first_page(true, vec![hit(21, &at(5), &[])]))
        .with(
            SEARCH_ISSUES_PAGE,
            search_page(Some(2), false, None, vec![hit(22, &at(4), &[]), foreign]),
        );
    let outcome = reads_lists::recent_took(
        &mut host,
        Some(PROJECT),
        &filter(None, Vec::new(), Vec::new(), None, None),
        5,
    );
    assert_eq!(outcome.err(), Some(Outcome::Unread(Unread::Inconsistent)));
}

/// A walked hit that names a parent answers with it, held to the
/// hit's own repository: a parent of the same project reads here, a
/// parent of another reads where the site names it.
#[test]
fn a_walked_hit_answers_its_parent_held_to_its_own_repository() {
    let here_parent = hit_of(
        23,
        &at(3),
        &[],
        HERE,
        PROJECT,
        Some((Some(HERE), PROJECT, 20)),
    );
    let far_parent = hit_of(
        24,
        &at(2),
        &[],
        HERE,
        PROJECT,
        Some((Some(9), "other/thing", 5)),
    );
    let mut host = Fake::default()
        .with(SEARCH_ISSUES, first_page(true, vec![hit(21, &at(5), &[])]))
        .with(
            SEARCH_ISSUES_PAGE,
            search_page(
                Some(4),
                false,
                None,
                vec![hit(22, &at(4), &[]), here_parent, far_parent],
            ),
        )
        .with(SEARCH_ISSUES, first_page(true, vec![hit(21, &at(5), &[])]));
    let took = reads_lists::recent_took(
        &mut host,
        Some(PROJECT),
        &filter(None, Vec::new(), Vec::new(), None, None),
        5,
    )
    .expect("the took with its parents");
    assert_eq!(took.items.len(), 4, "the parents are answered, not refused");
}

/// The walked search past the ten-page cap without one more kept than
/// the wanted cannot tell whether more stands: the inconsistent word.
#[test]
fn the_walked_search_past_the_tenth_page_without_overshoot_is_inconsistent() {
    let mut host =
        Fake::default().with(SEARCH_ISSUES, first_page(true, vec![hit(21, &at(5), &[])]));
    for page in 0..10u64 {
        host = host.with(
            SEARCH_ISSUES_PAGE,
            search_page(
                Some(30),
                true,
                Some(MARK),
                vec![hit(22 + page, &at(4), &[])],
            ),
        );
    }
    let outcome = reads_lists::recent_took(
        &mut host,
        Some(PROJECT),
        &filter(None, Vec::new(), Vec::new(), None, None),
        50,
    );
    assert_eq!(outcome.err(), Some(Outcome::Unread(Unread::Inconsistent)));
    assert_eq!(
        host.asked_count(),
        11,
        "the cap holds the walk to ten pages"
    );
}

/// A walked search page that says more and names no mark is the
/// inconsistent word: its document always names its mark.
#[test]
fn a_walked_search_page_without_its_mark_is_inconsistent() {
    let mut host =
        Fake::default().with(SEARCH_ISSUES, first_page(true, vec![hit(21, &at(5), &[])]));
    host = host.with(
        SEARCH_ISSUES_PAGE,
        search_page(Some(9), true, None, vec![hit(22, &at(4), &[])]),
    );
    let outcome = reads_lists::recent_took(
        &mut host,
        Some(PROJECT),
        &filter(None, Vec::new(), Vec::new(), None, None),
        5,
    );
    assert_eq!(outcome.err(), Some(Outcome::Unread(Unread::Inconsistent)));
    assert_eq!(host.asked_count(), 2);
}

/// The every-mark string repeats the mark's qualifier word, one per
/// mark, the state word and the kind word riding beside: the count is
/// asked only where the string expresses the whole filter, so the
/// count's own ask carries the shape.
#[test]
fn the_every_mark_string_repeats_the_marks_qualifier_word() {
    let mut host = Fake::default().with(SEARCH_COUNT, count_answer(7));
    let asked = filter(
        Some(true),
        vec![mark("acme:triage"), mark("acme:ready")],
        Vec::new(),
        Some(wit::Kind::Bug),
        None,
    );
    let count = reads_lists::site_count(&mut host, Some(PROJECT), &asked).expect("the count");
    assert_eq!(count, "7");
    assert_eq!(
        host.variables(0),
        vec![(
            "q".to_string(),
            format!("repo:{PROJECT} is:issue is:open label:\"acme:triage\" label:\"acme:ready\" type:Bug")
        )],
        "every mark repeats the mark's own qualifier word"
    );
    assert_eq!(host.operations(), [SEARCH_COUNT]);
}

/// The any-of string joins its values with commas inside one
/// qualifier word: never a second word, never a boolean word. The
/// milestone rides by its title, the site's own word (the search takes
/// no number), resolved by the targets walk the count asks first.
#[test]
fn the_any_of_string_joins_its_marks_in_one_qualifier_word() {
    let mut host = Fake::default()
        .with(TARGETS, milestones(&[(3, "the target")]))
        .with(SEARCH_COUNT, count_answer(0));
    let asked = filter(
        Some(false),
        Vec::new(),
        vec![mark("acme:one"), mark("acme:two")],
        None,
        Some("3"),
    );
    reads_lists::site_count(&mut host, Some(PROJECT), &asked).expect("the count");
    assert_eq!(
        host.operations(),
        [TARGETS, SEARCH_COUNT],
        "the target is resolved by the walk before the count is asked"
    );
    assert_eq!(
        host.variables(1),
        vec![(
            "q".to_string(),
            format!(
                "repo:{PROJECT} is:issue is:closed label:\"acme:one\",\"acme:two\" milestone:\"the target\""
            )
        )],
        "any of several joins inside one qualifier word, the milestone named by its title"
    );
}

/// The search asks a milestone by its title, the site's own word, never
/// by its number: the filter's number is resolved against the targets
/// walk, the title goes out quoted as a name of its characters ask,
/// and a target the site holds not is the port's absence, told before
/// the search is asked and never a quiet empty list.
#[test]
fn a_target_filter_asks_by_title_and_an_unknown_target_is_absence() {
    let mut host = Fake::default()
        .with(TARGETS, milestones(&[(3, "the target")]))
        .with(SEARCH_ISSUES, first_page(false, Vec::new()));
    let asked = filter(None, Vec::new(), Vec::new(), None, Some("3"));
    reads_lists::recent_took(&mut host, Some(PROJECT), &asked, 5).expect("the took");
    assert_eq!(
        host.operations(),
        [TARGETS, SEARCH_ISSUES],
        "the walk resolves the title before the search asks"
    );
    let words = host
        .variables(1)
        .into_iter()
        .find(|(name, _)| name == "q")
        .expect("the search string")
        .1;
    assert_eq!(
        words,
        format!("repo:{PROJECT} is:issue milestone:\"the target\" sort:updated"),
        "the milestone rides by its title, quoted, never by its number"
    );
    let mut host = Fake::default()
        .with(TARGETS, milestones(&[(3, "the target")]))
        .with(SEARCH_ISSUES, first_page(false, Vec::new()));
    let asked = filter(None, Vec::new(), Vec::new(), None, Some("9"));
    assert_eq!(
        reads_lists::recent_took(&mut host, Some(PROJECT), &asked, 5).err(),
        Some(Outcome::NotFound),
        "no milestone of that number stands on the site"
    );
    assert_eq!(
        host.operations(),
        [TARGETS],
        "the search of an unknown target is never asked"
    );
}

/// Every string sent carries the repository qualifier of the host's
/// instance words, first and whole: it is the first word of the string
/// and no other word names a repository, because no mark, kind or
/// target word may widen it or stand in its place. A kind of more than
/// one word, and a read while the host names no instance, are refused
/// before any request; a mark of more than one word goes out inside
/// double quotes, the reader's phrase, and widens nothing (tehas-
/// app/tehas-plugin-github#305).
#[test]
fn every_string_sent_carries_the_repository_qualifier_first_and_whole() {
    let mut host = Fake::default().with(SEARCH_COUNT, count_answer(4));
    let wide = filter(None, vec![mark("two words")], Vec::new(), None, None);
    reads_lists::site_count(&mut host, Some(PROJECT), &wide)
        .expect("a mark of two words is asked quoted");
    assert_eq!(
        host.variables(0),
        vec![(
            "q".to_string(),
            format!("repo:{PROJECT} is:issue label:\"two words\"")
        )],
        "the two words ride quoted behind the repository qualifier, which stands first and whole"
    );

    let mut host = Fake::default().with(SEARCH_COUNT, count_answer(4));
    let wide_any = filter(None, Vec::new(), vec![mark("two words")], None, None);
    reads_lists::site_count(&mut host, Some(PROJECT), &wide_any)
        .expect("an any-of mark of two words is asked quoted");
    assert_eq!(
        host.variables(0),
        vec![(
            "q".to_string(),
            format!("repo:{PROJECT} is:issue label:\"two words\"")
        )],
        "the any-of two words ride quoted inside one qualifier word"
    );

    let mut host = Fake::default().with(SEARCH_COUNT, count_answer(4));
    let wide_kind = filter(
        None,
        Vec::new(),
        Vec::new(),
        Some(wit::Kind::Other("two words".to_string())),
        None,
    );
    let outcome = reads_lists::site_count(&mut host, Some(PROJECT), &wide_kind);
    assert_eq!(outcome.err(), Some(Outcome::Refused(Refusal::Unsupported)));
    assert_eq!(
        host.asked_count(),
        0,
        "a kind word of two words asks nothing"
    );

    let mut host = Fake::default().with(SEARCH_COUNT, count_answer(4));
    let outcome = reads_lists::site_count(
        &mut host,
        None,
        &filter(Some(true), Vec::new(), Vec::new(), None, None),
    );
    assert_eq!(outcome.err(), Some(Outcome::Refused(Refusal::Unsupported)));
    assert_eq!(host.asked_count(), 0, "no named instance asks nothing");

    let mut host = Fake::default()
        .with(TARGETS, milestones(&[(3, "the target")]))
        .with(
            SEARCH_ISSUES,
            first_page(true, vec![hit(21, &at(5), &["acme:triage"])]),
        )
        .with(
            SEARCH_ISSUES_PAGE,
            search_page(
                Some(1),
                false,
                None,
                vec![hit(21, &at(5), &["acme:triage"])],
            ),
        )
        .with(
            SEARCH_ISSUES,
            first_page(true, vec![hit(21, &at(5), &["acme:triage"])]),
        );
    let asked = filter(
        Some(true),
        vec![mark("acme:triage")],
        vec![mark("acme:one")],
        Some(wit::Kind::Bug),
        Some("3"),
    );
    reads_lists::recent_took(&mut host, Some(PROJECT), &asked, 5).expect("the recent took");
    let words = host
        .variables(2)
        .into_iter()
        .find(|(name, _)| name == "q")
        .expect("the search string")
        .1;
    let first = words.split(' ').next().expect("a first word");
    assert_eq!(
        first,
        format!("repo:{PROJECT}"),
        "the repository qualifier stands first"
    );
    assert_eq!(
        words
            .split(' ')
            .filter(|word| word.starts_with("repo:"))
            .count(),
        1,
        "no mark, kind or target word stands in its place"
    );
}

/// The whole string of the search read composes with the repository
/// qualifier first and whole: the caller's words stand after it one
/// word apiece, a word the site could read as syntax stands quoted so
/// it never widens the qualifier nor stands in its place, and a search
/// of no word is no string.
#[test]
fn the_composed_search_string_carries_the_repository_qualifier_first_and_whole() {
    let q = reads_lists::compose_search(PROJECT, "docker pull", wit::Within::Titles, Some(true))
        .expect("a string for the words");
    assert_eq!(
        q,
        format!("repo:{PROJECT} is:issue in:title is:open docker pull"),
        "the qualifier stands first and the caller's words after"
    );
    let q = reads_lists::compose_search(
        PROJECT,
        "repo:other/x \"OR\" \"\" 2FA",
        wit::Within::Everything,
        None,
    )
    .expect("a string for the syntax words");
    assert_eq!(
        q,
        format!("repo:{PROJECT} is:issue in:title,body \"repo:other/x\" \"OR\" 2FA"),
        "a word the site could read as syntax stands quoted, never widening the qualifier"
    );
    assert_eq!(
        reads_lists::compose_search(PROJECT, "\"\"", wit::Within::Titles, Some(false)),
        None,
        "a search of no word asks nothing"
    );
}

/// Every word of other than plain letters and digits goes out quoted, so
/// that the host's gate takes a title as a person writes it: with an
/// accented letter, an apostrophe or a bracket. A dash, an ellipsis or a
/// backslash ends a word, and a word no quotes can carry is left out.
#[test]
fn a_title_of_any_letters_is_searched_for() {
    let title = |words: &str| {
        reads_lists::compose_search(PROJECT, words, wit::Within::Titles, None).map(|q| {
            q.strip_prefix(&format!("repo:{PROJECT} is:issue in:title "))
                .expect("the component's own words first")
                .to_string()
        })
    };
    for (words, want) in [
        ("Café menu isn't shown", "\"Café\" menu \"isn't\" shown"),
        ("Näyttö ei päivity", "\"Näyttö\" ei \"päivity\""),
        (
            "read [draft] 100% of a+b",
            "read \"[draft]\" \"100%\" of \"a+b\"",
        ),
        ("Login — broken…again", "Login broken again"),
        ("keep C:\\temp open", "keep \"C:\" temp open"),
        ("ship \u{1f680} a - b now", "ship a b now"),
        ("it\u{2019}s late", "late"),
    ] {
        assert_eq!(title(words).as_deref(), Some(want), "{words}");
    }
    assert_eq!(title("\u{1f680} -"), None, "no word to look for");
}

/// A long title is cut at a whole word to what one search string holds,
/// counted in bytes, and a word too long for it alone is passed by.
#[test]
fn a_long_title_is_searched_for_by_its_first_words() {
    let whole = format!("{}end", "käyttäjä ".repeat(40));
    let search =
        |words: &str| reads_lists::compose_search(PROJECT, words, wit::Within::Titles, None);
    let q = search(&whole).expect("the words that fit");
    assert!(q.len() <= 255, "{}", q.len());
    assert!(
        q.len() + " \"käyttäjä\"".len() > 255,
        "no room is left over"
    );
    assert!(q.ends_with(" \"käyttäjä\""), "{q}");
    let q = search(&format!("{} short", "x".repeat(300))).expect("the word that fits");
    assert!(q.ends_with(" in:title short"), "{q}");
}

/// The marks of a filter whose string is too long, for a project of a
/// long name, are asked in two searches, and the tickets of both are
/// answered as one: each once, the newest updated first, no more than
/// asked, and more where one was left out.
#[test]
fn a_search_too_long_for_one_string_is_asked_in_parts() {
    let project = format!("{}/{}", "o".repeat(39), "r".repeat(60));
    let marks: Vec<String> = (1..=9).map(|n| format!("tehas:state-{n}")).collect();
    let asked = filter(
        Some(false),
        Vec::new(),
        marks.iter().map(|name| mark(name)).collect(),
        None,
        None,
    );
    assert_eq!(
        reads_lists::search_words(Some(&project), &asked, true, None),
        None
    );
    let closed = |number: u64, hour: u64, marks: &[&str]| {
        let mut hit = hit_of(number, &at(hour), marks, HERE, "o/r", None);
        hit["state"] = json!("CLOSED");
        hit
    };
    let read = |first: u32| {
        let mut host = Fake::default()
            .with(
                SEARCH_ISSUES,
                first_page(
                    false,
                    vec![
                        closed(21, 5, &["tehas:state-1", "tehas:state-9"]),
                        closed(22, 3, &["tehas:state-2"]),
                    ],
                ),
            )
            .with(
                SEARCH_ISSUES,
                first_page(
                    false,
                    vec![
                        closed(21, 5, &["tehas:state-1", "tehas:state-9"]),
                        closed(23, 4, &["tehas:state-6"]),
                    ],
                ),
            );
        let took = reads_lists::recent_took(&mut host, Some(&project), &asked, first)
            .expect("the closed tickets");
        let numbers: Vec<String> = took
            .items
            .iter()
            .map(|digest| match &digest.key {
                wit::TicketKey::Number(number) => number.clone(),
                wit::TicketKey::Key(key) => panic!("{key}"),
            })
            .collect();
        (host, numbers, took.more)
    };
    let (host, numbers, more) = read(3);
    assert_eq!(
        (numbers, more),
        (vec!["21".into(), "23".into(), "22".into()], false)
    );
    let strings: Vec<String> = (0..host.asked_count())
        .map(|at| host.variables(at)[0].1.clone())
        .collect();
    assert_eq!(strings.len(), 2);
    for (string, half) in strings.iter().zip(marks.chunks(5)) {
        assert!(string.len() <= 255);
        let labels: Vec<String> = half.iter().map(|name| format!("\"{name}\"")).collect();
        assert!(
            string.contains(&format!(" label:{} ", labels.join(","))),
            "{string}"
        );
    }
    let (_, numbers, more) = read(2);
    assert_eq!((numbers, more), (vec!["21".into(), "23".into()], true));
}

/// The recent search walk's first ask carries the composed string as
/// its one given word and no `first` of the component's: the host fills
/// the `first` from the call in flight and holds the answer to it, so
/// no ask of the walk ever names that variable itself.
#[test]
fn the_recent_walk_asks_its_first_page_with_the_composed_string_and_no_first() {
    let mut host = Fake::default()
        .with(SEARCH_ISSUES, first_page(true, vec![hit(21, &at(5), &[])]))
        .with(
            SEARCH_ISSUES_PAGE,
            search_page(Some(1), false, None, vec![hit(21, &at(5), &[])]),
        );
    let asked = filter(
        Some(true),
        vec![mark("acme:triage")],
        Vec::new(),
        None,
        None,
    );
    reads_lists::recent_took(&mut host, Some(PROJECT), &asked, 5).expect("the recent took");
    assert_eq!(
        host.variables(0),
        vec![(
            "q".to_string(),
            format!("repo:{PROJECT} is:issue is:open label:\"acme:triage\" sort:updated")
        )],
        "the first ask carries the composed string as its one given word"
    );
    for at in 0..host.asked_count() {
        assert!(
            host.variables(at).iter().all(|(name, _)| name != "first"),
            "ask {at} of the walk sends no first of the component's"
        );
    }
}

/// The count quotes a colon label exactly as the walked read does: the
/// one quoting rule of `label_word` serves both strings, and both stand
/// quoted whole so the site reads one label name, never two.
#[test]
fn the_count_quotes_a_colon_label_exactly_as_the_walked_read_does() {
    let asked = filter(
        Some(true),
        vec![mark("acme:triage")],
        Vec::new(),
        None,
        None,
    );
    let mut host = Fake::default().with(SEARCH_COUNT, count_answer(2));
    reads_lists::site_count(&mut host, Some(PROJECT), &asked).expect("the count");
    let counted = host
        .variables(0)
        .into_iter()
        .find(|(name, _)| name == "q")
        .expect("the count's string")
        .1;
    let mut host = Fake::default()
        .with(
            SEARCH_ISSUES,
            first_page(true, vec![hit(21, &at(5), &["acme:triage"])]),
        )
        .with(
            SEARCH_ISSUES_PAGE,
            search_page(
                Some(1),
                false,
                None,
                vec![hit(21, &at(5), &["acme:triage"])],
            ),
        );
    reads_lists::recent_took(&mut host, Some(PROJECT), &asked, 5).expect("the walk");
    let walked = host
        .variables(0)
        .into_iter()
        .find(|(name, _)| name == "q")
        .expect("the walk's string")
        .1;
    // The walk sorts by update; the count needs no sort word. Beside
    // that word the two strings must stand alike, quote included.
    assert_eq!(
        counted,
        walked.replace(" sort:updated", ""),
        "the count quotes the colon label exactly as the walked read"
    );
    assert_eq!(
        counted,
        format!("repo:{PROJECT} is:issue is:open label:\"acme:triage\""),
        "the colon label stands quoted whole in both strings"
    );
}

/// A label name holding a double quote gets no answer before any
/// request: the string is no string at all, so the count and the walk
/// refuse while asking nothing, and no `q` the site could close early
/// ever leaves the component.
#[test]
fn a_label_holding_a_double_quote_is_refused_before_any_request() {
    let asked = filter(Some(true), vec![mark("acme:\"bot")], Vec::new(), None, None);
    assert_eq!(
        reads_lists::search_words(Some(PROJECT), &asked, false, None),
        None,
        "a quoted name is no string at all"
    );
    let mut host = Fake::default().with(SEARCH_COUNT, count_answer(1));
    let outcome = reads_lists::site_count(&mut host, Some(PROJECT), &asked);
    assert_eq!(outcome.err(), Some(Outcome::Refused(Refusal::Unsupported)));
    assert_eq!(
        host.asked_count(),
        0,
        "a label holding a quote asks nothing"
    );
    let mut host =
        Fake::default().with(SEARCH_ISSUES, first_page(true, vec![hit(21, &at(5), &[])]));
    let outcome = reads_lists::recent_took(&mut host, Some(PROJECT), &asked, 5);
    assert_eq!(outcome.err(), Some(Outcome::Refused(Refusal::Unsupported)));
    assert_eq!(
        host.asked_count(),
        0,
        "a label holding a quote asks nothing on the walk either"
    );
    let mut host = Fake::default();
    let outcome = reads_lists::recent_took(
        &mut host,
        Some(PROJECT),
        &filter(None, Vec::new(), vec![mark("a\"b")], None, None),
        5,
    );
    assert_eq!(outcome.err(), Some(Outcome::Refused(Refusal::Unsupported)));
    assert_eq!(
        host.asked_count(),
        0,
        "an any-of name holding a quote asks nothing"
    );
}

/// The closed walk asks the stamp before the first ask and carries the
/// cursor the last page answered, and the component's stamp stands on
/// every page.
#[test]
fn the_closed_walk_asks_the_stamp_then_the_cursor() {
    let mut host = Fake::default()
        .with(
            CLOSED_SINCE,
            closed_page(
                Some(2),
                true,
                Some(MARK),
                vec![closed_node(21, &at(1), &at(10), &at(10), &[])],
            ),
        )
        .with(
            CLOSED_SINCE,
            closed_page(
                Some(2),
                false,
                None,
                vec![closed_node(22, &at(2), &at(11), &at(11), &[])],
            ),
        );
    let closed = reads_lists::closed_since(
        &mut host,
        &filter(None, Vec::new(), Vec::new(), None, None),
        SINCE,
        50,
    )
    .expect("the closed list");
    assert_eq!(closed.len(), 2);
    assert_eq!(host.operations(), [CLOSED_SINCE, CLOSED_SINCE]);
    assert_eq!(
        host.variables(0),
        vec![("since".to_string(), STAMP.to_string())],
        "the stamp is the component's own word on every ask"
    );
    assert_eq!(
        host.variables(1),
        vec![
            ("since".to_string(), STAMP.to_string()),
            ("cursor".to_string(), MARK.to_string()),
        ]
    );
}

/// The site takes a ticket touched since the time, not one closed
/// then: the read keeps the tickets closed at or after the asked
/// second alone.
#[test]
fn the_closed_read_keeps_the_tickets_closed_since_not_those_touched_since() {
    let mut host = Fake::default().with(
        CLOSED_SINCE,
        closed_page(
            Some(2),
            false,
            None,
            vec![
                closed_node(21, &at(1), &at(9), "2026-11-19T18:00:00Z", &[]),
                closed_node(22, &at(2), &at(11), &at(11), &[]),
            ],
        ),
    );
    let closed = reads_lists::closed_since(
        &mut host,
        &filter(None, Vec::new(), Vec::new(), None, None),
        SINCE,
        50,
    )
    .expect("the closed list");
    let early = closed_node(0, &at(1), &at(1), "2026-11-19T18:00:00Z", &[]);
    let kept_before = early["closedAt"].as_str().unwrap() < STAMP;
    assert!(
        kept_before,
        "the law's own first node stands before the time"
    );
    assert_eq!(
        closed.len(),
        1,
        "only the ticket closed at or after the time"
    );
}

/// The closed walk past its bound is the cut word with no page more
/// asked, and the bound is held last, after the keeps.
#[test]
fn the_closed_walk_past_its_bound_is_cut_with_no_further_page() {
    let mut host = Fake::default().with(
        CLOSED_SINCE,
        closed_page(
            Some(9),
            true,
            Some(MARK),
            vec![
                closed_node(21, &at(1), &at(10), &at(10), &[]),
                closed_node(22, &at(2), &at(11), &at(11), &[]),
            ],
        ),
    );
    let outcome = reads_lists::closed_since(
        &mut host,
        &filter(None, Vec::new(), Vec::new(), None, None),
        SINCE,
        1,
    );
    assert_eq!(outcome.err(), Some(Outcome::Unread(Unread::Cut)));
    assert_eq!(host.asked_count(), 1);
}

/// A closed page that disagrees with the walked connection's own count
/// is the inconsistent word, as on the narrowed list.
#[test]
fn a_closed_page_that_disagrees_with_the_count_is_inconsistent() {
    let mut host = Fake::default()
        .with(
            CLOSED_SINCE,
            closed_page(
                Some(3),
                true,
                Some(MARK),
                vec![closed_node(21, &at(1), &at(10), &at(10), &[])],
            ),
        )
        .with(
            CLOSED_SINCE,
            closed_page(
                Some(2),
                false,
                None,
                vec![closed_node(22, &at(2), &at(11), &at(11), &[])],
            ),
        );
    let outcome = reads_lists::closed_since(
        &mut host,
        &filter(None, Vec::new(), Vec::new(), None, None),
        SINCE,
        50,
    );
    assert_eq!(outcome.err(), Some(Outcome::Unread(Unread::Inconsistent)));
}

/// A closed list that ends short of the count every page stands by is
/// the inconsistent word, as on the narrowed list.
#[test]
fn a_closed_list_that_ends_short_of_its_count_is_inconsistent() {
    let mut host = Fake::default();
    for (number, mark) in [(21, Some(MARK)), (22, None)] {
        let nodes = vec![closed_node(number, &at(1), &at(10), &at(10), &[])];
        let page = closed_page(Some(3), mark.is_some(), mark, nodes);
        host = host.with(CLOSED_SINCE, page);
    }
    let outcome = reads_lists::closed_since(
        &mut host,
        &filter(None, Vec::new(), Vec::new(), None, None),
        SINCE,
        50,
    );
    assert_eq!(outcome.err(), Some(Outcome::Unread(Unread::Inconsistent)));
    assert_eq!(host.asked_count(), 2, "both pages are read");
}

/// A page mark that breaks the rule for the word stops the closed
/// walk too, before the ask that would carry it.
#[test]
fn the_closed_walk_refuses_a_bad_mark_before_the_next_ask() {
    let mut host = Fake::default().with(
        CLOSED_SINCE,
        closed_page(
            Some(4),
            true,
            Some("bad mark!"),
            vec![closed_node(21, &at(1), &at(10), &at(10), &[])],
        ),
    );
    let outcome = reads_lists::closed_since(
        &mut host,
        &filter(None, Vec::new(), Vec::new(), None, None),
        SINCE,
        50,
    );
    assert_eq!(outcome.err(), Some(Outcome::Refused(Refusal::Invalid)));
    assert_eq!(host.asked_count(), 1);
}

/// The search string of a filter with no named instance carries no
/// project word and names no repository: no count and no walked page
/// is sent with it, as the other law holds. A mark of no word, and a
/// kind of no word, are no string at all: `None` says what the reads
/// answer as refusals.
#[test]
fn a_string_of_no_project_names_no_repository_and_no_wordless_mark_stands() {
    let asked = filter(None, vec![mark("acme:triage")], Vec::new(), None, None);
    let words = reads_lists::search_words(None, &asked, false, None).expect("the string");
    assert_eq!(
        words, "is:issue label:\"acme:triage\"",
        "no project word stands"
    );
    let nameless = wit::Mark::Unknown;
    let asked = filter(None, vec![nameless.clone()], Vec::new(), None, None);
    assert_eq!(
        reads_lists::search_words(Some(PROJECT), &asked, false, None),
        None
    );
    let asked = filter(None, Vec::new(), vec![nameless], None, None);
    assert_eq!(
        reads_lists::search_words(Some(PROJECT), &asked, false, None),
        None
    );
    let asked = filter(None, Vec::new(), Vec::new(), Some(wit::Kind::Unknown), None);
    assert_eq!(
        reads_lists::search_words(Some(PROJECT), &asked, false, None),
        None,
        "a kind of no word has no word for the string"
    );
    let asked = filter(None, Vec::new(), Vec::new(), None, Some("not-a-number"));
    assert_eq!(
        reads_lists::search_words(Some(PROJECT), &asked, false, None),
        None,
        "a target of no number has no word for the string"
    );
    let long_name = format!("acme:{}", "x".repeat(300));
    let long = vec![mark(&long_name), mark(&long_name)];
    assert_eq!(
        reads_lists::search_words(
            Some(PROJECT),
            &filter(None, long, Vec::new(), None, None),
            false,
            None,
        ),
        None,
        "a string past the rule for the word is no string"
    );
}

/// The real-table law of the walk and the count: every send they make
/// stands under the entry that serves it, judged against the generated
/// table. The search string rides as the one word the adapter may
/// give, of the kind the table names; the size of the page stays the
/// call's word, never given; the cursor rides only where a walk page
/// carries it.
#[test]
fn every_send_of_the_walk_and_the_count_stands_in_the_table() {
    let table = real_table::table();
    let asked = filter(
        Some(true),
        vec![mark("acme:triage")],
        Vec::new(),
        None,
        None,
    );
    let mut host = Fake::default()
        .with(
            SEARCH_ISSUES,
            first_page(true, vec![hit(21, &at(5), &["acme:triage"])]),
        )
        .with(
            SEARCH_ISSUES_PAGE,
            search_page(
                Some(1),
                false,
                None,
                vec![hit(21, &at(5), &["acme:triage"])],
            ),
        );
    reads_lists::recent_took(&mut host, Some(PROJECT), &asked, 5).expect("the walk");
    assert!(
        host.asked_count() >= 2,
        "the front re-read asks beside the pages"
    );
    for (operation, variables) in &host.asked {
        let send = real_table::Send {
            arguments: &[],
            query: &[],
            variables,
        };
        real_table::judge(&table, "tickets.recent", operation, &send)
            .unwrap_or_else(|why| panic!("the walk falls the table law on {operation}: {why}"));
    }
    let mut host = Fake::default().with(SEARCH_COUNT, count_answer(2));
    reads_lists::site_count(&mut host, Some(PROJECT), &asked).expect("the count");
    for (operation, variables) in &host.asked {
        let send = real_table::Send {
            arguments: &[],
            query: &[],
            variables,
        };
        real_table::judge(&table, "tickets.count", operation, &send)
            .unwrap_or_else(|why| panic!("the count falls the table law: {why}"));
    }
}

// The walked marks: the labels of the project, page by page under the
// cursor the last page answered.

/// The page of the walked marks: the whole count the walk pins its
/// pages to, the word that more follows, the mark to continue from,
/// and the labels the page gives.
fn marks_answer(total: Option<u64>, more: bool, cursor: Option<&str>, nodes: Vec<Value>) -> Value {
    json!({"data": {"repository": {"labels": {
        "totalCount": total,
        "pageInfo": {"hasNextPage": more, "endCursor": cursor},
        "nodes": nodes,
    }}}})
}

/// `count` labels from `from`: each with the id it keeps through a
/// rename and a name of the word table, all markable, none twice.
fn mark_nodes(from: u64, count: u64) -> Vec<Value> {
    (from..from + count)
        .map(|i| json!({"id": format!("LA_{i}"), "name": format!("area{i}")}))
        .collect()
}

/// The pages of a planted world of `total` labels, a hundred to a page
/// and the last saying nothing follows: each page stands by the same
/// whole count and hands the next its own mark.
fn planted_pages(total: u64) -> Vec<Value> {
    let pages = total.div_ceil(100);
    (0..pages)
        .map(|page| {
            let last = page + 1 == pages;
            let mark = (!last).then(|| format!("MARK{page}"));
            marks_answer(
                Some(total),
                !last,
                mark.as_deref(),
                mark_nodes(page * 100, (total - page * 100).min(100)),
            )
        })
        .collect()
}

/// The walk of the marks: the first page asks with no cursor of its
/// own, and every page after asks with the cursor the page before
/// answered, that cursor standing as the word the table lets the
/// component give. The whole read is judged by the real table, page
/// by page, beside the served entry that carries it.
#[test]
fn the_marks_walk_asks_with_the_cursor_the_last_page_answered() {
    let mut host = Fake::default()
        .with(
            LABELS_WITH_IDS,
            marks_answer(Some(3), true, Some(MARK), mark_nodes(0, 2)),
        )
        .with(
            LABELS_WITH_IDS,
            marks_answer(Some(3), false, None, mark_nodes(2, 1)),
        );
    let marks = reads_lists::marks_held(&mut host, 50).expect("the three marks");
    assert_eq!(marks.len(), 3, "all three stand, in the site's order");
    assert_eq!(marks[2].id, "LA_2");
    assert!(
        host.variables(0).is_empty(),
        "the first page asks no cursor: {:?}",
        host.variables(0)
    );
    assert_eq!(
        host.variables(1),
        vec![(String::from("cursor"), String::from(MARK))],
        "the second page asks with the cursor the first answered"
    );
    let table = real_table::table();
    for (operation, variables) in &host.asked {
        let send = real_table::Send {
            arguments: &[],
            query: &[],
            variables,
        };
        real_table::judge(&table, "tickets.marks", operation, &send).unwrap_or_else(|why| {
            panic!("the marks walk falls the table law on {operation}: {why}")
        });
    }
}

/// A planted world of more than a page answers whole: the pages stand
/// by the count the first page said, and the walk spends one ask per
/// page of the call's own hundred, no ask more. Ninety labels are one
/// ask, two hundred and fifty three pages, a thousand ten.
#[test]
fn the_marks_walk_answers_the_whole_planted_world_under_the_first_pages_count() {
    let mut host = Fake::default().with(
        LABELS_WITH_IDS,
        marks_answer(Some(90), false, None, mark_nodes(0, 90)),
    );
    let marks = reads_lists::marks_held(&mut host, 200).expect("the ninety");
    assert_eq!(marks.len(), 90);
    assert_eq!(host.asked_count(), 1, "ninety labels are one ask");

    let mut host = Fake::default();
    for page in planted_pages(250) {
        host = host.with(LABELS_WITH_IDS, page);
    }
    let marks = reads_lists::marks_held(&mut host, 300).expect("the two hundred fifty");
    assert_eq!(marks.len(), 250, "the planted world answers whole");
    assert_eq!(host.asked_count(), 3, "two hundred fifty is three pages");

    let mut host = Fake::default();
    for page in planted_pages(1000) {
        host = host.with(LABELS_WITH_IDS, page);
    }
    let marks = reads_lists::marks_held(&mut host, 1000).expect("the thousand");
    assert_eq!(marks.len(), 1000);
    assert_eq!(
        host.asked_count(),
        10,
        "a thousand is ten pages, one ask each"
    );
}

/// A cursor that repeats itself is refused: a page handing on the very
/// mark the walk already read under fails the read the inconsistent
/// word, and no ask goes out under the repeated mark.
#[test]
fn the_marks_walk_refuses_a_cursor_that_repeats_itself() {
    let mut host = Fake::default()
        .with(
            LABELS_WITH_IDS,
            marks_answer(Some(4), true, Some(MARK), mark_nodes(0, 2)),
        )
        .with(
            LABELS_WITH_IDS,
            marks_answer(Some(4), true, Some(MARK), mark_nodes(2, 2)),
        );
    let got = reads_lists::marks_held(&mut host, 50);
    assert_eq!(
        got.err(),
        Some(Outcome::Unread(Unread::Inconsistent)),
        "the repeated mark"
    );
    assert_eq!(
        host.asked_count(),
        2,
        "the repeated mark is never asked under"
    );
}

/// The named page cap bounds the walk: the queue that still says more
/// after the tenth page is the cut word, never read on, and no
/// eleventh page is asked.
#[test]
fn the_named_page_cap_bounds_the_marks_walk() {
    let mut host = Fake::default();
    for page in 0..11 {
        host = host.with(
            LABELS_WITH_IDS,
            marks_answer(
                Some(1100),
                true,
                Some(&format!("MARK{page}")),
                mark_nodes(page * 100, 100),
            ),
        );
    }
    let got = reads_lists::marks_held(&mut host, 2000);
    assert_eq!(
        got.err(),
        Some(Outcome::Unread(Unread::Cut)),
        "the cap cuts"
    );
    assert_eq!(
        host.asked_count(),
        10,
        "the walk turns ten pages and no more"
    );
}

/// The caller's bound cuts the walk: the page whose kept marks pass
/// the bound is the cut word with no page more asked, never a short
/// list handed over.
#[test]
fn the_marks_bound_cuts_the_walk_with_no_further_page() {
    let mut host = Fake::default()
        .with(
            LABELS_WITH_IDS,
            marks_answer(Some(6), true, Some(MARK), mark_nodes(0, 3)),
        )
        .with(
            LABELS_WITH_IDS,
            marks_answer(Some(6), false, None, mark_nodes(3, 3)),
        );
    let got = reads_lists::marks_held(&mut host, 2);
    assert_eq!(
        got.err(),
        Some(Outcome::Unread(Unread::Cut)),
        "the bound cuts"
    );
    assert_eq!(
        host.asked_count(),
        1,
        "the bound cuts before the second ask"
    );
}

/// The moving total asks once more and then answers Inconsistent: a
/// count that moves between two pages starts the walk once more, and
/// a second walk whose count moves too is the inconsistent word.
#[test]
fn a_moving_marks_total_asks_once_more_and_then_answers_inconsistent() {
    let mut host = Fake::default()
        .with(
            LABELS_WITH_IDS,
            marks_answer(Some(4), true, Some(MARK), mark_nodes(0, 2)),
        )
        .with(
            LABELS_WITH_IDS,
            marks_answer(Some(5), true, Some(MARK), mark_nodes(2, 2)),
        )
        .with(
            LABELS_WITH_IDS,
            marks_answer(Some(4), true, Some(MARK), mark_nodes(0, 2)),
        )
        .with(
            LABELS_WITH_IDS,
            marks_answer(Some(5), true, Some("MARK2"), mark_nodes(2, 2)),
        );
    let got = reads_lists::marks_held(&mut host, 50);
    assert_eq!(
        got.err(),
        Some(Outcome::Unread(Unread::Inconsistent)),
        "a second moving count"
    );
    assert_eq!(
        host.asked_count(),
        4,
        "the walk turned twice, two pages each"
    );
}

/// The moving total that stands on the second walk answers whole: the
/// count asked once more, and the world that stands by one count the
/// second time reads as the whole list it is.
#[test]
fn a_moving_marks_total_that_stands_on_the_second_walk_answers_whole() {
    let mut host = Fake::default()
        .with(
            LABELS_WITH_IDS,
            marks_answer(Some(3), true, Some(MARK), mark_nodes(0, 2)),
        )
        .with(
            LABELS_WITH_IDS,
            marks_answer(Some(9), true, Some(MARK), mark_nodes(2, 1)),
        )
        .with(
            LABELS_WITH_IDS,
            marks_answer(Some(3), true, Some(MARK), mark_nodes(0, 2)),
        )
        .with(
            LABELS_WITH_IDS,
            marks_answer(Some(3), false, None, mark_nodes(2, 1)),
        );
    let marks = reads_lists::marks_held(&mut host, 50).expect("the whole list");
    assert_eq!(marks.len(), 3, "the second walk answers whole");
    assert_eq!(
        host.asked_count(),
        4,
        "the drift cost the two asks it started again"
    );
}

/// A mark or an id answered twice is no answer, across the pages as
/// within one: the walk holds each id and each mark's name to once.
#[test]
fn a_mark_or_an_id_answered_twice_across_the_marks_pages_is_inconsistent() {
    let mut host = Fake::default()
        .with(
            LABELS_WITH_IDS,
            marks_answer(Some(4), true, Some(MARK), mark_nodes(0, 2)),
        )
        .with(
            LABELS_WITH_IDS,
            marks_answer(
                Some(4),
                false,
                None,
                vec![
                    json!({"id": "LA_1", "name": "area1"}),
                    json!({"id": "LA_9", "name": "area9"}),
                ],
            ),
        );
    let got = reads_lists::marks_held(&mut host, 50);
    assert_eq!(
        got.err(),
        Some(Outcome::Unread(Unread::Inconsistent)),
        "the id the first page already gave"
    );
    let same_name = marks_answer(Some(4), true, Some(MARK), mark_nodes(0, 2));
    let mut host = Fake::default().with(LABELS_WITH_IDS, same_name).with(
        LABELS_WITH_IDS,
        marks_answer(
            Some(4),
            false,
            None,
            vec![
                json!({"id": "LA_8", "name": "area1"}),
                json!({"id": "LA_9", "name": "area9"}),
            ],
        ),
    );
    let got = reads_lists::marks_held(&mut host, 50);
    assert_eq!(
        got.err(),
        Some(Outcome::Unread(Unread::Inconsistent)),
        "the name the first page already gave"
    );
}

/// A marks page that says more follows and names no mark to read
/// under is the cut word with nothing asked: the walk cannot stand,
/// nor say what stands past the page.
#[test]
fn a_marks_page_that_says_more_with_no_mark_to_read_under_is_cut() {
    let mut host = Fake::default().with(
        LABELS_WITH_IDS,
        marks_answer(Some(200), true, None, mark_nodes(0, 100)),
    );
    let got = reads_lists::marks_held(&mut host, 300);
    assert_eq!(
        got.err(),
        Some(Outcome::Unread(Unread::Cut)),
        "no mark to read under"
    );
    assert_eq!(host.asked_count(), 1);
}

/// A page mark that breaks the rule for the word is the ports'
/// `Refused(Invalid)` before the ask that would carry it, with no
/// further request: a text this component never wrote is no cursor.
#[test]
fn the_marks_walk_refuses_a_page_mark_that_breaks_the_rule_before_the_next_ask() {
    let mut host = Fake::default()
        .with(
            LABELS_WITH_IDS,
            marks_answer(Some(4), true, Some("no such mark!"), mark_nodes(0, 2)),
        )
        .with(
            LABELS_WITH_IDS,
            marks_answer(Some(4), false, None, mark_nodes(2, 2)),
        );
    let got = reads_lists::marks_held(&mut host, 50);
    assert_eq!(
        got.err(),
        Some(Outcome::Refused(Refusal::Invalid)),
        "no such mark"
    );
    assert_eq!(
        host.asked_count(),
        1,
        "the bad mark stops the walk before the ask"
    );
}

/// The real-table law of the marked roads: the one label the marked
/// walks send stands as the adapter word of the generated table, of the
/// scalar kind the table names, on the cursor pages alike, with no
/// argument word of the component's among the variables; the plain twin
/// stands with no label word at all. A send that names a second name,
/// or an empty word, falls the judge by its name.
#[test]
fn the_label_send_of_the_walked_reads_stands_in_the_table() {
    let table = real_table::table();
    let asked = filter(Some(false), vec![running()], vec![], None, None);
    let mut host = list_pages();
    reads_lists::narrowed_list(&mut host, &asked, 50).expect("the walked list");
    assert_eq!(
        host.operations(),
        vec![ISSUE_LIST_MARKED; 2],
        "the marked twin rides the walk"
    );
    for (operation, words) in &host.asked {
        let why = judge_send(&table, "tickets.list", operation, words);
        assert!(why.is_ok(), "{operation} label send: {why:?}");
    }
    let n = |num: u64, marks: &[&str]| closed_node(num, &at(1), &at(10), &at(10), marks);
    let page = || closed_page(Some(1), false, None, vec![n(21, &RUNNED)]);
    let mut host = Fake::default()
        .with(CLOSED_SINCE, page())
        .with(CLOSED_SINCE_MARKED, page());
    reads_lists::closed_since(&mut host, &asked, SINCE, 50).expect("the closed list");
    assert_eq!(
        host.operations(),
        vec![CLOSED_SINCE_MARKED],
        "the marked twin rides the closed walk"
    );
    for (operation, words) in &host.asked {
        let why = judge_send(&table, "tickets.closed_since", operation, words);
        assert!(why.is_ok(), "{operation} label send: {why:?}");
    }
    // The plain twin, asked when no single name stands, with no label
    // word of its own.
    let node = node(21, "CLOSED", &at(1), &at(10), &RUNNED);
    let mut host = Fake::default().with(ISSUE_LIST, list_page(Some(1), false, None, vec![node]));
    reads_lists::narrowed_list(&mut host, &filter(None, vec![], vec![], None, None), 50)
        .expect("the plain list");
    assert_eq!(
        host.operations(),
        vec![ISSUE_LIST],
        "the plain twin rides where no name stands"
    );
    for (operation, words) in &host.asked {
        let why = judge_send(&table, "tickets.list", operation, words);
        assert!(why.is_ok(), "{operation} plain send: {why:?}");
    }
    let two = format!("{RUNNING},{SHIPPED}");
    for bad in [two.as_str(), ""] {
        let variables = vec![("label".to_string(), bad.to_string())];
        let why = judge_send(&table, "tickets.list", ISSUE_LIST_MARKED, &variables)
            .expect_err("a second name and the empty word are no label word");
        assert!(why.contains("label"), "{bad:?}: falls by name: {why}");
    }
}
