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

use github_adapter::bindings::exports::tehas::adapter::site as wit;
use github_adapter::reads_lists::{
    self, CLOSED_SINCE, ISSUE_LIST, SEARCH_COUNT, SEARCH_ISSUES, SEARCH_ISSUES_PAGE,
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
        "totalCount": total,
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

/// Past the ten-page cap it is the cut word, never a short list.
#[test]
fn the_walk_past_the_tenth_page_is_cut() {
    let mut host = Fake::default();
    for page in 0..10u64 {
        host = host.with(
            ISSUE_LIST,
            list_page(
                Some(11),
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
    assert_eq!(
        host.asked_count(),
        10,
        "the cap holds the walk to ten pages"
    );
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
/// never asked away and never lost on a later page.
#[test]
fn the_walk_keeps_the_filter_from_every_page_it_read() {
    let mut page_one = node(21, "OPEN", &at(1), &at(2), &["acme:triage"]);
    page_one["issueType"] = json!({ "name": "Story" });
    let mut both = node(22, "OPEN", &at(2), &at(3), &["acme:triage", "acme:ready"]);
    both["issueType"] = json!({ "name": "Bug" });
    let mut last = node(23, "OPEN", &at(3), &at(4), &["acme:triage", "acme:ready"]);
    last["issueType"] = json!({ "name": "Bug" });
    let mut host = Fake::default()
        .with(
            ISSUE_LIST,
            list_page(Some(3), true, Some(MARK), vec![page_one]),
        )
        .with(
            ISSUE_LIST,
            list_page(Some(3), false, None, vec![both, last]),
        );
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
                Some(3),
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
            format!("repo:{PROJECT} is:issue is:open label:acme:triage label:acme:ready type:Bug")
        )],
        "every mark repeats the mark's own qualifier word"
    );
    assert_eq!(host.operations(), [SEARCH_COUNT]);
}

/// The any-of string joins its values with commas inside one
/// qualifier word: never a second word, never a boolean word.
#[test]
fn the_any_of_string_joins_its_marks_in_one_qualifier_word() {
    let mut host = Fake::default().with(SEARCH_COUNT, count_answer(0));
    let asked = filter(
        Some(false),
        Vec::new(),
        vec![mark("acme:one"), mark("acme:two")],
        None,
        Some("3"),
    );
    reads_lists::site_count(&mut host, Some(PROJECT), &asked).expect("the count");
    assert_eq!(
        host.variables(0),
        vec![(
            "q".to_string(),
            format!("repo:{PROJECT} is:issue is:closed label:acme:one,acme:two milestone:3")
        )],
        "any of several joins inside one qualifier word"
    );
}

/// Every string sent carries the repository qualifier of the host's
/// instance words, first and whole: it is the first word of the string
/// and no other word names a repository, because no mark, kind or
/// target word may widen it or stand in its place. A mark or a kind of
/// more than one word, and a read while the host names no instance,
/// are refused before any request.
#[test]
fn every_string_sent_carries_the_repository_qualifier_first_and_whole() {
    let mut host = Fake::default().with(SEARCH_COUNT, count_answer(4));
    let wide = filter(None, vec![mark("two words")], Vec::new(), None, None);
    let outcome = reads_lists::site_count(&mut host, Some(PROJECT), &wide);
    assert_eq!(outcome.err(), Some(Outcome::Refused(Refusal::Unsupported)));
    assert_eq!(
        host.asked_count(),
        0,
        "a mark word of two words asks nothing"
    );

    let mut host = Fake::default().with(SEARCH_COUNT, count_answer(4));
    let wide_any = filter(None, Vec::new(), vec![mark("two words")], None, None);
    let outcome = reads_lists::site_count(&mut host, Some(PROJECT), &wide_any);
    assert_eq!(outcome.err(), Some(Outcome::Refused(Refusal::Unsupported)));
    assert_eq!(
        host.asked_count(),
        0,
        "an any-of word of two words asks nothing"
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
        .variables(1)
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
    let words = reads_lists::search_words(None, &asked, false).expect("the string");
    assert_eq!(
        words, "is:issue label:acme:triage",
        "no project word stands"
    );
    let nameless = wit::Mark::Unknown;
    let asked = filter(None, vec![nameless.clone()], Vec::new(), None, None);
    assert_eq!(
        reads_lists::search_words(Some(PROJECT), &asked, false),
        None
    );
    let asked = filter(None, Vec::new(), vec![nameless], None, None);
    assert_eq!(
        reads_lists::search_words(Some(PROJECT), &asked, false),
        None
    );
    let asked = filter(None, Vec::new(), Vec::new(), Some(wit::Kind::Unknown), None);
    assert_eq!(
        reads_lists::search_words(Some(PROJECT), &asked, false),
        None,
        "a kind of no word has no word for the string"
    );
    let asked = filter(None, Vec::new(), Vec::new(), None, Some("not-a-number"));
    assert_eq!(
        reads_lists::search_words(Some(PROJECT), &asked, false),
        None,
        "a target of no number has no word for the string"
    );
    let long_name = format!("acme:{}", "x".repeat(300));
    let long = vec![mark(&long_name), mark(&long_name)];
    assert_eq!(
        reads_lists::search_words(
            Some(PROJECT),
            &filter(None, long, Vec::new(), None, None),
            false
        ),
        None,
        "a string past the rule for the word is no string"
    );
}
