//! The laws of the three deltas (`src/reads_delta.rs`): the cursor's
//! place and mark, the take with its oldest-first rule, and the three
//! reads driven over recorded answers through the readers, in the style
//! of the other reads law files. The fake transport is keyed by
//! operation name as the others key theirs; the three faults of
//! tehas-factory#5006 each have their law on a recorded answer in the
//! site's real shape: a comment is matched to its change by the issue
//! link the list actually carries, a change made between the two reads
//! with a newer comment behind it is not skipped, and a read with no
//! cursor applies the page cap before it reads every page. The
//! recordings of `tests/recorded/reads_delta` are each named in its
//! PROVENANCE; the pages a law counts out by hand it builds here, in
//! the same shapes.

use std::collections::{BTreeMap, VecDeque};
use std::path::Path;

use github_adapter::bindings::exports::tehas::adapter::site as wit;
use github_adapter::bindings::tehas::adapter::outcome::{RefBlueprintNo, RefTicketKey};
use github_adapter::reads_delta::{self, Later, Learnt, Of, Place};
use github_adapter::reads_rest::issue::{Answered, Ask};
use github_adapter::routes::Call;
use github_adapter::web_words::Instance;
use serde_json::{json, Value};
use tehas_ports::{Outcome, Passing, Refusal, Sent, Unread};

/// 2026-01-01T00:00:00Z and three steps of it, the seconds the answers
/// stand at; the words are what the site writes and the numbers what
/// the cursor marks.
const S0: &str = "2026-01-01T00:00:00Z";
const S1: &str = "2026-01-01T01:00:00Z";
const S2: &str = "2026-01-02T00:00:00Z";
const S3: &str = "2026-01-03T00:00:00Z";
const T0: i64 = 1_767_225_600;
const T1: i64 = 1_767_229_200;
const T2: i64 = 1_767_312_000;
const T3: i64 = 1_767_398_400;

/// The site's word of a second, the same civil reading the module keeps.
fn stamp(secs: i64) -> String {
    let z = secs.div_euclid(86_400) + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    let rest = secs.rem_euclid(86_400);
    format!(
        "{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z",
        rest / 3_600,
        (rest / 60) % 60,
        rest % 60
    )
}

/// The recorded answer `name` of `tests/recorded/reads_delta`.
fn recorded(name: &str) -> Vec<u8> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/recorded/reads_delta")
        .join(name);
    std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// The body of a built answer.
fn body(v: &Value) -> Vec<u8> {
    v.to_string().into_bytes()
}

/// One request the fake was asked: the operation, the arguments and the
/// query pairs of its call.
type Asked = (String, Vec<(String, String)>, Vec<(String, String)>);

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
    fn with(mut self, operation: &str, body: Vec<u8>) -> Self {
        self.answers
            .entry(operation.to_string())
            .or_default()
            .push_back(Ok(answered(Vec::new(), body)));
        self
    }

    /// The fake with `operation` answering `answer`.
    fn answer(mut self, operation: &str, answer: Result<Answered, Outcome>) -> Self {
        self.answers
            .entry(operation.to_string())
            .or_default()
            .push_back(answer);
        self
    }

    /// The operations asked, in order.
    fn operations(&self) -> Vec<&str> {
        self.asked.iter().map(|(op, _, _)| op.as_str()).collect()
    }

    /// How many times `operation` was asked.
    fn count(&self, operation: &str) -> usize {
        self.operations()
            .iter()
            .filter(|op| **op == operation)
            .count()
    }
}

/// A 2xx answer of these headers and this body.
fn answered(headers: Vec<(String, String)>, body: Vec<u8>) -> Answered {
    Answered { headers, body }
}

/// An answer of the fake: owned, so a queue can give its last again.
fn again(answer: &Result<Answered, Outcome>) -> Result<Answered, Outcome> {
    match answer {
        Ok(a) => Ok(answered(a.headers.clone(), a.body.clone())),
        Err(o) => Err(o.clone()),
    }
}

impl Ask for Fake {
    fn ask(&mut self, operation: &str, call: Call) -> Result<Answered, Outcome> {
        self.asked.push((
            operation.to_string(),
            call.arguments.clone(),
            call.query.clone(),
        ));
        assert!(
            call.variables.is_empty(),
            "{operation}: a variable of the call's own"
        );
        assert!(call.body.is_none(), "{operation}: a read sends no body");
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

/// The one project the reads answer for.
fn instance() -> Instance {
    Instance::held(&wit::InstanceWords {
        owner: "acme".to_string(),
        name: "widget".to_string(),
    })
    .expect("a held instance")
}

// The answer shapes, in the site's own words.

/// One page of the issues connection of the deltas' question, with
/// the count the question selects: `total`, the count of the whole
/// connection, the same on every page of one listing (the delta reads
/// no count).
fn issues_page(total: usize, nodes: Vec<Value>, next: Option<&str>) -> Value {
    json!({"data": {"repository": {"databaseId": 7001, "issues": {
        "totalCount": total,
        "pageInfo": {"hasNextPage": next.is_some(), "endCursor": next},
        "nodes": nodes,
    }}}})
}

/// The parts of an issue as the document selects them: these nodes, of
/// `total` in all.
fn parts(nodes: Vec<Value>, total: usize) -> Value {
    json!({"totalCount": total, "nodes": nodes,
        "pageInfo": {"hasNextPage": total > nodes.len(), "endCursor": "P"}})
}

/// One issue node of it, open or closed, with the fields the document
/// selects.
fn issue_node(number: u64, updated: &str, text: &str, closed: Option<&str>) -> Value {
    json!({"number": number, "title": format!("Issue {number}"), "body": text,
        "state": if closed.is_some() { "CLOSED" } else { "OPEN" },
        "stateReason": null, "url": format!("https://github.com/acme/widget/issues/{number}"),
        "createdAt": S0, "updatedAt": updated,
        "author": {"__typename": "User", "login": "octo-person", "databaseId": 101},
        "issueType": null, "milestone": null,
        "labels": {"totalCount": 0, "nodes": []}, "parent": null, "closedAt": closed,
        "subIssuesSummary": {"total": 0, "completed": 0}, "subIssues": parts(vec![], 0)})
}

/// One page of the pull requests connection of the changes delta, with
/// the count the question selects: `total`, the count of the whole
/// connection, the same on every page of one listing (the delta reads
/// no count).
fn changes_page(total: usize, nodes: Vec<Value>, next: Option<&str>) -> Value {
    json!({"data": {"repository": {"databaseId": 7001, "pullRequests": {
        "totalCount": total,
        "pageInfo": {"hasNextPage": next.is_some(), "endCursor": next},
        "nodes": nodes,
    }}}})
}

/// One pull request node of it, with every field the document selects,
/// open on a clean merge from a branch of this repository by a member.
fn pr_node(number: u64, updated: &str) -> Value {
    json!({"number": number, "title": format!("Change {number}"),
        "url": format!("https://github.com/acme/widget/pull/{number}"),
        "state": "OPEN", "isDraft": false, "isCrossRepository": false,
        "headRefName": format!("feature/issue-{number}"),
        "headRefOid": "0123456789abcdef0123456789abcdef01234567",
        "baseRefName": "main",
        "baseRefOid": "a0a0a0a0a0a0a0a0a0a0a0a0a0a0a0a0a0a0a0a0",
        "mergeable": "MERGEABLE", "mergeStateStatus": "CLEAN",
        "createdAt": S0, "updatedAt": updated, "lastEditedAt": null,
        "mergedAt": null, "closedAt": null,
        "additions": 3, "deletions": 1, "changedFiles": 1,
        "author": {"__typename": "User", "login": "octo-person", "databaseId": 101},
        "authorAssociation": "MEMBER",
        "editor": null, "mergedBy": null, "mergeCommit": null,
        "headRepository": {"databaseId": 7001}, "renames": {"nodes": []},
        "body": format!("The work of change {number}."),
        "labels": {"totalCount": 0, "nodes": []},
        "closingIssuesReferences": {"totalCount": 0, "nodes": []}})
}

/// One comment row of the repository's comments list, in the site's
/// real shape: the list carries the issue link and no pull request
/// link, whatever item the comment stands on, and its page link says which
/// kind the item is. This one stands on an issue.
fn comment_row(id: u64, number: u64, text: &str, updated: &str) -> Value {
    json!({"id": id,
        "html_url": format!("https://github.com/acme/widget/issues/{number}#issuecomment-{id}"),
        "issue_url": format!("https://api.github.com/repos/acme/widget/issues/{number}"),
        "body": text,
        "user": {"login": "octo-person", "id": 101, "type": "User"},
        "created_at": S0, "updated_at": updated})
}

/// As [`comment_row`], on a pull request.
fn change_comment_row(id: u64, number: u64, text: &str, updated: &str) -> Value {
    let mut row = comment_row(id, number, text, updated);
    row["html_url"] =
        format!("https://github.com/acme/widget/pull/{number}#issuecomment-{id}").into();
    row
}

/// A page of `count` comment rows, all on `number`, all standing at
/// `updated`, ids rising from `first`.
fn comment_rows(first: u64, count: u64, number: u64, updated: &str) -> Vec<Value> {
    (first..first + count)
        .map(|id| comment_row(id, number, &format!("Comment {id}"), updated))
        .collect()
}

/// The header of a page that is not the last, asked from `since`, as GitHub
/// writes it: the signs of the word are escaped.
fn next_link(since: &str) -> Vec<(String, String)> {
    vec![(
        "link".to_string(),
        format!(
            "<https://api.github.com/repositories/7/issues/comments?since={}&per_page=100&sort=updated&direction=asc&state=all&page=2>; rel=\"next\"",
            since.replace(':', "%3A")
        ),
    )]
}

fn malformed<T: std::fmt::Debug>(got: Result<T, Outcome>) {
    assert_eq!(got.err(), Some(Outcome::Unread(Unread::Malformed)));
}

// The tickets delta: the take, the marks, the cursor.

#[test]
fn the_ticket_delta_reads_its_issues_and_marks_the_second_it_got_to() {
    let page = issues_page(
        2,
        vec![
            issue_node(7, S1, "Plain text.", None),
            issue_node(
                8,
                S2,
                "Text <!-- tehas:finish issue=8 result=opened -->",
                None,
            ),
        ],
        None,
    );
    let mut host = Fake::default().with("deltas.issues", body(&page));
    let delta =
        reads_delta::tickets(&mut host, &mut Learnt::default(), None, 5).expect("the tickets read");
    assert_eq!(delta.tickets.len(), 2, "both tickets are given");
    assert_eq!(
        delta.tickets[1].text.trim(),
        "Text",
        "the text is read without the marker"
    );
    assert_eq!(
        delta.next,
        format!("v1 tickets i={T2}:8 c=- p=-"),
        "the mark names the second the list got to, with the item taken in it"
    );
    assert!(!delta.more);
    assert_eq!(
        host.asked,
        vec![("deltas.issues".to_string(), vec![], vec![])]
    );
}

/// Each ticket has its parts, with their titles and their open words, and
/// its parent: one of the same repository is named here, and only one of
/// another repository elsewhere. A ticket of more parts than one page
/// holds is never told with fewer: the delta is too large.
#[test]
fn the_ticket_delta_gives_each_ticket_its_parts_and_its_parent() {
    let here = json!({"databaseId": 7001, "nameWithOwner": "acme/widget"});
    let there = json!({"databaseId": 7101, "nameWithOwner": "octo/tools"});
    let part = |number: u64, state: &str| {
        json!({"number": number, "title": format!("Part {number}"), "state": state,
            "url": format!("https://github.com/acme/widget/issues/{number}"),
            "repository": here})
    };
    let mut whole = issue_node(7, S1, "a", None);
    whole["subIssues"] = parts(vec![part(8, "OPEN"), part(9, "CLOSED")], 2);
    whole["subIssuesSummary"] = json!({"total": 2, "completed": 1});
    whole["parent"] = json!({"number": 5, "repository": there});
    let mut child = issue_node(8, S2, "b", None);
    child["parent"] = json!({"number": 7, "repository": here});
    let read = |nodes: Vec<Value>| {
        let mut host = Fake::default().with(
            "deltas.issues",
            body(&issues_page(nodes.len(), nodes, None)),
        );
        reads_delta::tickets(&mut host, &mut Learnt::default(), None, 5)
    };

    let tickets = read(vec![whole.clone(), child])
        .expect("the tickets read")
        .tickets;
    let given: Vec<(Option<&str>, Option<&str>, bool)> = tickets[0]
        .parts
        .iter()
        .map(|part| (part.title.as_deref(), part.link.as_deref(), part.open))
        .collect();
    assert_eq!(
        given,
        [
            (
                Some("Part 8"),
                Some("https://github.com/acme/widget/issues/8"),
                true
            ),
            (
                Some("Part 9"),
                Some("https://github.com/acme/widget/issues/9"),
                false
            ),
        ]
    );
    assert!(tickets[1].parts.is_empty(), "this one has no parts");
    assert!(
        matches!(&tickets[0].digest.parent, Some(RefTicketKey::Elsewhere(at))
            if at.project == "octo/tools" && at.item == "5"),
        "{:?}",
        tickets[0].digest.parent
    );
    assert!(
        matches!(&tickets[1].digest.parent, Some(RefTicketKey::Here(wit::TicketKey::Number(no)))
            if no == "7"),
        "{:?}",
        tickets[1].digest.parent
    );

    whole["subIssues"] = parts((1..=100).map(|n| part(n, "OPEN")).collect(), 101);
    whole["subIssuesSummary"] = json!({"total": 101, "completed": 0});
    assert_eq!(
        read(vec![whole]).err(),
        Some(Outcome::Unread(Unread::TooLarge))
    );
}

#[test]
fn the_ticket_delta_pages_by_its_cursor_and_reads_a_second_again_whole() {
    // Three tickets, one of one second and two of the next; a bound of
    // one gives them one a pass, and each pass re-reads the list it got
    // to whole, skipping only the items already taken in its second.
    let page = issues_page(
        3,
        vec![
            issue_node(7, S1, "a", None),
            issue_node(8, S2, "b", None),
            issue_node(9, S2, "c", None),
        ],
        None,
    );
    let mut host = Fake::default().with("deltas.issues", body(&page));

    let first = reads_delta::tickets(&mut host, &mut Learnt::default(), None, 1).expect("first");
    assert_eq!(first.tickets.len(), 1);
    assert!(first.more, "the bound cut the delta");
    assert_eq!(first.next, format!("v1 tickets i={T1}:7 c=- p=-"));

    let second = reads_delta::tickets(&mut host, &mut Learnt::default(), Some(&first.next), 1)
        .expect("second");
    assert_eq!(second.tickets.len(), 1, "ticket 8, and not 7 again");
    assert_eq!(
        host.count("deltas.issues"),
        2,
        "the list was read again from its start"
    );
    assert_eq!(second.next, format!("v1 tickets i={T2}:8 c=- p=-"));

    let third = reads_delta::tickets(&mut host, &mut Learnt::default(), Some(&second.next), 1)
        .expect("third");
    assert_eq!(third.tickets.len(), 1);
    assert!(!third.more);
    assert_eq!(third.next, format!("v1 tickets i={T2}:8,9 c=- p=-"));
}

#[test]
fn the_ticket_delta_reads_on_past_a_page_by_its_cursor() {
    let mut host = Fake::default()
        .answer(
            "deltas.issues",
            Ok(answered(
                Vec::new(),
                body(&issues_page(
                    2,
                    vec![issue_node(7, S1, "a", None)],
                    Some("C1"),
                )),
            )),
        )
        .answer(
            "deltas.issues",
            Ok(answered(
                Vec::new(),
                body(&issues_page(2, vec![issue_node(8, S2, "b", None)], None)),
            )),
        );
    let delta =
        reads_delta::tickets(&mut host, &mut Learnt::default(), None, 5).expect("both pages read");
    assert_eq!(delta.tickets.len(), 2);
    assert!(!delta.more);
    assert_eq!(
        host.asked[0].1,
        Vec::<(String, String)>::new(),
        "no cursor asked"
    );
    assert_eq!(
        host.asked[1].1,
        vec![("cursor".to_string(), "C1".to_string())],
        "the second page asked by the cursor the answer named"
    );
}

#[test]
fn the_delta_never_answers_the_cut_outcome_past_the_cap() {
    // A list that never ends: the pass reads its twelve pages and
    // answers what it has, with more. The cut outcome is never the
    // delta's answer.
    let mut host = Fake::default().with(
        "deltas.issues",
        // An endless list: its count stands past the twelve pages the
        // cap reads.
        body(&issues_page(
            1300,
            (1..=100)
                .map(|n| issue_node(n, S1, "a", None))
                .collect::<Vec<Value>>(),
            Some("C"),
        )),
    );
    let delta =
        reads_delta::tickets(&mut host, &mut Learnt::default(), None, 500).expect("what it has");
    assert_eq!(host.count("deltas.issues"), 12, "the cap of twelve pages");
    assert_eq!(
        delta.tickets.len(),
        100,
        "the second page carried no new ticket"
    );
    assert!(delta.more, "more wait past what it gave");
}

#[test]
fn an_answer_that_is_no_answer_is_the_ports_unread_word() {
    let mut host = Fake::default().with("deltas.issues", b"not json".to_vec());
    malformed(reads_delta::tickets(
        &mut host,
        &mut Learnt::default(),
        None,
        5,
    ));

    let mut host = Fake::default().with(
        "deltas.issues",
        body(&json!({"errors": [{"message": "x"}]})),
    );
    malformed(reads_delta::tickets(
        &mut host,
        &mut Learnt::default(),
        None,
        5,
    ));

    // A page that says more follows and names no cursor is none the
    // document can give.
    let mut host = Fake::default().with(
        "deltas.issues",
        body(
            &json!({"data": {"repository": {"databaseId": 7001, "issues": {
                "pageInfo": {"hasNextPage": true, "endCursor": null}, "nodes": []
            }}}}),
        ),
    );
    malformed(reads_delta::tickets(
        &mut host,
        &mut Learnt::default(),
        None,
        5,
    ));
}

// The blueprints delta: its comments, their markers, the take's order.

#[test]
fn the_blueprint_delta_takes_issue_comments_and_reads_their_markers() {
    let mut host = Fake::default()
        .with(
            "deltas.issues",
            recorded("../counted/reads_delta/issues-7-open.json"),
        )
        .with("deltas.comments", recorded("comments-on-7.json"));
    let delta = reads_delta::blueprints(&mut host, &mut Learnt::default(), &instance(), None, 5)
        .expect("the blueprints read");
    assert_eq!(delta.blueprints.len(), 1);
    let blueprint = &delta.blueprints[0];
    assert_eq!(blueprint.no, "7");
    assert!(blueprint.open);
    assert!(
        !blueprint.body.contains("tehas:"),
        "the body is read without the markers"
    );
    assert_eq!(
        delta.comments.len(),
        2,
        "both comments of the read blueprint"
    );
    assert!(
        delta.comments.iter().all(|(no, _)| no == "7"),
        "each comment stands with its blueprint"
    );
    let marked = &delta
        .comments
        .iter()
        .find(|(_, c)| c.id == "500")
        .expect("the marked comment")
        .1;
    assert_eq!(
        marked.markers.len(),
        1,
        "the marker of its own blueprint is read"
    );
    assert!(!marked.body.contains("tehas:"));
    assert_eq!(marked.author.as_ref().expect("an author").login, "octo-dev");
    assert_eq!(
        delta.next,
        format!("v1 blueprints i={T2}:7 c={T2}:501 p=-"),
        "both marks moved; only the last comment stands at the comment second"
    );
    assert_eq!(
        host.operations(),
        vec!["deltas.issues", "deltas.comments"],
        "no probe: every comment names an item this pass read"
    );
}

#[test]
fn the_delta_gives_oldest_first_and_an_item_before_a_comment_of_its_second() {
    // Comment 500 stands at T1, ticket 7 and comment 501 at T2. A bound
    // of two gives 500, then 7 before 501: the item of a second is told
    // before the comment of the same one, and what the bound stops keeps
    // its mark.
    let mut host = Fake::default()
        .with(
            "deltas.issues",
            body(&issues_page(1, vec![issue_node(7, S2, "text", None)], None)),
        )
        .with(
            "deltas.comments",
            body(&json!([
                comment_row(500, 7, "one", S1),
                comment_row(501, 7, "two", S2)
            ])),
        );
    let delta = reads_delta::blueprints(&mut host, &mut Learnt::default(), &instance(), None, 2)
        .expect("two of three");
    assert_eq!(delta.blueprints.len(), 1);
    assert_eq!(delta.comments.len(), 1);
    assert_eq!(delta.comments[0].1.id, "500");
    assert!(delta.more, "the bound cut the delta");
    assert_eq!(
        delta.next,
        format!("v1 blueprints i={T2}:7 c={T1}:500 p=-"),
        "the standing comment holds its mark behind"
    );
    let again = reads_delta::blueprints(
        &mut host,
        &mut Learnt::default(),
        &instance(),
        Some(&delta.next),
        2,
    )
    .expect("the rest");
    assert_eq!(
        again.comments.len(),
        1,
        "the standing comment is told at last"
    );
    assert_eq!(again.comments[0].1.id, "501");
    assert!(!again.more);
}

// The changes delta: fault one, the comment matched by the issue link
// the list actually carries.

#[test]
fn the_change_delta_takes_pull_request_comments_matched_by_the_issue_link() {
    // The recorded list carries the comment on pull request 9 by its
    // issue link and its page alone, with no pull request link on it at
    // all: matching on a field the list never carries would return no
    // comment; matching on the issue link returns it, with its change.
    let mut host = Fake::default()
        .with("deltas.changes", recorded("changes-9-open.json"))
        .with(
            "deltas.comments",
            recorded("comments-on-9-by-issue-link.json"),
        );
    let delta = reads_delta::changes(
        &mut host,
        &mut Learnt::default(),
        &instance(),
        None,
        5,
        &mut None,
    )
    .expect("the changes read");
    assert_eq!(delta.changes.len(), 1);
    assert_eq!(delta.changes[0].no, "9");
    assert_eq!(
        delta.comments.len(),
        1,
        "the comment on the pull request reads as its own"
    );
    assert_eq!(delta.comments[0].0, "9");
    assert_eq!(delta.comments[0].1.id, "502");
    assert!(
        !host.operations().contains(&"pulls.get"),
        "the comment names a change this pass read: nothing to ask it for"
    );
    assert_eq!(delta.next, format!("v1 changes i={T2}:9 c={T3}:502 p=-"));
}

/// The changes delta reads each change whole, as the other readers of
/// a pull request node do: its body without its own markers, the
/// blueprints that body says it closes, and the closing references
/// read against the answered project's id, so an issue of this project
/// is named here and not elsewhere.
#[test]
fn the_change_delta_reads_the_body_and_closes_of_this_project() {
    let mut node = pr_node(9, S2);
    node["body"] = json!("The work.\n\nCloses #7\n\n<!-- tehas:finish issue=9 result=opened -->");
    node["closingIssuesReferences"] = json!({"totalCount": 2, "nodes": [
        {"number": 7, "repository": {"databaseId": 7001, "nameWithOwner": "acme/widget"}},
        {"number": 7, "repository": {"databaseId": 8002, "nameWithOwner": "octo/tools"}},
    ]});
    let mut host = Fake::default()
        .with("deltas.changes", body(&changes_page(1, vec![node], None)))
        .with("deltas.comments", body(&json!([])));
    let delta = reads_delta::changes(
        &mut host,
        &mut Learnt::default(),
        &instance(),
        None,
        5,
        &mut None,
    )
    .expect("the changes read");
    assert_eq!(delta.changes.len(), 1);
    let change = &delta.changes[0];
    assert_eq!(change.no, "9");
    let text = change.body.as_deref().expect("the change's body is read");
    assert!(text.contains("Closes #7"), "the body is kept: {text:?}");
    assert!(
        !text.contains("tehas:"),
        "the body is read without its own markers: {text:?}"
    );
    assert!(
        matches!(change.says_closes.as_slice(), [RefBlueprintNo::Here(no)] if no == "7"),
        "the body says it closes 7 of this project: {:?}",
        change.says_closes
    );
    assert!(
        matches!(change.closes.as_slice(), [RefBlueprintNo::Here(no), RefBlueprintNo::Elsewhere(at)]
            if no == "7" && at.project == "octo/tools" && at.item == "7"),
        "the reference to 7 of the answered project is named here, \
         and 7 of another project stays elsewhere: {:?}",
        change.closes
    );
}

#[test]
fn a_comment_of_an_unknown_absent_number_is_passed_over_by_one_ask() {
    // A comment naming a number the changes read did not reach: the
    // pull request read is asked once for the number and answers it
    // holds none, so the comment is passed over, its mark moved and its
    // story told once.
    let mut host = Fake::default()
        .with(
            "deltas.changes",
            body(&changes_page(1, vec![pr_node(9, S2)], None)),
        )
        .with(
            "deltas.comments",
            body(&json!([
                change_comment_row(502, 9, "mine", S3),
                change_comment_row(504, 7, "a change's that is gone", S3)
            ])),
        )
        .answer("pulls.get", Err(Outcome::NotFound));
    let delta = reads_delta::changes(
        &mut host,
        &mut Learnt::default(),
        &instance(),
        None,
        5,
        &mut None,
    )
    .expect("the changes read");
    assert_eq!(
        delta.comments.len(),
        1,
        "only the comment of the read change"
    );
    assert_eq!(delta.comments[0].1.id, "502");
    assert_eq!(host.count("pulls.get"), 1, "one number, one ask");
    assert_eq!(
        delta.next,
        format!("v1 changes i={T2}:9 c={T3}:502,504 p=-"),
        "the passed-over comment moved the mark all the same"
    );
}

#[test]
fn a_comment_of_another_project_is_passed_over_and_said_once() {
    let mut host = Fake::default()
        .with(
            "deltas.changes",
            body(&changes_page(1, vec![pr_node(9, S2)], None)),
        )
        .with("deltas.comments", recorded("comments-foreign.json"));
    let delta = reads_delta::changes(
        &mut host,
        &mut Learnt::default(),
        &instance(),
        None,
        5,
        &mut None,
    )
    .expect("the changes read");
    assert!(
        delta.comments.is_empty(),
        "a comment of another project names no item of this delta"
    );
    assert_eq!(
        delta.next,
        format!("v1 changes i={T2}:9 c={T3}:503 p=-"),
        "passed over: its mark moved and its story was told"
    );
    assert_eq!(
        host.count("pulls.get"),
        0,
        "a comment of another project is not even asked after"
    );
    let again = reads_delta::changes(
        &mut host,
        &mut Learnt::default(),
        &instance(),
        Some(&delta.next),
        5,
        &mut None,
    )
    .expect("the next pass");
    assert!(
        again.comments.is_empty(),
        "the foreign comment is not said twice"
    );
}

#[test]
fn a_comment_address_that_is_no_issue_address_makes_the_list_no_answer() {
    let row = json!({"id": 502,
        "html_url": "https://github.com/acme/widget/issues/9#issuecomment-502",
        "issue_url": "https://api.github.com/repos/acme/widget/pull/9",
        "body": "x", "user": {"login": "octo-person", "id": 101, "type": "User"},
        "created_at": S0, "updated_at": S3});
    let mut host = Fake::default()
        .with(
            "deltas.issues",
            body(&issues_page(1, vec![issue_node(7, S2, "a", None)], None)),
        )
        .with("deltas.comments", body(&json!([row])));
    malformed(reads_delta::blueprints(
        &mut host,
        &mut Learnt::default(),
        &instance(),
        None,
        5,
    ));
}

#[test]
fn a_full_page_of_one_second_is_read_on_from_that_second() {
    // A hundred comments all of one second: the read goes on from it.
    let mut host = Fake::default()
        .with(
            "deltas.issues",
            body(&issues_page(1, vec![issue_node(7, S2, "a", None)], None)),
        )
        .answer(
            "deltas.comments",
            Ok(answered(
                next_link(S1),
                body(&json!(comment_rows(1, 100, 7, S1))),
            )),
        )
        .answer(
            "deltas.comments",
            Ok(answered(
                Vec::new(),
                body(&json!(comment_rows(101, 3, 7, S3))),
            )),
        );
    let delta = reads_delta::blueprints(&mut host, &mut Learnt::default(), &instance(), None, 500)
        .expect("all read");
    assert_eq!(delta.comments.len(), 103);
    assert!(!delta.more);
    assert_eq!(
        host.count("deltas.comments"),
        2,
        "one page more, not a stall"
    );
    assert!(
        host.asked[2]
            .2
            .contains(&("since".to_string(), S1.to_string())),
        "the next page asked from the second of the last comment: {:?}",
        host.asked[2].2
    );
}

#[test]
fn the_comments_read_on_by_time_so_an_edit_meanwhile_is_not_lost() {
    // A full page rising from T0 to T2: the next page is asked from T2,
    // the second the page ended at, so a comment edited while the read
    // ran still stands in its page.
    let first_page: Vec<Value> = (1..=100i64)
        .map(|id| comment_row(id as u64, 7, &format!("Comment {id}"), &stamp(T0 + id - 1)))
        .collect();
    let last_second = stamp(T0 + 99);
    let mut host = Fake::default()
        .with(
            "deltas.issues",
            body(&issues_page(1, vec![issue_node(7, S2, "a", None)], None)),
        )
        .answer(
            "deltas.comments",
            Ok(answered(
                next_link(&stamp(T0 + 130)),
                body(&json!(first_page)),
            )),
        )
        .answer(
            "deltas.comments",
            Ok(answered(
                Vec::new(),
                body(&json!([
                    comment_row(100, 7, "Comment 100, edited meanwhile", S3),
                    comment_row(101, 7, "Comment 101", S3),
                ])),
            )),
        );
    let delta = reads_delta::blueprints(&mut host, &mut Learnt::default(), &instance(), None, 500)
        .expect("all read");
    assert_eq!(host.count("deltas.comments"), 2);
    assert!(
        host.asked[2]
            .2
            .contains(&("since".to_string(), last_second.clone())),
        "read on from the second the page ended at, not from a page count: {:?}",
        host.asked[2].2
    );
    let told: Vec<&str> = delta.comments.iter().map(|(_, c)| c.id.as_str()).collect();
    assert_eq!(told.len(), 101, "every comment once");
    assert_eq!(
        told.iter().filter(|id| **id == "100").count(),
        1,
        "the comment redelivered by the time-on is told once"
    );
}

#[test]
fn the_change_delta_pages_on_by_its_cursor_and_resumes_at_its_page() {
    // A bound of one over two pages: the cursor carries the page of the
    // first entry the bound left, and the next pass asks from it.
    let mut host = Fake::default()
        .with("deltas.comments", body(&json!([])))
        .answer(
            "deltas.changes",
            Ok(answered(
                Vec::new(),
                body(&changes_page(2, vec![pr_node(8, S1)], Some("Y3Vyc29yOjE="))),
            )),
        )
        .answer(
            "deltas.changes",
            Ok(answered(
                Vec::new(),
                body(&changes_page(2, vec![pr_node(9, S2)], None)),
            )),
        );
    let delta = reads_delta::changes(
        &mut host,
        &mut Learnt::default(),
        &instance(),
        None,
        1,
        &mut None,
    )
    .expect("one of two");
    assert_eq!(delta.changes.len(), 1);
    assert!(delta.more);
    assert_eq!(
        delta.next,
        format!("v1 changes i={T1}:8 c=- p=Y3Vyc29yOjE="),
        "the cursor holds the page it resumes at"
    );
    let second = reads_delta::changes(
        &mut host,
        &mut Learnt::default(),
        &instance(),
        Some(&delta.next),
        5,
        &mut None,
    )
    .expect("the rest");
    let resumes = host
        .asked
        .iter()
        .filter(|(op, _, _)| op == "deltas.changes")
        .nth(2)
        .expect("the third ask of the list, the resume");
    assert_eq!(
        resumes.1,
        vec![("after".to_string(), "Y3Vyc29yOjE=".to_string())],
        "asked from the page the cursor named"
    );
    assert_eq!(second.changes.len(), 1);
    assert_eq!(second.changes[0].no, "9");
    assert!(!second.more);
    assert_eq!(
        second.next,
        format!("v1 changes i={T2}:9 c=- p=Y3Vyc29yOjE="),
        "the cursor keeps the page it resumes at: the last page read, read again whole, nothing new taken from it"
    );
}

#[test]
fn a_cursor_of_a_second_with_no_items_reads_that_second_again() {
    let empty = format!("v1 tickets i={T2}: c=- p=-");
    let place = Place::parse(Of::Tickets, Some(&empty)).expect("a second with nothing taken");
    let mark = place.items.as_ref().expect("the mark of the tickets");
    assert_eq!((mark.at, mark.seen.len()), (T2, 0), "read again whole");
    assert_eq!(place.cursor(), empty);
    let place = Place::parse(Of::Changes, Some("v1 changes i=- c=- p=Y3Vyc29yOjE="))
        .expect("our own text reads back");
    assert_eq!(place.page.as_deref(), Some("Y3Vyc29yOjE="));
    assert_eq!(place.cursor(), "v1 changes i=- c=- p=Y3Vyc29yOjE=");
    let fresh = Place::parse(Of::Tickets, None).expect("no cursor is a fresh place");
    assert!(fresh.items.is_none() && fresh.comments.is_none() && fresh.page.is_none());
}

#[test]
fn a_cursor_not_the_adapters_is_refused_with_nothing_sent() {
    let bad: &[(&str, &str)] = &[
        ("tickets", "2026-01-01T00:00:00Z"),
        ("tickets", "v2 tickets i=- c=- p=-"),
        ("tickets", "v1 blueprints i=- c=- p=-"),
        ("tickets", "v1 tickets i=12:01 c=- p=-"),
        ("tickets", "v1 tickets i=12:1,1 c=- p=-"),
        ("tickets", "v1 tickets i=- c=-x p=-"),
        ("tickets", "v1 tickets i=- c=- p=abc"),
        ("tickets", "v1 tickets i=- c=-"),
        ("blueprints", "v1 blueprints i=- c=- p=x"),
        ("changes", "v1 changes i=12:- c=- p=-"),
        ("changes", "v1 changes i=- c=- p="),
    ];
    for (of, cursor) in bad {
        let mut host = Fake::default();
        let got = match *of {
            "tickets" => {
                reads_delta::tickets(&mut host, &mut Learnt::default(), Some(cursor), 5).map(|_| ())
            }
            "blueprints" => reads_delta::blueprints(
                &mut host,
                &mut Learnt::default(),
                &instance(),
                Some(cursor),
                5,
            )
            .map(|_| ()),
            _ => reads_delta::changes(
                &mut host,
                &mut Learnt::default(),
                &instance(),
                Some(cursor),
                5,
                &mut None,
            )
            .map(|_| ()),
        };
        assert_eq!(
            got.err(),
            Some(Outcome::Refused(Refusal::Invalid)),
            "the cursor {cursor} of {of}"
        );
        assert!(host.asked.is_empty(), "a refused cursor sent nothing");
    }
}

// Fault two of tehas-factory#5006: the order of the two reads cannot let
// a change made between them, followed by a newer comment, move the
// cursor past that change.

#[test]
fn a_change_made_between_the_reads_with_a_comment_after_it_is_not_skipped() {
    // Pass one reads the changes list while pull request 9 stands old;
    // between the two reads 9 changes, and a comment on it lands after.
    // The comment names an item the pass should have read and did not,
    // so it stands: the comment mark stays behind it and the changes
    // cursor starts over, and pass two reads the list whole and gives
    // the change with its comment.
    let comment = json!([change_comment_row(502, 9, "on the new shape", S3)]);
    let mut host = Fake::default()
        .answer(
            "deltas.changes",
            Ok(answered(
                Vec::new(),
                body(&changes_page(1, vec![pr_node(8, S1)], None)),
            )),
        )
        .answer(
            "deltas.changes",
            Ok(answered(
                Vec::new(),
                body(&changes_page(2, vec![pr_node(8, S1), pr_node(9, S2)], None)),
            )),
        )
        .answer("deltas.comments", Ok(answered(Vec::new(), body(&comment))))
        // Between the reads: the pull request read answers 9 standing
        // at S2, the second its change stood at.
        .answer(
            "pulls.get",
            Ok(answered(
                Vec::new(),
                body(&json!({"number": 9, "updated_at": S2})),
            )),
        );

    let first = reads_delta::changes(
        &mut host,
        &mut Learnt::default(),
        &instance(),
        None,
        5,
        &mut None,
    )
    .expect("pass one");
    assert_eq!(first.changes.len(), 1, "only the change the read saw");
    assert!(
        first.comments.is_empty(),
        "the standing comment is not told yet"
    );
    assert!(first.more, "what stands waits past the cursor");
    assert_eq!(
        first.next,
        format!("v1 changes i={T1}:8 c=- p=-"),
        "the comment mark did not move past the standing comment"
    );

    let second = reads_delta::changes(
        &mut host,
        &mut Learnt::default(),
        &instance(),
        Some(&first.next),
        5,
        &mut None,
    )
    .expect("pass two reads the list whole again");
    assert_eq!(
        second.changes.len(),
        1,
        "the change made between the reads, not skipped"
    );
    assert_eq!(second.changes[0].no, "9");
    assert_eq!(second.comments.len(), 1, "with its comment beside it");
    assert_eq!(second.comments[0].0, "9");
    assert_eq!(second.comments[0].1.id, "502");
    assert!(!second.more);
    assert_eq!(second.next, format!("v1 changes i={T2}:9 c={T3}:502 p=-"));
}

/// A delta that says more holds something: where a standing comment left
/// a pass nothing to give, the list is read again at once, and gives the
/// change with its comment. Where the list does not give the change then
/// either, no more is said to wait, and the cursor still stands before
/// the comment.
#[test]
fn a_delta_that_says_more_is_never_empty() {
    let place = format!("v1 changes i={T1}:8 c=- p=-");
    let read = |second: Vec<Value>| {
        let page = |nodes: Vec<Value>| {
            Ok(answered(
                Vec::new(),
                body(&changes_page(nodes.len(), nodes, None)),
            ))
        };
        let comment = json!([change_comment_row(502, 9, "on the new shape", S3)]);
        let mut host = Fake::default()
            .answer("deltas.changes", page(vec![pr_node(8, S1)]))
            .answer("deltas.changes", page(second))
            .with("deltas.comments", body(&comment))
            .with("pulls.get", body(&json!({"number": 9, "updated_at": S2})));
        let delta = reads_delta::changes(
            &mut host,
            &mut Learnt::default(),
            &instance(),
            Some(&place),
            5,
            &mut None,
        )
        .expect("a delta");
        (delta, host.count("deltas.changes"))
    };
    let (delta, reads) = read(vec![pr_node(8, S1), pr_node(9, S2)]);
    assert_eq!((delta.changes.len(), delta.comments.len()), (1, 1));
    assert!(!delta.more);
    assert_eq!(reads, 2);

    let (delta, reads) = read(vec![pr_node(8, S1)]);
    assert!(delta.changes.is_empty() && delta.comments.is_empty());
    assert!(!delta.more, "an empty delta says nothing waits");
    assert_eq!(delta.next, place);
    assert_eq!(reads, 2, "read once more and not again");
}

/// The same for the blueprints.
#[test]
fn a_blueprint_delta_that_says_more_is_never_empty() {
    let place = format!("v1 blueprints i={T1}:7 c=- p=-");
    let page = |nodes: Vec<Value>| {
        Ok(answered(
            Vec::new(),
            body(&issues_page(nodes.len(), nodes, None)),
        ))
    };
    let mut host = Fake::default()
        .answer("deltas.issues", page(vec![issue_node(7, S1, "a", None)]))
        .answer(
            "deltas.issues",
            page(vec![
                issue_node(7, S1, "a", None),
                issue_node(9, S2, "b", None),
            ]),
        )
        .with(
            "deltas.comments",
            body(&json!([comment_row(502, 9, "a word", S3)])),
        )
        .with("issues.get", body(&json!({"number": 9, "updated_at": S2})));
    let delta = reads_delta::blueprints(
        &mut host,
        &mut Learnt::default(),
        &instance(),
        Some(&place),
        5,
    )
    .expect("the delta");
    assert_eq!((delta.blueprints.len(), delta.comments.len()), (1, 1));
    assert!(!delta.more);
}

// Fault three of tehas-factory#5006: a read with no cursor applies the
// page cap before it reads every page, and answers what it has, with
// more: a follower gets its first cursor.

#[test]
fn a_read_from_no_cursor_applies_the_page_cap_before_reading_every_page() {
    // Twenty full pages of comments, none of them read whole.
    let mut host = Fake::default().with(
        "deltas.changes",
        body(&changes_page(1, vec![pr_node(9, S1)], None)),
    );
    for page in 0..20u32 {
        let at = stamp(T0 + i64::from(page));
        // The last page is not full: it ends the list.
        let count = if page == 19 { 99 } else { 100 };
        host = host.answer(
            "deltas.comments",
            Ok(answered(
                next_link(&stamp(T0 + i64::from(page) + 1)),
                body(&json!(comment_rows(
                    u64::from(page) * 100 + 1,
                    count,
                    9,
                    &at
                ))),
            )),
        );
    }
    let delta = reads_delta::changes(
        &mut host,
        &mut Learnt::default(),
        &instance(),
        None,
        5000,
        &mut None,
    )
    .expect("what it has");
    assert_eq!(
        host.count("deltas.comments"),
        12,
        "the cap holds before every page is read"
    );
    assert!(delta.more, "the rest waits past the cursor");
    assert_eq!(delta.comments.len(), 1_200);
    let cursor = delta.next.clone();
    assert!(
        cursor.contains(&format!("c={}:1101", T0 + 11)) && cursor.ends_with(",1200 p=-"),
        "the follower's first cursor marks the second the list got to: {cursor}"
    );
    let again = reads_delta::changes(
        &mut host,
        &mut Learnt::default(),
        &instance(),
        Some(&cursor),
        5000,
        &mut None,
    )
    .expect("on");
    assert_eq!(
        host.count("deltas.comments"),
        20,
        "the read continues where it stood"
    );
    assert!(!again.more, "the list ended on the second pass");
}

#[test]
fn a_hundred_pages_of_passed_over_comments_do_not_stall_the_change_delta() {
    // Thirteen full pages of comments, all of issues and none of a
    // change: each is passed over by its page link, and the read moves on by its marks to the end.
    let mut host = Fake::default()
        .with(
            "deltas.changes",
            body(&changes_page(1, vec![pr_node(9, S1)], None)),
        )
        .answer("pulls.get", Err(Outcome::NotFound));
    for page in 0..13u32 {
        let at = stamp(T0 + i64::from(page));
        host = host.answer(
            "deltas.comments",
            Ok(answered(
                if page < 12 {
                    next_link(&stamp(T0 + i64::from(page) + 1))
                } else {
                    Vec::new()
                },
                body(&json!(comment_rows(u64::from(page) * 100 + 1, 100, 7, &at))),
            )),
        );
    }
    let first = reads_delta::changes(
        &mut host,
        &mut Learnt::default(),
        &instance(),
        None,
        5000,
        &mut None,
    )
    .expect("the first pass");
    assert_eq!(host.count("deltas.comments"), 12, "the cap of twelve pages");
    assert_eq!(
        host.count("pulls.get"),
        0,
        "their page links say that they are an issue's"
    );
    assert!(first.comments.is_empty(), "none of them is a change's");
    let second = reads_delta::changes(
        &mut host,
        &mut Learnt::default(),
        &instance(),
        Some(&first.next),
        5000,
        &mut None,
    )
    .expect("the second pass goes on");
    assert_eq!(
        host.count("deltas.comments"),
        14,
        "the last page read at last, and once more from its own second"
    );
    assert!(!second.more, "the list ended, passed over all the way");
    assert!(
        second.next.contains(&format!("c={}:1201", T0 + 12)) && second.next.ends_with(",1300 p=-"),
        "the mark moved over every passed-over comment: {}",
        second.next
    );
}

/// Where a comment stands and the same read gave something, both lists say
/// that more waits.
#[test]
fn a_standing_comment_beside_what_was_given_is_said_to_wait() {
    let place = format!("v1 blueprints i={T1}:7 c=- p=-");
    let nodes = vec![issue_node(7, S1, "a", None), issue_node(8, S2, "b", None)];
    let mut host = Fake::default()
        .with("deltas.issues", body(&issues_page(2, nodes, None)))
        .with(
            "deltas.comments",
            body(&json!([comment_row(502, 9, "a word", S3)])),
        )
        .with("issues.get", body(&json!({"number": 9, "updated_at": S3})));
    let from = Some(place.as_str());
    let delta = reads_delta::blueprints(&mut host, &mut Learnt::default(), &instance(), from, 5)
        .expect("the delta");
    assert_eq!((delta.blueprints.len(), delta.comments.len()), (1, 0));
    assert!(delta.more, "the comment waits");
}

/// Only the link to the next page says that a page has one: a full page of
/// one second with a link to another page beside it is the last.
#[test]
fn a_page_link_that_is_not_the_next_is_no_next_page() {
    for (rel, more) in [("prev", false), ("last", false), ("next", true)] {
        let page = "https://api.github.com/repositories/7/issues/comments?page=2";
        let link = ("link".to_string(), format!("<{page}>; rel=\"{rel}\""));
        let rows = json!(comment_rows(1, 100, 9, S1));
        let mut host = Fake::default()
            .with(
                "deltas.changes",
                body(&changes_page(1, vec![pr_node(9, S1)], None)),
            )
            .answer("deltas.comments", Ok(answered(vec![link], body(&rows))));
        let place = format!("v1 changes i={T0}: c={T1}: p=-");
        let delta = reads_delta::changes(
            &mut host,
            &mut Learnt::default(),
            &instance(),
            Some(&place),
            500,
            &mut None,
        )
        .expect("the delta");
        assert_eq!((delta.comments.len(), delta.more), (100, more), "{rel}");
    }
}

/// What a cursor keeps of a change to be asked for again is no number of a
/// change, and no number of a change is such a word: each reads back as what
/// it was written from, and what cannot be written is told.
#[test]
fn a_change_kept_in_a_cursor_is_no_number_of_one() {
    const NUMBERS: u64 = 1_000_000_000_000;
    for number in [1, 7, 68, 999_999, u64::from(u32::MAX), NUMBERS - 1] {
        assert_eq!(Later::unpacked(number), None, "{number}");
        for tries in [1, 2, 3, 9] {
            let word = Later { number, tries }.packed().expect("a word");
            assert!(word >= NUMBERS);
            assert_eq!(Later::unpacked(word), Some(Later { number, tries }));
        }
    }
    for (number, tries) in [(0, 1), (7, 0), (NUMBERS, 1), (u64::MAX, 1), (7, u64::MAX)] {
        assert_eq!(Later { number, tries }.packed(), None, "{number}, {tries}");
    }
    // A change of such a number is none the site has.
    let mut host = Fake::default().with(
        "deltas.changes",
        body(&changes_page(1, vec![pr_node(NUMBERS, S1)], None)),
    );
    let learnt = &mut Learnt::default();
    malformed(reads_delta::changes(
        &mut host,
        learnt,
        &instance(),
        None,
        5,
        &mut None,
    ));
}

/// Three of them beside the taken items of a long second push none of those
/// out, stand in the form every cursor has, and are read back. Another list
/// keeps none.
#[test]
fn changes_kept_in_a_cursor_leave_every_taken_item() {
    let taken: Vec<u64> = (1..=3000).collect();
    let later: Vec<Later> = (1..=3)
        .map(|n| Later {
            number: 4000 + n,
            tries: 1 + n % 2,
        })
        .collect();
    let place = Place {
        of: Of::Changes,
        items: Some(reads_delta::Mark {
            at: T1,
            seen: taken.clone(),
        }),
        comments: None,
        page: None,
        later: later.clone(),
    };
    let text = place.cursor();
    let words: Vec<String> = taken.iter().map(u64::to_string).collect();
    let packed = "2000000004001,1000000004002,2000000004003";
    let want = format!("v1 changes i={T1}:{},{packed} c=- p=-", words.join(","));
    assert_eq!(text, want);
    assert_eq!(Place::parse(Of::Changes, Some(&text)), Ok(place));
    let other = Place::parse(Of::Tickets, Some(&text.replace("changes", "tickets")));
    assert!(other.expect("a place").later.is_empty());
}

/// A place keeps no change for ever: a call that has no room to ask for it
/// counts as a try, and the third says no more.
#[test]
fn a_change_no_call_has_room_for_is_not_kept_for_ever() {
    let mut learnt = Learnt::default();
    let mut from = format!("v1 changes i={T1}:8,1000000000009 c=- p=-");
    let mut said = Vec::new();
    for _ in 0..3 {
        // Two lists before it that take all the time of a poll.
        for _ in 0..2 {
            let place = format!("v1 tickets i={T1}:7 c=- p=-");
            let got = reads_delta::tickets(&mut Endless, &mut learnt, Some(&place), 5);
            assert!(got.is_err());
        }
        let page = changes_page(1, vec![pr_node(8, S1)], None);
        let mut host = Fake::default()
            .with("deltas.changes", body(&page))
            .with("deltas.changes-page", body(&page))
            .with("deltas.comments", body(&json!([])));
        let mut told = None;
        let words = instance();
        let place = Some(from.as_str());
        let delta = reads_delta::changes(&mut host, &mut learnt, &words, place, 5, &mut told)
            .expect("a delta");
        assert_eq!(host.count("PullByNumber"), 0);
        said.push((delta.more, told.is_some()));
        from = delta.next;
    }
    assert_eq!(said, [(true, true), (false, true), (false, false)]);
}

/// A site that ends every page of more than one issue, and gives one the
/// caller has on page after page.
struct Endless;

impl Ask for Endless {
    fn ask(&mut self, operation: &str, call: Call) -> Result<Answered, Outcome> {
        self.ask_told(operation, call).0
    }

    fn ask_told(&mut self, operation: &str, _: Call) -> (Result<Answered, Outcome>, bool) {
        let late = Outcome::Unavailable {
            why: Passing::Timeout,
            sent: Sent::Maybe,
        };
        match operation {
            "deltas.issues-page" => {
                let nodes = vec![issue_node(7, S1, "a", None)];
                let page = issues_page(1000, nodes, Some("bmV4dA=="));
                (Ok(answered(Vec::new(), body(&page))), false)
            }
            _ => (Err(late), true),
        }
    }
}
