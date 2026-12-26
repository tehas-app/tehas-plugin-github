//! The laws of what a ticket waits on, and of its parts, where some of it
//! stands in a repository the token may not see. GitHub leaves such an item
//! out of the list and out of the list's count, and only the summary beside
//! the list counts it: so it answered the desk on 2026-12-25 about a ticket
//! with one such blocker, and about an epic with one such part. No answer to
//! the documents that end in Counted is recorded, so the answers are composed
//! here: the nodes are the ones of `work_items.rs`, the summaries those two.

use serde_json::{json, Value};

use super::super::wit_site::GuestBoard;
use super::deltas::name_the_project;
use super::work_items::{issue, labeled, list, project, GitHub};
use super::*;

/// What a read tells of a ticket: what it waits on, where the read gives
/// that, and its parts, each by its name and its state.
type Told = Result<(Option<Vec<String>>, Option<Vec<String>>), String>;

/// One read, over the site its node stands in.
type Road = (&'static str, Box<dyn Fn(&Value) -> (Told, Vec<String>)>);

const UNKNOWN: &str = "unknown/unknown#unknown";

fn blocker(b: &wit_site::Blocker) -> String {
    let on = match &b.on {
        world::RefItem::Here(wit_site::Item::Ticket(wit_site::TicketKey::Number(no))) => {
            format!("#{no}")
        }
        world::RefItem::Elsewhere(at) => format!("{}#{}", at.project, at.item),
        other => format!("{other:?}"),
    };
    let state = match b.state {
        world::BlockerState::Open => "open",
        world::BlockerState::Closed => "closed",
        _ => "neither",
    };
    format!("{on} {state}")
}

fn part(p: &wit_site::Part) -> String {
    let key = match &p.key {
        world::RefTicketKey::Here(wit_site::TicketKey::Number(no)) => format!("#{no}"),
        world::RefTicketKey::Elsewhere(at) => format!("{}#{}", at.project, at.item),
        other => format!("{other:?}"),
    };
    let state = if p.open { "open" } else { "closed" };
    // What a person reads of it, and where a person opens it.
    let named = match (&p.title, &p.link) {
        (Some(_), Some(_)) => "",
        (None, None) => ", no title, no link",
        _ => ", half named",
    };
    format!("{key} {state}{named}")
}

fn told(blockers: &[wit_site::Blocker], parts: &[wit_site::Part]) -> Told {
    Ok((
        Some(blockers.iter().map(blocker).collect()),
        Some(parts.iter().map(part).collect()),
    ))
}

fn ticket_told(ticket: Result<wit_site::Ticket, wit_site::Outcome>) -> Told {
    let ticket = ticket.map_err(|o| word(&o))?;
    told(&ticket.blockers, &ticket.parts)
}

fn word(outcome: &wit_site::Outcome) -> String {
    format!("{outcome:?}")
}

fn seven() -> wit_site::TicketKey {
    wit_site::TicketKey::Number("7".to_string())
}

/// Runs `law` behind the gate of `method` over a site of the one ticket,
/// whose document named by `large` is too large to answer.
fn over<R>(
    method: &'static str,
    node: &Value,
    ask: &wit_site::BoardAsk,
    large: Option<&'static str>,
    law: impl FnOnce() -> R,
) -> (R, Vec<String>) {
    let site = GitHub::of_one(node.clone(), ask);
    let answers = move |request: &Outbound| {
        if request.path != "/graphql" {
            return site.answer(request, 0);
        }
        let name = operation_of(request);
        if Some(name.as_str()) == large {
            return Err(Error::TooLarge);
        }
        let several = ["OpenWork", "Board", "DeltaIssues"];
        let several = several.iter().any(|of| name.starts_with(of));
        if !several && name != "IssueFirstWholeCounted" {
            return site.answer(request, 0);
        }
        let mut node = site.node(7, None, 1, None, true);
        let text = &crate::corpus::document(&name).expect("the text").text;
        // This one is read forward.
        node["events"]["pageInfo"]["hasNextPage"] = false.into();
        node["events"]["pageInfo"]["endCursor"] = Value::Null;
        let held = node.as_object_mut().expect("a node");
        if text.contains("closers: closedByPullRequestsReferences") {
            held["closers"] = list(Vec::new());
        } else {
            held.remove("closers");
        }
        let mut repository = project(1);
        if several {
            repository["issues"] = list(vec![node]);
        } else {
            repository["issue"] = node;
        }
        let whole = json!({ "data": { "repository": repository } });
        answered(200, &[], whole.to_string().as_bytes())
    };
    let (got, sent) = if method == "tickets.delta" {
        // As `on_one_connection` of `deltas.rs` asks it: its first page has
        // no `since`, which the judge behind `answering` wants.
        ANSWERING.with(|held| *held.borrow_mut() = Some(Box::new(answers)));
        let got = through(Vec::new(), law);
        ANSWERING.with(|held| held.borrow_mut().take());
        got
    } else {
        answering(method, answers, law)
    };
    let sent = sent
        .iter()
        .filter(|r| r.path == "/graphql")
        .map(operation_of)
        .collect();
    (got, sent)
}

/// A list of the board.
type Items = [(
    wit_site::TicketKey,
    Result<wit_site::WorkItem, wit_site::Outcome>,
)];

/// Its one item.
fn first(items: &Items) -> Told {
    let [(_, item)] = items else {
        return Err(format!("{} items", items.len()));
    };
    match item {
        Ok(work) => told(&work.ticket.blockers, &work.ticket.parts),
        Err(outcome) => Err(word(outcome)),
    }
}

/// Every read that tells what a ticket waits on or its parts, so that each
/// document that asks a list and its summary is asked by one of them.
fn roads() -> Vec<Road> {
    use wit_site::{HappenedKind as K, Window as W};
    fn plain() -> wit_site::BoardAsk {
        board_ask(any_filter())
    }
    let mut roads: Vec<Road> = vec![
        (
            "tickets.blockers",
            Box::new(|node| {
                let (got, sent) = over("tickets.blockers", node, &plain(), None, || {
                    Tickets::default().blockers(seven())
                });
                let got = got.map(|b| (Some(b.iter().map(blocker).collect()), None));
                (got.map_err(|o| word(&o)), sent)
            }),
        ),
        (
            "tickets.parts",
            Box::new(|node| {
                let (got, sent) = over("tickets.parts", node, &plain(), None, || {
                    Tickets::default().parts(seven())
                });
                let got = got.map(|p| (None, Some(p.iter().map(part).collect())));
                (got.map_err(|o| word(&o)), sent)
            }),
        ),
        (
            "board.work_item",
            Box::new(|node| {
                let (got, sent) = over("board.work_item", node, &plain(), None, || {
                    Board::default().work_item(seven(), plain())
                });
                (ticket_told(got.map(|work| work.ticket)), sent)
            }),
        ),
        (
            "board.work_items",
            Box::new(|node| {
                let (got, sent) = over("board.work_items", node, &plain(), None, || {
                    Board::default().work_items(vec![seven()], plain())
                });
                (first(&got), sent)
            }),
        ),
    ];
    for (name, window) in [
        ("tickets.ticket cut", None),
        ("tickets.ticket last", Some(W::Last(5))),
        ("tickets.ticket whole", Some(W::Whole(50))),
    ] {
        roads.push((
            name,
            Box::new(move |node| {
                let (got, sent) = over("tickets.ticket", node, &plain(), None, || {
                    let cut = world::Depth::Cut(world::DepthCut { notes: 0 });
                    Tickets::default().ticket(seven(), cut, window)
                });
                (ticket_told(got), sent)
            }),
        ));
    }
    for large in [None, Some("DeltaIssuesCounted")] {
        roads.push((
            "tickets.delta",
            Box::new(move |node| {
                let (got, sent) = over("tickets.delta", node, &plain(), large, || {
                    name_the_project();
                    Tickets::default().delta(None, 5)
                });
                let got = got
                    .map_err(|o| word(&o))
                    .and_then(|d| match &d.tickets[..] {
                        [one] => Ok((None, Some(one.parts.iter().map(part).collect()))),
                        other => Err(format!("{} tickets", other.len())),
                    });
                (got, sent)
            }),
        ));
    }
    let changes = Some((world::ChangeStates::Open, W::Whole(20)));
    let every = Some((world::ChangeStates::All, W::Whole(10)));
    let mut queue = |kind: Option<K>, changes, standing: &'static str| {
        for large in [None, Some(standing)] {
            roads.push((
                standing,
                Box::new(move |node| {
                    let ask = wit_site::BoardAsk {
                        history_by_kind: kind.map_or_else(Vec::new, |k| {
                            vec![(K::Marked, W::Whole(9)), (k, W::Whole(9))]
                        }),
                        changes,
                        ..plain()
                    };
                    let (got, sent) = over("board.open_work", node, &ask, large, || {
                        Board::default().open_work(ask.clone(), 50)
                    });
                    (
                        got.map_err(|o| word(&o)).and_then(|q| first(&q.items)),
                        sent,
                    )
                }),
            ));
        }
    };
    queue(None, None, "OpenWorkCounted");
    queue(None, changes, "OpenWorkChangesCounted");
    queue(Some(K::Closed), None, "OpenWorkEventsCounted");
    queue(Some(K::Closed), changes, "OpenWorkEventsChangesCounted");
    queue(Some(K::Unknown), None, "OpenWorkEventsMovedCounted");
    queue(
        Some(K::Unknown),
        changes,
        "OpenWorkEventsChangesMovedCounted",
    );
    for changes in [None, every] {
        roads.push((
            "board.target_work",
            Box::new(move |node| {
                let ask = wit_site::BoardAsk { changes, ..plain() };
                let (got, sent) = over("board.target_work", node, &ask, None, || {
                    Board::default().target_work(ask.clone(), "4".to_string(), 50)
                });
                (got.map_err(|o| word(&o)).and_then(|all| first(&all)), sent)
            }),
        ));
        roads.push((
            "board.closed_work",
            Box::new(move |node| {
                let ask = wit_site::BoardAsk { changes, ..plain() };
                let mut node = node.clone();
                node["state"] = "CLOSED".into();
                node["stateReason"] = "COMPLETED".into();
                node["closedAt"] = node["updatedAt"].clone();
                let (got, sent) = over("board.closed_work", &node, &ask, None, || {
                    Board::default().closed_work(ask.clone(), 0, 50)
                });
                (got.map_err(|o| word(&o)).and_then(|all| first(&all)), sent)
            }),
        ));
    }
    roads
}

/// The one ticket: what it waits on and its parts as the lists show them,
/// each by its number and state, and what the summaries count.
fn ticket(blockers: &[(u64, &str)], open: u64, parts: &[(u64, &str)], of: (u64, u64)) -> Value {
    let mut node = issue(
        7,
        vec![labeled(1, "epic"), labeled(2, "wide, name")],
        Vec::new(),
    );
    let nodes = |all: &[(u64, &str)]| {
        let one = |(no, state): &(u64, &str)| {
            json!({ "number": no, "title": format!("item {no}"), "state": state,
                "url": format!("https://github.com/acme/widget/issues/{no}"), "repository": project(1) })
        };
        list(all.iter().map(one).collect())
    };
    node["blockedBy"] = nodes(blockers);
    node["issueDependenciesSummary"] = json!({ "blockedBy": open });
    node["subIssues"] = nodes(parts);
    node["subIssuesSummary"] = json!({ "total": of.0, "completed": of.1 });
    node
}

fn texts(all: &[&str]) -> Vec<String> {
    all.iter().map(ToString::to_string).collect()
}

/// Each open one the token may not see stands as an entry of its own, open
/// and of an unknown name, behind what the list names; a closed one holds
/// nothing back, whatever the totals say.
#[test]
fn an_open_one_the_token_may_not_see_is_told_and_a_closed_one_is_not() {
    let unknown = format!("{UNKNOWN} open");
    let unnamed = format!("{UNKNOWN} open, no title, no link");
    let (unknown, unnamed) = (unknown.as_str(), unnamed.as_str());
    let (seen, two) = (
        [(5, "OPEN"), (6, "CLOSED")],
        ["#5 open", "#6 closed", unknown],
    );
    let cases: Vec<(&str, Value, Vec<&str>, Vec<&str>)> = vec![
        (
            "one alone, the lists empty",
            ticket(&[], 1, &[], (1, 0)),
            vec![unknown],
            vec![unnamed],
        ),
        (
            "one beside an open and a closed one",
            ticket(&seen, 2, &seen, (3, 1)),
            two.to_vec(),
            vec!["#5 open", "#6 closed", unnamed],
        ),
        (
            "closed ones alone",
            ticket(&[], 0, &[], (2, 2)),
            vec![],
            vec![],
        ),
        (
            "a closed one beside an open and a closed one",
            ticket(&seen, 1, &seen, (3, 2)),
            vec!["#5 open", "#6 closed"],
            vec!["#5 open", "#6 closed"],
        ),
        (
            "two stay two",
            ticket(&[], 2, &[], (3, 1)),
            vec![unknown, unknown],
            vec![unnamed, unnamed],
        ),
        (
            "none",
            ticket(&seen, 1, &seen, (2, 1)),
            vec!["#5 open", "#6 closed"],
            vec!["#5 open", "#6 closed"],
        ),
        (
            "a count behind its list",
            ticket(&seen, 0, &seen, (1, 1)),
            vec!["#5 open", "#6 closed"],
            vec!["#5 open", "#6 closed"],
        ),
    ];
    let mut asked = BTreeSet::new();
    for (road, read) in roads() {
        for (case, node, blockers, parts) in &cases {
            let (got, sent) = read(node);
            assert!(got.is_ok(), "{road}, {case}, {sent:?}: {got:?}");
            let (b, p) = got.expect("a ticket");
            assert!(b.is_some() || p.is_some(), "{road}: nothing told");
            if let Some(b) = b {
                assert_eq!(b, texts(blockers), "{road}, {case}: the blockers");
            }
            if let Some(p) = p {
                assert_eq!(p, texts(parts), "{road}, {case}: the parts");
            }
            asked.extend(sent);
        }
    }
    let counted: BTreeSet<String> = crate::corpus::persisted()
        .expect("the list")
        .iter()
        .map(|document| document.name.clone())
        .filter(|name| name.ends_with("Counted"))
        .collect();
    asked.retain(|name| name.ends_with("Counted"));
    assert_eq!(asked, counted, "each such document is read here");
}

/// A count of more completed parts than there are lags behind, and is no
/// failure: every read gives the parts its list shows, as they are, and the
/// delta stands.
#[test]
fn more_completed_parts_than_there_are_add_none_and_fail_no_read() {
    let seen = [(5, "OPEN"), (6, "CLOSED")];
    let node = ticket(&seen, 1, &seen, (1, 2));
    let want = texts(&["#5 open", "#6 closed"]);
    let mut wrong = Vec::new();
    let mut held = BTreeSet::new();
    for (road, read) in roads() {
        match read(&node).0 {
            Ok((_, None)) => {}
            Ok((_, Some(parts))) if parts == want => {
                held.insert(road);
            }
            other => wrong.push((road, other)),
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
    for road in ["tickets.parts", "board.work_item", "tickets.delta"] {
        assert!(held.contains(road), "{road} tells the parts");
    }
}

/// An answer without the count is no answer of these documents, as one
/// without the list is none: an answer of the older documents, a null and a
/// count that is no number are `Unread(Malformed)`, never a count of none.
#[test]
fn a_ticket_without_its_count_is_unread() {
    let malformed = word(&wit_site::Outcome::Unread(world::Unread::Malformed));
    let whole = ticket(&[(5, "CLOSED")], 0, &[(6, "CLOSED")], (1, 1));
    let without = |summary: &str, count: Option<(&str, Value)>| {
        let mut node = whole.clone();
        match count {
            None => {
                node.as_object_mut().expect("a node").remove(summary);
            }
            Some(("", instead)) => node[summary] = instead,
            Some((key, instead)) => node[summary][key] = instead,
        }
        node
    };
    let (waits, parts) = ("issueDependenciesSummary", "subIssuesSummary");
    for (road, read) in roads() {
        let (got, sent) = read(&whole);
        assert!(got.is_ok(), "{road}, {sent:?}: {got:?}");
        let (b, p) = got.expect("a ticket");
        for (told, summary, keys) in [
            (b.is_some(), waits, &["blockedBy"][..]),
            (p.is_some(), parts, &["total", "completed"][..]),
        ] {
            if !told {
                continue;
            }
            let mut nodes = vec![
                without(summary, None),
                without(summary, Some(("", Value::Null))),
                without(summary, Some(("", json!({})))),
            ];
            for key in keys {
                for instead in [Value::Null, json!("1"), json!(-1), json!(1.5)] {
                    nodes.push(without(summary, Some((key, instead))));
                }
            }
            for node in nodes {
                let (got, _) = read(&node);
                assert_eq!(got, Err(malformed.clone()), "{road}: {}", node[summary]);
            }
        }
    }
}

/// A list that is itself not whole keeps its own word, whatever the summary
/// counts past it.
#[test]
fn a_list_that_is_not_whole_keeps_its_word() {
    let mut node = ticket(&[(5, "OPEN")], 9, &[(6, "OPEN")], (9, 0));
    node["blockedBy"]["totalCount"] = 2.into();
    node["subIssues"]["totalCount"] = 2.into();
    let want = word(&wit_site::Outcome::Unread(world::Unread::Inconsistent));
    for (road, read) in roads() {
        assert_eq!(read(&node).0, Err(want.clone()), "{road}");
    }
}

/// The parts of a list of three pages are held against the count once, over
/// the whole list: one open part the token may not see is one entry, at the
/// end, and none where there is none, though each page alone shows fewer
/// than the count.
#[test]
fn a_list_of_several_pages_is_counted_once_and_whole() {
    let page = |from: u64, to: u64, more: bool, of: (u64, u64)| {
        let nodes: Vec<Value> = (from..=to)
            .map(|no| {
                let state = if no % 2 == 0 { "CLOSED" } else { "OPEN" };
                json!({ "number": 100 + no, "title": "t", "state": state,
                    "url": "https://github.com/acme/widget/issues/1", "repository": project(1) })
            })
            .collect();
        let whole = json!({ "data": { "repository": { "databaseId": 1, "issue": { "number": 7,
            "subIssuesSummary": { "total": of.0, "completed": of.1 },
            "subIssues": { "totalCount": 250, "nodes": nodes,
                "pageInfo": { "hasNextPage": more, "endCursor": format!("c{to}") } } } } } });
        answered(200, &[], whole.to_string().as_bytes())
    };
    for (of, unseen) in [((250, 125), 0), ((252, 126), 1), ((252, 125), 2)] {
        let pages = vec![
            page(1, 100, true, of),
            page(101, 200, true, of),
            page(201, 250, false, of),
        ];
        let (got, asked) = behind("tickets.parts", pages, || Tickets::default().parts(seven()));
        let got: Vec<String> = got.expect("the parts").iter().map(part).collect();
        assert_eq!(asked.len(), 3);
        assert_eq!(got.len(), 250 + unseen, "{of:?}");
        let (named, unnamed) = got.split_at(250);
        assert!(named.iter().all(|p| !p.contains(UNKNOWN)), "{of:?}");
        assert!(unnamed
            .iter()
            .all(|p| *p == format!("{UNKNOWN} open, no title, no link")));
    }
}

/// A count no list of the site can reach is cut, and makes no list of its
/// length.
#[test]
fn a_count_past_every_list_is_cut() {
    let node = ticket(&[], 5_000_000_000, &[], (5_000_000_000, 0));
    let cut = word(&wit_site::Outcome::Unread(world::Unread::Cut));
    let large = word(&wit_site::Outcome::Unread(world::Unread::TooLarge));
    for (road, read) in roads() {
        // The delta tells parts that are too many as too large.
        let want = if road == "tickets.delta" {
            &large
        } else {
            &cut
        };
        assert_eq!(read(&node).0.as_ref(), Err(want), "{road}");
    }
}
