//! The laws of the changes walk (`src/reads_changes.rs`): the pulls
//! list of a project followed page by page under the component's own
//! cursor. Each law drives the walk over a fake `Ask` keyed by
//! operation name, which answers from its queue and keeps what it was
//! asked, every variable named: the first page is asked with no word
//! of its own and the next under the `after` cursor the last page
//! answered. The walked connection stands by one count: the count of
//! every page is the count of the walk, a page standing by another is
//! the inconsistent word, as a change number answered twice, as the
//! same cursor twice; the walk ends where its count is met, and a list
//! that never meets it is inconsistent too. A merge or update stamp
//! ends the walk at the first change older than it. Past the ten pages
//! the read is the cut word, as the list outgrowing the bound mid-walk
//! is, with no page more asked. A page saying more with nothing to say,
//! or with no cursor to continue from, is no answer the document gives,
//! as a page giving more nodes than its `first`, as a node that reads
//! whole as no change, as an answer whose data says errors; a cursor of
//! no rule is refused before the ask that would carry it, and the walk
//! carries no further word than that one.

use std::collections::{BTreeMap, VecDeque};

use github_adapter::bindings::exports::tehas::adapter::site as wit;
use github_adapter::bindings::tehas::adapter::outcome as world;
use github_adapter::reads_changes::{self, PageReader, PULLS_LIST, PULLS_LIST_VIEWER};
use github_adapter::reads_rest::issue::{Answered, Ask};
use github_adapter::routes::Call;
use serde_json::{json, Value};
use tehas_ports::{Outcome, Refusal, Unread};

/// The operations asked, with the variables each call named.
type Asked = (String, Vec<(String, String)>);

/// The project the walk asks of.
const PROJECT: &str = "acme/widget";
/// The stable id of that project, the one the pages answer.
const HERE: u64 = 7;
/// The stable id of another project, no answer of this walk.
const ELSEWHERE: u64 = 8;
/// The database id of the account asking, the viewer's own.
const MINE: u64 = 101;
/// The database id of another account.
const THEIRS: u64 = 102;
/// A page cursor of the site's own alphabet, one the rule takes.
const MARK: &str = "Y3Vyc29yLW9uZQ";

/// The fake host keyed by operation name: each operation answers from
/// its own queue in turn, the last answer again past it, and an
/// operation with no queue is a refusal no walk stands for.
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

/// A filter that narrows nothing: the site's own list, whole.
fn any_filter() -> wit::ChangeFilter {
    wit::ChangeFilter {
        states: world::ChangeStates::All,
        author: None,
        head: None,
        carrying: Vec::new(),
        closing: Vec::new(),
        merged_since: None,
        updated_since: None,
        numbers: Vec::new(),
        bodies: false,
    }
}

/// A filter of an update time alone: the list comes newest-edits first
/// and the walk stops at the first change older than the stamp.
fn updated_since(stamp: i64) -> wit::ChangeFilter {
    wit::ChangeFilter {
        updated_since: Some(stamp),
        ..any_filter()
    }
}

/// The seconds the walk stands at, days apart.
fn day(one: u64) -> i64 {
    1_767_225_600 + (one as i64) * 86_400
}

/// The same second as the site writes it, the word the nodes carry.
fn stamp(one: u64) -> String {
    let seconds = day(one);
    let days = (seconds - 1_767_225_600) / 86_400;
    format!("2026-01-{:02}T12:00:00Z", days + 1)
}

/// One page of the walked list: the count it stands by, the page
/// words, the project it answers, and the nodes.
fn page_of(total: u64, more: bool, cursor: Option<&str>, nodes: Vec<Value>) -> Value {
    page_under(HERE, total, more, cursor, nodes, None)
}

/// The same beside the account asking, of the project named.
fn page_under(
    here: u64,
    total: u64,
    more: bool,
    cursor: Option<&str>,
    nodes: Vec<Value>,
    viewer: Option<u64>,
) -> Value {
    json!({
        "data": {
            "repository": {
                "databaseId": here,
                "pullRequests": {
                    "totalCount": total,
                    "pageInfo": { "hasNextPage": more, "endCursor": cursor },
                    "nodes": nodes,
                },
            },
            "viewer": viewer.map(|id| json!({ "databaseId": id })),
        }
    })
}

/// One change node of a page: open, authored by `author`, updated at
/// the `updated`-th day of the walk's calendar.
fn node(number: u64, author: Option<u64>, updated: u64) -> Value {
    json!({
        "number": number,
        "title": format!("Change {number}"),
        "url": format!("https://github.com/{PROJECT}/pull/{number}"),
        "state": "OPEN",
        "isDraft": false,
        "isCrossRepository": false,
        "headRefName": format!("feature/issue-{number}"),
        "headRefOid": "0123456789abcdef0123456789abcdef01234567",
        "baseRefName": "main",
        "baseRefOid": "a0a0a0a0a0a0a0a0a0a0a0a0a0a0a0a0a0a0a0a0",
        "mergeable": "MERGEABLE",
        "mergeStateStatus": "CLEAN",
        "createdAt": stamp(0),
        "updatedAt": stamp(updated),
        "lastEditedAt": null,
        "mergedAt": null,
        "closedAt": null,
        "additions": 1,
        "deletions": 0,
        "changedFiles": 1,
        "author": author.map(|id| json!({ "__typename": "User", "login": format!("u{id}"), "databaseId": id })),
        "editor": null,
        "mergedBy": null,
        "mergeCommit": null,
        "renames": { "nodes": [] },
        "labels": { "totalCount": 0, "nodes": [] },
        "closingIssuesReferences": { "totalCount": 0, "nodes": [] },
    })
}

/// The numbers of the kept changes, as the walk hands them back.
fn numbers(changes: &[wit::ChangeDigest]) -> Vec<&str> {
    changes.iter().map(|change| change.no.as_str()).collect()
}

/// The walk over the fake, keeping every change of every page.
fn walked(
    host: &mut Fake,
    filter: &wit::ChangeFilter,
    me: bool,
    bound: u32,
    read: PageReader,
) -> Result<Vec<wit::ChangeDigest>, Outcome> {
    reads_changes::changes(
        host,
        PULLS_LIST,
        filter,
        me,
        bound,
        read,
        &mut |_viewer, _change| true,
    )
}

/// The walk turns its pages on the cursor the last page answered: the
/// first is asked with no word of its own, the next under `after`, and
/// the keeps come back in the order of their numbers.
#[test]
fn the_walk_turns_the_pages_on_the_cursor_the_last_page_answered() {
    let mut host = Fake::default()
        .with(
            PULLS_LIST,
            page_of(
                3,
                true,
                Some(MARK),
                vec![node(1, None, 1), node(2, None, 1)],
            ),
        )
        .with(PULLS_LIST, page_of(3, false, None, vec![node(3, None, 1)]));
    let got = walked(&mut host, &any_filter(), false, 100, reads_changes::page).expect("the walk");
    assert_eq!(numbers(&got), ["1", "2", "3"]);
    assert_eq!(host.operations(), [PULLS_LIST, PULLS_LIST]);
    assert!(
        host.variables(0).is_empty(),
        "the first page asks no word of its own"
    );
    assert_eq!(
        host.variables(1),
        vec![("after".to_string(), MARK.to_string())],
        "the next page rides the cursor the last answered"
    );
}

/// An edit of a change, and a new title of it, whose account the site no
/// longer names is told as the ghost's, in the second the change was opened
/// too: neither looks like a change that was never edited.
#[test]
fn an_edit_of_a_change_by_an_account_that_is_gone_is_the_ghosts() {
    let mut edited = node(1, None, 1);
    edited["lastEditedAt"] = stamp(0).into();
    let mut renamed = node(2, None, 1);
    renamed["renames"]["nodes"] = json!([{ "createdAt": stamp(0), "actor": null }]);
    let never = node(3, None, 1);
    let nodes = vec![edited, renamed, never].into_iter().map(|mut node| {
        node["body"] = "".into();
        node
    });
    let answer = page_of(3, false, None, nodes.collect());
    for read in [reads_changes::page, reads_changes::page_bodies] {
        let mut host = Fake::default().with(PULLS_LIST, answer.clone());
        let got = walked(&mut host, &any_filter(), false, 100, read).expect("the walk");
        for change in &got[..2] {
            let editor = change.editor.as_ref().expect("the ghost, never no one");
            assert_eq!((editor.login.as_str(), &editor.id), ("ghost", &None));
            assert_eq!(change.edited, Some(change.created));
        }
        assert!(got[2].edited.is_none() && got[2].editor.is_none());
    }
}

/// A change whose text was edited and whose title was changed in the same
/// second is told with the account of the edit; a title changed later is
/// the last edit.
#[test]
fn a_title_changed_in_the_second_of_an_edit_leaves_the_edit_its_editor() {
    let account =
        |id: u64| json!({ "__typename": "User", "login": format!("u{id}"), "databaseId": id });
    let edited = |number, renamed| {
        let mut change = node(number, None, renamed);
        change["body"] = "".into();
        change["lastEditedAt"] = stamp(1).into();
        change["editor"] = account(41);
        change["renames"]["nodes"] = json!([{ "createdAt": stamp(renamed), "actor": account(42) }]);
        change
    };
    let answer = page_of(2, false, None, vec![edited(1, 1), edited(2, 2)]);
    for read in [reads_changes::page, reads_changes::page_bodies] {
        let mut host = Fake::default().with(PULLS_LIST, answer.clone());
        let got = walked(&mut host, &any_filter(), false, 100, read).expect("the walk");
        for (change, by) in got.iter().zip(["41", "42"]) {
            let editor = change.editor.as_ref().expect("an editor");
            assert_eq!(editor.id.as_deref(), Some(by));
            assert_eq!(change.edited, Some(change.updated));
        }
    }
}

/// The walk of one page that meets its count asks once.
#[test]
fn the_walk_of_a_whole_list_asks_one_page() {
    let mut host = Fake::default().with(
        PULLS_LIST,
        page_of(
            3,
            false,
            None,
            vec![node(1, None, 1), node(2, None, 1), node(3, None, 1)],
        ),
    );
    let got = walked(&mut host, &any_filter(), false, 100, reads_changes::page).expect("the walk");
    assert_eq!(numbers(&got), ["1", "2", "3"]);
    assert_eq!(host.asked_count(), 1, "the count is met on the first page");
}

/// A page standing by another count than the walk reads is no answer
/// of one connection.
#[test]
fn a_page_standing_by_another_count_is_inconsistent() {
    let mut host = Fake::default()
        .with(
            PULLS_LIST,
            page_of(4, true, Some(MARK), vec![node(1, None, 1)]),
        )
        .with(PULLS_LIST, page_of(3, false, None, vec![node(2, None, 1)]));
    let got = walked(&mut host, &any_filter(), false, 100, reads_changes::page);
    assert!(unread(&got, Unread::Inconsistent), "{got:?}");
    assert_eq!(host.asked_count(), 2);
}

/// A change the pages answer twice is no answer of one walk.
#[test]
fn a_change_answered_on_two_pages_is_inconsistent() {
    let mut host = Fake::default()
        .with(
            PULLS_LIST,
            page_of(
                3,
                true,
                Some(MARK),
                vec![node(1, None, 1), node(2, None, 1)],
            ),
        )
        .with(
            PULLS_LIST,
            page_of(3, false, None, vec![node(2, None, 1), node(3, None, 1)]),
        );
    let got = walked(&mut host, &any_filter(), false, 100, reads_changes::page);
    assert!(unread(&got, Unread::Inconsistent), "{got:?}");
    assert_eq!(host.asked_count(), 2);
}

/// The walk ends where its count is met: a last page that leaves
/// changes of the count unread never met it.
#[test]
fn a_list_that_never_meets_its_count_is_inconsistent() {
    let mut host = Fake::default().with(
        PULLS_LIST,
        page_of(3, false, None, vec![node(1, None, 1), node(2, None, 1)]),
    );
    let got = walked(&mut host, &any_filter(), false, 100, reads_changes::page);
    assert!(unread(&got, Unread::Inconsistent), "{got:?}");
    assert_eq!(host.asked_count(), 1);
}

/// A page that says more follows and holds no change says so of
/// nothing: the site's word against its own page.
#[test]
fn a_page_that_says_more_with_nothing_to_say_is_inconsistent() {
    let mut host = Fake::default().with(PULLS_LIST, page_of(2, true, Some(MARK), Vec::new()));
    let got = walked(&mut host, &any_filter(), false, 100, reads_changes::page);
    assert!(unread(&got, Unread::Inconsistent), "{got:?}");
    assert_eq!(host.asked_count(), 1, "no second page is asked");
}

/// A page that says more follows and names no cursor to continue from
/// is no answer the document gives.
#[test]
fn a_page_that_says_more_and_names_no_cursor_is_malformed() {
    let mut host = Fake::default().with(PULLS_LIST, page_of(3, true, None, vec![node(1, None, 1)]));
    let got = walked(&mut host, &any_filter(), false, 100, reads_changes::page);
    assert!(unread(&got, Unread::Malformed), "{got:?}");
    assert_eq!(host.asked_count(), 1);
}

/// The same cursor twice walks the same page again.
#[test]
fn the_same_cursor_twice_is_inconsistent() {
    let mut host = Fake::default()
        .with(
            PULLS_LIST,
            page_of(3, true, Some(MARK), vec![node(1, None, 1)]),
        )
        .with(
            PULLS_LIST,
            page_of(3, true, Some(MARK), vec![node(2, None, 1)]),
        );
    let got = walked(&mut host, &any_filter(), false, 100, reads_changes::page);
    assert!(unread(&got, Unread::Inconsistent), "{got:?}");
    assert_eq!(
        host.asked_count(),
        2,
        "the repeat cursor is caught before a third ask"
    );
}

/// A cursor that breaks the mapping's rule for the word is refused
/// before the ask that would carry it, with no further request.
#[test]
fn a_cursor_of_no_rule_is_refused_before_the_ask_that_would_carry_it() {
    let mut host = Fake::default().with(
        PULLS_LIST,
        page_of(3, true, Some("not a cursor!"), vec![node(1, None, 1)]),
    );
    let got = walked(&mut host, &any_filter(), false, 100, reads_changes::page);
    assert!(
        matches!(got, Err(Outcome::Refused(Refusal::Invalid))),
        "{got:?}"
    );
    assert_eq!(host.asked_count(), 1);
}

/// Past the ten pages one walk turns, the list is cut, never read on.
#[test]
fn past_ten_pages_the_walk_is_cut() {
    let mut host = Fake::default();
    for page in 0..10u64 {
        host = host.with(
            PULLS_LIST,
            page_of(
                100,
                true,
                Some(&format!("cursor-{page}")),
                vec![node(page + 1, None, 1)],
            ),
        );
    }
    let got = walked(&mut host, &any_filter(), false, 100, reads_changes::page);
    assert!(unread(&got, Unread::Cut), "{got:?}");
    assert_eq!(host.asked_count(), 10, "the cap asks no eleventh page");
}

/// The list that outgrows the caller's bound mid-walk is cut, with no
/// page more asked.
#[test]
fn a_list_that_outgrows_the_bound_is_cut_mid_walk() {
    let mut host = Fake::default().with(
        PULLS_LIST,
        page_of(
            3,
            false,
            None,
            vec![node(1, None, 1), node(2, None, 1), node(3, None, 1)],
        ),
    );
    let got = walked(&mut host, &any_filter(), false, 2, reads_changes::page);
    assert!(unread(&got, Unread::Cut), "{got:?}");
    assert_eq!(host.asked_count(), 1);
}

/// A merge or update stamp asks the list newest-edits first and ends
/// the walk at the first change older than it: the pages behind the
/// stamp hold nothing the filter can take, though the last page read
/// still says more follows.
#[test]
fn a_time_filter_stops_at_the_first_change_older_than_its_stamp() {
    let mut host = Fake::default().with(
        PULLS_LIST,
        page_of(
            9,
            true,
            Some(MARK),
            vec![
                node(5, None, 3),
                node(4, None, 2),
                node(3, None, 1),
                node(2, None, 1),
            ],
        ),
    );
    let filter = updated_since(day(2));
    let got = reads_changes::changes(
        &mut host,
        PULLS_LIST,
        &filter,
        false,
        100,
        reads_changes::page,
        &mut |viewer, change| {
            viewer.is_none() && filter.updated_since.is_none_or(|s| change.updated >= s)
        },
    )
    .expect("the walk stops at the stamp");
    assert_eq!(numbers(&got), ["4", "5"]);
    assert_eq!(
        host.asked_count(),
        1,
        "the stamp ends the walk, page word and all"
    );
}

/// The handle's own author asks the document beside the viewer: a page
/// that names no asking account is no answer of that document.
#[test]
fn the_handle_asks_the_viewer_and_a_page_naming_none_is_malformed() {
    let mut host = Fake::default().with(
        PULLS_LIST,
        page_of(1, false, None, vec![node(1, Some(MINE), 1)]),
    );
    let got = walked(&mut host, &any_filter(), true, 100, reads_changes::page);
    assert!(unread(&got, Unread::Malformed), "{got:?}");
    assert_eq!(host.asked_count(), 1);
}

/// Every change of the handle's own is the asking account the page
/// names: the take is asked of the viewer the first page gave, and the
/// keeps of both pages come back in the order of their numbers.
#[test]
fn the_handle_holds_its_own_to_the_viewer_the_pages_name() {
    let mut host = Fake::default()
        .with(
            PULLS_LIST_VIEWER,
            page_under(
                HERE,
                4,
                true,
                Some(MARK),
                vec![node(2, Some(MINE), 1), node(1, Some(THEIRS), 1)],
                Some(MINE),
            ),
        )
        .with(
            PULLS_LIST_VIEWER,
            page_under(
                HERE,
                4,
                false,
                None,
                vec![node(4, Some(MINE), 1), node(3, Some(THEIRS), 1)],
                Some(MINE),
            ),
        );
    let mut seen_viewer: Vec<Option<String>> = Vec::new();
    let got = reads_changes::changes(
        &mut host,
        PULLS_LIST_VIEWER,
        &any_filter(),
        true,
        100,
        reads_changes::page,
        &mut |viewer, change| {
            seen_viewer.push(viewer.map(str::to_string));
            change.author.as_ref().and_then(|a| a.id.as_deref()) == Some(&MINE.to_string())
        },
    )
    .expect("the handle's own");
    assert_eq!(numbers(&got), ["2", "4"]);
    assert!(
        seen_viewer.iter().all(|v| v.as_deref() == Some("101")),
        "{seen_viewer:?}: the take was not asked of the viewer"
    );
    assert_eq!(host.operations(), [PULLS_LIST_VIEWER, PULLS_LIST_VIEWER]);
}

/// A page of another project than the walk reads is no answer of this
/// one.
#[test]
fn a_page_of_another_project_is_inconsistent() {
    let mut host = Fake::default()
        .with(
            PULLS_LIST,
            page_of(2, true, Some(MARK), vec![node(1, None, 1)]),
        )
        .with(
            PULLS_LIST,
            page_under(ELSEWHERE, 2, false, None, vec![node(2, None, 1)], None),
        );
    let got = walked(&mut host, &any_filter(), false, 100, reads_changes::page);
    assert!(unread(&got, Unread::Inconsistent), "{got:?}");
    assert_eq!(host.asked_count(), 2);
}

/// The keeps come back in the order of their numbers, whatever order
/// the site's pages give them in.
#[test]
fn the_keeps_come_in_the_order_of_their_numbers() {
    let mut host = Fake::default().with(
        PULLS_LIST,
        page_of(
            3,
            false,
            None,
            vec![node(3, None, 1), node(1, None, 1), node(2, None, 1)],
        ),
    );
    let got = walked(&mut host, &any_filter(), false, 100, reads_changes::page).expect("the walk");
    assert_eq!(numbers(&got), ["1", "2", "3"]);
}

/// The walk hands the caller the whole say of the list: what the take
/// keeps of every page is all that comes back, and the walk still
/// reads to the count.
#[test]
fn what_the_take_keeps_is_all_that_comes_back() {
    let mut host = Fake::default().with(
        PULLS_LIST,
        page_of(
            3,
            false,
            None,
            vec![node(1, None, 1), node(2, None, 1), node(3, None, 1)],
        ),
    );
    let got = reads_changes::changes(
        &mut host,
        PULLS_LIST,
        &any_filter(),
        false,
        100,
        reads_changes::page,
        &mut |_viewer, change| change.no == "2",
    )
    .expect("the kept one");
    assert_eq!(numbers(&got), ["2"]);
    assert_eq!(host.asked_count(), 1);
}

/// An answer whose data says errors is no answer at all.
#[test]
fn an_answer_that_says_errors_is_malformed() {
    let mut host = Fake::default();
    host.answer(
        PULLS_LIST,
        Ok(answered(
            serde_json::to_vec(&json!({ "errors": [{ "message": "something" }] })).unwrap(),
        )),
    );
    let got = walked(&mut host, &any_filter(), false, 100, reads_changes::page);
    assert!(unread(&got, Unread::Malformed), "{got:?}");
    assert_eq!(host.asked_count(), 1);
}

/// A node that reads whole as no change is no answer the document
/// gives.
#[test]
fn a_node_that_reads_as_no_change_is_malformed() {
    let mut broken = node(1, None, 1);
    broken.as_object_mut().expect("the node").remove("title");
    let mut host = Fake::default().with(PULLS_LIST, page_of(1, false, None, vec![broken]));
    let got = walked(&mut host, &any_filter(), false, 100, reads_changes::page);
    assert!(unread(&got, Unread::Malformed), "{got:?}");
}

/// More nodes than the document's `first` is no answer the document
/// can give.
#[test]
fn more_nodes_than_the_page_holds_is_malformed() {
    let nodes: Vec<Value> = (1..=101u64).map(|n| node(n, None, 1)).collect();
    let mut host = Fake::default().with(PULLS_LIST, page_of(101, false, None, nodes));
    let got = walked(&mut host, &any_filter(), false, 200, reads_changes::page);
    assert!(unread(&got, Unread::Malformed), "{got:?}");
}

/// The Bodies reader takes each node its body: a node the Bodies
/// document holds no body for is no answer of that document.
#[test]
fn the_bodies_reader_asks_each_node_its_body() {
    let mut with_body = node(1, None, 1);
    with_body["body"] = json!("the text of the change");
    let mut host = Fake::default().with(PULLS_LIST, page_of(1, false, None, vec![with_body]));
    let got = walked(
        &mut host,
        &any_filter(),
        false,
        100,
        reads_changes::page_bodies,
    )
    .expect("the bodies page reads");
    assert_eq!(numbers(&got), ["1"]);
    assert_eq!(got[0].body.as_deref(), Some("the text of the change"));

    let mut host =
        Fake::default().with(PULLS_LIST, page_of(1, false, None, vec![node(1, None, 1)]));
    let got = walked(
        &mut host,
        &any_filter(),
        false,
        100,
        reads_changes::page_bodies,
    );
    assert!(unread(&got, Unread::Malformed), "{got:?}");
}

/// A page that fails is the answer: no further page is asked past the
/// failed one.
#[test]
fn a_failing_page_is_the_answer_and_no_further_page_is_asked() {
    let mut host = Fake::default();
    host.answer(PULLS_LIST, Err(Outcome::Refused(Refusal::Unsupported)));
    host.answer(
        PULLS_LIST,
        Ok(answered(
            serde_json::to_vec(&page_of(3, false, None, vec![node(2, None, 1)])).unwrap(),
        )),
    );
    let got = walked(&mut host, &any_filter(), false, 100, reads_changes::page);
    assert!(
        matches!(got, Err(Outcome::Refused(Refusal::Unsupported))),
        "{got:?}"
    );
    assert_eq!(host.asked_count(), 1);
}

/// Whether the answer is the ports' `Unread` of this word.
fn unread<V: std::fmt::Debug>(got: &Result<V, Outcome>, word: Unread) -> bool {
    matches!(got, Err(Outcome::Unread(w)) if *w == word)
}
