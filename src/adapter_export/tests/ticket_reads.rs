//! The ports' own laws of `parts-since`, `label-names` and of a ticket's
//! move (`tehas_ports::laws::{parts, labels}`), held to the component over
//! a GitHub this file holds: each ticket's parent, links and moves, and the
//! project's labels. The digests the laws compare with are GitHub's truth,
//! not the component's, so an answer cannot vouch for itself. It is built
//! here and recorded from nowhere. Below them, the laws of these reads'
//! failures.

use std::num::{NonZeroU32, NonZeroU64};

use serde_json::{json, Value};
use tehas_ports as ports;
use tehas_ports::laws::{labels, parts, Law};
use tehas_ports::{At, Bound, Got, HappenedKind, Lost, Passing, Sent, TicketKey};

use super::super::wit_site::GuestTickets;
use super::*;

const HERE: u64 = 1;

fn project(id: u64) -> Value {
    json!({ "databaseId": id, "nameWithOwner": if id == HERE { "acme/widget" } else { "acme/gadget" } })
}

fn person(id: u64) -> Value {
    json!({ "__typename": "User", "login": format!("person-{id}"), "databaseId": id })
}

fn stamp(hour: u64) -> String {
    format!("2026-03-01T{hour:02}:00:00Z")
}

fn at(hour: u64) -> At {
    At::new(crate::reads_graphql::from_iso(&stamp(hour)).expect("a time"))
}

/// The parent `number` of the project `of`.
fn parent(number: u64, of: u64) -> Value {
    json!({ "number": number, "repository": project(of) })
}

/// A link to the parent `to`, by the person of the hour it was made in.
fn linked(hour: u64, to: Value) -> Value {
    json!({ "__typename": "ParentIssueAddedEvent", "createdAt": stamp(hour), "actor": person(hour), "parent": to })
}

fn removed(hour: u64) -> Value {
    json!({ "__typename": "ParentIssueRemovedEvent", "createdAt": stamp(hour) })
}

fn moved(hour: u64) -> Value {
    json!({ "__typename": "TransferredEvent", "createdAt": stamp(hour), "actor": person(hour) })
}

/// GitHub: its tickets by number (the parent, then the events in order),
/// its labels, and what goes wrong.
#[derive(Clone, Default)]
struct GitHub {
    tickets: BTreeMap<u64, (Value, Vec<Value>)>,
    labels: Vec<String>,
    /// The numbers the host fills in this call.
    asked: Vec<u64>,
    /// The errors beside the data.
    errors: Vec<Value>,
    /// The project a ticket is answered from in place of this one.
    elsewhere: BTreeMap<u64, u64>,
    /// Whether the host leaves its coordinates alone of such a ticket.
    stubbed: bool,
    /// The labels after the first page of a walk, in turn, where the list
    /// changes while it is read.
    changing: Vec<Vec<String>>,
    /// The labels counted beyond those the pages show.
    uncounted: usize,
    /// The number a ticket is answered under in place of its own.
    renumbered: BTreeMap<u64, u64>,
}

impl GitHub {
    fn answer(&self, request: &Outbound) -> Result<Answer, Error> {
        let body: Value =
            serde_json::from_slice(request.body.as_deref().expect("a body")).expect("JSON");
        let mut repository = project(HERE);
        let mut errors = self.errors.clone();
        match operation_of(request).as_str() {
            "PartsSince" => {
                for (i, no) in self.asked.iter().enumerate() {
                    let alias = format!("s{i}");
                    repository[&alias] = self.tickets.get(no).map_or(Value::Null, |(parent, events)| {
                        let newest = |link: bool| {
                            let of = |e: &&Value| (e["__typename"] != "TransferredEvent") == link;
                            json!({
                                "totalCount": events.iter().filter(of).count(),
                                "nodes": events.iter().rev().find(of).into_iter().collect::<Vec<_>>(),
                            })
                        };
                        let from = self.elsewhere.get(no).copied().unwrap_or(HERE);
                        if self.stubbed && from != HERE {
                            return json!({ "number": no, "repository": project(from) });
                        }
                        json!({
                            "number": self.renumbered.get(no).unwrap_or(no),
                            "repository": project(from), "parent": parent,
                            "events": newest(true), "timelineItems": newest(false),
                        })
                    });
                    if repository[&alias].is_null() {
                        errors.push(json!({ "type": "NOT_FOUND", "path": ["repository", alias], "message": "none" }));
                    }
                }
            }
            "LabelsWithIds" => {
                let from: usize = body["variables"]["cursor"]
                    .as_str()
                    .map_or(0, |c| c.parse().expect("a mark"));
                let nodes: Vec<Value> = self.labels.iter().enumerate().skip(from).take(100)
                    .map(|(i, name)| json!({ "id": format!("LA_{i}"), "createdAt": stamp(1), "name": name }))
                    .collect();
                let end = from + nodes.len();
                repository["labels"] = json!({
                    "totalCount": self.labels.len() + self.uncounted,
                    "pageInfo": { "hasNextPage": end < self.labels.len(), "endCursor": end.to_string() },
                    "nodes": nodes,
                });
            }
            "IssueEventsMoved" => {
                let events: Vec<&Value> = self.tickets[&self.asked[0]]
                    .1
                    .iter()
                    .filter(|e| e["__typename"] == "TransferredEvent")
                    .collect();
                repository["issue"] = json!({
                    "number": self.asked[0], "milestone": null,
                    "events": { "pageInfo": { "hasNextPage": false, "endCursor": null }, "nodes": events },
                });
            }
            other => assert_eq!(other, "a question of these laws"),
        }
        let mut whole = json!({ "data": { "repository": repository } });
        if !errors.is_empty() {
            whole["errors"] = errors.into();
        }
        answered(200, &[], whole.to_string().as_bytes())
    }

    /// A call to the component over this GitHub, and the requests it made.
    fn call<R>(
        &self,
        method: &'static str,
        asked: Vec<u64>,
        law: impl FnOnce(&Tickets) -> R,
    ) -> (R, usize) {
        let mut site = self.clone();
        site.asked = asked;
        let (got, sent) = answering(
            method,
            move |request| {
                let got = site.answer(request);
                if !site.changing.is_empty() {
                    site.labels = site.changing.remove(0);
                }
                got
            },
            || law(&Tickets::default()),
        );
        (got, sent.len())
    }

    fn since(&self, asked: &[u64]) -> Vec<String> {
        let keys: Vec<_> = asked
            .iter()
            .map(|no| wit_site::TicketKey::Number(no.to_string()))
            .collect();
        let (told, sent) = self.call("tickets.parts_since", asked.to_vec(), |t| {
            t.parts_since(keys)
        });
        assert_eq!(sent, 1, "ten tickets are one question");
        let order: Vec<_> = told
            .iter()
            .map(|(key, _)| ticket_number(key).expect("a number").to_string())
            .collect();
        assert_eq!(order, asked.iter().map(u64::to_string).collect::<Vec<_>>());
        told.iter()
            .map(|(_, answer)| answer.as_ref().map_or_else(word, |_| "ok".to_string()))
            .collect()
    }
}

/// The number of a key, 0 for one that has none: no ticket has that.
fn number_of(key: &TicketKey) -> u64 {
    match key {
        TicketKey::Number(no) => no.get(),
        TicketKey::Key(_) => 0,
    }
}

fn no(n: u64) -> TicketKey {
    TicketKey::Number(NonZeroU64::new(n).expect("a number"))
}

fn from_world<T>(answer: Result<T, wit_site::Outcome>) -> Got<T> {
    answer.map_err(crate::bindings::outcome_from_world)
}

fn reference(parent: &Value) -> Option<ports::Ref<TicketKey>> {
    let number = parent.get("number")?.as_u64()?;
    Some(if parent["repository"]["databaseId"] == HERE {
        ports::Ref::Here(no(number))
    } else {
        ports::Ref::Elsewhere {
            project: ports::ProjectName::new(parent["repository"]["nameWithOwner"].as_str()?),
            item: ports::ItemName::new(number.to_string()),
        }
    })
}

fn unserved<T>() -> Got<T> {
    Err(Outcome::Refused(Refusal::Unsupported))
}

impl ports::Reports for GitHub {
    fn take_reports(&mut self) -> Got<Vec<ports::Report>> {
        unserved()
    }
}

impl ports::Cites for GitHub {
    fn cite(&self, _: &ports::Cite) -> String {
        String::new()
    }
    fn link(&self, _: &ports::Cite) -> Option<ports::WebLink> {
        None
    }
}

/// The three reads are the component's. `several` is GitHub's truth.
impl ports::Tickets for GitHub {
    fn parts_since(&mut self, keys: &[TicketKey]) -> Vec<(TicketKey, Got<ports::PartSince>)> {
        // The laws ask more than one question has places: ten at a time,
        // as a caller does.
        let mut told = Vec::new();
        for keys in keys.chunks(10) {
            let asked: Vec<u64> = keys.iter().map(number_of).collect();
            let words = asked
                .iter()
                .map(|no| wit_site::TicketKey::Number(no.to_string()))
                .collect();
            let (got, _) = self.call("tickets.parts_since", asked, |t| t.parts_since(words));
            told.extend(got.into_iter().map(|(key, answer)| {
                let key = no(ticket_number(&key)
                    .expect("a number")
                    .parse()
                    .expect("a number"));
                (
                    key,
                    from_world(answer).map(|told| {
                        let mut part = ports::PartSince::new();
                        part.parent = told.parent.map(|parent| match parent {
                            world::RefTicketKey::Here(key) => {
                                ports::Ref::Here(no(ticket_number(&key)
                                    .expect("a number")
                                    .parse()
                                    .expect("a number")))
                            }
                            world::RefTicketKey::Elsewhere(of) => ports::Ref::Elsewhere {
                                project: ports::ProjectName::new(of.project),
                                item: ports::ItemName::new(of.item),
                            },
                        });
                        part.since = told.since.map(At::new);
                        part.by = told.by.map(|by| {
                            let mut account = ports::Account::new(
                                {
                                    assert!(matches!(by.realm, world::Realm::CodeHost));
                                    ports::Realm::CodeHost
                                },
                                ports::Login::new(by.login),
                                ports::AccountKind::Person,
                            );
                            account.id = by.id.map(ports::AccountId::new);
                            account
                        });
                        part
                    }),
                )
            }));
        }
        told
    }
    fn label_names(&mut self, bound: Bound) -> Got<ports::LabelNames> {
        let (got, _) = self.call("tickets.label_names", Vec::new(), |t| {
            t.label_names(bound.get())
        });
        from_world(got).map(|told| {
            use world::LabelUnfit as W;
            let mut names = ports::LabelNames::new();
            names.names = told
                .names
                .into_iter()
                .map(|n| ports::LabelName::new(n).expect("a name"))
                .collect();
            names.left_out = told
                .left_out
                .into_iter()
                .map(|row| {
                    let why = match row.why {
                        W::Empty => ports::LabelUnfit::Empty,
                        W::TooLong => ports::LabelUnfit::TooLong,
                        W::Control => ports::LabelUnfit::Control,
                        W::Unknown => ports::LabelUnfit::Unknown,
                    };
                    ports::LabelLeftOut::new(why, row.count)
                })
                .collect();
            names
        })
    }
    fn history(
        &mut self,
        key: &TicketKey,
        _: ports::Window,
        only: Option<&[HappenedKind]>,
    ) -> Got<ports::Took<ports::TicketEvent>> {
        assert_eq!(only, Some(&[HappenedKind::Unknown][..]));
        let asked = number_of(key);
        let (got, _) = self.call("tickets.history", vec![asked], |t| {
            t.history(
                wit_site::TicketKey::Number(asked.to_string()),
                wit_site::Window::Whole(500),
                Some(vec![wit_site::HappenedKind::Unknown]),
            )
        });
        from_world(got).map(|told| {
            let mut took = ports::Took::default();
            took.items = told
                .items
                .into_iter()
                .map(|event| {
                    assert!(matches!(event.what, world::Happened::Unknown));
                    let mut told = ports::TicketEvent::new(ports::Happened::Unknown);
                    told.at = event.at.map(At::new);
                    told
                })
                .collect();
            took.more = told.more;
            took
        })
    }
    fn several(&mut self, keys: &[TicketKey]) -> Vec<(TicketKey, Got<ports::TicketDigest>)> {
        let of = |key: &TicketKey| {
            let (parent, _) = self.tickets.get(&number_of(key)).ok_or(Outcome::NotFound)?;
            let mut digest = ports::TicketDigest::new(
                key.clone(),
                ports::TicketState::Open,
                at(0),
                at(0),
                ports::Revision::new("1"),
                ports::WebLink::new("https://github.com/acme/widget/issues/1").expect("a link"),
            );
            digest.parent = reference(parent);
            digest.labels = self.labels.clone();
            Ok(digest)
        };
        keys.iter().map(|key| (key.clone(), of(key))).collect()
    }
    fn ticket(
        &mut self,
        _: &TicketKey,
        _: ports::Depth,
        _: Option<ports::Window>,
    ) -> Got<ports::Ticket> {
        unserved()
    }
    fn what_is(&mut self, _: NonZeroU64) -> Got<ports::Item> {
        unserved()
    }
    fn what_are(&mut self, _: &[NonZeroU64]) -> Vec<(NonZeroU64, Got<ports::Item>)> {
        Vec::new()
    }
    fn list(&mut self, _: &ports::Filter, _: Bound) -> Got<ports::Whole<ports::TicketDigest>> {
        unserved()
    }
    fn recent(
        &mut self,
        _: &ports::Filter,
        _: NonZeroU32,
    ) -> Got<ports::Took<ports::TicketDigest>> {
        unserved()
    }
    fn count(&mut self, _: &ports::Filter) -> Got<u64> {
        unserved()
    }
    fn several_with_closers(
        &mut self,
        _: &[TicketKey],
    ) -> Vec<(TicketKey, Got<ports::WithCloser>)> {
        Vec::new()
    }
    fn notes(&mut self, _: &TicketKey, _: ports::Window) -> Got<ports::Took<ports::Comment>> {
        unserved()
    }
    fn note_edits(&mut self, _: &ports::CommentId, _: Bound) -> Got<ports::Whole<ports::Edit>> {
        unserved()
    }
    fn blockers(&mut self, _: &TicketKey) -> Got<ports::Whole<ports::Blocker>> {
        unserved()
    }
    fn parts(&mut self, _: &TicketKey) -> Got<ports::Whole<ports::Part>> {
        unserved()
    }
    fn closed_since(
        &mut self,
        _: &ports::Filter,
        _: At,
        _: Bound,
    ) -> Got<ports::Whole<ports::ClosedTicket>> {
        unserved()
    }
    fn search(
        &mut self,
        _: &str,
        _: ports::Within,
        _: Option<bool>,
        _: NonZeroU32,
    ) -> Got<ports::Took<ports::TicketDigest>> {
        unserved()
    }
    fn filed_by(
        &mut self,
        _: &ports::AccountId,
        _: At,
        _: Bound,
    ) -> Got<ports::Whole<ports::Filed>> {
        unserved()
    }
    fn find_marked(
        &mut self,
        _: &ports::Mark,
        _: &ports::MarkerKind,
        _: &ports::MarkerKey,
        _: Option<bool>,
    ) -> Got<ports::Whole<TicketKey>> {
        unserved()
    }
    fn kinds(&mut self) -> Got<ports::Whole<ports::Kind>> {
        unserved()
    }
    fn marks(&mut self, _: Bound) -> Got<ports::Whole<ports::MarkHeld>> {
        unserved()
    }
    fn targets(&mut self, _: Bound) -> Got<ports::Whole<ports::Target>> {
        unserved()
    }
    fn delta(&mut self, _: Option<&ports::Cursor>, _: Bound) -> Got<ports::TicketDelta> {
        unserved()
    }
    fn new_ticket_link(&self, _: &str, _: &str) -> ports::WebLink {
        ports::WebLink::new("https://github.com/acme/widget/issues/new").expect("a link")
    }
}

fn holds(law: Law) {
    let said = law.map_err(|broken| format!("{}: {}", broken.law, broken.what));
    assert_eq!(said, Ok(()));
}

/// The tickets of the laws, each a shape of its links.
fn github() -> GitHub {
    let tickets = [
        // Linked, taken off and linked again.
        (
            1,
            parent(50, HERE),
            vec![
                linked(1, parent(50, HERE)),
                removed(2),
                linked(3, parent(50, HERE)),
            ],
        ),
        // Another parent between.
        (
            2,
            parent(50, HERE),
            vec![
                linked(1, parent(50, HERE)),
                linked(2, parent(51, HERE)),
                linked(4, parent(50, HERE)),
            ],
        ),
        // The newest event is a removal, and the ticket has a parent.
        (
            3,
            parent(50, HERE),
            vec![linked(1, parent(50, HERE)), removed(5)],
        ),
        // Moved after its link, and before it.
        (4, parent(50, 2), vec![linked(6, parent(50, 2)), moved(7)]),
        (
            5,
            parent(50, HERE),
            vec![moved(8), linked(9, parent(50, HERE))],
        ),
        // No event of the link, moved or not.
        (6, parent(50, HERE), vec![]),
        (7, parent(50, HERE), vec![moved(10)]),
        // A part of none, whatever came before.
        (
            8,
            Value::Null,
            vec![linked(1, parent(50, HERE)), removed(2), moved(3)],
        ),
        // The newest link is to another parent: the same number elsewhere.
        (9, parent(50, HERE), vec![linked(11, parent(50, 2))]),
        // The newest link names no parent the reader may see.
        (10, parent(50, HERE), vec![linked(12, Value::Null)]),
    ];
    GitHub {
        tickets: tickets
            .into_iter()
            .map(|(n, parent, events)| (n, (parent, events)))
            .collect(),
        ..Default::default()
    }
}

/// The ports' laws of `parts-since` hold of the component: one answer for
/// each key, the parent the digest says, and the time and account of the
/// newest link or of the later move, none where no time proves the link.
#[test]
fn the_ports_laws_of_a_parts_time_hold() {
    let mut site = github();
    let keys: Vec<TicketKey> = (1..=10).map(no).collect();
    holds(parts::one_answer_for_each_key(&mut site, &keys, &no(99)));
    let by = |hour: u64| Some(ports::AccountId::new(hour.to_string()));
    let some = |n: u64, hour: u64| (no(n), Some(at(hour)), by(hour));
    let none = |n: u64| (no(n), None, None);
    let want = [
        some(1, 3),
        some(2, 4),
        none(3),
        some(4, 7),
        some(5, 9),
        none(6),
        none(7),
        none(8),
        none(9),
        none(10),
    ];
    holds(parts::since_the_newest_link(&mut site, &want));
}

/// An event the site counts and does not show is `Unread(Cut)` for its
/// ticket alone, a link's and a move's alike. One it gives no time leaves
/// the parent without one.
#[test]
fn a_link_or_a_move_not_shown_is_cut_and_one_without_a_time_gives_none() {
    let mut site = github();
    // GitHub answers a hidden event as null: held here by its kind.
    for (n, hidden) in [(20, "events"), (21, "timelineItems")] {
        let mut told = github();
        told.asked = vec![1, 2];
        let (got, _) = answering(
            "tickets.parts_since",
            move |request| {
                let mut answer = told.answer(request)?;
                let mut body: Value = serde_json::from_slice(&answer.body).expect("JSON");
                body["data"]["repository"]["s0"][hidden]["nodes"] = json!([null]);
                answer.body = body.to_string().into_bytes();
                Ok(answer)
            },
            || {
                Tickets::default().parts_since(vec![
                    wit_site::TicketKey::Number("1".to_string()),
                    wit_site::TicketKey::Number("2".to_string()),
                ])
            },
        );
        assert!(unread_of(&got[0].1, Unread::Cut), "{n}: {hidden}");
        assert!(got[1].1.is_ok());
    }
    let mut link = linked(3, parent(50, HERE));
    link["createdAt"] = Value::Null;
    let mut move_of = moved(4);
    move_of["createdAt"] = Value::Null;
    site.tickets.insert(1, (parent(50, HERE), vec![link]));
    site.tickets.insert(
        2,
        (parent(50, HERE), vec![linked(3, parent(50, HERE)), move_of]),
    );
    let want = [(no(1), None, None), (no(2), None, None)];
    holds(parts::since_the_newest_link(&mut site, &want));
}

/// A ticket linked at the first hour and moved at the seventh, the words
/// of `told` in place of those its list `key` holds.
fn listed(key: &'static str, told: Value) -> Result<wit_site::PartSince, wit_site::Outcome> {
    let mut site = GitHub::default();
    let events = vec![linked(1, parent(50, HERE)), moved(7)];
    site.tickets.insert(1, (parent(50, HERE), events));
    site.asked = vec![1];
    let (got, sent) = answering(
        "tickets.parts_since",
        move |request| {
            let mut answer = site.answer(request)?;
            let mut body: Value = serde_json::from_slice(&answer.body).expect("JSON");
            let list = &mut body["data"]["repository"]["s0"][key];
            for (word, value) in told.as_object().expect("the words") {
                list[word] = value.clone();
            }
            answer.body = body.to_string().into_bytes();
            Ok(answer)
        },
        || Tickets::default().parts_since(vec![wit_site::TicketKey::Number("1".to_string())]),
    );
    assert_eq!((got.len(), sent.len()), (1, 1));
    got.into_iter().next().expect("one answer").1
}

/// The time of [`listed`], in hours.
fn hour_of(key: &'static str, told: Value) -> Option<At> {
    listed(key, told).expect("an answer").since.map(At::new)
}

/// A move the site counts and leaves out of its list is `Unread(Cut)`,
/// never the older time of the link; a link left out the same way is cut
/// too. A count that is missing or no number is not zero, and a list that
/// counts none and shows one is no answer.
#[test]
fn a_move_counted_and_left_out_is_no_older_time() {
    for list in ["events", "timelineItems"] {
        for told in [
            json!({ "totalCount": 1, "nodes": [] }),
            json!({ "totalCount": 2, "nodes": [] }),
            json!({ "totalCount": null, "nodes": [] }),
            json!({ "totalCount": "0", "nodes": [] }),
            json!({ "totalCount": -1, "nodes": [] }),
            json!({ "totalCount": null }),
            json!({ "totalCount": 0, "nodes": [null] }),
        ] {
            let said = told.to_string();
            let got = listed(list, told);
            assert!(unread_of(&got, Unread::Cut), "{list}: {said}");
        }
        let got = listed(list, json!({ "totalCount": 0 }));
        assert!(unread_of(&got, Unread::Malformed), "{list}");
    }
    // None counted and none shown: never moved, and never linked.
    let none = json!({ "totalCount": 0, "nodes": [] });
    assert_eq!(hour_of("timelineItems", none.clone()), Some(at(1)));
    assert_eq!(hour_of("events", none), None);
}

/// Each list is asked for its newest event alone and for its count, for
/// every ticket: a count above the one event shown is no gap, and the
/// answer has that event's time.
#[test]
fn a_count_above_the_newest_event_leaves_its_time() {
    let text = &crate::corpus::document("PartsSince")
        .expect("the text")
        .text;
    for kinds in [
        "PARENT_ISSUE_ADDED_EVENT, PARENT_ISSUE_REMOVED_EVENT",
        "TRANSFERRED_EVENT",
    ] {
        let asks = format!("timelineItems(itemTypes: [{kinds}], last: 1) {{ totalCount nodes {{");
        assert_eq!(text.matches(&asks).count(), 10, "{kinds}");
    }
    let link = json!({ "totalCount": 3, "nodes": [linked(9, parent(50, HERE))] });
    assert_eq!(hour_of("events", link), Some(at(9)));
    let step = json!({ "totalCount": 3, "nodes": [moved(8)] });
    assert_eq!(hour_of("timelineItems", step), Some(at(8)));
}

/// A history asked for the unknown kind holds the ticket's move with its
/// time, and nothing of a ticket that never moved.
#[test]
fn a_move_into_the_project_is_the_unknown_kind_of_a_history() {
    let mut site = github();
    holds(parts::a_move_is_in_the_history(&mut site, &no(4), at(7)));
    let told = ports::Tickets::history(
        &mut site,
        &no(1),
        ports::Window::Last(NonZeroU32::MIN),
        Some(&[HappenedKind::Unknown]),
    );
    assert!(told.expect("a history").items.is_empty());
}

/// An error under one ticket is that ticket's word, and a ticket answered
/// from another project or by another number is never taken for the one
/// asked: the others stand.
#[test]
fn a_part_that_fails_fails_alone() {
    let ok = "ok".to_string();
    let said = |outcome| word(&crate::bindings::outcome_to_world(outcome));
    let alone = |outcome| vec![ok.clone(), said(outcome), ok.clone()];
    for (kind, want) in [
        ("FORBIDDEN", Outcome::Forbidden),
        ("SERVICE_UNAVAILABLE", Outcome::Unread(Unread::Inconsistent)),
    ] {
        let mut site = github();
        site.errors =
            vec![json!({ "type": kind, "path": ["repository", "s1", "parent"], "message": "no" })];
        assert_eq!(site.since(&[1, 2, 3]), alone(want));
    }
    // Another ticket of this project in the place of the one asked.
    let mut site = github();
    site.renumbered.insert(2, 7);
    assert_eq!(
        site.since(&[1, 2, 3]),
        alone(Outcome::Unread(Unread::Inconsistent))
    );
    // A ticket that moved: answered from its new place, or not at all.
    let mut site = github();
    site.elsewhere.insert(2, 2);
    assert_eq!(
        site.since(&[1, 2, 3]),
        alone(Outcome::Conflict(Lost::Elsewhere))
    );
    site.stubbed = true;
    assert_eq!(
        site.since(&[1, 2, 3]),
        alone(Outcome::Conflict(Lost::Elsewhere))
    );
    site.tickets.remove(&2);
    assert_eq!(site.since(&[1, 2, 3]), alone(Outcome::NotFound));
}

/// What is wrong with the whole question is every key's outcome, one for
/// each in the order asked, a key asked twice twice. A host that has no
/// route for it is `Refused(Unsupported)`, never an answer.
#[test]
fn a_fault_of_the_whole_question_is_every_parts() {
    use crate::bindings::tehas::adapter::outcome::Sent as S;
    let faults: Vec<(Result<Answer, Error>, Outcome)> = vec![
        (
            answered(502, &[], b"no"),
            Outcome::Unavailable {
                why: Passing::Server,
                sent: Sent::Maybe,
            },
        ),
        (
            Err(Error::Timeout(S::Maybe)),
            Outcome::Unavailable {
                why: Passing::Timeout,
                sent: Sent::Maybe,
            },
        ),
        (Err(Error::TooLarge), Outcome::Unread(Unread::TooLarge)),
        (
            Err(Error::Refused(Rule::Route)),
            Outcome::Refused(Refusal::Unsupported),
        ),
        (answered(403, &[], b"{}"), Outcome::Forbidden),
        (
            answered(200, &[], b"{\"data\":null}"),
            Outcome::Unread(Unread::Malformed),
        ),
    ];
    let key = |n: &str| wit_site::TicketKey::Number(n.to_string());
    for (reply, want) in faults {
        let ((told, rows), sent) = behind("tickets.parts_since", vec![reply], || {
            let tickets = Tickets::default();
            (
                tickets.parts_since(vec![key("3"), key("1"), key("3")]),
                Tickets::take_reports(&tickets),
            )
        });
        assert_eq!(sent.len(), 1, "{want:?}");
        let order: Vec<_> = told
            .iter()
            .map(|(key, _)| ticket_number(key).expect("a number"))
            .collect();
        assert_eq!(order, ["3", "1", "3"]);
        let said = word(&crate::bindings::outcome_to_world(want));
        assert!(
            told.iter()
                .all(|(_, answer)| answer.as_ref().is_err_and(|why| word(why) == said)),
            "{said}: {told:?}"
        );
        assert_eq!((rows.len(), rows[0].calls), (1, 1), "{said}");
    }
}

/// No key asks nothing; a key that is no number, a number that is no
/// number word and more keys than the question has places are refused for
/// every key, with nothing sent.
#[test]
fn a_part_that_cannot_be_asked_sends_nothing() {
    let key = |n: &str| wit_site::TicketKey::Number(n.to_string());
    let asked = |keys: Vec<wit_site::TicketKey>| {
        let count = keys.len();
        let (told, sent) = through(Vec::new(), || Tickets::default().parts_since(keys));
        assert!(sent.is_empty());
        assert_eq!(told.len(), count);
        told.iter()
            .map(|(_, answer)| word(answer.as_ref().expect_err("refused")))
            .collect::<Vec<_>>()
    };
    let said = |refusal| {
        word(&crate::bindings::outcome_to_world(Outcome::Refused(
            refusal,
        )))
    };
    assert!(asked(Vec::new()).is_empty());
    let named = wit_site::TicketKey::Key("AB-1".to_string());
    assert_eq!(
        asked(vec![key("1"), named]),
        vec![said(Refusal::Unsupported); 2]
    );
    assert_eq!(
        asked(vec![key("1"), key("7x")]),
        vec![said(Refusal::Invalid); 2]
    );
    assert_eq!(
        asked((1..=11).map(|n| key(&n.to_string())).collect()),
        vec![said(Refusal::Invalid); 11]
    );
}

/// Labels of every kind: marks of the closed set, names no mark can have,
/// and a name of each reason a list leaves one out.
fn held(count: usize) -> Vec<String> {
    let mut held = vec![
        "wide, name".to_string(),
        "epic".to_string(),
        String::new(),
        "x".repeat(256),
        "x".repeat(257),
        "two\nlines".to_string(),
        "y".repeat(300),
        " blank ends ".to_string(),
    ];
    held.extend((held.len()..count).map(|i| format!("label {i:03}")));
    held.truncate(count);
    held
}

/// The ports' laws of `label-names` hold of the component, for a project of
/// no label, of one page and of more.
#[test]
fn the_ports_laws_of_the_label_names_hold() {
    let bound = |n: u32| Bound::new(n).expect("a bound");
    for count in [0, 1, 8, 100, 101, 230] {
        let mut site = GitHub {
            labels: held(count),
            ..github()
        };
        holds(labels::every_label_is_named_or_counted(
            &mut site,
            &held(count),
            bound(500),
        ));
        if count > 1 {
            holds(labels::past_the_bound_is_cut(&mut site, count as u32));
            holds(labels::a_tickets_labels_are_in_the_list(
                &mut site,
                &[no(1)],
                bound(500),
            ));
        }
    }
}

/// A walk of the labels takes a request for each hundred, and the first
/// alone where the site says it holds more than the bound. A list that
/// changes while it is read is read once more; one that changes again is
/// `Unread(Inconsistent)`, never the part that was read.
#[test]
fn the_label_names_walk_the_marks_pages() {
    let site = GitHub {
        labels: held(230),
        ..github()
    };
    let ask = |site: &GitHub, bound| {
        site.call("tickets.label_names", Vec::new(), |t| t.label_names(bound))
    };
    let (got, sent) = ask(&site, 230);
    assert_eq!((got.expect("the names").names.len(), sent), (226, 3));
    let (got, sent) = ask(&site, 229);
    assert!(unread_of(&got, Unread::Cut));
    assert_eq!(sent, 1);
    // One label more after the first page.
    let once = GitHub {
        changing: vec![held(231)],
        ..site.clone()
    };
    let (got, sent) = ask(&once, 500);
    assert_eq!((got.expect("the names").names.len(), sent), (227, 2 + 3));
    let twice = GitHub {
        changing: vec![held(231), held(231), held(232)],
        ..site.clone()
    };
    let (got, sent) = ask(&twice, 500);
    assert!(unread_of(&got, Unread::Inconsistent));
    assert_eq!(sent, 4);
    // The last page ends short of the count, in both walks.
    let short = GitHub {
        uncounted: 1,
        ..site
    };
    let (got, sent) = ask(&short, 500);
    assert!(unread_of(&got, Unread::Inconsistent));
    assert_eq!(sent, 6);
}
