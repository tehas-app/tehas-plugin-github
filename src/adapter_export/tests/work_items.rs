//! The laws of several tickets in one question, over a GitHub this file
//! holds as one node for each issue: every document that asks an issue is
//! answered from the same node, so what one read tells and another does
//! not is the reads' doing. It is built here and recorded from nowhere.

use std::rc::Rc;

use serde_json::{json, Value};

use super::super::wit_site::GuestBoard;
use super::*;

const HERE: u64 = 1;

/// What GitHub or the host answers in place of the data.
type Reply = fn() -> Result<Answer, Error>;

pub(super) fn project(id: u64) -> Value {
    json!({ "databaseId": id, "nameWithOwner": if id == HERE { "acme/widget" } else { "acme/gadget" } })
}

fn person(id: u64) -> Value {
    json!({ "__typename": "User", "login": format!("person-{id}"), "databaseId": id })
}

fn stamp(minute: usize) -> String {
    format!(
        "2026-03-{:02}T{:02}:{:02}:00Z",
        1 + minute / 1440,
        minute / 60 % 24,
        minute % 60
    )
}

pub(super) fn list(nodes: Vec<Value>) -> Value {
    json!({
        "totalCount": nodes.len(),
        "pageInfo": { "hasNextPage": false, "endCursor": null },
        "nodes": nodes,
    })
}

/// One change that names an issue as closed by it.
fn pull(no: u64, state: &str) -> Value {
    let ended = (state != "OPEN").then(|| stamp(no as usize));
    json!({
        "baseRepository": project(HERE), "repository": project(HERE), "number": no,
        "title": format!("change {no}"), "url": format!("https://github.com/acme/widget/pull/{no}"),
        "state": state, "isDraft": false, "isCrossRepository": false,
        "headRefName": format!("work-{no}"), "headRefOid": "a".repeat(40),
        "baseRefName": "main", "baseRefOid": "b".repeat(40),
        "mergeable": "MERGEABLE", "mergeStateStatus": "CLEAN",
        "createdAt": stamp(1), "updatedAt": stamp(2), "lastEditedAt": null,
        "mergedAt": if state == "MERGED" { json!(ended) } else { Value::Null },
        "closedAt": ended, "additions": 1, "deletions": 2, "changedFiles": 1,
        "author": person(7), "editor": null,
        "mergedBy": if state == "MERGED" { person(8) } else { Value::Null },
        "mergeCommit": if state == "MERGED" { json!({ "oid": "c".repeat(40) }) } else { Value::Null },
        "renames": { "nodes": [] }, "labels": list(Vec::new()),
        "closingIssuesReferences": list(vec![json!({ "number": 7, "repository": project(HERE) })]),
    })
}

/// One event of a history at `minute`.
fn event(typename: &str, minute: usize, more: Value) -> Value {
    let mut node =
        json!({ "__typename": typename, "createdAt": stamp(minute), "actor": person(7) });
    for (key, value) in more.as_object().expect("an object") {
        node[key] = value.clone();
    }
    node
}

pub(super) fn labeled(minute: usize, name: &str) -> Value {
    event(
        "LabeledEvent",
        minute,
        json!({ "id": format!("LE_{minute}"), "label": { "id": "LA_1", "name": name } }),
    )
}

fn note(id: usize) -> Value {
    json!({
        "databaseId": id, "body": format!("note {id}: {}", "long ".repeat(60)), "author": person(8),
        "createdAt": stamp(id), "lastEditedAt": null, "editor": null,
    })
}

/// An issue, open, with a label and the events and notes given.
pub(super) fn issue(no: u64, events: Vec<Value>, notes: Vec<Value>) -> Value {
    json!({
        "number": no, "repository": project(HERE), "title": format!("ticket {no}"),
        "body": format!("Text of {no}, {}", "and more ".repeat(40)),
        "state": "OPEN", "stateReason": null, "url": format!("https://github.com/acme/widget/issues/{no}"),
        "createdAt": stamp(0), "updatedAt": stamp(3), "closedAt": null,
        "author": person(7), "authorAssociation": "MEMBER", "issueType": { "name": "Bug" },
        "milestone": { "number": 4, "title": "Next", "state": "OPEN", "dueOn": stamp(900) },
        "labels": list(vec![json!({ "id": "LA_1", "name": "epic" }), json!({ "id": "LA_2", "name": "wide, name" })]),
        "parent": { "number": 3, "repository": project(HERE) },
        "lastEditedAt": null, "editor": null,
        "assignees": list(vec![person(9)]),
        "issueDependenciesSummary": { "blockedBy": 0 }, "subIssuesSummary": { "total": 1, "completed": 0 },
        "blockedBy": list(vec![json!({ "number": 5, "state": "CLOSED", "repository": project(2) })]),
        "subIssues": list(vec![json!({ "number": 6, "title": "part", "url": "https://github.com/acme/widget/issues/6", "state": "OPEN", "repository": project(HERE) })]),
        "closes": { "nodes": [] },
        "mentions": list(vec![json!({ "__typename": "CrossReferencedEvent", "source": { "__typename": "PullRequest", "number": 41, "repository": project(HERE) } })]),
        "closers": [], "history": events, "notes": notes,
    })
}

/// GitHub: its issues, the numbers and the item types the host fills in
/// this call, and the answers that go wrong.
#[derive(Clone, Default)]
pub(super) struct GitHub {
    issues: Vec<Value>,
    asked: Vec<u64>,
    types: Vec<String>,
    /// The errors beside the data of the one question.
    errors: Vec<Value>,
    /// The operation that fails whole, after how many of its answers.
    fails: Option<(&'static str, usize, Reply)>,
    /// Whether the host leaves its coordinates alone of a ticket that
    /// stands in another project.
    stubbed: bool,
    /// Whether it fails that one time alone.
    fails_once: bool,
}

/// The last `n` of `all` before the place `before` names.
fn last_of(all: &[Value], n: usize, before: Option<&str>) -> Value {
    let end = before.map_or(all.len(), |at| at.parse().expect("a mark"));
    let from = end.saturating_sub(n);
    json!({
        "totalCount": all.len(),
        "pageInfo": { "hasPreviousPage": from > 0, "startCursor": from.to_string() },
        "nodes": all[from..end],
    })
}

impl GitHub {
    /// The site of one ticket, asked for `ask`.
    pub(super) fn of_one(node: Value, ask: &wit_site::BoardAsk) -> GitHub {
        GitHub {
            asked: vec![node["number"].as_u64().expect("a number")],
            issues: vec![node],
            types: types_of(ask),
            ..Default::default()
        }
    }

    fn issue(&self, no: u64) -> Option<&Value> {
        self.issues.iter().find(|i| i["number"] == no)
    }

    /// The node of an issue as the documents take it, with the lists the
    /// words of the question ask.
    pub(super) fn node(
        &self,
        no: u64,
        events: Option<&str>,
        notes: usize,
        before: Option<&str>,
        every: bool,
    ) -> Value {
        let Some(held) = self.issue(no) else {
            return Value::Null;
        };
        let mut node = held.clone();
        let taken: Vec<Value> = held["history"]
            .as_array()
            .expect("events")
            .iter()
            .filter(|e| {
                self.types
                    .iter()
                    .any(|t| e["__typename"] == crate::reads_graphql::typename_of(t))
            })
            .cloned()
            .collect();
        node["events"] = last_of(&taken, 100, events.filter(|c| !c.is_empty()));
        // Fewer were counted when the question was asked.
        if let (Some(counted), None) = (held.get("counted"), events) {
            node["events"]["totalCount"] = counted.clone();
        }
        node["comments"] = last_of(held["notes"].as_array().expect("notes"), notes, before);
        let closers = held["closers"].as_array().expect("closers").iter();
        let closers = closers.filter(|p| every || p["state"] != "CLOSED");
        node["closedByPullRequestsReferences"] = list(closers.cloned().collect());
        // What the fake holds beside the fields a document selects.
        if let Some(node) = node.as_object_mut() {
            node.retain(|key, _| !["history", "notes"].contains(&key.as_str()));
        }
        node
    }

    /// The answer of the one question over the tickets of `closers`, each
    /// with the page of its changes that this gives, by `every`.
    pub(super) fn of_closers(
        request: &Outbound,
        closers: impl Fn(u64, bool) -> Option<Value>,
    ) -> Result<Answer, Error> {
        let body: Value =
            serde_json::from_slice(request.body.as_deref().expect("a body")).expect("JSON");
        let every = body["variables"]["every"].to_string().contains("true");
        let asked = (0..crate::reads_work_items::TICKETS)
            .filter_map(|at| body["variables"][format!("n{at}")].as_str()?.parse().ok());
        let site = GitHub {
            issues: asked
                .filter(|no| closers(*no, every).is_some())
                .map(|no| issue(no, Vec::new(), Vec::new()))
                .collect(),
            asked: vec![0],
            ..Default::default()
        };
        let answer = site.answer(request, 0)?;
        // The site of these laws names the project by another number.
        let text = String::from_utf8(answer.body).expect("text");
        let mut whole: Value = serde_json::from_str(&text.replace(
            "\"databaseId\":1,\"nameWithOwner\"",
            "\"databaseId\":7001,\"nameWithOwner\"",
        ))
        .expect("JSON");
        for node in whole["data"]["repository"]
            .as_object_mut()
            .expect("tickets")
            .values_mut()
        {
            if let Some(no) = node["number"].as_u64() {
                node["closedByPullRequestsReferences"] = closers(no, every).expect("a ticket");
            }
        }
        whole["data"]["repository"]["databaseId"] = 7001.into();
        answered(200, &[], whole.to_string().as_bytes())
    }

    /// The issue as the rest route gives it.
    fn rest(&self, no: u64) -> Option<Value> {
        let held = self.issue(no)?;
        let user = |a: &Value| match a {
            Value::Null => Value::Null,
            a => json!({ "login": a["login"], "id": a["databaseId"], "type": a["__typename"] }),
        };
        let lower = |v: &Value| v.as_str().map(str::to_ascii_lowercase);
        let labels = held["labels"]["nodes"].as_array().expect("labels").iter();
        let assignees = held["assignees"]["nodes"]
            .as_array()
            .expect("people")
            .iter();
        Some(json!({
            "number": no, "title": held["title"], "body": held["body"], "state": lower(&held["state"]),
            "state_reason": lower(&held["stateReason"]), "html_url": held["url"],
            "created_at": held["createdAt"], "updated_at": held["updatedAt"], "closed_at": held["closedAt"],
            "user": user(&held["author"]), "author_association": held["authorAssociation"],
            "labels": labels.map(|l| json!({ "name": l["name"], "node_id": l["id"] })).collect::<Vec<_>>(),
            "assignees": assignees.map(user).collect::<Vec<_>>(),
            "comments": held["notes"].as_array().map(Vec::len), "type": held["issueType"],
            "milestone": match &held["milestone"] {
                Value::Null => Value::Null,
                m => json!({ "number": m["number"], "title": m["title"], "state": lower(&m["state"]), "due_on": m["dueOn"] }),
            },
        }))
    }

    pub(super) fn answer(&self, request: &Outbound, turn: usize) -> Result<Answer, Error> {
        if request.path != "/graphql" {
            let Some((_, no)) = request.args.iter().find(|(name, _)| name == "number") else {
                return answered(200, &[], b"{\"id\":1}");
            };
            return match self.rest(no.parse().expect("a number")) {
                Some(body) => answered(200, &[], body.to_string().as_bytes()),
                None => answered(404, &[], b"{\"message\":\"Not Found\"}"),
            };
        }
        let operation = operation_of(request);
        if let Some((name, after, reply)) = self.fails {
            if name == operation && (turn == after || (turn > after && !self.fails_once)) {
                return reply();
            }
        }
        let body: Value =
            serde_json::from_slice(request.body.as_deref().expect("a body")).expect("JSON");
        let word = |name: &str| match &body["variables"][name] {
            Value::Null => None,
            Value::String(word) => Some(word.clone()),
            other => Some(other.to_string()),
        };
        let number = |name: &str| word(name).map(|w| w.parse::<u64>().expect("a number"));
        let one = number("number").unwrap_or(self.asked[0]);
        let cursor = word("cursor").or(word("before"));
        let notes = number("notes").unwrap_or(100) as usize;
        if operation == "ChangeCloses" {
            let of = |issue: &Value| issue["closers"].as_array().expect("closers").clone();
            let all = self.issues.iter().flat_map(of);
            let of = |pull: Value| {
                let links = &pull["closingIssuesReferences"]["totalCount"];
                Some((pull["number"].as_u64()?, links.as_u64()?))
            };
            return links_site(request, HERE, &all.filter_map(of).collect::<Vec<_>>());
        }
        let mut repository = project(HERE);
        let mut errors = Vec::new();
        match operation.as_str() {
            "WorkItemsCounted" => {
                // The numbers are the component's own words, and a place whose
                // `use` word is false is left out of the answer.
                let mut places = 0;
                while let Some(used) = word(&format!("use{places}")) {
                    let at = places;
                    places += 1;
                    let no = number(&format!("n{at}")).expect("a number");
                    if used != "true" {
                        continue;
                    }
                    let every = word("every").as_deref() == Some("true");
                    let alias = format!("s{at}");
                    let mut node = self.node(no, None, notes, None, every);
                    if node.is_null() {
                        errors.push(json!({ "type": "NOT_FOUND", "path": ["repository", alias], "message": "none" }));
                    } else {
                        for (flag, key) in [
                            ("events", "events"),
                            ("changes", "closedByPullRequestsReferences"),
                        ] {
                            if word(flag).as_deref() != Some("true") {
                                node.as_object_mut().expect("a node").remove(key);
                            }
                        }
                        if word("noted").as_deref() != Some("true") {
                            node["comments"]
                                .as_object_mut()
                                .expect("notes")
                                .remove("nodes");
                        }
                        node.as_object_mut().expect("a node").remove("mentions");
                    }
                    if self.stubbed && node["repository"]["databaseId"] != HERE {
                        const KEPT: [&str; 2] = ["number", "repository"];
                        if let Some(node) = node.as_object_mut() {
                            node.retain(|key, _| KEPT.contains(&key.as_str()));
                        }
                    }
                    repository[alias] = node;
                }
                assert_eq!(places, crate::reads_work_items::TICKETS);
                errors.extend(self.errors.iter().cloned());
            }
            "IssuesWithClosers" => repository["s0"] = self.node(one, None, 1, None, false),
            "OneTicketClosers" => repository["s0"] = self.node(one, None, 1, None, true),
            "OneTicketNotes" => {
                repository["issue"] = self.node(one, None, notes, cursor.as_deref(), false)
            }
            _ => repository["issue"] = self.node(one, cursor.as_deref(), 1, None, false),
        }
        let mut whole = json!({ "data": { "repository": repository } });
        if !errors.is_empty() {
            whole["errors"] = errors.into();
        }
        answered(200, &[], whole.to_string().as_bytes())
    }
}

fn number(no: u64) -> wit_site::TicketKey {
    wit_site::TicketKey::Number(no.to_string())
}

/// The item types the host fills for `ask`.
fn types_of(ask: &wit_site::BoardAsk) -> Vec<String> {
    let kinds: Vec<_> = ask.history_by_kind.iter().map(|(kind, _)| *kind).collect();
    let types = crate::reads_graphql::history_item_types((!kinds.is_empty()).then_some(&kinds[..]));
    types
        .expect("kinds the site has")
        .into_iter()
        .map(str::to_string)
        .collect()
}

/// A call over `github` behind the gate of `method`, and the operations it
/// asked.
fn call<R>(
    method: &'static str,
    github: &GitHub,
    asked: &[u64],
    ask: &wit_site::BoardAsk,
    law: impl FnOnce(&Board) -> R,
) -> (R, Vec<String>) {
    let mut site = github.clone();
    site.asked = asked.to_vec();
    site.types = types_of(ask);
    let turns = Rc::new(RefCell::new(BTreeMap::<String, usize>::new()));
    let (got, sent) = answering(
        method,
        move |request| {
            let name = if request.path == "/graphql" {
                operation_of(request)
            } else {
                request.path.clone()
            };
            let mut turns = turns.borrow_mut();
            let turn = turns.entry(name).or_default();
            *turn += 1;
            site.answer(request, *turn - 1)
        },
        || law(&Board::default()),
    );
    let sent = sent
        .iter()
        .map(|r| {
            if r.path == "/graphql" {
                operation_of(r)
            } else {
                r.path.clone()
            }
        })
        .collect();
    (got, sent)
}

/// Ten keys, some given more than once, one that names nothing twice.
const TEN: [u64; 10] = [1, 2, 9, 1, 3, 2, 1, 4, 9, 2];

type Told = Vec<(
    wit_site::TicketKey,
    Result<wit_site::WorkItem, wit_site::Outcome>,
)>;

fn together(github: &GitHub, asked: &[u64], ask: &wit_site::BoardAsk) -> (Told, Vec<String>) {
    let keys = asked.iter().copied().map(number).collect();
    let (told, sent) = call("board.work_items", github, asked, ask, |board| {
        board.work_items(keys, ask.clone())
    });
    let order: Vec<_> = told.iter().map(|(key, _)| format!("{key:?}")).collect();
    let want: Vec<_> = asked
        .iter()
        .map(|no| format!("{:?}", number(*no)))
        .collect();
    assert_eq!(order, want, "one answer for each key, in the order asked");
    (told, sent)
}

/// How many of the requests are a question of several tickets.
fn questions(sent: &[String]) -> usize {
    sent.iter().filter(|op| *op == "WorkItemsCounted").count()
}

/// The words of each answer: `ok`, or how it failed.
fn words(told: &Told) -> Vec<String> {
    told.iter()
        .map(|(_, answer)| answer.as_ref().map_or_else(word, |_| "ok".to_string()))
        .collect()
}

fn said(outcome: Outcome) -> String {
    word(&crate::bindings::outcome_to_world(outcome))
}

/// The tickets of the laws: 1 open and busy, 2 closed by a merged change,
/// 3 with a history past one page and a move into the project, 4 with more
/// notes than a page. 9 names nothing.
fn github() -> GitHub {
    let mut busy = issue(
        1,
        vec![
            labeled(5, "epic"),
            labeled(6, "wide, name"),
            event("AssignedEvent", 7, json!({ "assignee": null })),
            event(
                "RenamedTitleEvent",
                8,
                json!({ "previousTitle": "old", "currentTitle": "ticket 1" }),
            ),
        ],
        vec![note(1), note(2), note(3)],
    );
    busy["closers"] = json!([
        pull(31, "OPEN"),
        pull(32, "MERGED"),
        pull(33, "CLOSED"),
        pull(34, "OPEN")
    ]);
    busy["lastEditedAt"] = stamp(3).into();
    let closing = event(
        "ClosedEvent",
        20,
        json!({
            "stateReason": "COMPLETED",
            "closer": { "__typename": "PullRequest", "number": 32, "merged": true, "url": "https://github.com/acme/widget/pull/32", "repository": project(HERE) },
        }),
    );
    let mut closed = issue(
        2,
        vec![
            labeled(5, "epic"),
            labeled(6, "wide, name"),
            closing.clone(),
        ],
        Vec::new(),
    );
    closed["state"] = "CLOSED".into();
    closed["stateReason"] = "COMPLETED".into();
    closed["closedAt"] = stamp(20).into();
    closed["closes"]["nodes"] = json!([closing]);
    closed["milestone"] = json!({ "number": 5, "title": "Past", "state": "CLOSED", "dueOn": null });
    closed["parent"] = Value::Null;
    let mut events = vec![
        labeled(1, "epic"),
        labeled(2, "wide, name"),
        event("TransferredEvent", 3, json!({})),
    ];
    events.extend((10..160).map(|at| event("ReopenedEvent", at, json!({}))));
    let long = issue(3, events, Vec::new());
    let talk = issue(
        4,
        vec![labeled(5, "epic"), labeled(6, "wide, name")],
        (1..=230).map(note).collect(),
    );
    GitHub {
        issues: vec![busy, closed, long, talk],
        ..Default::default()
    }
}

/// The asks of the laws, one of each shape.
fn asks() -> Vec<(&'static str, wit_site::BoardAsk)> {
    use wit_site::{HappenedKind as K, Window as W};
    let ask = || board_ask(any_filter());
    vec![
        ("nothing beside", ask()),
        (
            "the last events",
            wit_site::BoardAsk {
                history: Some(W::Last(2)),
                ..ask()
            },
        ),
        (
            "every event",
            wit_site::BoardAsk {
                history: Some(W::Whole(500)),
                ..ask()
            },
        ),
        (
            "events past the bound",
            wit_site::BoardAsk {
                history: Some(W::Whole(3)),
                ..ask()
            },
        ),
        (
            "events of four kinds",
            wit_site::BoardAsk {
                history_by_kind: vec![
                    (K::Marked, W::Whole(9)),
                    (K::Closed, W::Last(1)),
                    (K::Assigned, W::Whole(9)),
                    (K::Unknown, W::Whole(9)),
                ],
                ..ask()
            },
        ),
        (
            "the open changes",
            wit_site::BoardAsk {
                changes: Some((world::ChangeStates::Open, W::Last(5))),
                ..ask()
            },
        ),
        (
            "every change",
            wit_site::BoardAsk {
                changes: Some((world::ChangeStates::All, W::Whole(20))),
                ..ask()
            },
        ),
        (
            "one change of more",
            wit_site::BoardAsk {
                changes: Some((world::ChangeStates::All, W::Last(1))),
                ..ask()
            },
        ),
        (
            "two notes cut",
            wit_site::BoardAsk {
                depth: world::Depth::Cut(world::DepthCut { notes: 2 }),
                ..ask()
            },
        ),
        (
            "two notes",
            wit_site::BoardAsk {
                depth: world::Depth::Last(world::DepthLast { notes: 2 }),
                ..ask()
            },
        ),
        (
            "a window past a page",
            wit_site::BoardAsk {
                depth: world::Depth::Last(world::DepthLast { notes: 150 }),
                ..ask()
            },
        ),
        (
            "every note and event",
            wit_site::BoardAsk {
                depth: world::Depth::All,
                history: Some(W::Whole(500)),
                changes: Some((world::ChangeStates::Open, W::Whole(20))),
                ..ask()
            },
        ),
    ]
}

/// The ports' law of the read (`items::each_is_its_work_item`): each
/// answer is what the work item read answers for the key and the same ask,
/// but that no change is said to name it, whatever the ask, a key asked
/// twice twice, a closed ticket and one that names nothing among them. The
/// filter and the control of the ask are not applied.
#[test]
fn each_of_several_tickets_is_its_own_work_item() {
    let github = github();
    let asked = [2, 1, 9, 3, 4, 1];
    for (name, ask) in asks() {
        let narrow = wit_site::BoardAsk {
            filter: wit_site::Filter {
                carrying: vec![wit_site::Mark::Epic],
                target: Some("77".to_string()),
                ..any_filter()
            },
            control: Some(number(5)),
            ..ask.clone()
        };
        let (told, sent) = together(&github, &asked, &narrow);
        assert_eq!(questions(&sent), 2, "{name}: {sent:?}");
        for (no, (_, have)) in asked.iter().zip(&told) {
            let (mut want, _) = call("board.work_item", &github, &[*no], &ask, |board| {
                board.work_item(number(*no), ask.clone())
            });
            if let Ok(item) = &mut want {
                assert!(
                    !item.ticket.mentioned_by.is_empty(),
                    "{name}: {no} is named by a change"
                );
                item.ticket.mentioned_by.clear();
            }
            assert_eq!(
                format!("{have:#?}"),
                format!("{want:#?}"),
                "{name}: ticket {no}"
            );
        }
        assert_eq!(words(&told)[2], said(Outcome::NotFound));
    }
}

/// Three tickets go to a question, the last one takes what is left: ten
/// keys are four questions. Tickets the one answer holds whole take the one request. One with a
/// longer history or more notes takes its own beside it, the shortest
/// first, by its number.
#[test]
fn several_tickets_are_asked_in_one_question() {
    let github = github();
    for (name, ask) in asks() {
        let (_, sent) = together(&github, &[1, 2, 9], &ask);
        assert_eq!(sent, ["WorkItemsCounted"], "{name}");
        for (count, want) in [(1, 1), (3, 1), (4, 2), (6, 2), (7, 3), (9, 3), (10, 4)] {
            let whole = [1, 2, 9, 1, 2, 1, 9, 2, 1, 2];
            let (told, sent) = together(&github, &whole[..count], &ask);
            assert_eq!(sent.len(), want, "{name}: {count} tickets");
            assert_eq!(told.len(), count);
        }
    }
    let ask = asks().pop().expect("an ask").1;
    let (told, sent) = together(&github, &[4, 3, 1], &ask);
    assert_eq!(words(&told), ["ok"; 3]);
    let want = [
        "WorkItemsCounted",
        "OneTicketNotes",
        "OneTicketNotes",
        "OneTicketNotes",
        "IssueEventsLast",
        "IssueEventsLast",
    ];
    let mut sorted = sent.clone();
    sorted.sort_unstable();
    let mut want = want.map(str::to_string).to_vec();
    assert_eq!(sent[0], want[0]);
    want.sort_unstable();
    assert_eq!(sorted, want);
}

/// Change `no`, open, of `links` links as [`links_site`] numbers them, its
/// branch in the repository or in a fork.
fn linked(no: u64, links: u64, fork: bool) -> Value {
    let mut pull = closing(pull(no, "OPEN"), HERE, links);
    pull["isCrossRepository"] = fork.into();
    pull
}

/// The ask of a ticket with its open changes, or with every change.
fn changes_of(every: bool) -> wit_site::BoardAsk {
    asks().swap_remove(if every { 6 } else { 5 }).1
}

/// The changes of one ticket, or how its read failed.
type Given = Result<(Vec<(String, usize)>, bool), String>;

/// The changes of each answer by their numbers and the counts of their
/// links, and whether there are more; or how it failed.
fn given(told: &Told) -> Vec<Given> {
    let of = |change: &wit_site::ChangeDigest| (change.no.clone(), change.closes.len());
    let answers = told.iter().map(|(_, answer)| match answer {
        Ok(item) => Ok((
            item.changes.items.iter().map(of).collect(),
            item.changes.more,
        )),
        Err(outcome) => Err(word(outcome)),
    });
    answers.collect()
}

/// A change of more links than the one answer gives is asked for the rest,
/// and the ticket is what the read of it alone answers. One that is not
/// whole then is left out of its ticket where it comes from a fork, which
/// says that there are more unless open ones alone are asked for, and cuts
/// that ticket alone where its branch is in the repository.
#[test]
fn a_change_of_many_links_reads_the_same_together_and_alone() {
    let cut = said(Outcome::Unread(Unread::Cut));
    for every in [false, true] {
        let ask = changes_of(every);
        for fork in [false, true] {
            for (links, questions) in [(50, 0), (51, 1), (201, 3), (501, 0)] {
                let mut github = github();
                github.issues[1]["closers"] = json!([linked(35, links, fork)]);
                let (told, sent) = together(&github, &[1, 2], &ask);
                assert_eq!(sent.len(), 1 + questions, "{links}: {sent:?}");
                let whole = Ok((vec![("35".to_string(), links as usize)], false));
                let want = match (links, fork) {
                    (501, true) => Ok((vec![], every)),
                    (501, false) => Err(cut.clone()),
                    _ => whole,
                };
                assert_eq!(given(&told)[1], want, "{links}, {fork}");
                assert!(told[0].1.is_ok());
                let (mut alone, _) = call("board.work_item", &github, &[2], &ask, |board| {
                    board.work_item(number(2), ask.clone())
                });
                if let Ok(item) = &mut alone {
                    item.ticket.mentioned_by.clear();
                }
                assert_eq!(format!("{:?}", told[1].1), format!("{alone:?}"));
            }
        }
    }
}

/// A ticket that was moved to another project comes as its number and its
/// project alone. It is told as elsewhere, asks for no links, and never
/// reads as a ticket whose changes are whole; the ticket beside it has the
/// links of its change asked for.
#[test]
fn a_moved_ticket_asks_for_no_links_beside_one_that_does() {
    let ask = changes_of(false);
    let elsewhere = said(Outcome::Conflict(tehas_ports::Lost::Elsewhere));
    for stubbed in [false, true] {
        let mut site = github();
        site.stubbed = stubbed;
        site.issues[0]["repository"] = project(2);
        site.issues[0]["closers"] = json!([linked(36, 501, false), linked(37, 51, true)]);
        site.issues[1]["closers"] = json!([linked(35, 51, false)]);
        crate::wit_shell::told_lines();
        let (told, sent) = together(&site, &[1, 2], &ask);
        let whole = Ok((vec![("35".to_string(), 51)], false));
        assert_eq!(given(&told), [Err(elsewhere.clone()), whole]);
        assert_eq!(sent, ["WorkItemsCounted", "ChangeCloses"]);
        let (told, sent) = together(&site, &[1], &ask);
        assert_eq!(given(&told), [Err(elsewhere.clone())]);
        assert_eq!(sent, ["WorkItemsCounted"]);
        let lines = crate::wit_shell::told_lines();
        assert!(!lines.iter().any(|line| line.contains("#3")), "{lines:?}");
    }
}

/// Where a question for links has no answer, no ticket reads as whole
/// without its change: one of the repository cuts its ticket, one from a
/// fork is left out of it. A limit that
/// names its time is the word of the tickets with such a change, and the
/// others stand.
#[test]
fn no_ticket_of_several_hides_a_change_whose_links_have_no_answer() {
    let ask = changes_of(false);
    let cut = said(Outcome::Unread(Unread::Cut));
    let whole = |no: u64| Ok((vec![(no.to_string(), 1)], false));
    let mut site = github();
    site.issues[0]["closers"] = json!([linked(35, 51, false)]);
    site.issues[1]["closers"] = json!([linked(36, 51, true)]);
    site.issues[2]["closers"] = json!([pull(37, "OPEN")]);
    let ends: [Reply; 5] = [
        || Err(Error::Refused(Rule::Route)),
        || Err(Error::Timeout(world::Sent::Maybe)),
        || Err(Error::Spent),
        || answered(502, &[], b""),
        || answered(403, &[], b"{}"),
    ];
    for reply in ends {
        site.fails = Some(("ChangeCloses", 0, reply));
        let (told, sent) = together(&site, &[1, 2, 3], &ask);
        assert_eq!(
            given(&told),
            [Err(cut.clone()), Ok((vec![], false)), whole(37)]
        );
        assert_eq!(sent.len(), 2);
    }
    let limits: [Reply; 2] = [
        || answered(429, &[("x-ratelimit-reset", "1800000000")], b"{}"),
        || answered(401, &[], b"{}"),
    ];
    for reply in limits {
        site.fails = Some(("ChangeCloses", 0, reply));
        let (told, _) = together(&site, &[1, 2, 3], &ask);
        let got = given(&told);
        assert!(got[0].is_err() && got[0] != Err(cut.clone()), "{got:?}");
        assert_eq!((&got[1], &got[2]), (&got[0], &whole(37)));
    }
}

/// Where a question of the call fails, nothing further is asked, no links
/// either: a ticket read before it with a change of the repository that is
/// not whole is no whole ticket, and one with a change from a fork stands
/// without it, or has the call's own word.
#[test]
fn no_links_are_asked_for_once_a_call_has_ended() {
    let ask = changes_of(false);
    let ends: [(Reply, bool); 4] = [
        (|| Err(Error::Timeout(world::Sent::Maybe)), true),
        (|| answered(502, &[], b""), true),
        (
            || answered(429, &[("x-ratelimit-reset", "1800000000")], b"{}"),
            false,
        ),
        (|| answered(401, &[], b"{}"), false),
    ];
    for (reply, stands) in ends {
        let mut site = github();
        site.issues[0]["closers"] = json!([linked(35, 51, false)]);
        site.issues[1]["closers"] = json!([linked(36, 51, true)]);
        site.issues[2]["closers"] = json!([pull(37, "OPEN")]);
        site.fails = Some(("WorkItemsCounted", 1, reply));
        let (told, sent) = together(&site, &[1, 2, 3, 4], &ask);
        assert_eq!(sent, ["WorkItemsCounted", "WorkItemsCounted"]);
        let got = given(&told);
        assert!(got[0].is_err() && got[3].is_err(), "{got:?}");
        assert_eq!(got[1] == Ok((vec![], false)), stands, "{got:?}");
        assert!(got[1].is_err() != stands, "{got:?}");
        assert_eq!(got[2], Ok((vec![("37".to_string(), 1)], false)));
    }
}

/// A call asks for links after eight requests at most, and then five times:
/// ten tickets in four questions, with four pages of their own, are thirteen
/// requests. After nine none is asked: every change that is not whole is
/// left out or cuts its ticket.
#[test]
fn ten_tickets_ask_thirteen_requests_at_most_with_links_among_them() {
    let asked: Vec<u64> = (1..=10).collect();
    for (pages, links) in [(0, 5), (4, 5), (5, 0), (95, 0)] {
        let mut ask = changes_of(false);
        ask.history = Some(wit_site::Window::Whole(9_000));
        // The first tickets have pages of history past the one answer.
        let github = GitHub {
            issues: (1..=10u64)
                .map(|no| {
                    let own = match pages {
                        95 => {
                            if no == 1 {
                                5
                            } else {
                                10
                            }
                        }
                        _ if no * 2 <= pages => 2,
                        _ if no == 5 && pages == 5 => 1,
                        _ => 0,
                    };
                    let count = match own {
                        0 => 2,
                        1 => 101,
                        pages => pages as usize * 100,
                    };
                    let mut events = vec![labeled(1, "epic"), labeled(2, "wide, name")];
                    let more = (2..count).map(|at| event("ReopenedEvent", at + 1, json!({})));
                    events.extend(more);
                    let mut issue = issue(no, events, Vec::new());
                    issue["closers"] = json!([linked(30 + no, 51, no > 5)]);
                    issue
                })
                .collect(),
            ..Default::default()
        };
        let (told, sent) = together(&github, &asked, &ask);
        let count = sent.iter().filter(|name| *name == "ChangeCloses").count();
        assert_eq!(count, links, "{pages}: {sent:?}");
        assert!(sent.len() <= 99, "{}", sent.len());
        let last = sent.len() - count;
        assert!(sent[last..].iter().all(|name| name == "ChangeCloses"));
        for (at, got) in given(&told).into_iter().enumerate() {
            let no = at + 1;
            match (no <= 5, links) {
                (true, 5) => assert_eq!(got, Ok((vec![((30 + no).to_string(), 51)], false))),
                (true, _) => assert_eq!(got, Err(said(Outcome::Unread(Unread::Cut)))),
                (false, _) => assert_eq!(got, Ok((vec![], false))),
            }
        }
        match pages {
            0 | 4 => assert_eq!(sent.len(), 4 + pages as usize + 5),
            95 => assert_eq!(sent.len(), 99),
            _ => assert!(sent.len() > 8),
        }
    }
}

/// The questions of one ticket count before the questions for links, which
/// are the last of the call: no link is asked for after eight requests, and
/// a call whose tickets are all too large together stays inside its bound.
/// A change that is not whole then is left out or cuts its ticket alone.
#[test]
fn tickets_asked_one_by_one_ask_for_links_after_eight_requests_at_most() {
    const HOST: usize = 100;
    let all: Vec<u64> = (1..=10).collect();
    // The first tickets have a history of ten pages.
    let site = |long: u64| GitHub {
        issues: (1..=10u64)
            .map(|no| {
                let count = if no <= long { 1_000 } else { 2 };
                let mut events = vec![labeled(1, "epic"), labeled(2, "wide, name")];
                events.extend((2..count).map(|at| event("ReopenedEvent", at + 1, json!({}))));
                let mut issue = issue(no, events, Vec::new());
                issue["closers"] = json!([linked(30 + no, 51, no > 5)]);
                issue
            })
            .collect(),
        ..Default::default()
    };
    let cut = || Err(said(Outcome::Unread(Unread::Cut)));
    let mut ask = changes_of(false);
    ask.history = Some(wit_site::Window::Whole(9_000));
    // The tickets asked, those too large together, the tickets with a long
    // history, the questions for tickets, for pages and for links.
    let cases = [
        (&all[..3], &all[..], 0, 4, 0, 3),
        (&all[..], &all[..1], 0, 7, 0, 5),
        (&all[..], &all[9..], 0, 4, 0, 5),
        (&all[..6], &all[..], 0, 8, 0, 5),
        (&all[..], &[1, 4][..], 0, 10, 0, 0),
        (&all[..], &all[..], 0, 13, 0, 0),
        (&all[..], &all[..], 9, 13, 80, 0),
        (&all[..], &all[..], 10, 13, 80, 0),
    ];
    for (asked, heavy, long, questions, pages, links) in cases {
        let (told, parts, sent, _) = weighed(&site(long), asked, &ask, heavy, &[]);
        let case = format!("{} asked, {} heavy, {long} long", asked.len(), heavy.len());
        assert_eq!(parts.len(), questions, "{case}");
        assert_eq!(sent, questions + pages + links, "{case}");
        assert!(sent < HOST, "{case}");
        let mut read = 0;
        for (no, got) in (1u64..).zip(given(&told)) {
            read += usize::from(no <= long && got.is_ok());
            match (no <= 5, links) {
                (true, 0) => assert_eq!(got, cut(), "{case}: {no}"),
                (true, _) => {
                    let whole = vec![((30 + no).to_string(), 51)];
                    assert_eq!(got, Ok((whole, false)), "{case}: {no}");
                }
                // A history the call has no request left for.
                (false, _) if no <= long && got.is_err() => assert_eq!(got, cut(), "{case}"),
                (false, _) => assert_eq!(got, Ok((vec![], false)), "{case}: {no}"),
            }
        }
        // Eight histories of ten pages are read, five of them of tickets cut.
        assert_eq!(read, if long == 0 { 0 } else { 3 }, "{case}");
    }
}

/// An error GitHub gives under one ticket is that ticket's own word, the
/// others stand: forbidden where it says so, else the answer does not add
/// up. A ticket it answers from another project moved there.
#[test]
fn an_error_of_one_ticket_is_its_own() {
    let ask = board_ask(any_filter());
    let at = |path: Value, kind: Value| {
        let mut site = github();
        site.errors = vec![json!({ "type": kind, "path": path, "message": "no" })];
        words(&together(&site, &[1, 2, 3], &ask).0)
    };
    let ok = "ok".to_string();
    let inconsistent = said(Outcome::Unread(Unread::Inconsistent));
    let alone = |word: String| vec![ok.clone(), word, ok.clone()];
    assert_eq!(
        at(json!(["repository", "s1"]), json!("FORBIDDEN")),
        alone(said(Outcome::Forbidden))
    );
    assert_eq!(
        at(json!(["repository", "s1", "parent"]), json!("FORBIDDEN")),
        alone(said(Outcome::Forbidden))
    );
    for kind in [
        json!("NOT_FOUND"),
        json!("SERVICE_UNAVAILABLE"),
        Value::Null,
    ] {
        assert_eq!(
            at(json!(["repository", "s1", "labels", "nodes", 0]), kind),
            alone(inconsistent.clone())
        );
    }
    let mut site = github();
    site.issues[1]["repository"] = project(2);
    assert_eq!(
        words(&together(&site, &[1, 2, 3], &ask).0),
        alone(said(Outcome::Conflict(tehas_ports::Lost::Elsewhere)))
    );
    // The same where the host hands on the ticket's coordinates alone.
    site.stubbed = true;
    assert_eq!(
        words(&together(&site, &[1, 2, 3], &ask).0),
        alone(said(Outcome::Conflict(tehas_ports::Lost::Elsewhere)))
    );
    // An error that lies under no ticket is every ticket's.
    let malformed = said(Outcome::Unread(Unread::Malformed));
    for path in [
        json!(["repository"]),
        json!(["repository", "labels"]),
        json!(["repository", "s3"]),
        json!(["repository", "s10"]),
        json!(["viewer", "s1"]),
        Value::Null,
    ] {
        assert_eq!(at(path, json!("FORBIDDEN")), vec![malformed.clone(); 3]);
    }
}

/// What is wrong with the whole question is every key's outcome, one for
/// each in the order asked, recorded once: the site down, an answer too
/// late, a limit spent, and a host that has no route for the question, which
/// is `Refused(Unsupported)`.
#[test]
fn a_fault_of_the_whole_question_is_every_tickets() {
    use crate::bindings::tehas::adapter::outcome::Sent as S;
    use tehas_ports::{Passing, Sent};
    let faults: Vec<(Reply, Outcome)> = vec![
        (
            || answered(502, &[], b"no"),
            Outcome::Unavailable {
                why: Passing::Server,
                sent: Sent::Maybe,
            },
        ),
        (
            || Err(Error::Timeout(S::Maybe)),
            Outcome::Unavailable {
                why: Passing::Timeout,
                sent: Sent::Maybe,
            },
        ),
        (
            || Err(Error::Refused(Rule::Route)),
            Outcome::Refused(Refusal::Unsupported),
        ),
        (
            || Err(Error::Refused(Rule::Body)),
            Outcome::Refused(Refusal::Invalid),
        ),
        (|| answered(401, &[], b"{}"), Outcome::SignedOut),
        (|| answered(403, &[], b"{}"), Outcome::Forbidden),
        (
            || {
                answered(200, &[], b"{\"data\":{\"repository\":null},\"errors\":[{\"type\":\"NOT_FOUND\",\"path\":[\"repository\"]}]}")
            },
            Outcome::NotFound,
        ),
    ];
    let ask = board_ask(any_filter());
    for (reply, want) in faults {
        let mut site = github();
        site.fails = Some(("WorkItemsCounted", 0, reply));
        let keys: Vec<_> = [3, 1, 3].map(number).to_vec();
        let ((told, rows), sent) = call("board.work_items", &site, &[3, 1, 3], &ask, |board| {
            (
                board.work_items(keys, ask.clone()),
                Board::take_reports(board),
            )
        });
        assert_eq!(sent.len(), 1, "{want:?}");
        assert_eq!(words(&told), vec![said(want.clone()); 3]);
        assert_eq!((rows.len(), rows[0].calls), (1, 1), "{want:?}: {rows:?}");
    }
}

/// What fails while one ticket is read on from its own documents is that
/// ticket's word. Where the site gives out nothing further is sent, the
/// tickets not read whole yet have the site's word, and those read stand.
#[test]
fn a_fault_beside_the_question_leaves_the_tickets_read() {
    use tehas_ports::{Passing, Sent};
    let ask = asks().pop().expect("an ask").1;
    let mut site = github();
    let ok = "ok".to_string();
    site.fails = Some(("IssueEventsLast", 1, || answered(502, &[], b"no")));
    let down = said(Outcome::Unavailable {
        why: Passing::Server,
        sent: Sent::Maybe,
    });
    let (told, sent) = together(&site, &[1, 3, 3], &ask);
    assert_eq!(words(&told), [ok.clone(), down.clone(), down.clone()]);
    assert_eq!(
        sent,
        ["WorkItemsCounted", "IssueEventsLast", "IssueEventsLast"]
    );
    // A question that meets it leaves a ticket of the one before it that
    // still waits on its own document no more whole.
    site.fails = Some(("WorkItemsCounted", 1, || answered(502, &[], b"no")));
    let (told, sent) = together(&site, &[1, 3, 2, 1], &ask);
    assert_eq!(words(&told), [ok.clone(), down.clone(), ok.clone(), down]);
    assert_eq!(sent, ["WorkItemsCounted", "WorkItemsCounted"]);
    for (reply, want) in [
        ((|| answered(403, &[], b"{}")) as Reply, Outcome::Forbidden),
        (|| Err(Error::TooLarge), Outcome::Unread(Unread::TooLarge)),
    ] {
        site.fails = Some(("IssueEventsLast", 0, reply));
        assert_eq!(
            words(&together(&site, &[3, 4, 1], &ask).0),
            [said(want), ok.clone(), ok.clone()]
        );
    }
}

/// Together the tickets take no more requests than one call has: the one
/// that would need more is `Unread(Cut)`, the shorter ones are whole.
#[test]
fn a_ticket_the_requests_do_not_reach_is_cut_alone() {
    let mut github = github();
    for (no, count) in [(5, 8_000), (6, 5_000)] {
        let mut events = vec![labeled(1, "epic"), labeled(2, "wide, name")];
        events.extend((0..count).map(|at| event("ReopenedEvent", at + 3, json!({}))));
        github.issues.push(issue(no, events, Vec::new()));
    }
    let mut ask = asks().swap_remove(2).1;
    ask.history = Some(wit_site::Window::Whole(9_000));
    let (told, sent) = together(&github, &[5, 6, 3, 1], &ask);
    let ok = "ok".to_string();
    assert_eq!(
        words(&told),
        [
            said(Outcome::Unread(Unread::Cut)),
            ok.clone(),
            ok.clone(),
            ok
        ]
    );
    assert_eq!(sent.len(), 2 + 2 + 51);
}

/// The host lets one call make a hundred requests, and the component stops
/// one before. Ten tickets that need every one of the ninety nine are read
/// whole: four questions, and ninety five pages of their own documents. One
/// event more, and the ticket that has it is `Unread(Cut)`, alone; the
/// longest are not asked at all where they no longer fit.
#[test]
fn ten_tickets_end_honestly_at_the_requests_of_a_call() {
    const HOST: usize = 100;
    let mut ask = asks().swap_remove(2).1;
    ask.history = Some(wit_site::Window::Whole(9_000));
    // Nine tickets of ten pages and one of five.
    let site = |last: usize| {
        let long = |no: u64| {
            let count = if no == 1 { last } else { 1_000 };
            let mut events = vec![labeled(1, "epic"), labeled(2, "wide, name")];
            events.extend((2..count).map(|at| event("ReopenedEvent", at + 1, json!({}))));
            issue(no, events, Vec::new())
        };
        GitHub {
            issues: (1..=10).map(long).collect(),
            ..Default::default()
        }
    };
    let asked: Vec<u64> = (1..=10).rev().collect();
    let (told, sent) = together(&site(500), &asked, &ask);
    assert_eq!(words(&told), ["ok"; 10]);
    assert_eq!((sent.len(), questions(&sent)), (HOST - 1, 4));
    let (told, sent) = together(&site(501), &asked, &ask);
    let cut = said(Outcome::Unread(Unread::Cut));
    assert!(sent.len() < HOST);
    let said = words(&told);
    assert_eq!(said.iter().filter(|word| **word == cut).count(), 1);
    assert_eq!(said.iter().filter(|word| *word == "ok").count(), 9);
    // Histories that grew since the question counted them end the same way.
    let mut grown = site(501);
    for held in &mut grown.issues[8..] {
        held["counted"] = 100.into();
    }
    let (told, sent) = together(&grown, &asked, &ask);
    assert!(sent.len() < HOST);
    let said = words(&told);
    assert!(said.contains(&cut), "{said:?}");
    assert!(said.iter().all(|word| *word == cut || word == "ok"));
    assert_eq!(said.len(), 10);
}

/// Ten keys over four questions answer in the order asked, one for each, a
/// key given twice twice, also where the second question fails. Where the
/// site gives out there, nothing further is sent and every ticket not asked
/// has that word: never not found, not even the one that names nothing. An
/// answer that does not read is its question's alone, and the next ones are
/// asked.
#[test]
fn a_question_that_fails_among_others_keeps_every_key_in_its_place() {
    use tehas_ports::{Passing, Sent};
    let github = github();
    let ask = board_ask(any_filter());
    let ok = || "ok".to_string();
    let none = || said(Outcome::NotFound);
    let (told, sent) = together(&github, &TEN, &ask);
    assert_eq!(sent.len(), 4);
    let whole = [
        ok(),
        ok(),
        none(),
        ok(),
        ok(),
        ok(),
        ok(),
        ok(),
        none(),
        ok(),
    ];
    assert_eq!(words(&told), whole);
    for ((key, answer), no) in told.iter().zip(TEN) {
        assert_eq!(format!("{key:?}"), format!("{:?}", number(no)));
        if let Ok(item) = answer {
            assert_eq!(format!("{:?}", item.ticket.digest.key), format!("{key:?}"));
        }
    }
    let server = Outcome::Unavailable {
        why: Passing::Server,
        sent: Sent::Maybe,
    };
    let ends: [(Reply, Outcome); 4] = [
        (|| answered(502, &[], b"no"), server),
        (|| answered(401, &[], b"{}"), Outcome::SignedOut),
        (|| answered(403, &[], b"{}"), Outcome::Forbidden),
        (
            || Err(Error::Refused(Rule::Route)),
            Outcome::Refused(Refusal::Unsupported),
        ),
    ];
    for (reply, outcome) in ends {
        for turn in 0..4 {
            let mut site = github.clone();
            site.fails = Some(("WorkItemsCounted", turn, reply));
            let (told, sent) = together(&site, &TEN, &ask);
            assert_eq!(sent.len(), turn + 1, "{outcome:?}: nothing after it");
            let mut want = whole.to_vec();
            want[turn * 3..].fill(said(outcome.clone()));
            assert_eq!(words(&told), want, "{outcome:?} at {turn}");
        }
    }
    let mut site = github.clone();
    site.fails = Some(("WorkItemsCounted", 1, || {
        answered(200, &[], b"{\"data\":null}")
    }));
    site.fails_once = true;
    let (told, sent) = together(&site, &TEN, &ask);
    assert_eq!(sent.len(), 4, "the others are asked");
    let mut want = whole.to_vec();
    want[3..6].fill(said(Outcome::Unread(Unread::Malformed)));
    assert_eq!(words(&told), want);
}

/// The site whose answer to a question that asks one of `heavy` beside
/// others, or one of `never` at all, is too large. Beside the answers and
/// the rows of the tally, the tickets of each question.
fn weighed(
    github: &GitHub,
    asked: &[u64],
    ask: &wit_site::BoardAsk,
    heavy: &[u64],
    never: &[u64],
) -> (Told, Vec<Vec<u64>>, usize, usize) {
    let mut site = github.clone();
    site.asked = asked.to_vec();
    site.types = types_of(ask);
    let parts = Rc::new(RefCell::new(Vec::new()));
    let seen = Rc::clone(&parts);
    let (heavy, never) = (heavy.to_vec(), never.to_vec());
    let board = Board::default();
    let (told, sent) = answering(
        "board.work_items",
        move |request| {
            if operation_of(request) == "WorkItemsCounted" {
                let words = question(request).1;
                let part: Vec<u64> = (0..crate::reads_work_items::TICKETS)
                    .filter(|at| words[format!("use{at}")] == "true")
                    .map(|at| words[format!("n{at}")].as_str().expect("a word"))
                    .map(|no| no.parse().expect("a number"))
                    .collect();
                seen.borrow_mut().push(part.clone());
                let holds = |of: &[u64]| part.iter().any(|no| of.contains(no));
                if holds(&never) || (part.len() > 1 && holds(&heavy)) {
                    return Err(Error::TooLarge);
                }
            }
            site.answer(request, 0)
        },
        || board.work_items(asked.iter().copied().map(number).collect(), ask.clone()),
    );
    let order: Vec<_> = told.iter().map(|(key, _)| format!("{key:?}")).collect();
    let want: Vec<_> = asked
        .iter()
        .map(|no| format!("{:?}", number(*no)))
        .collect();
    assert_eq!(order, want, "one answer for each key, in the order asked");
    let rows = Board::take_reports(&board)
        .iter()
        .map(|row| row.calls as usize)
        .sum();
    let parts = parts.borrow().clone();
    (told, parts, sent.len(), rows)
}

/// Ten tickets with one event each past the two their labels need, all
/// whole in one answer.
fn ten_plain() -> GitHub {
    let plain = |no| {
        issue(
            no,
            vec![labeled(1, "epic"), labeled(2, "wide, name")],
            vec![note(1)],
        )
    };
    GitHub {
        issues: (1..=10).map(plain).collect(),
        ..Default::default()
    }
}

/// Where three tickets are too large for one answer each is asked alone,
/// after the questions of the others: all ten are answered, and nothing is
/// told as failed. One that is too large alone is told so, and the other
/// nine stand.
#[test]
fn tickets_too_large_together_are_asked_one_by_one() {
    let ask = board_ask(any_filter());
    let asked: Vec<u64> = (1..=10).collect();
    let site = ten_plain();
    let (want, _) = together(&site, &asked, &ask);
    let questions = [
        vec![1, 2, 3],
        vec![4, 5, 6],
        vec![7, 8, 9],
        vec![10],
        vec![4],
        vec![5],
        vec![6],
    ];
    let (told, parts, _, rows) = weighed(&site, &asked, &ask, &[5], &[]);
    assert_eq!(parts, questions);
    assert_eq!(rows, 0, "nothing failed");
    assert_eq!(format!("{told:#?}"), format!("{want:#?}"));
    let (told, parts, _, rows) = weighed(&site, &asked, &ask, &[], &[5]);
    assert_eq!(parts, questions);
    let mut words_of = vec!["ok".to_string(); 10];
    words_of[4] = said(Outcome::Unread(Unread::TooLarge));
    assert_eq!((words(&told), rows), (words_of, 1));
    // One key is one question, asked once.
    let (told, parts, _, _) = weighed(&site, &[5], &ask, &[], &[5]);
    assert_eq!(parts, [[5]]);
    assert_eq!(words(&told), [said(Outcome::Unread(Unread::TooLarge))]);
}

/// The most questions ten tickets take: every one of them too large is
/// thirteen, of the ninety nine requests a call may send, and each ticket
/// is told as too large.
#[test]
fn ten_tickets_all_too_large_take_thirteen_requests() {
    let asked: Vec<u64> = (1..=10).collect();
    for (name, ask) in asks() {
        let (told, parts, sent, _) = weighed(&ten_plain(), &asked, &ask, &[], &asked);
        assert_eq!((parts.len(), sent), (4 + 9, 4 + 9), "{name}");
        assert_eq!(
            words(&told),
            vec![said(Outcome::Unread(Unread::TooLarge)); 10],
            "{name}"
        );
    }
}

/// Where every question of several is too large and the histories need more
/// requests than the call has left, the call ends inside its bound and each
/// ticket not reached is told `Unread(Cut)`, none left out.
#[test]
fn tickets_asked_one_by_one_end_honestly_at_the_requests_of_a_call() {
    const HOST: usize = 100;
    let mut ask = asks().swap_remove(2).1;
    ask.history = Some(wit_site::Window::Whole(9_000));
    let asked: Vec<u64> = (1..=10).collect();
    // Nine tickets of ten pages and one of `last`.
    let site = |last: usize| {
        let long = |no: u64| {
            let count = if no == 1 { last * 100 } else { 1_000 };
            let mut events = vec![labeled(1, "epic"), labeled(2, "wide, name")];
            events.extend((2..count).map(|at| event("ReopenedEvent", at + 1, json!({}))));
            issue(no, events, Vec::new())
        };
        GitHub {
            issues: (1..=10).map(long).collect(),
            ..Default::default()
        }
    };
    // Thirteen questions leave eighty six: six pages, and eight of ten.
    let (told, parts, sent, _) = weighed(&site(6), &asked, &ask, &asked, &[]);
    assert_eq!((parts.len(), sent), (13, HOST - 1));
    let mut want = vec!["ok".to_string(); 10];
    want[9] = said(Outcome::Unread(Unread::Cut));
    assert_eq!(words(&told), want);
    let (told, _, sent, _) = weighed(&site(7), &asked, &ask, &asked, &[]);
    assert!(sent < HOST);
    want[8] = want[9].clone();
    assert_eq!(words(&told), want);
}

/// Ten tickets whole are held to the room of one answer: the greatest is
/// cut first, for its own key, and the others stand.
#[test]
fn the_greatest_of_ten_tickets_is_cut_for_the_room_of_one_answer() {
    let mut site = ten_plain();
    let ask = board_ask(any_filter());
    let asked: Vec<u64> = (1..=10).collect();
    // The text stands three times: with its markers in the ticket and the
    // blueprint, and once without.
    for held in &mut site.issues {
        held["body"] = "x".repeat(500_000).into();
    }
    let (told, ..) = weighed(&site, &asked, &ask, &asked, &[]);
    assert_eq!(words(&told), ["ok"; 10]);
    site.issues[6]["body"] = "x".repeat(1_500_000).into();
    let (told, _, _, rows) = weighed(&site, &asked, &ask, &asked, &[]);
    let mut want = vec!["ok".to_string(); 10];
    want[6] = said(Outcome::Unread(Unread::Cut));
    assert_eq!((words(&told), rows), (want, 0));
}

/// Asks no document serves, keys that are no numbers and more keys than
/// the question has places are refused for every key, with nothing sent;
/// no key asks nothing.
#[test]
fn an_ask_not_served_is_refused_for_every_ticket_with_nothing_sent() {
    let ask = || board_ask(any_filter());
    let merged = wit_site::BoardAsk {
        changes: Some((world::ChangeStates::Merged, wit_site::Window::Last(1))),
        ..ask()
    };
    let priority = wit_site::BoardAsk {
        history_by_kind: vec![(wit_site::HappenedKind::Priority, wit_site::Window::Whole(5))],
        ..ask()
    };
    for refused_ask in [merged, priority] {
        let board = Board::default();
        let (told, sent) = through(Vec::new(), || {
            board.work_items(vec![number(9), number(7), number(9)], refused_ask)
        });
        assert!(sent.is_empty());
        assert_eq!(told.len(), 3);
        assert!(told.iter().all(|(_, answer)| unsupported(answer)));
        assert_eq!(Board::take_reports(&board)[0].calls, 1);
    }
    let key = || wit_site::TicketKey::Key("AB-1".to_string());
    let (told, sent) = through(Vec::new(), || {
        Board::default().work_items(vec![number(7), key()], ask())
    });
    assert!(sent.is_empty() && told.iter().all(|(_, answer)| unsupported(answer)));
    let (told, sent) = through(Vec::new(), || {
        Board::default().work_items((1..=11).map(number).collect(), ask())
    });
    assert!(sent.is_empty());
    assert_eq!(
        words(&told),
        vec![said(Outcome::Refused(Refusal::Invalid)); 11]
    );
    let (told, sent) = through(Vec::new(), || {
        Board::default().work_items(Vec::new(), ask())
    });
    assert!(sent.is_empty() && told.is_empty());
}

/// A ticket's move into the project is an unknown happening with its time
/// where the ask names the kind, and it alone: an assignment to nobody the
/// site can name reads as unknown too and is not answered for it. An ask
/// that does not name the kind asks the documents as they stood.
#[test]
fn a_move_is_told_where_the_ask_names_the_unknown_kind() {
    use wit_site::{HappenedKind as K, Window as W};
    let site = github();
    let named = |kinds: Vec<(K, W)>| wit_site::BoardAsk {
        history_by_kind: kinds,
        ..board_ask(any_filter())
    };
    let ask = named(vec![
        (K::Marked, W::Whole(9)),
        (K::Assigned, W::Whole(9)),
        (K::Unknown, W::Whole(9)),
    ]);
    let unknown = |answer: &Result<wit_site::WorkItem, wit_site::Outcome>| {
        let item = answer.as_ref().expect("a ticket");
        let events = item.ticket.history.items.iter();
        assert!(!item.ticket.history.more);
        events
            .filter(|e| matches!(e.what, world::Happened::Unknown))
            .map(|e| e.at)
            .collect::<Vec<_>>()
    };
    let moved = crate::reads_graphql::from_iso(&stamp(3));
    let (mut told, _) = together(&site, &[1, 3], &ask);
    assert_eq!(unknown(&told.remove(1).1), [moved]);
    assert!(unknown(&told.remove(0).1).is_empty());
    for (kind, document) in [
        (K::Unknown, "IssueEventsLastMoved"),
        (K::Marked, "IssueEventsLast"),
    ] {
        let ask = named(vec![
            (K::Marked, W::Whole(9)),
            (kind, W::Whole(9)),
            (K::Reopened, W::Whole(500)),
        ]);
        let (_, sent) = together(&site, &[3], &ask);
        assert_eq!(sent, ["WorkItemsCounted", document, document]);
    }
}

/// The open work asks the documents that select a move where the ask names
/// the unknown kind, and the ones that select none for every other ask.
#[test]
fn the_queue_asks_the_documents_of_a_move_for_the_unknown_kind_alone() {
    use wit_site::{HappenedKind as K, Window as W};
    let changes = Some((world::ChangeStates::Open, W::Whole(20)));
    let notes = world::Depth::Last(world::DepthLast { notes: 2 });
    let ask = |kind| wit_site::BoardAsk {
        history_by_kind: vec![(kind, W::Whole(9))],
        ..board_ask(any_filter())
    };
    for (kind, end) in [(K::Marked, ""), (K::Unknown, "Moved")] {
        for (name, ask) in [
            ("OpenWorkEventsCounted", ask(kind)),
            (
                "OpenWorkEventsChangesCounted",
                wit_site::BoardAsk {
                    changes,
                    ..ask(kind)
                },
            ),
            (
                "OpenWorkEventsNotesCounted",
                wit_site::BoardAsk {
                    depth: notes,
                    ..ask(kind)
                },
            ),
            (
                "OpenWorkEventsChangesNotesCounted",
                wit_site::BoardAsk {
                    depth: notes,
                    changes,
                    ..ask(kind)
                },
            ),
        ] {
            let (_, sent) = behind("board.open_work", vec![answered(502, &[], b"no")], || {
                Board::default().open_work(ask, 50)
            });
            let asked = name.replace("Counted", &format!("{end}Counted"));
            assert_eq!(operation_of(&sent[0]), asked);
        }
    }
    let bare = wit_site::BoardAsk {
        history: Some(W::Whole(9)),
        ..board_ask(any_filter())
    };
    let (_, sent) = behind("board.open_work", vec![answered(502, &[], b"no")], || {
        Board::default().open_work(bare, 50)
    });
    assert_eq!(operation_of(&sent[0]), "OpenWorkEventsCounted");
}

/// A ticket that outgrows the room of one answer only by the older notes of
/// its own document is cut then, and the others stand.
#[test]
fn a_ticket_that_grows_past_the_room_of_one_answer_is_cut_alone() {
    let mut site = ten_plain();
    let ask = wit_site::BoardAsk {
        depth: world::Depth::All,
        ..board_ask(any_filter())
    };
    let asked: Vec<u64> = (1..=10).collect();
    let long = |id| {
        let mut held = note(id);
        held["body"] = "x".repeat(40_000).into();
        held
    };
    // A note's text stands twice: a page of a hundred has room, 230 have
    // none.
    for (count, want) in [
        (100, "ok".to_string()),
        (230, said(Outcome::Unread(Unread::Cut))),
    ] {
        site.issues[6]["notes"] = (1..=count).map(long).collect();
        let (told, ..) = weighed(&site, &asked, &ask, &[], &[]);
        let mut words_of = vec!["ok".to_string(); 10];
        words_of[6] = want;
        assert_eq!(words(&told), words_of, "{count} notes");
    }
}

/// Every standing document of the open work has a twin that takes the page
/// size, and where its own page is too large the twin is asked: the items
/// are the ones the standing page gives, the move of a ticket among them
/// where the ask names it.
#[test]
fn a_page_too_large_is_asked_of_the_twin_that_carries_the_same() {
    use wit_site::{HappenedKind as K, Window as W};
    let changes = Some((world::ChangeStates::Open, W::Whole(20)));
    let kinds = |kind| vec![(K::Marked, W::Whole(9)), (kind, W::Whole(9))];
    let mut ticket = issue(
        5,
        vec![
            labeled(1, "epic"),
            labeled(2, "wide, name"),
            event("TransferredEvent", 3, json!({})),
        ],
        vec![note(1)],
    );
    ticket["closers"] = json!([pull(31, "OPEN")]);
    let mut twins = std::collections::BTreeSet::new();
    for (by_kind, changes, standing, twin) in [
        (vec![], None, "OpenWorkCounted", "OpenWorkNotesCounted"),
        (
            vec![],
            changes,
            "OpenWorkChangesCounted",
            "OpenWorkChangesNotesCounted",
        ),
        (
            kinds(K::Closed),
            None,
            "OpenWorkEventsCounted",
            "OpenWorkEventsNotesCounted",
        ),
        (
            kinds(K::Closed),
            changes,
            "OpenWorkEventsChangesCounted",
            "OpenWorkEventsChangesNotesCounted",
        ),
        (
            kinds(K::Unknown),
            None,
            "OpenWorkEventsMovedCounted",
            "OpenWorkEventsNotesMovedCounted",
        ),
        (
            kinds(K::Unknown),
            changes,
            "OpenWorkEventsChangesMovedCounted",
            "OpenWorkEventsChangesNotesMovedCounted",
        ),
    ] {
        let ask = wit_site::BoardAsk {
            history_by_kind: by_kind,
            changes,
            ..board_ask(any_filter())
        };
        let site = GitHub {
            issues: vec![ticket.clone()],
            types: types_of(&ask),
            ..Default::default()
        };
        let read = |large: bool| {
            let site = site.clone();
            let (got, sent) = answering(
                "board.open_work",
                move |request| {
                    let operation = operation_of(request);
                    if large && operation == standing {
                        return Err(Error::TooLarge);
                    }
                    let mut node = site.node(5, None, 1, None, false);
                    // Each document answers what its own text selects.
                    let text = &crate::corpus::document(&operation).expect("the text").text;
                    let lists = node.as_object_mut().expect("a node");
                    if !text.contains("events: timelineItems") {
                        lists.remove("events");
                    }
                    if !text.contains("closedByPullRequestsReferences") {
                        lists.remove("closedByPullRequestsReferences");
                    }
                    if !text.contains("TransferredEvent") {
                        if let Some(nodes) = node["events"]["nodes"].as_array_mut() {
                            nodes.retain(|e| e["__typename"] != "TransferredEvent");
                        }
                    }
                    let mut repository = project(HERE);
                    repository["issues"] = list(vec![node]);
                    let whole = json!({ "data": { "repository": repository } });
                    answered(200, &[], whole.to_string().as_bytes())
                },
                || Board::default().open_work(ask.clone(), 50),
            );
            let names: Vec<_> = sent.iter().map(operation_of).collect();
            (got.expect("the queue").items, names)
        };
        let (want, asked) = read(false);
        assert_eq!(asked, [standing]);
        assert!(want[0].1.is_ok(), "{standing}: {:?}", want[0].1);
        let (got, asked) = read(true);
        assert_eq!(asked, [standing, twin]);
        assert_eq!(format!("{got:#?}"), format!("{want:#?}"), "{twin}");
        let events = &got[0].1.as_ref().expect("a ticket").ticket.history.items;
        let moves = events
            .iter()
            .filter(|e| matches!(e.what, world::Happened::Unknown));
        assert_eq!(
            moves.count(),
            usize::from(twin.ends_with("MovedCounted")),
            "{twin}"
        );
        twins.insert(twin);
    }
    let documents = crate::corpus::persisted().expect("the list");
    let all: std::collections::BTreeSet<_> = documents
        .iter()
        .map(|document| document.name.as_str())
        .filter(|name| {
            name.starts_with("OpenWork") && name.ends_with("Counted") && name.contains("Notes")
        })
        .collect();
    assert_eq!(twins, all, "every twin of the open work");
}
