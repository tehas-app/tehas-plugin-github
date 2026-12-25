//! The laws of the three deltas over a list whose page of a hundred gets
//! no answer: too many long texts for one answer, or more than GitHub
//! finishes in time. GitHub is held here as two lists of nodes and one of
//! comments, each question answered from them as it asks; it is built
//! here and recorded from nowhere, but for the answer of `tests/made`.

use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

use serde_json::{json, Value};

use super::super::wit_site::GuestBlueprints;
use super::*;

/// The changes and issues one call of tehas asks at most.
const BOUND: u32 = 200;

/// The seconds a call has at the host, and those after which GitHub ends a
/// request it has not finished.
const CALL: u32 = 29;
const ENDED: u32 = 10;

/// The requests one call may send.
const REQUESTS: u32 = 100;

/// What answers a page of the changes or the issues in place of its nodes:
/// by the place its first item has in the list, and by its size.
type Instead = Rc<dyn Fn(usize, usize) -> Option<Result<Answer, Error>>>;

/// What one call spent: its seconds, its requests, and those of them that
/// GitHub did not finish.
#[derive(Clone, Copy, Debug, Default)]
struct Spent {
    seconds: u32,
    requests: u32,
    ended: u32,
    /// The items asked for alone.
    alone: u32,
}

/// GitHub as these laws hold it.
struct Held {
    pulls: Vec<(String, String)>,
    issues: Vec<(String, String)>,
    comments: Vec<(String, String)>,
    instead: Instead,
    /// The seconds an answered page of the changes or the issues takes, and
    /// one of another kind; a page not finished takes [`ENDED`].
    pace: (u32, u32),
    /// The kind of item the comments' page links name. In a pile every number
    /// is an issue and a change, which GitHub never has: there a comment is
    /// one of the list that reads it. None where each link stands as given.
    read_for: Cell<Option<&'static str>>,
    /// The last items of the lists that no page of them names yet, though each
    /// is answered alone.
    hidden: usize,
    /// The largest page of the comments that is answered.
    remarks_to: usize,
    /// The documents the host does not know.
    unknown: &'static [&'static str],
    /// The `date` of every page of the changes or the issues.
    date: Option<String>,
    /// The links of the changes that have more than a list gives.
    links: Vec<(u64, u64)>,
    /// What the question for links is told in place of them, by its change.
    untold: Untold,
}

/// What answers the question for the links of a change in place of them.
type Untold = Rc<dyn Fn(u64) -> Option<Result<Answer, Error>>>;

/// Every page as it stands.
fn whole_pages() -> Instead {
    Rc::new(|_, _| None)
}

/// The second `n` of the lists.
fn at(n: usize) -> String {
    format!(
        "2026-01-01T{:02}:{:02}:{:02}Z",
        n / 3600,
        n / 60 % 60,
        n % 60
    )
}

/// The `date` of an answer sent in the second `n` of the lists.
fn date(n: usize) -> String {
    let at = at(n);
    format!("Thu, 01 Jan 2026 {} GMT", &at[11..19])
}

/// The labels of an item, a hundred of the longest name where `full`.
fn labels(full: bool) -> Value {
    let mark = "\u{10348}".repeat(48);
    let nodes: Vec<_> = (0..if full { 100 } else { 0 })
        .map(|n| json!({"id": format!("LA_{n}"), "name": format!("{mark}{n}")}))
        .collect();
    json!({"totalCount": nodes.len(), "nodes": nodes})
}

/// A change with this text, its title, labels and links as many as a page
/// gives where `full`.
fn pull(no: usize, text: &str, full: bool) -> Value {
    let links: Vec<_> = (0..if full { 50 } else { 0 })
        .map(|n| {
            json!({"number": 1 + n,
                "repository": {"databaseId": 7, "nameWithOwner": "acme/widget"}})
        })
        .collect();
    json!({"number": no, "title": title(no, full),
        "url": format!("https://github.com/acme/widget/pull/{no}"),
        "state": "OPEN", "isDraft": false, "isCrossRepository": false,
        "headRefName": format!("work-{no}"), "headRefOid": "a".repeat(40),
        "baseRefName": "main", "baseRefOid": "b".repeat(40),
        "mergeable": "MERGEABLE", "mergeStateStatus": "CLEAN",
        "createdAt": at(0), "updatedAt": at(no), "lastEditedAt": null,
        "mergedAt": null, "closedAt": null,
        "additions": 3, "deletions": 1, "changedFiles": 1,
        "author": {"__typename": "User", "login": "octo-person", "databaseId": 101},
        "authorAssociation": "MEMBER",
        "editor": null, "mergedBy": null, "mergeCommit": null,
        "headRepository": {"databaseId": 7}, "body": text, "labels": labels(full),
        "closingIssuesReferences": {"totalCount": links.len(), "nodes": links}})
}

/// An issue, as [`pull`]; its parts as many as a page gives where `full`.
fn issue(no: usize, text: &str, full: bool) -> Value {
    let parts: Vec<_> = (0..if full { 100 } else { 0 })
        .map(|n| {
            json!({"number": 5000 + n, "title": title(n, full), "state": "OPEN",
                "url": format!("https://github.com/acme/widget/issues/{}", 5000 + n),
                "repository": {"databaseId": 7, "nameWithOwner": "acme/widget"}})
        })
        .collect();
    json!({"number": no, "title": title(no, full), "body": text,
        "state": "OPEN", "stateReason": null,
        "url": format!("https://github.com/acme/widget/issues/{no}"),
        "createdAt": at(0), "updatedAt": at(no), "closedAt": null,
        "author": {"__typename": "User", "login": "octo-person", "databaseId": 101},
        "issueType": null, "milestone": null, "labels": labels(full), "parent": null,
        "subIssues": {"totalCount": parts.len(), "nodes": parts,
            "pageInfo": {"hasNextPage": false, "endCursor": null}}})
}

fn title(no: usize, full: bool) -> String {
    match full {
        true => "\u{10348}".repeat(256),
        false => format!("Item {no}"),
    }
}

/// A comment on the item `no`, last touched in the second `n`.
fn comment(id: usize, no: usize, text: &str, n: usize) -> Value {
    json!({"id": id,
        "html_url": format!("https://github.com/acme/widget/issues/{no}#issuecomment-{id}"),
        "issue_url": format!("https://api.github.com/repos/acme/widget/issues/{no}"),
        "body": text, "user": {"login": "octo-person", "id": 101, "type": "User"},
        "created_at": at(0), "updated_at": at(n)})
}

/// As [`comment`], on a change.
fn change_comment(id: usize, no: usize, text: &str, n: usize) -> Value {
    let mut row = comment(id, no, text, n);
    row["html_url"] = format!("https://github.com/acme/widget/pull/{no}#issuecomment-{id}").into();
    row
}

/// Each item beside the second it was last touched in.
fn held_as(items: Vec<Value>) -> Vec<(String, String)> {
    let word = |item: &Value, name: &str| item[name].as_str().map(str::to_string);
    items
        .iter()
        .map(|item| {
            let touched = word(item, "updatedAt").or_else(|| word(item, "updated_at"));
            (touched.expect("a time"), item.to_string())
        })
        .collect()
}

/// The first `count` numbers as changes and as issues with this text.
fn pile(count: usize, text: &str, full: bool) -> Held {
    let numbers = 1..=count;
    Held {
        pulls: held_as(numbers.clone().map(|no| pull(no, text, full)).collect()),
        issues: held_as(numbers.map(|no| issue(no, text, full)).collect()),
        comments: Vec::new(),
        instead: whole_pages(),
        pace: (0, 0),
        read_for: Cell::new(Some("issues")),
        hidden: 0,
        remarks_to: 100,
        unknown: &[],
        date: Some(date(80_000)),
        links: Vec::new(),
        untold: Rc::new(|_| None),
    }
}

/// The header of a page of the comments that is not the last, as GitHub
/// writes it: the words of the question again, their signs escaped, beside
/// the number of the next page.
fn next_link(since: &str, size: usize) -> String {
    let since = match since {
        "" => String::new(),
        word => format!("since={}&", word.replace(':', "%3A")),
    };
    format!(
        "<https://api.github.com/repositories/7/issues/comments?{since}per_page={size}&sort=updated&direction=asc&state=all&page=2>; rel=\"next\""
    )
}

impl Held {
    /// The answer of one request, `spent` the seconds of its call so far
    /// and its requests.
    fn answer(&self, spent: &Cell<Spent>, request: &Outbound) -> Result<Answer, Error> {
        let (took, answer) = match request.path.as_str() {
            "/graphql" => self.page(request),
            path if path.ends_with("/issues/comments") => self.remarks(request),
            _ => (self.pace.1, self.one(request)),
        };
        let mut now = spent.get();
        now.seconds += took;
        now.requests += 1;
        now.ended += u32::from(took == ENDED);
        now.alone += u32::from(!request.path.ends_with("comments") && request.path != "/graphql");
        spent.set(now);
        if now.requests > REQUESTS {
            return Err(Error::Spent);
        }
        match now.seconds > CALL {
            true => Err(Error::Timeout(world::Sent::Maybe)),
            false => answer,
        }
    }

    fn page(&self, request: &Outbound) -> (u32, Result<Answer, Error>) {
        let (name, words) = question(request);
        if self.unknown.contains(&name.as_str()) {
            return (0, Err(Error::Refused(Rule::Route)));
        }
        if name == "ChangeCloses" {
            let told = (self.untold)(number(words["number"].as_str().expect("a number")));
            let took = told.as_ref().map_or(self.pace.0, |_| ENDED);
            return (
                took,
                told.unwrap_or_else(|| links_site(request, 7, &self.links)),
            );
        }
        let (list, all) = match name.starts_with("DeltaIssues") {
            true => ("issues", &self.issues),
            false => ("pullRequests", &self.pulls),
        };
        let all = &all[..all.len() - self.hidden];
        let since = words["since"].as_str().unwrap_or_default();
        let all: Vec<&str> = all
            .iter()
            .filter(|(touched, _)| touched.as_str() >= since)
            .map(|(_, node)| node.as_str())
            .collect();
        let gone = match list {
            "issues" => self.issues.len() - self.hidden - all.len(),
            _ => 0,
        };
        let size = words["first"].as_str().map_or(100, |n| n.parse().unwrap());
        let from: usize = words["cursor"]
            .as_str()
            .map_or(0, |c| c[1..].parse().unwrap());
        if let Some(answer) = (self.instead)(gone + from, size) {
            return (ENDED, answer);
        }
        let (nodes, more, next) = part(&all, &words, "cursor", 100);
        let info = json!({"hasNextPage": more, "endCursor": next});
        let body = format!(
            r#"{{"data":{{"repository":{{"databaseId":7,"{list}":{{"totalCount":{},"pageInfo":{info},"nodes":[{}]}}}}}}}}"#,
            all.len(),
            nodes.join(",")
        );
        let headers: Vec<_> = self
            .date
            .iter()
            .map(|date| ("date", date.as_str()))
            .collect();
        let answer = match body.len() > 16 << 20 {
            true => Err(Error::TooLarge),
            false => answered(200, &headers, body.as_bytes()),
        };
        (self.pace.0, answer)
    }

    fn remarks(&self, request: &Outbound) -> (u32, Result<Answer, Error>) {
        let word = |name: &str| {
            let pair = request.query.iter().find(|(key, _)| key == name);
            pair.map(|(_, word)| word.clone())
        };
        let since = word("since").unwrap_or_default();
        let size: usize = word("per_page").expect("a page size").parse().unwrap();
        if size > self.remarks_to {
            return (ENDED, answered(502, &[], b""));
        }
        let left: Vec<&str> = self
            .comments
            .iter()
            .filter(|(touched, _)| *touched >= since)
            .map(|(_, row)| row.as_str())
            .collect();
        let rows = &left[..left.len().min(size)];
        let link = next_link(&since, size);
        let headers: &[(&str, &str)] = match left.len() > size {
            true => &[("link", &link)],
            false => &[],
        };
        let mut body = format!("[{}]", rows.join(","));
        if let Some(kind) = self.read_for.get() {
            let page = |kind: &str| format!("https://github.com/acme/widget/{kind}/");
            body = body.replace(&page("issues"), &page(kind));
        }
        (self.pace.1, answered(200, headers, body.as_bytes()))
    }

    fn one(&self, request: &Outbound) -> Result<Answer, Error> {
        let no: usize = request.args[0].1.parse().expect("a number");
        // In a pile the item stands at its number, else it is looked for.
        let word = format!("\"number\":{no},");
        let find = |list: &[(String, String)]| {
            let at_place = list.get(no - 1).filter(|(_, node)| node.contains(&word));
            let found = at_place.or_else(|| list.iter().find(|(_, node)| node.contains(&word)));
            found.map(|(touched, _)| touched.clone())
        };
        let change = find(&self.pulls);
        let answer = match request.path.contains("/pulls/") {
            true => change.map(|touched| json!({"number": no, "updated_at": touched})),
            // The site answers a change as an issue too, and says what it is.
            false => find(&self.issues)
                .map(|touched| json!({"number": no, "updated_at": touched}))
                .or(change.map(|t| json!({"number": no, "updated_at": t, "pull_request": {}}))),
        };
        match answer {
            Some(item) => sent(item.to_string().into_bytes()),
            None => answered(404, &[], b"{}"),
        }
    }
}

/// One delta as every law here reads it: its items and its comments by
/// their numbers, whether more waits, and the cursor after it.
struct Told {
    items: Vec<u64>,
    comments: Vec<u64>,
    more: bool,
    next: String,
}

/// The three deltas: the method, its two documents, and how it is called.
type Delta = (
    &'static str,
    [&'static str; 2],
    fn(Option<String>) -> Result<Told, wit_site::Outcome>,
);

fn number(word: &str) -> u64 {
    word.parse().expect("a number")
}

const TICKETS: Delta = (
    "tickets.delta",
    ["DeltaIssues", "DeltaIssuesPage"],
    |from| {
        let got = Tickets::default().delta(from, BOUND)?;
        let key = |ticket: &wit_site::TicketDigest| match &ticket.key {
            wit_site::TicketKey::Number(no) | wit_site::TicketKey::Key(no) => number(no),
        };
        Ok(Told {
            items: got.tickets.iter().map(|t| key(&t.digest)).collect(),
            comments: Vec::new(),
            more: got.more,
            next: got.next,
        })
    },
);

const BLUEPRINTS: Delta = (
    "blueprints.delta",
    ["DeltaIssues", "DeltaIssuesPage"],
    |from| {
        let got = Blueprints::default().delta(from, BOUND)?;
        Ok(Told {
            items: got.blueprints.iter().map(|b| number(&b.no)).collect(),
            comments: got.comments.iter().map(|(_, c)| number(&c.id)).collect(),
            more: got.more,
            next: got.next,
        })
    },
);

const CHANGES: Delta = (
    "code-host.delta",
    ["DeltaPullsOldest", "DeltaPullsOldestPage"],
    |from| {
        let got = CodeHost::default().delta(from, BOUND)?;
        Ok(Told {
            items: got.changes.iter().map(|c| number(&c.no)).collect(),
            comments: got.comments.iter().map(|(_, c)| number(&c.id)).collect(),
            more: got.more,
            next: got.next,
        })
    },
);

const DELTAS: [Delta; 3] = [TICKETS, BLUEPRINTS, CHANGES];

/// One call of a delta from a cursor, and what it asked: each page of its
/// list by its document and size, and the count of all its requests.
fn call(
    held: &Rc<Held>,
    delta: Delta,
    from: Option<&str>,
) -> (Result<Told, wit_site::Outcome>, Vec<(String, u64)>, usize) {
    LEARNT.set(Default::default());
    let (got, pages, spent) = on_one_connection(held, delta, from);
    (got, pages, spent.requests as usize)
}

/// As [`call`], on the connection of the call before it, which knows the
/// sizes that one learnt; and what it spent.
fn on_one_connection(
    held: &Rc<Held>,
    delta: Delta,
    from: Option<&str>,
) -> (Result<Told, wit_site::Outcome>, Vec<(String, u64)>, Spent) {
    name_the_project();
    let (method, _, read) = delta;
    let (site, spent) = (Rc::clone(held), Rc::new(Cell::new(Spent::default())));
    let clock = Rc::clone(&spent);
    if held.read_for.get().is_some() {
        held.read_for.set(Some(match method {
            "code-host.delta" => "pull",
            _ => "issues",
        }));
    }
    let from = from.map(str::to_string);
    let answers = move |request: &Outbound| site.answer(&clock, request);
    // The judge behind [`answering`] wants every word of a route but its
    // cursor, and the first page of the issues has no `since`. There the
    // call in flight alone holds each request to the method's entry.
    let (got, asked) = match method {
        "code-host.delta" => answering(method, answers, || read(from)),
        _ => {
            ANSWERING.with(|held| *held.borrow_mut() = Some(Box::new(answers)));
            let got = through(Vec::new(), || read(from));
            ANSWERING.with(|held| held.borrow_mut().take());
            got
        }
    };
    let pages = asked
        .iter()
        .filter(|request| request.path == "/graphql")
        .map(question)
        .map(|(name, words)| {
            let size = words["first"].as_str().map_or(100, number);
            (name, size)
        })
        .collect();
    (got, pages, spent.get())
}

fn name_the_project() {
    <Site as wit_site::Guest>::configure_instance(wit_site::InstanceWords {
        owner: "acme".to_string(),
        name: "widget".to_string(),
    });
}

/// What the calls of a delta gave one after another, each from the cursor
/// of the one before, until one says no more waits.
struct Walked {
    items: Vec<u64>,
    comments: Vec<u64>,
    calls: Vec<Vec<u64>>,
    /// The most requests one of them made.
    most: usize,
}

/// Reads a delta to its end. Each call opens with the standing document at
/// its hundred, and moves its cursor or says that it is done.
fn walked(held: &Rc<Held>, delta: Delta) -> Walked {
    let (method, [standing, page], _) = delta;
    let mut walked = Walked {
        items: Vec::new(),
        comments: Vec::new(),
        calls: Vec::new(),
        most: 0,
    };
    let mut from: Option<String> = None;
    loop {
        let no = walked.calls.len() + 1;
        assert!(no < 100, "{method}: no end");
        let (got, pages, asked) = call(held, delta, from.as_deref());
        let told = got
            .map_err(|word| format!("{method}, call {no}: {word:?}"))
            .expect("a delta");
        assert_eq!(pages[0], (standing.to_string(), 100), "{method}, call {no}");
        for (name, size) in &pages {
            let want = if *size == 100 { standing } else { page };
            assert_eq!(name, want, "{method}, call {no}");
        }
        assert!(
            !told.more || from.as_ref() != Some(&told.next),
            "{method}, call {no}: stands still at {}",
            told.next
        );
        walked.items.extend(told.items);
        walked.comments.extend(told.comments);
        walked
            .calls
            .push(pages.iter().map(|(_, size)| *size).collect());
        walked.most = walked.most.max(asked);
        from = Some(told.next);
        if !told.more {
            return walked;
        }
    }
}

fn numbers(count: usize) -> Vec<u64> {
    (1..=count as u64).collect()
}

/// Whether the page of a hundred of both lists is one the component
/// refuses by its size, and its bytes.
fn first_page(held: &Held) -> (bool, usize) {
    let all: usize = held.pulls.iter().map(|(_, node)| node.len() + 1).sum();
    let nodes: Vec<&str> = held.pulls.iter().map(|(_, node)| node.as_str()).collect();
    let page = format!("[{}]", nodes.join(","));
    (super::super::too_large(page.as_bytes()).is_some(), all)
}

/// Thirty nine changes of the longest text, or as many issues, are read
/// whole by a number of calls, each of which moves its cursor.
#[test]
fn a_delta_of_the_longest_texts_is_read_by_smaller_pages() {
    let held = Rc::new(pile(39, &full_text(), true));
    assert!(first_page(&held).0, "past the line as one page");
    for delta in DELTAS {
        let got = walked(&held, delta);
        assert_eq!(got.items, numbers(39), "{}", delta.0);
        // Every page names a cursor, the last one too, so a list ends with
        // the page after its last item, which is empty.
        let want: &[&[u64]] = match delta.0 {
            "code-host.delta" => &[&[100, 25, 25, 25]],
            _ => &[&[100, 25, 5, 5, 5, 5, 5], &[100, 100]],
        };
        assert_eq!(got.calls, want, "{}", delta.0);
        assert!(got.most <= 8, "{}: {} requests", delta.0, got.most);
    }
}

/// A hundred changes of about a hundred kilobytes, the page GitHub answers
/// and the component does not open.
#[test]
fn a_delta_of_a_hundred_long_texts_is_read_by_smaller_pages() {
    let held = Rc::new(pile(100, &"\u{f6}".repeat(53_000), false));
    let (large, bytes) = first_page(&held);
    assert!(large && bytes > 10_000_000, "{bytes}");
    for delta in DELTAS {
        let got = walked(&held, delta);
        assert_eq!(got.items, numbers(100), "{}", delta.0);
        assert_eq!(got.calls, [[100, 25, 25, 25, 25, 25]], "{}", delta.0);
        assert!(got.most <= 7, "{}: {} requests", delta.0, got.most);
    }
}

/// The items one delta gives are held to one answer to tehas: what has no
/// room is left to the next call.
#[test]
fn a_delta_gives_no_more_than_one_answer_carries() {
    let held = Rc::new(pile(150, &full_text(), true));
    name_the_project();
    let from = Rc::clone(&held);
    let (got, _) = answering(
        "code-host.delta",
        move |request| from.answer(&Cell::new(Spent::default()), request),
        || CodeHost::default().delta(None, BOUND),
    );
    let got = got.expect("the delta");
    let holds: usize = got.changes.iter().map(crate::answer_size::held).sum();
    assert!(got.more && got.changes.len() > 25, "{}", got.changes.len());
    assert!(holds <= crate::answer_size::LIST_ROOM, "{holds}");
    for delta in DELTAS {
        assert_eq!(walked(&held, delta).items, numbers(150), "{}", delta.0);
    }
}

/// One item of the longest text, every sign of it written as an escape, is
/// read where it is alone on its page.
#[test]
fn one_longest_text_all_in_escapes_is_read_alone() {
    let mut held = pile(3, "a text", false);
    for list in [&mut held.pulls, &mut held.issues] {
        let node = &mut list[1].1;
        *node = node.replace(
            "\"a text\"",
            &format!("\"{}\"", r"\ud800\udf48".repeat(65_536)),
        );
        assert!(node.len() > 780_000);
    }
    held.instead = Rc::new(|from, size| {
        (from <= 1 && from + size > 1 && size > 1).then(|| answered(502, &[], b""))
    });
    let held = Rc::new(held);
    for delta in DELTAS {
        assert_eq!(walked(&held, delta).items, numbers(3), "{}", delta.0);
    }
}

/// Where a hundred, twenty five and five all end after GitHub's ten
/// seconds, every call still moves its cursor inside its own time.
#[test]
fn every_call_moves_where_only_a_page_of_one_is_finished_in_time() {
    // A call that goes on in the changes starts at the next one. In the
    // issues it reads the last one again first, so it asks two pages of one.
    let all = [((1, 1), 3), ((4, 1), 3), ((9, 1), 1)];
    for (pace, moved) in all {
        let mut held = pile(30, "a text", false);
        held.comments = held_as((1..=30).map(|n| comment(900 + n, n, "c", 40 + n)).collect());
        // A page that holds more than one item is the one not finished.
        held.instead =
            Rc::new(|from, size| (size > 1 && from + 1 < 30).then(|| answered(502, &[], b"")));
        held.pace = pace;
        let held = Rc::new(held);
        for delta in DELTAS.into_iter().rev().take(moved) {
            let got = walked(&held, delta);
            assert_eq!(got.items, numbers(30), "{} at {pace:?}", delta.0);
            // One size that was not finished, and the pages of one after it.
            assert_eq!(got.calls[0][..2], [100, 1], "{}", delta.0);
            let beside = if delta.0 == "tickets.delta" { 0 } else { 30 };
            assert_eq!(got.comments.len(), beside, "{} at {pace:?}", delta.0);
            assert!(got.most <= 100, "{}: {}", delta.0, got.most);
        }
    }
}

/// Issues last touched in one second are all read by pages of one, though
/// the list of the issues starts each call at that second again.
#[test]
fn issues_of_one_second_are_read_by_pages_of_one() {
    let mut held = pile(20, "a text", false);
    for (touched, node) in &mut held.issues {
        *node = node.replace(
            &format!("\"updatedAt\":\"{touched}\""),
            &format!("\"updatedAt\":\"{}\"", at(7)),
        );
        *touched = at(7);
    }
    held.instead = Rc::new(|_, size| (size > 1).then(|| answered(502, &[], b"")));
    let held = Rc::new(held);
    for delta in [TICKETS, BLUEPRINTS] {
        assert_eq!(walked(&held, delta).items, numbers(20), "{}", delta.0);
    }
}

/// The comments beside a long list are read as the list is: none is lost
/// or given twice, and long ones are asked for by smaller pages too.
#[test]
fn the_comments_beside_a_long_list_are_all_read() {
    let mut rows: Vec<_> = (1..=60)
        .map(|n| comment(900 + n, 1 + n % 39, "c", n))
        .collect();
    let all: BTreeSet<u64> = (901..=960).collect();
    for text in ["c".to_string(), full_text()] {
        for row in &mut rows {
            row["body"] = text.clone().into();
        }
        let mut held = pile(39, &full_text(), true);
        held.comments = held_as(rows.clone());
        let held = Rc::new(held);
        for delta in [BLUEPRINTS, CHANGES] {
            let got = walked(&held, delta);
            assert_eq!(got.items, numbers(39), "{}", delta.0);
            assert_eq!(got.comments.len(), 60, "{}", delta.0);
            assert_eq!(got.comments.into_iter().collect::<BTreeSet<_>>(), all);
        }
    }
}

/// A comment on an item still to come in the list waits for it, and the
/// list goes on where it was: from its start again, by pages of one, the
/// calls would end among the items already given.
///
/// Ninety items take thirty calls and one: a call gives three where only
/// pages of one are finished, since the three deltas of a poll share sixty
/// seconds and each ends early. By twenty five calls the poll was too long.
#[test]
fn a_comment_on_an_item_still_to_come_does_not_start_the_list_again() {
    let mut held = pile(90, "a text", false);
    held.comments = held_as(vec![comment(901, 80, "c", 1), comment(902, 81, "c", 200)]);
    held.instead =
        Rc::new(|from, size| (size > 1 && from + 1 < 90).then(|| answered(502, &[], b"")));
    let held = Rc::new(held);
    for delta in [BLUEPRINTS, CHANGES] {
        let got = walked(&held, delta);
        assert_eq!(got.items, numbers(90), "{}", delta.0);
        assert_eq!(got.comments, [901, 902], "{}", delta.0);
        assert!(got.calls.len() <= 31, "{}: {}", delta.0, got.calls.len());
    }
}

/// Comments on more items read before than one call has requests for, each
/// item asked for alone, are read by several calls. None of them fails.
///
/// They take up to twenty three calls, where five were enough when a call
/// asked as long as it had requests: two such calls were sixty seconds at a
/// second a question, and tehas then ends the poll and keeps none of it.
#[test]
fn comments_on_many_items_read_before_are_read_by_several_calls() {
    let mut held = pile(250, "a text", false);
    let rows = (1..=240).map(|n| comment(900 + n, n, "c", 1000 + n));
    held.comments = held_as(rows.collect());
    let held = Rc::new(held);
    for delta in [BLUEPRINTS, CHANGES] {
        let got = walked(&held, delta);
        assert_eq!(got.items, numbers(250), "{}", delta.0);
        let want: Vec<u64> = (901..=1140).collect();
        assert_eq!(got.comments, want, "{}", delta.0);
        assert!(got.calls.len() <= 23, "{}: {}", delta.0, got.calls.len());
    }
}

/// One item that GitHub never gives, alone on its page, on a made answer:
/// what came before it is given and more is said to wait; the next call,
/// which starts at the item, ends as unread or unavailable, never as a
/// list with nothing new.
#[test]
fn an_item_that_never_comes_holds_the_list_in_plain_words_on_a_made_answer() {
    for (status, headers, body) in super::super::made::answers("page-without-an-end") {
        for (before, delta) in [0, 1, 3, 9].iter().flat_map(|n| DELTAS.map(|d| (*n, d))) {
            let mut held = pile(12, "a text", false);
            let never = Answer {
                status,
                headers: headers.clone(),
                body: body.clone(),
            };
            held.instead = Rc::new(move |from, size| {
                (from <= before && from + size > before).then(|| Ok(never.clone()))
            });
            let held = Rc::new(held);
            let (mut items, mut from) = (Vec::new(), None);
            let word = loop {
                match call(&held, delta, from.as_deref()).0 {
                    Ok(told) => {
                        assert!(told.more && !told.items.is_empty(), "{}", delta.0);
                        items.extend(told.items);
                        from = Some(told.next);
                    }
                    Err(word) => break word,
                }
            };
            assert_eq!(items, numbers(before), "{} at {status}", delta.0);
            let plain = matches!(
                word,
                wit_site::Outcome::Unread(_) | wit_site::Outcome::Unavailable(_)
            );
            assert!(plain, "{} at {status}: {word:?}", delta.0);
        }
    }
}

/// A list whose first page is answered is asked by its standing document
/// alone, page for page as ever.
#[test]
fn an_ordinary_delta_asks_its_standing_document_alone() {
    let held = Rc::new(pile(130, "a text", false));
    for delta in DELTAS {
        let got = walked(&held, delta);
        assert_eq!(got.items, numbers(130), "{}", delta.0);
        assert_eq!(got.calls, [[100, 100, 100]], "{}", delta.0);
    }
}

/// A tehas that does not know the smaller page is told what it was told
/// before: the page is too large.
#[test]
fn a_host_without_the_smaller_page_is_told_the_page_is_too_large() {
    let mut held = pile(39, &full_text(), true);
    held.unknown = &["DeltaIssuesPage", "DeltaPullsOldestPage"];
    let held = Rc::new(held);
    for delta in DELTAS {
        let (got, _, _) = call(&held, delta, None);
        let word = got.err().expect("no answer");
        let large = crate::bindings::outcome_to_world(Outcome::Unread(Unread::TooLarge));
        assert_eq!(format!("{word:?}"), format!("{large:?}"), "{}", delta.0);
    }
}

/// An answer past GitHub's resource limits, with this beside that word.
fn past_limits(data: &str) -> Result<Answer, Error> {
    let body = format!(
        r#"{{"data": {data}, "errors": [{{"type": "RESOURCE_LIMITS_EXCEEDED", "message": "x"}}]}}"#
    );
    answered(200, &[], body.as_bytes())
}

/// What stands beside that word: nothing, or an answer with a hole in it.
const BESIDE_IT: [&str; 2] = ["null", r#"{"repository": null}"#];

/// The calls of a delta to its first failure: the items they gave and the
/// failure, or None where the list ended.
fn to_the_failure(held: &Rc<Held>, delta: Delta) -> (Told, Option<wit_site::Outcome>) {
    let mut all = Told {
        items: Vec::new(),
        comments: Vec::new(),
        more: true,
        next: String::new(),
    };
    for _ in 0..100 {
        let from = (!all.next.is_empty()).then(|| all.next.clone());
        let told = match call(held, delta, from.as_deref()).0 {
            Err(word) => return (all, Some(word)),
            Ok(told) => told,
        };
        assert!(
            from.as_ref() != Some(&told.next) || !told.more,
            "{}",
            delta.0
        );
        all.items.extend(told.items);
        all.comments.extend(told.comments);
        all.next = told.next;
        if !told.more {
            return (all, None);
        }
    }
    (all, None)
}

fn is_plain(word: &wit_site::Outcome) -> bool {
    matches!(
        word,
        wit_site::Outcome::Unread(_) | wit_site::Outcome::Unavailable(_)
    )
}

/// A page past GitHub's resource limits is asked smaller, whatever stands
/// beside that word.
#[test]
fn a_page_past_the_resource_limits_is_asked_smaller_in_both_forms() {
    for data in BESIDE_IT {
        for delta in DELTAS {
            let mut held = pile(12, "a text", false);
            held.instead = Rc::new(move |_, size| (size > 1).then(|| past_limits(data)));
            let got = walked(&Rc::new(held), delta);
            assert_eq!(got.items, numbers(12), "{}: {data}", delta.0);
        }
    }
}

/// One item past the limits alone on its page: the ones before it are
/// given, and the next call says that the item cannot be read.
#[test]
fn what_stands_before_an_item_past_the_resource_limits_is_given() {
    for data in BESIDE_IT {
        for delta in DELTAS {
            let mut held = pile(12, "a text", false);
            held.instead = Rc::new(move |from, size| {
                (from <= 2 && from + size > 2).then(|| past_limits(data))
            });
            let (got, word) = to_the_failure(&Rc::new(held), delta);
            assert_eq!(got.items, numbers(2), "{}: {data}", delta.0);
            let word = word.expect("a failure");
            assert!(is_plain(&word), "{}: {data}: {word:?}", delta.0);
        }
    }
}

/// A page of a hundred that fails behind an answered one leaves what that
/// one gave, and the next call says the failure.
#[test]
fn a_later_page_that_fails_leaves_what_came_before_it() {
    for delta in DELTAS {
        let mut held = pile(130, "a text", false);
        held.instead = Rc::new(|from, _| (from >= 99).then(|| answered(200, &[], b"no answer")));
        let (got, word) = to_the_failure(&Rc::new(held), delta);
        assert_eq!(got.items, numbers(100), "{}", delta.0);
        assert!(is_plain(&word.expect("a failure")), "{}", delta.0);
    }
}

/// The cursor of a caller who has six hundred changes and is sent back to
/// the start of their list.
fn from_the_start() -> String {
    format!("v1 changes i={}:600 c=- p=-", 1_767_225_600 + 600)
}

/// A walk over changes already taken moves its place with every call, also
/// where GitHub ends every page but those of one, or fails on the way. It
/// says that more waits, though it gives nothing: tehas tells its agents how
/// far all three lists are read, and this one is not read to its end.
#[test]
fn a_walk_over_taken_changes_moves_with_every_call() {
    for fails in [usize::MAX, 7] {
        let mut held = pile(601, "a text", false);
        held.pace = (1, 1);
        held.instead =
            Rc::new(move |from, size| (size > 1 || from == fails).then(|| answered(502, &[], b"")));
        let held = Rc::new(held);
        let mut from = from_the_start();
        let mut places = BTreeSet::from([from.clone()]);
        let word = loop {
            let (got, _, spent) = {
                LEARNT.set(Default::default());
                on_one_connection(&held, CHANGES, Some(&from))
            };
            assert!(spent.seconds <= 14 || fails == 7, "{spent:?}");
            match got {
                Ok(told) if told.items.is_empty() => {
                    assert!(told.more, "{}", told.next);
                    assert!(places.insert(told.next.clone()), "stands at {}", told.next);
                    from = told.next;
                }
                Ok(told) => {
                    assert_eq!(told.items, [601]);
                    break None;
                }
                Err(word) => break Some(word),
            }
        };
        match fails {
            7 => assert!(from.ends_with(" p=c7") && word.as_ref().is_some_and(is_plain)),
            _ => assert!(word.is_none() && places.len() <= 151, "{}", places.len()),
        }
    }
}

/// A comment on a change made while the list was read sends no call back to
/// the start of the list, and a second pass that fails does not take the
/// place of the first.
#[test]
fn a_comment_on_a_new_change_keeps_the_place_of_the_list() {
    for (hidden, pace) in [(1, 1), (1, 9), (2, 1), (usize::MAX, 1)] {
        let mut held = pile(600, "a text", false);
        held.comments = held_as(vec![
            comment(900, 599, "c", 599),
            comment(901, 600, "c", 600),
        ]);
        held.pace = (pace, 1);
        // The last change is not on the first `hidden` pages that reach it.
        let short: Vec<_> = held.pulls[..599].to_vec();
        let reads = Cell::new(0);
        held.instead = Rc::new(move |from, size| {
            if size > 1 && from + 1 < 600 {
                return Some(answered(502, &[], b""));
            }
            if from + size < 600 {
                return None;
            }
            reads.set(reads.get() + 1);
            (reads.get() <= hidden).then(|| {
                let nodes: Vec<&str> = short.iter().skip(from).map(|(_, n)| n.as_str()).collect();
                let nodes = nodes.join(",");
                sent(
                    format!(
                        r#"{{"data":{{"repository":{{"databaseId":7,"pullRequests":{{"totalCount":599,"pageInfo":{{"hasNextPage":false,"endCursor":null}},"nodes":[{nodes}]}}}}}}}}"#
                    )
                    .into_bytes(),
                )
            })
        });
        let held = Rc::new(held);
        let mut from = format!("v1 changes i={}:598 c=- p=c597", 1_767_225_600 + 598);
        let (mut items, mut comments) = (Vec::new(), Vec::new());
        let calls = if hidden == usize::MAX { 12 } else { 4 };
        for no in 1..=calls {
            let told = call(&held, CHANGES, Some(&from)).0;
            let told = told
                .map_err(|word| format!("{hidden} at {pace}, call {no}: {word:?}"))
                .expect("a delta");
            items.extend(told.items);
            comments.extend(told.comments);
            from = told.next;
        }
        assert!(comments.starts_with(&[900]), "{comments:?}");
        if hidden != usize::MAX {
            assert_eq!(items, [599, 600], "{hidden} at {pace}");
            assert_eq!(comments, [900, 901], "{hidden} at {pace}");
        }
    }
}

/// Comments of one second past the largest page GitHub gives are never
/// passed over in silence: the next larger page is asked, and where that
/// gets no answer the call says so.
#[test]
fn comments_of_one_second_are_never_passed_over() {
    for (count, largest, reads) in [
        (12, 5, false),
        (12, 25, true),
        (30, 25, false),
        (130, 100, false),
    ] {
        for delta in [BLUEPRINTS, CHANGES] {
            let mut held = pile(3, "a text", false);
            let rows = (1..=count).map(|n| comment(900 + n, 1, "c", 50));
            let after = comment(1990, 2, "c", 60);
            held.comments = held_as(rows.chain([after]).collect());
            held.remarks_to = largest;
            let (got, word) = to_the_failure(&Rc::new(held), delta);
            let what = format!("{}: {count} by {largest}", delta.0);
            assert_eq!(got.items, numbers(3), "{what}");
            assert_eq!(word.is_none(), reads, "{what}: {word:?}");
            let given = if reads { count + 1 } else { largest };
            assert_eq!(got.comments.len(), given, "{what}");
        }
    }
}

/// Where no page of the comments is answered and there is nothing else to
/// give, the delta is a failure and no empty answer.
#[test]
fn comments_that_never_come_are_no_empty_answer() {
    for delta in [BLUEPRINTS, CHANGES] {
        let mut held = pile(0, "a text", false);
        held.comments = held_as(vec![comment(901, 1, "c", 50)]);
        held.remarks_to = 0;
        let (got, _, _) = call(&Rc::new(held), delta, None);
        assert!(got.err().as_ref().is_some_and(is_plain), "{}", delta.0);
    }
}

/// Short comments behind a page GitHub did not finish are read to their
/// end by smaller pages, one of which is not taken for the last; and one
/// page that was not finished is all a call meets.
#[test]
fn the_comments_go_from_a_hundred_to_the_smallest_page() {
    for delta in [BLUEPRINTS, CHANGES] {
        let mut held = pile(3, "a text", false);
        let rows = (1..=40).map(|n| comment(900 + n, 1, "c", 50 + n));
        held.comments = held_as(rows.collect());
        held.remarks_to = 5;
        held.pace = (1, 1);
        let held = Rc::new(held);
        LEARNT.set(Default::default());
        let (_, _, spent) = on_one_connection(&held, delta, None);
        assert_eq!(spent.ended, 1, "{}", delta.0);
        let got = walked(&held, delta);
        let want: Vec<u64> = (901..=940).collect();
        assert_eq!(got.comments, want, "{}", delta.0);
    }
}

/// A read asks for no more than one answer can carry: the lists end at the
/// page that filled it.
#[test]
fn a_read_asks_no_page_past_the_room_of_an_answer() {
    let held = Rc::new(pile(150, &full_text(), true));
    let (_, pages, _) = call(&held, CHANGES, None);
    let sizes: Vec<u64> = pages.iter().map(|(_, size)| *size).collect();
    assert_eq!(sizes, [100, 25, 25, 25]);
    for delta in [BLUEPRINTS, CHANGES] {
        let mut held = pile(1, "a text", false);
        let rows = (1..=150).map(|n| comment(900 + n, 1, &full_text(), n));
        held.comments = held_as(rows.collect());
        let (got, _, asked) = call(&Rc::new(held), delta, None);
        assert!(got.is_ok_and(|told| told.more), "{}", delta.0);
        assert!(asked <= 7, "{}: {asked}", delta.0);
    }
}

/// The second pass of a call begins at the size the first one learnt.
#[test]
fn the_second_pass_begins_at_the_size_of_the_first() {
    let mut held = pile(3, "a text", false);
    held.comments = held_as(vec![comment(901, 2, "c", 9)]);
    held.pace = (1, 1);
    held.read_for.set(Some("pull"));
    // The list never gives the change of the comment.
    held.pulls.truncate(1);
    held.instead = Rc::new(|_, size| (size > 1).then(|| answered(502, &[], b"")));
    let site = pile(3, "a text", false);
    let spent = Rc::new(Cell::new(Spent::default()));
    let clock = Rc::clone(&spent);
    name_the_project();
    LEARNT.set(Default::default());
    let from = format!("v1 changes i={}:1 c=- p=-", 1_767_225_600 + 1);
    let answers = move |request: &Outbound| match request.path.contains("/pulls/") {
        true => site.answer(&clock, request),
        false => held.answer(&clock, request),
    };
    let (got, asked) = answering("code-host.delta", answers, || (CHANGES.2)(Some(from)));
    let got = got.expect("the delta");
    assert!(got.items.is_empty() && got.comments.is_empty());
    let lists = asked.iter().filter(|r| r.path == "/graphql").count();
    assert!(lists > 3, "two passes: {lists}");
    assert_eq!(spent.get().ended, 1);
}

/// A connection begins every list at the standing hundred, keeps the size
/// it learnt, each list its own, and tries the next larger one in the call
/// after one that met no refusal.
#[test]
fn a_learnt_size_is_kept_on_its_connection_and_grows_again() {
    let whole = Rc::new(pile(30, "a text", false));
    let mut held = pile(30, "a text", false);
    held.instead = Rc::new(|_, size| (size > 1).then(|| answered(502, &[], b"")));
    let held = Rc::new(held);
    LEARNT.set(Default::default());
    let first = |held: &Rc<Held>, delta| {
        let (_, pages, _) = on_one_connection(held, delta, None);
        pages
            .iter()
            .map(|(_, size)| *size)
            .take(2)
            .collect::<Vec<_>>()
    };
    assert_eq!(first(&held, TICKETS), [100, 1]);
    assert_eq!(first(&held, BLUEPRINTS), [1, 1]);
    assert_eq!(first(&held, CHANGES), [100, 1]);
    assert_eq!(first(&held, TICKETS), [5, 1]);
    assert_eq!(first(&whole, TICKETS), [1, 1]);
    assert_eq!(first(&whole, TICKETS), [5, 5]);
    assert_eq!(first(&whole, TICKETS), [25, 25]);
    assert_eq!(first(&whole, TICKETS), [100, 100]);
    assert_eq!(first(&whole, CHANGES), [1, 1]);
}

/// One poll: the three deltas in turn on one connection, as tehas reads
/// them, each from its place and to the first that fails. Its seconds, its
/// requests and those GitHub did not finish, and whether all were read.
fn poll(held: &Rc<Held>, places: &mut [Option<String>; 3]) -> (Vec<Spent>, bool) {
    let (spent, told) = poll_told(held, places);
    (spent, told.is_some())
}

/// As [`poll`], with what its three deltas gave where all were read.
fn poll_told(held: &Rc<Held>, places: &mut [Option<String>; 3]) -> (Vec<Spent>, Option<Vec<Told>>) {
    LEARNT.set(Default::default());
    let (mut spent, mut all) = (Vec::new(), Vec::new());
    let mut next = places.clone();
    for (delta, place) in DELTAS.into_iter().zip(&mut next) {
        let (got, _, mut one) = on_one_connection(held, delta, place.as_deref());
        one.seconds = one.seconds.min(CALL);
        spent.push(one);
        match got {
            Ok(told) => {
                *place = Some(told.next.clone());
                all.push(told);
            }
            Err(_) => return (spent, None),
        }
    }
    *places = next;
    (spent, Some(all))
}

/// The lists the polls are measured over, by name: every page GitHub ends
/// where it is larger than `items`, or `remarks` for the comments.
fn polled() -> Vec<(&'static str, Rc<Held>)> {
    let lists = |count: usize, items: usize, remarks: usize, last: bool| {
        let mut held = pile(count, "a text", false);
        // Half of the comments stand on items a caller has long had.
        held.comments = held_as(
            (0..count)
                .map(|n| comment(9000 + n, 1 + n / 2, "c", n))
                .collect(),
        );
        held.pace = (1, 1);
        held.remarks_to = remarks;
        held.instead = Rc::new(move |from, size| {
            (size > items && (last || from + 1 < count)).then(|| answered(502, &[], b""))
        });
        Rc::new(held)
    };
    vec![
        ("every page is answered", lists(300, 100, 100, false)),
        ("pages of one alone", lists(300, 1, 100, false)),
        ("pages of one alone, to the end", lists(300, 1, 100, true)),
        ("pages of five", lists(300, 5, 100, false)),
        ("and comments by five", lists(300, 1, 5, false)),
        ("comments alone by five", lists(300, 100, 5, false)),
    ]
}

/// The three deltas of one poll end well inside the sixty seconds tehas
/// gives them, at a second for each answered question and ten for each
/// that GitHub does not finish; and no list meets more than one of these.
#[test]
fn the_three_deltas_of_one_poll_end_in_time() {
    for (what, held) in polled() {
        let mut places = [None, None, None];
        for no in 1..=4 {
            let before = places.clone();
            let (spent, read) = poll(&held, &mut places);
            let seconds: u32 = spent.iter().map(|one| one.seconds).sum();
            let ended: u32 = spent.iter().map(|one| one.ended).sum();
            assert!(read, "{what}, poll {no}");
            // Fifty where no page is refused: a poll there has no ten
            // seconds to come, so it reads on for longer.
            let most = if ended == 0 { 50 } else { 44 };
            assert!(seconds <= most, "{what}, poll {no}: {seconds} s");
            assert!(ended <= 3, "{what}, poll {no}: {ended}");
            assert!(before != places, "{what}, poll {no}");
        }
    }
}

/// The same where a poll meets an item that never comes in every list at
/// once, behind each number of good ones, and comments by the smallest page
/// beside them. Tehas ends a poll after sixty seconds and then keeps none of
/// its places, so the next one would meet the same.
#[test]
fn a_poll_that_meets_what_never_comes_ends_in_time() {
    for (before, remarks) in (0..12).flat_map(|n| [(n, 100), (n, 5)]) {
        let mut held = pile(30, "a text", false);
        held.comments = held_as((1..=30).map(|n| comment(900 + n, 1, "c", n)).collect());
        held.pace = (1, 1);
        held.remarks_to = remarks;
        held.instead = Rc::new(move |from, size| {
            (size > 1 || from == before).then(|| answered(502, &[], b""))
        });
        let held = Rc::new(held);
        let mut places = [None, None, None];
        let mut no = 0;
        loop {
            no += 1;
            let (spent, read) = poll(&held, &mut places);
            let seconds: u32 = spent.iter().map(|one| one.seconds).sum();
            let ended: u32 = spent.iter().map(|one| one.ended).sum();
            assert!(seconds <= 50, "{before}, {remarks}, poll {no}: {seconds} s");
            assert!(ended <= 4, "{before}, {remarks}, poll {no}: {ended}");
            if !read {
                let last = spent.last().expect("a call");
                assert!(last.ended <= 2 && last.seconds <= 23, "{last:?}");
                break;
            }
            assert!(no < 20, "{before}, {remarks}");
        }
    }
}

/// A project as GitHub has it: the first `count` numbers are issues where
/// odd and changes where even, each with a comment of its own kind in the
/// second `1000 + n`, and each itself touched in that second where `fresh`,
/// else long before.
fn project(count: usize, fresh: bool) -> Held {
    let mut held = pile(count, "a text", false);
    held.read_for.set(None);
    held.pace = (1, 1);
    for (list, odd) in [(&mut held.issues, true), (&mut held.pulls, false)] {
        let numbered = std::mem::take(list).into_iter().zip(1..);
        *list = numbered
            .filter(|(_, no)| (no % 2 == 1) == odd)
            .map(|((touched, node), no)| match fresh {
                true => {
                    let was = format!("\"updatedAt\":\"{touched}\"");
                    let now = format!("\"updatedAt\":\"{}\"", at(1000 + no));
                    (at(1000 + no), node.replace(&was, &now))
                }
                false => (touched, node),
            })
            .collect();
    }
    let row = |n: usize| match n % 2 {
        1 => comment(9000 + n, n, "c", 1000 + n),
        _ => change_comment(9000 + n, n, "c", 1000 + n),
    };
    held.comments = held_as((1..=count).map(row).collect());
    held
}

/// The polls that read a project to its end, each of them in time; what the
/// three deltas gave together, and the items they asked for alone.
fn caught_up(held: Held) -> (usize, [Vec<u64>; 3], [Vec<u64>; 3], u32) {
    let held = Rc::new(held);
    let mut places = [None, None, None];
    let mut items: [Vec<u64>; 3] = Default::default();
    let mut comments: [Vec<u64>; 3] = Default::default();
    let mut alone = 0;
    for polls in 1..=30 {
        let (spent, told) = poll_told(&held, &mut places);
        // Fifty seconds, for no page of it is refused: see the limit of a
        // call while every page comes.
        let seconds: u32 = spent.iter().map(|one| one.seconds).sum();
        assert!(seconds <= 50, "poll {polls}: {seconds} s");
        alone += spent.iter().map(|one| one.alone).sum::<u32>();
        let told = told.expect("all three deltas");
        let more = told.iter().any(|one| one.more);
        for (n, one) in told.into_iter().enumerate() {
            items[n].extend(one.items);
            comments[n].extend(one.comments);
        }
        if !more {
            return (polls, items, comments, alone);
        }
    }
    (usize::MAX, items, comments, alone)
}

/// The numbers from one to `count` that are odd, or even, `more` added.
fn every_other(count: u64, odd: bool, more: u64) -> Vec<u64> {
    let all = 1..=count;
    all.filter(|n| (n % 2 == 1) == odd)
        .map(|n| n + more)
        .collect()
}

/// An ordinary project, every page of it answered, is caught up poll by
/// poll: each item and each comment comes once and in its order, from the
/// list of its own kind. Where the items were touched with their comments,
/// as on an ordinary day, no item is asked for alone, and a poll reads as
/// much as one read may give.
#[test]
fn an_ordinary_project_is_caught_up_with_nothing_lost_or_given_twice() {
    // The items, whether touched with their comments, and the most polls.
    for (count, fresh, most) in [
        (40, true, 1),
        (120, true, 1),
        (300, true, 2),
        (240, false, 3),
    ] {
        let (polls, items, comments, alone) = caught_up(project(count, fresh));
        let count = count as u64;
        let issues = every_other(count, true, 0);
        assert_eq!(
            items,
            [issues.clone(), issues, every_other(count, false, 0)]
        );
        let of_issues = every_other(count, true, 9000);
        assert_eq!(
            comments,
            [Vec::new(), of_issues, every_other(count, false, 9000)]
        );
        assert!(polls <= most, "{count}: {polls} polls");
        assert_eq!(alone == 0, fresh, "{count}: {alone}");
    }
}

/// A comment of the other list's kind is passed over without a question,
/// and the place behind it moves on; one of the list's own kind on an item
/// the read did not give is asked about, and given.
#[test]
fn a_comment_of_the_other_kind_is_not_asked_about() {
    for (delta, own, other) in [(BLUEPRINTS, 1, 2), (CHANGES, 2, 1)] {
        // The caller has every item, and none of the comments.
        let held = Rc::new(project(2, false));
        let (word, page) = match delta.0 {
            "code-host.delta" => ("changes", "c1"),
            _ => ("blueprints", "-"),
        };
        let from = format!("v1 {word} i={}:7 c=- p={page}", 1_767_225_600 + 5);
        LEARNT.set(Default::default());
        let (got, _, spent) = on_one_connection(&held, delta, Some(&from));
        let told = got.expect("the delta");
        assert_eq!(told.comments, [9000 + own], "{}", delta.0);
        assert_eq!(spent.alone, 1, "{}", delta.0);
        assert!(told.next.contains(":9002 "), "{}", told.next);
        // Of the other kind alone.
        let mut held = project(2, false);
        held.comments.remove(own as usize - 1);
        LEARNT.set(Default::default());
        let (got, _, spent) = on_one_connection(&Rc::new(held), delta, Some(&from));
        let told = got.expect("the delta");
        assert!(told.comments.is_empty() && !told.more, "{}", delta.0);
        assert_eq!(spent.alone, 0, "{}", delta.0);
        assert!(
            told.next.contains(&format!(":{} ", 9000 + other)),
            "{}",
            told.next
        );
    }
}

/// A page link that names neither kind, another project or site, or another
/// number or comment than the row's own, says nothing: the item its issue
/// link names is asked about.
#[test]
fn a_page_link_that_is_not_the_comments_own_is_no_word_on_its_kind() {
    for (delta, no, kind) in [(BLUEPRINTS, 2, "pull"), (CHANGES, 1, "issues")] {
        let id = 9000 + no;
        let site = "https://github.com/acme/widget";
        for link in [
            format!("{site}/discussions/{no}#issuecomment-{id}"),
            format!("https://github.com/acme/gadget/{kind}/{no}#issuecomment-{id}"),
            format!("https://github.com/other/widget/{kind}/{no}#issuecomment-{id}"),
            format!("https://github.example/acme/widget/{kind}/{no}#issuecomment-{id}"),
            format!("{site}/{kind}/{}#issuecomment-{id}", no + 10),
            format!("{site}/{kind}/{no}#issuecomment-{}", id + 1),
            format!("{site}/{kind}/{no}"),
            String::new(),
        ] {
            let mut held = project(2, false);
            let (touched, _) = held.comments[no - 1].clone();
            let mut row = comment(id, no, "c", 1000 + no);
            row["html_url"] = link.clone().into();
            held.comments = vec![(touched, row.to_string())];
            LEARNT.set(Default::default());
            let (got, _, spent) = on_one_connection(&Rc::new(held), delta, None);
            let told = got.expect("the delta");
            assert!(told.comments.is_empty(), "{}: {link}", delta.0);
            assert_eq!(spent.alone, 1, "{}: {link}", delta.0);
        }
    }
}

/// A poll whose first two lists read as long as an ordinary one may, and
/// whose last then meets pages GitHub does not finish: in the changes, and
/// in the comments beside them. It ends inside the sixty seconds.
#[test]
fn a_poll_whose_last_list_meets_what_is_not_finished_ends_in_time() {
    for (before, remarks) in (0..8).flat_map(|n| [(n, 100), (n, 5), (n, 0)]) {
        for only_ones in [true, false] {
            // The first two lists: comments on issues read long before.
            let mut calm = pile(250, "a text", false);
            calm.comments = held_as(
                (1..=240)
                    .map(|n| comment(900 + n, n, "c", 1000 + n))
                    .collect(),
            );
            calm.pace = (1, 1);
            let calm = Rc::new(calm);
            let mut last = pile(250, "a text", false);
            last.comments = calm.comments.clone();
            last.pace = (1, 1);
            last.remarks_to = remarks;
            last.instead = Rc::new(move |from, size| {
                let stands = from <= before && from + size > before;
                (stands || only_ones && size > 1).then(|| answered(502, &[], b""))
            });
            let last = Rc::new(last);
            // The poll before took the issues, and stands in their comments.
            let place = |word: &str| format!("v1 {word} i={}:250 c=- p=-", 1_767_225_600 + 250);
            LEARNT.set(Default::default());
            let mut seconds = Vec::new();
            for (delta, held, from) in [
                (TICKETS, &calm, None),
                (BLUEPRINTS, &calm, Some(place("blueprints"))),
                (CHANGES, &last, None),
            ] {
                let (got, _, spent) = on_one_connection(held, delta, from.as_deref());
                assert!(got.is_ok() || delta.0 == "code-host.delta", "{}", delta.0);
                seconds.push(spent.seconds.min(CALL));
            }
            let what = format!("{before}, {remarks}, {only_ones}: {seconds:?}");
            assert!(seconds[1] > 20, "a full ordinary call: {what}");
            assert!(seconds.iter().sum::<u32>() <= 55, "{what}");
        }
    }
}

/// A comment behind another that is passed over stands on an item the list
/// does not name yet, and the list fails when it is read once more: the
/// place behind the comment passed over is kept, and more is said to wait. Once the list names the item, it and its comment come.
#[test]
fn a_second_pass_that_fails_leaves_the_place_of_the_first() {
    for delta in [BLUEPRINTS, CHANGES] {
        let rows = vec![comment(901, 99, "c", 5), comment(902, 3, "c", 9)];
        let mut held = pile(3, "a text", false);
        held.comments = held_as(rows.clone());
        held.hidden = 3;
        let reads = Cell::new(0);
        held.instead = Rc::new(move |_, _| {
            reads.set(reads.get() + 1);
            (reads.get() > 1).then(|| answered(502, &[], b""))
        });
        let (got, _, _) = call(&Rc::new(held), delta, None);
        let told = got
            .map_err(|word| format!("{}: {word:?}", delta.0))
            .expect("the first pass");
        assert!(told.items.is_empty() && told.comments.is_empty() && told.more);
        assert!(told.next.contains(":901 "), "{}", told.next);

        let mut held = pile(3, "a text", false);
        held.comments = held_as(rows);
        let (got, _, _) = call(&Rc::new(held), delta, Some(&told.next));
        assert_eq!(got.expect("the next poll").comments, [902], "{}", delta.0);
    }
}

/// The limit of a call is the small one from the first page of its
/// connection that got no answer for its size: in the comments of the call
/// itself, or in another list by a call before it. Without one a call with
/// as many comments to ask about reads on for longer.
#[test]
fn a_refusal_anywhere_on_the_connection_makes_the_calls_short() {
    let with_old_comments = |remarks_to: usize| {
        let mut held = pile(250, "a text", false);
        held.comments = held_as(
            (1..=240)
                .map(|n| comment(900 + n, n, "c", 1000 + n))
                .collect(),
        );
        held.pace = (1, 1);
        held.remarks_to = remarks_to;
        Rc::new(held)
    };
    let from = format!("v1 changes i={}:250 c=- p=c250", 1_767_225_600 + 250);
    let seconds = |held: &Rc<Held>| {
        let (got, _, spent) = on_one_connection(held, CHANGES, Some(&from));
        assert!(got.is_ok_and(|told| told.more && !told.comments.is_empty()));
        spent.seconds
    };
    LEARNT.set(Default::default());
    assert_eq!(seconds(&with_old_comments(100)), 23);
    LEARNT.set(Default::default());
    assert_eq!(seconds(&with_old_comments(5)), 14);

    let mut slow = pile(30, "a text", false);
    slow.pace = (1, 1);
    slow.instead = Rc::new(|_, size| (size > 1).then(|| answered(502, &[], b"")));
    LEARNT.set(Default::default());
    let (_, _, spent) = on_one_connection(&Rc::new(slow), TICKETS, None);
    assert_eq!(spent.ended, 1);
    assert_eq!(seconds(&with_old_comments(100)), 14);

    // In the comments of a call before it, whose items were all answered.
    LEARNT.set(Default::default());
    let place = from
        .replace("changes", "blueprints")
        .replace("p=c250", "p=-");
    let (_, _, spent) = on_one_connection(&with_old_comments(5), BLUEPRINTS, Some(&place));
    assert_eq!((spent.ended, spent.seconds), (1, 14));
    assert_eq!(seconds(&with_old_comments(100)), 14);
}

/// Three calls of a connection share their time while every page comes too:
/// what the two before it took beyond their part, the third does not take.
#[test]
fn three_full_calls_share_one_poll() {
    let mut held = pile(250, "a text", false);
    held.comments = held_as(
        (1..=240)
            .map(|n| comment(900 + n, n, "c", 1000 + n))
            .collect(),
    );
    held.pace = (1, 1);
    let held = Rc::new(held);
    let from = format!("v1 changes i={}:250 c=- p=c250", 1_767_225_600 + 250);
    LEARNT.set(Default::default());
    let mut seconds = 0;
    for _ in 0..3 {
        let (got, _, spent) = on_one_connection(&held, CHANGES, Some(&from));
        assert!(got.is_ok_and(|told| !told.comments.is_empty()));
        seconds += spent.seconds;
    }
    assert!(seconds <= 50, "{seconds} s");
}

/// Sets the items of a list after the first `alone` into one second.
fn into_one_second(list: &mut [(String, String)], alone: usize, second: usize) {
    for (touched, node) in &mut list[alone..] {
        let was = format!("\"updatedAt\":\"{touched}\"");
        *node = node.replace(&was, &format!("\"updatedAt\":\"{}\"", at(second)));
        *touched = at(second);
    }
}

/// More issues of one second than a call reads by pages of one, all of them
/// had before: a new one of that second is behind them, so the call fails.
/// An empty answer would say that nothing is new.
#[test]
fn a_read_of_taken_issues_alone_is_a_failure_and_no_empty_answer() {
    let mut held = pile(60, "a text", false);
    into_one_second(&mut held.issues, 0, 7);
    held.instead = Rc::new(|_, size| (size > 1).then(|| answered(502, &[], b"")));
    let held = Rc::new(held);
    let taken: Vec<String> = (1..=59).map(|no| no.to_string()).collect();
    for (delta, word) in [(TICKETS, "tickets"), (BLUEPRINTS, "blueprints")] {
        let from = format!(
            "v1 {word} i={}:{} c=- p=-",
            1_767_225_600 + 7,
            taken.join(",")
        );
        let (got, _, _) = call(&held, delta, Some(&from));
        assert!(got.err().as_ref().is_some_and(is_plain), "{}", delta.0);
    }
}

/// A comment on a change that stands before the caller's page: one touched
/// in the second the list got to, listed before the last one read. The list
/// is then read from its start, and gives the change with its comment.
#[test]
fn a_comment_on_a_change_before_the_place_starts_the_list_again() {
    let mut held = pile(6, "a text", false);
    into_one_second(&mut held.pulls, 4, 6);
    held.comments = held_as(vec![comment(905, 5, "c", 20)]);
    let held = Rc::new(held);
    // The caller has all but the fifth, and the page behind the sixth.
    let mut from = format!("v1 changes i={}:6 c=- p=c6", 1_767_225_600 + 6);
    let (mut items, mut comments) = (Vec::new(), Vec::new());
    for _ in 0..3 {
        let told = call(&held, CHANGES, Some(&from)).0.expect("a delta");
        items.extend(told.items);
        comments.extend(told.comments);
        from = told.next;
    }
    assert_eq!((items, comments), (vec![5], vec![905]));
}

/// A comment on a change still to come, in a list not read to its end, is no
/// reason to read again in the same call: the place moves on and more is
/// said to wait, however far off the change still is.
#[test]
fn a_comment_on_a_change_still_to_come_is_no_second_pass() {
    let mut held = pile(2601, "a text", false);
    held.comments = held_as(vec![comment(901, 2601, "c", 2601)]);
    held.pace = (0, 0);
    let held = Rc::new(held);
    let from = format!("v1 changes i={}:2600 c=- p=-", 1_767_225_600 + 2600);
    let (got, _, asked) = call(&held, CHANGES, Some(&from));
    let told = got.expect("the delta");
    assert!(told.items.is_empty() && told.comments.is_empty());
    assert!(told.more, "the place moved to {}", told.next);
    assert!(asked <= 14, "one pass: {asked}");
}

/// More changes of one second than one page holds: where the bound or the
/// room of an answer cuts a read between them, each comes and comes once.
/// GitHub promises no order of what stands in one second, so both are read.
#[test]
fn a_cut_between_changes_of_one_second_loses_none() {
    let full = full_text();
    let lists = [
        (150, "a text", 40),
        (260, "a text", 200),
        (60, full.as_str(), 200),
    ];
    for ((count, text, bound), lowest_first) in
        lists.into_iter().flat_map(|l| [(l, true), (l, false)])
    {
        let mut held = pile(count, text, false);
        into_one_second(&mut held.pulls, 10, 20);
        if !lowest_first {
            held.pulls[10..].reverse();
        }
        let held = Rc::new(held);
        name_the_project();
        let (mut items, mut from) = (Vec::new(), None);
        for no in 0.. {
            assert!(no < 40, "{count} by {bound}: no end");
            LEARNT.set(Default::default());
            let (site, spent) = (Rc::clone(&held), Cell::new(Spent::default()));
            let word: Option<String> = from.clone();
            let answers = move |request: &Outbound| site.answer(&spent, request);
            let read = || CodeHost::default().delta(word, bound);
            let got = answering("code-host.delta", answers, read)
                .0
                .expect("a delta");
            items.extend(got.changes.iter().map(|change| number(&change.no)));
            from = Some(got.next);
            if !got.more {
                break;
            }
        }
        items.sort_unstable();
        assert_eq!(
            items,
            numbers(count),
            "{count} by {bound}, lowest first {lowest_first}"
        );
    }
}

/// Numbers by chance, the same for a seed on every run.
struct Dice(u64);

impl Dice {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 >> 11
    }

    fn to(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }

    fn hit(&mut self, percent: usize) -> bool {
        self.to(100) < percent
    }

    fn of<T: Copy>(&mut self, all: &[T]) -> T {
        all[self.to(all.len())]
    }
}

/// A small project in motion: the second each item was last touched in, and
/// the item and the second of each comment. Odd numbers are issues.
#[derive(Default)]
struct Moving {
    now: usize,
    items: BTreeMap<usize, usize>,
    remarks: BTreeMap<usize, (usize, usize)>,
    /// Whether what stands in one second is listed by rising numbers, as the
    /// lists usually are, or by falling ones: no order of it is promised.
    lowest_first: bool,
    /// How often each item was touched, which its title says.
    states: BTreeMap<usize, usize>,
    clock: Clock,
}

/// What the `date` of an answer of the site says.
#[derive(Clone, Copy, Debug)]
enum Clock {
    /// The second it is, so many of them off.
    By(i64),
    /// Nothing.
    None,
    /// What is no `date`.
    Odd,
}

impl Default for Clock {
    fn default() -> Self {
        Clock::By(0)
    }
}

/// What a site under strain answers: the largest page of a list and of the
/// comments, and which failure a larger one is.
#[derive(Clone, Copy)]
struct Strain {
    items: usize,
    remarks: usize,
    refusal: usize,
}

impl Strain {
    fn refused(self, kinds: usize) -> Result<Answer, Error> {
        match self.refusal % kinds {
            0 => answered(502, &[], b""),
            1 => Err(Error::TooLarge),
            kind => past_limits(BESIDE_IT[kind - 2]),
        }
    }
}

impl Moving {
    /// Touches an item in the second `n`.
    fn touch(&mut self, no: usize, n: usize) {
        self.items.insert(no, n);
        *self.states.entry(no).or_default() += 1;
    }

    /// The state an item stands in: its second, and how often it was touched.
    fn state(&self, no: usize) -> i64 {
        let second = 1_767_225_600 + self.items[&no] as i64;
        1000 * second + self.states[&no] as i64
    }

    /// Whether the change has more links than a list gives.
    fn is_long(no: usize) -> bool {
        no.is_multiple_of(6)
    }

    /// Some events, some of them in one second, and some in the second of
    /// what stood.
    fn on(&mut self, dice: &mut Dice, events: usize) {
        self.now += dice.to(2);
        for _ in 0..events {
            self.now += usize::from(dice.hit(20));
            let known = self.items.len();
            let no = match known == 0 || dice.hit(40) {
                true => known + 1,
                false => 1 + dice.to(known),
            };
            self.touch(no, self.now);
            if !dice.hit(60) {
                continue;
            }
            // A comment, new or edited; an edit does not touch its item.
            let id = match self.remarks.len() {
                old if old > 0 && dice.hit(20) => 5000 + dice.to(old),
                old => 5000 + old,
            };
            let on = self.remarks.get(&id).map_or(no, |(no, _)| *no);
            self.remarks.insert(id, (on, self.now));
        }
    }

    /// Where an item or a comment of a second stands in its list.
    fn place(&self, second: usize, no: usize) -> (usize, usize) {
        match self.lowest_first {
            true => (second, no),
            false => (second, usize::MAX - no),
        }
    }

    fn answer(&self, request: &Outbound, strain: Strain) -> Result<Answer, Error> {
        if request.path == "/graphql" {
            return self.page(request, strain);
        }
        if request.path.ends_with("/issues/comments") {
            return self.comments(request, strain);
        }
        let no: usize = request.args[0].1.parse().expect("a number");
        let pulls = request.path.contains("/pulls/");
        match self.items.get(&no) {
            Some(second) if !(pulls && no % 2 == 1) => {
                let mut item = json!({"number": no, "updated_at": at(*second)});
                if no.is_multiple_of(2) && !pulls {
                    item["pull_request"] = json!({});
                }
                sent(item.to_string().into_bytes())
            }
            _ => answered(404, &[], b"{}"),
        }
    }

    fn page(&self, request: &Outbound, strain: Strain) -> Result<Answer, Error> {
        let (name, words) = question(request);
        if name == "ChangeCloses" {
            let no = number(words["number"].as_str().expect("a number"));
            return links_site(request, 7, &[(no, 68)]);
        }
        let issues = name.starts_with("DeltaIssues");
        let size = words["first"]
            .as_str()
            .map_or(100, |n| n.parse().expect("a size"));
        let since = words["since"].as_str().unwrap_or_default();
        let after = words["cursor"].as_str().map(|cursor| {
            let (second, no) = cursor[1..].split_once('A').expect("a cursor");
            self.place(
                second.parse().expect("a second"),
                no.parse().expect("a number"),
            )
        });
        let mut left: Vec<(usize, usize)> = self
            .items
            .iter()
            .map(|(no, second)| (*second, *no))
            .filter(|(second, no)| (no % 2 == 1) == issues && at(*second).as_str() >= since)
            .filter(|(second, no)| after.is_none_or(|last| self.place(*second, *no) > last))
            .collect();
        left.sort_by_key(|(second, no)| self.place(*second, *no));
        let page = &left[..left.len().min(size)];
        if page.len() > strain.items {
            return strain.refused(4);
        }
        let node = |(second, no): &(usize, usize)| {
            let mut node = match issues {
                true => issue(*no, "b", false),
                false if Moving::is_long(*no) => closing(pull(*no, "b", false), 7, 68),
                false => pull(*no, "b", false),
            };
            node["title"] = format!("Item {}", self.states[no]).into();
            node["updatedAt"] = at(*second).into();
            node
        };
        let nodes: Vec<Value> = page.iter().map(node).collect();
        let end = page.last().map(|(second, no)| format!("K{second}A{no}"));
        let list = if issues { "issues" } else { "pullRequests" };
        let body = json!({"data": {"repository": {"databaseId": 7, list: {
            "totalCount": left.len(), "nodes": nodes,
            "pageInfo": {"hasNextPage": left.len() > size, "endCursor": end}}}}});
        let date = match self.clock {
            Clock::By(by) => date(self.now.checked_add_signed(by as isize).expect("a second")),
            Clock::None => String::new(),
            Clock::Odd => at(self.now),
        };
        let headers: &[(&str, &str)] = match self.clock {
            Clock::None => &[],
            _ => &[("date", &date)],
        };
        answered(200, headers, body.to_string().as_bytes())
    }

    fn comments(&self, request: &Outbound, strain: Strain) -> Result<Answer, Error> {
        let word = |name: &str| {
            let pair = request.query.iter().find(|(key, _)| key == name);
            pair.map(|(_, word)| word.clone()).unwrap_or_default()
        };
        let (since, size) = (word("since"), word("per_page"));
        let size: usize = size.parse().expect("a page size");
        let mut left: Vec<(usize, usize, usize)> = self
            .remarks
            .iter()
            .map(|(id, (no, second))| (*second, *id, *no))
            .filter(|(second, _, _)| at(*second) >= since)
            .collect();
        left.sort_by_key(|(second, id, _)| self.place(*second, *id));
        let page = &left[..left.len().min(size)];
        if page.len() > strain.remarks {
            return strain.refused(2);
        }
        let row = |(second, id, no): &(usize, usize, usize)| match no % 2 {
            1 => comment(*id, *no, "c", *second),
            _ => change_comment(*id, *no, "c", *second),
        };
        let rows: Vec<Value> = page.iter().map(row).collect();
        let link = next_link(&since, size);
        let headers: &[(&str, &str)] = match left.len() > size {
            true => &[("link", &link)],
            false => &[],
        };
        answered(200, headers, Value::from(rows).to_string().as_bytes())
    }
}

/// What a delta gave of its items or comments: the number of each, and the
/// second it was touched in; for a change its state ([`Moving::state`]).
type Given = Vec<(usize, i64)>;

/// One read of a delta: its items, its comments, whether more waits, and
/// the place after it.
type Read = fn(Option<String>, u32) -> Result<(Given, Given, bool, String), wit_site::Outcome>;

fn given_comments(all: &[(String, wit_site::Comment)]) -> Given {
    let second = |one: &wit_site::Comment| one.edited.unwrap_or(one.created);
    let one = |(_, one): &(String, wit_site::Comment)| (number(&one.id) as usize, second(one));
    all.iter().map(one).collect()
}

const READS: [(&str, Read); 2] = [
    ("blueprints.delta", |from, bound| {
        let got = Blueprints::default().delta(from, bound)?;
        // A blueprint of the delta carries no second.
        let items = got.blueprints.iter().map(|b| (number(&b.no) as usize, 0));
        let comments = given_comments(&got.comments);
        Ok((items.collect(), comments, got.more, got.next))
    }),
    ("code-host.delta", |from, bound| {
        let got = CodeHost::default().delta(from, bound)?;
        let items = got.changes.iter().map(|c| {
            let no = number(&c.no) as usize;
            let links = if Moving::is_long(no) { 68 } else { 0 };
            assert_eq!(c.closes.len(), links, "{no}");
            let state = c.title.rsplit(' ').next().map_or(0, number);
            (no, 1000 * c.updated + state as i64)
        });
        let comments = given_comments(&got.comments);
        Ok((items.collect(), comments, got.more, got.next))
    }),
];

/// Reads a project in motion by many calls, small and large, on a site under
/// strain that fails now and then and changes while it is read, until it is
/// quiet. By then the last state of every item and comment is to be given,
/// and no state twice. What is wrong is told in words.
fn storm(seed: u64, lowest_first: bool) -> Vec<String> {
    let mut dice = Dice(seed * 7919 + 12345);
    let mut site = Moving {
        now: 1000,
        lowest_first,
        ..Moving::default()
    };
    let events = 5 + dice.to(120);
    site.on(&mut dice, events);
    let site = Rc::new(RefCell::new(site));
    let mut from: [Option<String>; 2] = [None, None];
    let mut gave: [(Given, Given); 2] = Default::default();
    let mut wrong = Vec::new();
    name_the_project();
    let mut still = 0;
    for step in 0.. {
        let calm = step >= 60;
        if step == 900 {
            wrong.push(format!("seed {seed}: never quiet: {from:?}"));
            break;
        }
        if !calm && dice.hit(60) {
            let events = 1 + dice.to(6);
            site.borrow_mut().on(&mut dice, events);
        }
        if dice.hit(40) {
            LEARNT.set(Default::default());
        }
        let bound = dice.of(&[1, 3, 10, 200]);
        let strain = match calm {
            true => Strain {
                items: 100,
                remarks: 100,
                refusal: 0,
            },
            false => Strain {
                items: dice.of(&[1, 5, 25, 100]),
                remarks: dice.of(&[5, 25, 100, 100]),
                refusal: dice.to(4),
            },
        };
        // In the calm no more happens, and the time goes on.
        site.borrow_mut().now += usize::from(calm);
        let mut moved = false;
        for (n, (method, read)) in READS.into_iter().enumerate() {
            // Something happens before this question of the call; this one
            // and all after it fail.
            let mut nth = |percent: usize| match !calm && dice.hit(percent) {
                true => dice.to(8),
                false => usize::MAX,
            };
            let (race, fails) = (nth(35), nth(20));
            let own = RefCell::new(Dice(dice.next() | 1));
            let (world, asked) = (Rc::clone(&site), Cell::new(0));
            let answers = move |request: &Outbound| {
                let no = asked.replace(asked.get() + 1);
                if no >= fails {
                    return Err(Error::Timeout(world::Sent::Maybe));
                }
                if no == race {
                    let mut own = own.borrow_mut();
                    let events = 1 + own.to(3);
                    world.borrow_mut().on(&mut own, events);
                }
                world.borrow().answer(request, strain)
            };
            let word = from[n].clone();
            let got = match method {
                "code-host.delta" => answering(method, answers, || read(word, bound)).0,
                _ => {
                    ANSWERING.with(|held| *held.borrow_mut() = Some(Box::new(answers)));
                    let got = through(Vec::new(), || read(word, bound)).0;
                    ANSWERING.with(|held| held.borrow_mut().take());
                    got
                }
            };
            let Ok((items, comments, more, next)) = got else {
                moved = true;
                continue;
            };
            let stands = from[n].as_ref() == Some(&next);
            if more && stands {
                wrong.push(format!("seed {seed} {method}: more, and stands at {next}"));
            }
            moved |= more || !stands;
            gave[n].0.extend(items);
            gave[n].1.extend(comments);
            from[n] = Some(next);
        }
        still = if calm && !moved { still + 1 } else { 0 };
        if still > 3 {
            break;
        }
    }
    let site = site.borrow();
    let times = |given: &Given, no: usize| -> Vec<i64> {
        let own = given.iter().filter(|(id, _)| *id == no);
        own.map(|(_, second)| *second).collect()
    };
    let right =
        |had: &[i64], last: i64| had.last() == Some(&last) && had.is_sorted_by(|a, b| a < b);
    for (n, (method, _)) in READS.into_iter().enumerate() {
        let own = |no: usize| (no % 2 == 1) == (n == 0);
        for (no, second) in site.items.iter().filter(|(no, _)| own(**no)) {
            let had = times(&gave[n].0, *no);
            // Of a blueprint only that it came is known.
            if had.is_empty() || (n == 1 && !right(&had, site.state(*no))) {
                wrong.push(format!(
                    "seed {seed} {method}: item {no} of {second}: {had:?}"
                ));
            }
        }
        for (id, (_, second)) in site.remarks.iter().filter(|(_, (no, _))| own(*no)) {
            let had = times(&gave[n].1, *id);
            if !right(&had, 1_767_225_600 + *second as i64) {
                wrong.push(format!(
                    "seed {seed} {method}: comment {id} of {second}: {had:?}"
                ));
            }
        }
    }
    wrong
}

/// What is touched again while its list is read stands on two pages of it,
/// and is given once, in its last state.
#[test]
fn what_is_touched_while_its_list_is_read_comes_once_in_its_last_state() {
    // Pages of five; the first of the eight is touched after the first page.
    for on_items in [true, false] {
        let mut site = Moving {
            now: 60,
            lowest_first: true,
            ..Moving::default()
        };
        match on_items {
            true => (1..=8).for_each(|no| site.touch(2 * no, no)),
            false => {
                site.touch(2, 1);
                site.remarks.extend((1..=8).map(|no| (no, (2, no))));
            }
        }
        name_the_project();
        LEARNT.set(Default::default());
        let site = RefCell::new(site);
        let touched = Cell::new(false);
        let answers = move |request: &Outbound| {
            let second_page = match request.path == "/graphql" {
                true => on_items && question(request).1["cursor"].is_string(),
                false => !on_items && request.query.iter().any(|(key, _)| key == "since"),
            };
            if second_page && !touched.replace(true) {
                let mut site = site.borrow_mut();
                match on_items {
                    true => [(2, 50), (18, 51)].map(|(no, n)| site.touch(no, n)).len(),
                    false => [(1, (2, 50)), (9, (2, 51))]
                        .map(|(id, one)| site.remarks.insert(id, one))
                        .len(),
                };
            }
            let strain = Strain {
                items: 5,
                remarks: 5,
                refusal: 1,
            };
            site.borrow().answer(request, strain)
        };
        let (method, read) = READS[1];
        let got = answering(method, answers, || read(None, 200)).0;
        let (items, comments, more, _) = got.expect("a delta");
        let (given, first) = if on_items { (items, 2) } else { (comments, 1) };
        let own = given.iter().filter(|(no, _)| *no == first);
        let states: Vec<i64> = own.map(|(_, state)| *state).collect();
        let second = 1_767_225_600 + 50;
        let want = if on_items { 1000 * second + 2 } else { second };
        assert_eq!((given.len(), states, more), (9, vec![want], false));
    }
}

/// The projects by chance of each order of what stands in one second.
const SEEDS: u64 = 12;

/// Many small projects by chance, in both orders of what stands in one
/// second, with changes of many links and with events in the second a list is
/// read in: the last state of each item and comment comes, and none twice.
#[test]
fn projects_in_motion_lose_nothing_and_give_nothing_twice() {
    for lowest_first in [true, false] {
        let wrong: Vec<String> = (1..=SEEDS)
            .flat_map(|seed| storm(seed, lowest_first))
            .collect();
        assert!(wrong.is_empty(), "lowest first {lowest_first}: {wrong:#?}");
    }
}

// A change whose links or labels its list gives not whole.

/// Gives the change `no` these links and labels, from a fork or not.
fn many(held: &mut Held, no: usize, links: u64, labels: usize, fork: bool) {
    let (_, text) = &mut held.pulls[no - 1];
    let node: Value = serde_json::from_str(text).expect("a change");
    let mut node = closing(node, 7, links);
    node["isCrossRepository"] = fork.into();
    if labels > 100 {
        node = labelled(node, labels as u64);
    }
    *text = node.to_string();
    held.links.push((no as u64, links));
}

/// A project of `count` changes, each touched in its own second and with one
/// comment made in it, at a second for each answered question.
fn commented(count: usize) -> Held {
    let mut held = pile(count, "a text", false);
    let on = |n: usize| change_comment(9000 + n, n, "c", n);
    held.comments = held_as((1..=count).map(on).collect());
    held.pace = (1, 1);
    held
}

/// Adds `count` comments on an issue behind all others, which the read of the
/// changes passes over page by page.
fn beside(held: &mut Held, count: usize) {
    let last = held.pulls.len() + held.comments.len();
    let on = |n: usize| comment(50_000 + n, 5000, "c", last + n);
    held.comments.extend(held_as((1..=count).map(on).collect()));
}

/// What the calls of the changes delta gave, each from the place of the one
/// before: the number and the links of every change, the comments with their
/// changes, what each call spent, and the log.
#[derive(Debug, Default)]
struct Through {
    changes: Vec<(u64, usize)>,
    comments: Vec<(u64, u64)>,
    spent: Vec<Spent>,
    log: Vec<String>,
    from: Option<String>,
}

/// One call of the changes delta from the place `had` stands at, on a new
/// connection. It takes no longer than a call may, and one that says more
/// has moved its place.
fn one_call(held: &Rc<Held>, had: &mut Through) -> Result<bool, wit_site::Outcome> {
    name_the_project();
    LEARNT.set(Default::default());
    held.read_for.set(None);
    crate::wit_shell::told_lines();
    let (site, spent) = (Rc::clone(held), Rc::new(Cell::new(Spent::default())));
    let (clock, from) = (Rc::clone(&spent), had.from.clone());
    let answers = move |request: &Outbound| site.answer(&clock, request);
    let read = || CodeHost::default().delta(from, BOUND);
    let got = answering("code-host.delta", answers, read).0;
    had.spent.push(spent.get());
    had.log.extend(crate::wit_shell::told_lines());
    let got = got?;
    // Read again by its own reader, a comment stands on a change that is given
    // or was before: none comes ahead of its change.
    let changes = got.changes.iter().map(|c| (number(&c.no), c.closes.len()));
    had.changes.extend(changes);
    let comments = got
        .comments
        .iter()
        .map(|(no, c)| (number(no), number(&c.id)));
    had.comments.extend(comments);
    assert!(
        !got.more || had.from.as_ref() != Some(&got.next),
        "stands still at {}",
        got.next
    );
    had.from = Some(got.next);
    Ok(got.more)
}

/// Every call from `from` until one says no more waits, `most` at most.
fn to_its_end(held: Held, from: Option<String>, most: usize) -> Through {
    let held = Rc::new(held);
    let mut had = Through {
        from,
        ..Through::default()
    };
    while one_call(&held, &mut had).expect("a delta") {
        assert!(had.spent.len() < most, "no end in {most} calls: {had:?}");
    }
    had
}

/// The place of a caller who has the first `n` changes and their comments, in
/// the words of every version that wrote a cursor.
fn after_the(n: usize) -> Option<String> {
    let at = 1_767_225_600 + n;
    Some(format!("v1 changes i={at}:{n} c={at}:{} p=-", 9000 + n))
}

/// Every change of `count` past the first `had`, in order, `no` with these
/// links; and their comments, the change `out` left out.
fn all_of(had: &Through, past: u64, count: u64, many: (u64, usize), out: Option<u64>) {
    let numbers = past + 1..=count;
    let changes: Vec<_> = numbers
        .clone()
        .filter(|no| Some(*no) != out)
        .map(|no| (no, if no == many.0 { many.1 } else { 0 }))
        .collect();
    assert_eq!(had.changes, changes, "{had:?}");
    let comments: Vec<_> = numbers.map(|no| (no, 9000 + no)).collect();
    assert_eq!(had.comments, comments, "{had:?}");
}

/// A change with more links than its list gives comes whole in its place,
/// wherever it stands and however many comments wait behind it: from no
/// cursor and from one, of the repository and from a fork, each change and
/// each comment once.
#[test]
fn a_change_of_many_links_comes_whole_in_its_place() {
    for fork in [false, true] {
        for (count, no, past) in [
            (90, 45, 0),
            (90, 90, 0),
            (90, 1, 0),
            (90, 45, 44),
            (300, 210, 0),
            (300, 45, 44),
            (1300, 1201, 0),
            (1300, 1201, 1200),
        ] {
            for (links, issues) in [(51, 900), (68, 0), (68, 1200), (500, 900)] {
                let mut held = commented(count);
                many(&mut held, no, links, 0, fork);
                beside(&mut held, issues);
                let from = (past > 0).then(|| after_the(past)).flatten();
                let had = to_its_end(held, from, 5 + (count - past) / 60);
                let whole = (no as u64, links as usize);
                all_of(&had, past as u64, count as u64, whole, None);
                let longest = had.spent.iter().map(|one| one.seconds).max();
                assert!(longest <= Some(23), "{count}, {no}, {links}: {longest:?}");
            }
        }
    }
}

/// So does one with more comments behind it than one call reads, those of an
/// issue before its own.
#[test]
fn a_change_of_many_links_comes_whole_before_any_count_of_comments() {
    for count in [550, 600, 1200, 2600] {
        let mut held = pile(10, "a text", false);
        held.pace = (1, 1);
        many(&mut held, 5, 68, 0, false);
        let row = |n: usize| match n > count {
            false => comment(50_000 + n, 5000, "c", 10 + n),
            true => change_comment(9000 + n - count, 10, "c", 10 + n),
        };
        held.comments = held_as((1..=count + 30).map(row).collect());
        let had = to_its_end(held, None, 2 + count / 1000);
        let links = |no: u64| if no == 5 { 68 } else { 0 };
        let changes: Vec<_> = (1..=10).map(|no| (no, links(no))).collect();
        assert_eq!(had.changes, changes, "{count}");
        let comments: Vec<_> = (1..=30).map(|n| (10, 9000 + n)).collect();
        assert_eq!(had.comments, comments, "{count}");
    }
}

/// Behind a cursor at the start of a long list of changes the caller has, the
/// change with many links still comes: each call moves the place or gives.
#[test]
fn a_change_of_many_links_comes_whole_behind_a_long_list_of_taken_ones() {
    for (past, links) in [(850, 68), (850, 500), (1850, 500)] {
        let mut held = commented(past + 30);
        many(&mut held, past + 1, links, 0, false);
        let had = to_its_end(held, after_the(past), 6);
        let whole = (past as u64 + 1, links as usize);
        all_of(&had, past as u64, past as u64 + 30, whole, None);
    }
}

/// Several of them come one call after another, also where the first needs
/// every question a call has for links.
#[test]
fn several_changes_of_many_links_come_one_after_another() {
    let mut held = commented(40);
    for (no, links) in [
        (3, 500),
        (4, 68),
        (5, 68),
        (6, 201),
        (7, 68),
        (8, 500),
        (9, 51),
    ] {
        many(&mut held, no, links, 0, no % 2 == 0);
    }
    let want = held.links.clone();
    let had = to_its_end(held, None, 6);
    let links = |no: u64| {
        want.iter()
            .find(|(one, _)| *one == no)
            .map_or(0, |(_, n)| *n as usize)
    };
    let changes: Vec<_> = (1..=40).map(|no| (no, links(no))).collect();
    assert_eq!(had.changes, changes);
    let comments: Vec<_> = (1..=40).map(|no| (no, 9000 + no)).collect();
    assert_eq!(had.comments, comments);
}

/// A change of more links or labels than are ever read is passed by this
/// read, whoever opened it: the log names it, its comments are given, and the
/// place moves on, also where it is all that waits.
#[test]
fn a_change_too_large_to_be_read_whole_is_passed_and_named() {
    for fork in [false, true] {
        for (links, labels, why) in [
            (501, 0, "500 links"),
            (600, 0, "500 links"),
            (3, 120, "100 labels"),
        ] {
            for (count, no, past) in [
                (1, 1, 0),
                (10, 4, 0),
                (10, 4, 3),
                (10, 10, 9),
                (400, 210, 0),
            ] {
                let mut held = commented(count);
                many(&mut held, no, links, labels, fork);
                let from = (past > 0).then(|| after_the(past)).flatten();
                let had = to_its_end(held, from, 3 + count / 60);
                let (no, past) = (no as u64, past as u64);
                all_of(&had, past, count as u64, (no, 0), Some(no));
                let line = format!("changes left out: 1 (more than {why}: #{no})");
                assert!(
                    !had.log.is_empty() && had.log.iter().all(|one| *one == line),
                    "{:?}",
                    had.log
                );
            }
        }
    }
}

/// The question for links that has no answer: refused, late, out of the time
/// or the questions of a call, and answered with nothing that reads.
fn unanswered() -> Vec<Untold> {
    vec![
        Rc::new(|_| Some(Err(Error::Refused(Rule::Route)))),
        Rc::new(|_| Some(Err(Error::Timeout(world::Sent::Maybe)))),
        Rc::new(|_| Some(Err(Error::Spent))),
        Rc::new(|_| Some(answered(502, &[], b""))),
        Rc::new(|_| Some(answered(403, &[], b"{}"))),
        Rc::new(|_| Some(sent(b"{".to_vec()))),
        Rc::new(|_| Some(sent(br#"{"data": null}"#.to_vec()))),
    ]
}

/// Where the question for the links of a change of the repository has no
/// answer, what stands before the change is given and the place waits at it,
/// for as long as that is so; its comment waits too. Then it comes, and
/// nothing is lost or given twice.
#[test]
fn a_change_of_the_repository_waits_where_its_links_have_no_answer() {
    for (at, untold) in unanswered().into_iter().enumerate() {
        for no in [1, 6] {
            let mut held = commented(10);
            // An old comment of the change that was edited stands before it.
            held.comments[1] = held_as(vec![change_comment(9002, no, "c", 2)]).remove(0);
            many(&mut held, no, 68, 0, false);
            held.untold = Rc::clone(&untold);
            let mut held = Rc::new(held);
            let mut had = Through::default();
            if no > 1 {
                assert!(one_call(&held, &mut had).expect("what stands before it"));
                assert_eq!(had.changes, (1..6).map(|no| (no, 0)).collect::<Vec<_>>());
                assert_eq!(had.comments, [(1, 9001)], "answer {at}");
            }
            let from = had.from.clone();
            for _ in 0..3 {
                let got = one_call(&held, &mut had);
                let cut = matches!(got, Err(wit_site::Outcome::Unread(world::Unread::Cut)));
                assert!(cut, "answer {at}: {got:?}");
                assert_eq!(had.from, from, "answer {at}");
            }
            let line = "changes not whole, and not left out: 1 (";
            assert!(
                had.log.iter().all(|one| one.starts_with(line)),
                "{:?}",
                had.log
            );
            assert_eq!(had.log.len(), had.spent.len());
            Rc::get_mut(&mut held).expect("the site").untold = Rc::new(|_| None);
            while one_call(&held, &mut had).expect("a delta") {}
            let links = |one: u64| if one == no as u64 { 68 } else { 0 };
            let changes: Vec<_> = (1..=10).map(|no| (no, links(no))).collect();
            assert_eq!(had.changes, changes, "answer {at}");
            let mut comments: Vec<_> = had.comments.iter().map(|(_, id)| *id).collect();
            comments.sort_unstable();
            assert_eq!(comments, (9001..=9010).collect::<Vec<_>>(), "answer {at}");
        }
    }
}

/// One from a fork holds no list: where its own question has no answer it is
/// passed, and the log names it.
#[test]
fn a_change_from_a_fork_holds_no_list_where_its_links_have_no_answer() {
    for (at, untold) in unanswered().into_iter().enumerate() {
        for no in [1, 6] {
            let mut held = commented(10);
            many(&mut held, no, 68, 0, true);
            held.untold = Rc::clone(&untold);
            let had = to_its_end(held, None, 3);
            all_of(&had, 0, 10, (no as u64, 0), Some(no as u64));
            let out = had.log.iter().filter(|line| line.contains("left out: 1 ("));
            let named = format!(": #{no})");
            let out: Vec<_> = out
                .filter(|line| line.starts_with("changes left out"))
                .collect();
            assert!(
                out.len() == 1 && out[0].ends_with(&named),
                "{at}: {:?}",
                had.log
            );
        }
    }
}

/// From no cursor, a large project with such changes is read to its end by a
/// few calls, and each of them keeps what it reached: no answer is without a
/// place past the one before, nor lost with the call after it.
#[test]
fn a_large_project_is_read_from_no_cursor_and_every_call_keeps_its_place() {
    let mut held = commented(2600);
    for (no, links, fork) in [(1, 500, false), (130, 68, true), (1700, 68, false)] {
        many(&mut held, no, links, 0, fork);
    }
    many(&mut held, 900, 700, 0, false);
    // Long touched before their comments, so that each comment stands on a
    // change of an earlier call.
    let comments = (1..=2600).map(|n| change_comment(9000 + n, n, "c", 3000 + n));
    held.comments = held_as(comments.collect());
    let held = Rc::new(held);
    let mut had = Through::default();
    let mut places = BTreeSet::new();
    loop {
        let gave = (had.changes.len(), had.comments.len());
        let more = one_call(&held, &mut had).expect("a delta");
        assert!(places.insert(had.from.clone()), "{:?}", had.from);
        assert!((had.changes.len(), had.comments.len()) > gave);
        let spent = had.spent.last().expect("a call");
        assert!(spent.seconds <= 23, "{spent:?}");
        if !more {
            break;
        }
        assert!(places.len() < 200, "no end");
    }
    let changes: Vec<_> = had.changes.iter().map(|(no, _)| *no).collect();
    let want: Vec<_> = (1..=2600).filter(|no| *no != 900).collect();
    assert_eq!(changes, want);
    assert_eq!(had.comments.len(), 2600);
}

/// Behind other changes one waits where the call has no time left for its
/// links, and is the first of the next call.
#[test]
fn a_change_of_many_links_waits_where_the_call_has_no_time_for_them() {
    let mut held = commented(8);
    held.instead = Rc::new(|_, size| (size > 1).then(|| answered(502, &[], b"")));
    many(&mut held, 4, 500, 0, false);
    let held = Rc::new(held);
    let mut had = Through::default();
    assert!(one_call(&held, &mut had).expect("those before it"));
    assert_eq!(had.changes, [(1, 0), (2, 0), (3, 0)]);
    assert!(had.spent[0].seconds <= 14, "{:?}", had.spent);
    while one_call(&held, &mut had).expect("a delta") {}
    let whole = (4, 500);
    all_of(&had, 0, 8, whole, None);
}

/// Where the first change needs the time that is left of a poll, no page is
/// read behind it before its links are.
#[test]
fn the_links_of_the_first_change_come_before_the_pages_behind_it() {
    let mut held = pile(250, "a text", false);
    let old = |n: usize| comment(900 + n, n, "c", 1000 + n);
    held.comments = held_as((1..=240).map(old).collect());
    held.pace = (1, 1);
    many(&mut held, 1, 500, 0, false);
    let held = Rc::new(held);
    let from = format!("v1 changes i={}:250 c=- p=c250", 1_767_225_600 + 250);
    LEARNT.set(Default::default());
    for _ in 0..2 {
        let (got, ..) = on_one_connection(&held, CHANGES, Some(&from));
        assert!(got.is_ok());
    }
    let (got, _, spent) = on_one_connection(&held, CHANGES, None);
    assert_eq!(got.expect("a delta").items[0], 1);
    assert_eq!(spent.requests, 6, "one page and five questions");
}

/// A poll with such a change in it ends in time: the change first or behind
/// others, its question answered or never finished, beside lists that take
/// all the time a poll has for them.
#[test]
fn a_poll_with_a_change_of_many_links_ends_in_time() {
    let mut longest = (0, String::new());
    for (links, no, late) in [68, 500]
        .into_iter()
        .flat_map(|links| [1, 150].map(|no| (links, no)))
        .flat_map(|(links, no)| [(links, no, false), (links, no, true)])
    {
        for (what, held) in polled() {
            let mut held = Rc::into_inner(held).expect("its one holder");
            many(&mut held, no, links, 0, false);
            if late {
                held.untold = Rc::new(|_| Some(answered(502, &[], b"")));
            }
            let held = Rc::new(held);
            let mut places = [None, None, None];
            for poll_no in 1..=3 {
                let (spent, read) = poll(&held, &mut places);
                let seconds: u32 = spent.iter().map(|one| one.seconds).sum();
                let word = format!("{what}, {links} links at {no}, late {late}, poll {poll_no}");
                if seconds > longest.0 {
                    longest = (seconds, format!("{word}: {spent:?}"));
                }
                assert!(read || late, "{word}");
                if !read {
                    break;
                }
            }
        }
    }
    assert!(longest.0 <= 55, "{longest:?}");
}

// What is touched in the second its list was read in.

/// Reads the changes of a project from the place `from` until a call says no
/// more waits; the changes, and the requests each call made.
fn read_moving(
    site: &Rc<RefCell<Moving>>,
    strain: Strain,
    from: &mut Option<String>,
) -> (Given, Vec<usize>) {
    name_the_project();
    let (mut gave, mut asked) = (Vec::new(), Vec::new());
    loop {
        LEARNT.set(Default::default());
        let world = Rc::clone(site);
        let answers = move |request: &Outbound| world.borrow().answer(request, strain);
        let word = from.clone();
        let (method, read) = READS[1];
        let (got, requests) = answering(method, answers, || read(word, 200));
        let (items, _, more, next) = got.expect("a delta");
        assert!(!more || from.as_ref() != Some(&next), "stands at {next}");
        gave.extend(items);
        asked.push(requests.len());
        *from = Some(next);
        if !more {
            return (gave, asked);
        }
        assert!(asked.len() < 1200, "no end");
    }
}

const PAGES: [Strain; 3] = [pages_of(100), pages_of(5), pages_of(1)];

const fn pages_of(items: usize) -> Strain {
    Strain {
        items,
        remarks: 100,
        refusal: 0,
    }
}

/// The last state of each change of the site, as a delta gives it.
fn last_states(site: &Rc<RefCell<Moving>>) -> Given {
    let site = site.borrow();
    let mut all: Given = site.items.keys().map(|no| (*no, site.state(*no))).collect();
    all.sort_unstable();
    all
}

/// The last state given of each change, and whether one was given twice in
/// one state.
fn last_given(gave: &Given) -> (Given, bool) {
    let mut last: BTreeMap<usize, i64> = BTreeMap::new();
    let mut twice = false;
    for (no, state) in gave {
        twice |= last.insert(*no, *state) == Some(*state);
    }
    (last.into_iter().collect(), twice)
}

/// A change touched in the second of a read, after it, comes with a later
/// call in its last state: listed before the last one read, behind it, or
/// itself among those read. It is so by any page, in either order of one
/// second, and where the clock of the answer is a second ahead of the times
/// or behind them.
#[test]
fn what_is_touched_in_the_second_of_a_read_comes_with_the_next_ones() {
    for (lowest_first, clock) in [true, false]
        .into_iter()
        .flat_map(|first| [0, 1, -1].map(|by| (first, Clock::By(by))))
    {
        for strain in PAGES {
            for tied in [1, 4, 12] {
                // The last `tied` of the changes stand in the second of the read.
                let mut site = Moving {
                    now: 100,
                    lowest_first,
                    clock,
                    ..Moving::default()
                };
                for n in 1..=20 {
                    site.touch(20 + 2 * n, if n > 20 - tied { 100 } else { n });
                }
                let site = Rc::new(RefCell::new(site));
                let mut from = None;
                let (mut gave, _) = read_moving(&site, strain, &mut from);
                // An old one, one behind them all, and one that stood there.
                for no in [2, 24, 90, 60] {
                    site.borrow_mut().touch(no, 100);
                }
                gave.extend(read_moving(&site, strain, &mut from).0);
                site.borrow_mut().now = 103;
                gave.extend(read_moving(&site, strain, &mut from).0);
                let word = format!("{lowest_first} {clock:?} {} {tied}", strain.items);
                assert_eq!(last_given(&gave), (last_states(&site), false), "{word}");
            }
        }
    }
}

/// A list whose changes all stand in one second is read to its end, once that
/// second is over; and with no `date`, or one that is no word on the time, it
/// is read at once.
#[test]
fn a_list_of_one_second_is_read_to_its_end() {
    for clock in [Clock::By(0), Clock::None, Clock::Odd, Clock::By(-40_000)] {
        for (count, strain) in [(300, PAGES[0]), (40, PAGES[1]), (40, PAGES[2])] {
            // As many as no one call reads, where nothing says that it is over.
            let count = if matches!(clock, Clock::None) && count == 300 {
                1300
            } else {
                count
            };
            let mut site = Moving {
                now: 50_000,
                lowest_first: true,
                clock,
                ..Moving::default()
            };
            for n in 1..=count {
                site.touch(2 * n, 50_000);
            }
            let site = Rc::new(RefCell::new(site));
            let mut from = None;
            let mut gave = read_moving(&site, strain, &mut from).0;
            let dated = matches!(clock, Clock::By(0));
            assert_eq!(gave.is_empty(), dated, "{clock:?}");
            site.borrow_mut().now += 2;
            gave.extend(read_moving(&site, strain, &mut from).0);
            assert_eq!(
                last_given(&gave),
                (last_states(&site), false),
                "{clock:?} {count}"
            );
        }
    }
}

/// Without a `date` that says when a list was read nothing is held back, and
/// another change touched in its last second still comes, wherever it is
/// listed; by pages of one that second is read on, as it may hold many pages.
#[test]
fn an_answer_without_its_time_is_a_doubt_and_no_loss() {
    // A page of more than five is too large, and answered in time.
    let too_large = Strain {
        refusal: 1,
        ..PAGES[1]
    };
    for clock in [Clock::None, Clock::Odd, Clock::By(-40_000)] {
        for (lowest_first, strain) in [true, false]
            .into_iter()
            .flat_map(|first| [PAGES[0], too_large].map(|strain| (first, strain)))
        {
            let mut site = Moving {
                now: 50_000,
                lowest_first,
                clock,
                ..Moving::default()
            };
            for n in 1..=20 {
                site.touch(20 + 2 * n, if n > 14 { 50_000 } else { 49_000 + n });
            }
            let site = Rc::new(RefCell::new(site));
            let mut from = None;
            let mut gave = read_moving(&site, strain, &mut from).0;
            assert_eq!(gave.len(), 20, "{clock:?}");
            for no in [2, 24, 90] {
                site.borrow_mut().touch(no, 50_000);
            }
            gave.extend(read_moving(&site, strain, &mut from).0);
            let word = format!("{clock:?} {lowest_first} {}", strain.items);
            assert_eq!(last_given(&gave), (last_states(&site), false), "{word}");
        }
    }
}

/// A call where nothing changed asks one page of the changes and one of the
/// comments, however many changes stand in the last second.
#[test]
fn a_call_without_changes_asks_two_questions() {
    let mut site = Moving {
        now: 100,
        lowest_first: true,
        ..Moving::default()
    };
    for n in 1..=250 {
        site.touch(2 * n, if n > 130 { 100 } else { 50 });
    }
    let site = Rc::new(RefCell::new(site));
    let mut from = None;
    read_moving(&site, PAGES[0], &mut from);
    site.borrow_mut().now = 200;
    read_moving(&site, PAGES[0], &mut from);
    for _ in 0..3 {
        let place = from.clone();
        assert_eq!(read_moving(&site, PAGES[0], &mut from), (vec![], vec![2]));
        assert_eq!(from, place);
    }
}

/// A change touched in every second waits until it is left alone for two of
/// them. It holds back nothing else: each call gives every other change that
/// stood for two seconds, however busy the project is.
#[test]
fn a_change_touched_in_every_second_holds_back_no_other() {
    let site = Rc::new(RefCell::new(Moving {
        now: 100,
        lowest_first: true,
        ..Moving::default()
    }));
    let (mut from, mut gave) = (None, Vec::new());
    for n in 0..40 {
        let now = 100 + n;
        site.borrow_mut().now = now;
        // One of nine others in each second, and now and then a new one.
        for no in [2, 4 + 2 * (n % 9), 100 + 2 * (n / 4)] {
            site.borrow_mut().touch(no, now);
        }
        gave.extend(read_moving(&site, PAGES[0], &mut from).0);
        let given = last_given(&gave);
        assert!(!given.1, "twice");
        let site = site.borrow();
        for (no, _) in site.items.iter().filter(|(_, at)| **at + 2 <= now) {
            let state = (*no, site.state(*no));
            assert!(given.0.contains(&state), "second {now}: {state:?}");
        }
        assert!(gave.iter().all(|(no, _)| *no != 2));
    }
    site.borrow_mut().now += 2;
    gave.extend(read_moving(&site, PAGES[0], &mut from).0);
    assert_eq!(last_given(&gave), (last_states(&site), false));
}

/// Where the `date` of the answers is behind the times of the changes by less
/// than a minute, a change is given later by as much, and is not lost.
#[test]
fn a_date_that_is_behind_makes_a_change_late_and_no_more() {
    let site = Rc::new(RefCell::new(Moving {
        now: 100,
        lowest_first: true,
        clock: Clock::By(-30),
        ..Moving::default()
    }));
    (1..=5).for_each(|n| site.borrow_mut().touch(2 * n, if n > 3 { 100 } else { 50 }));
    let (mut from, mut gave) = (None, Vec::new());
    for (now, count) in [(100, 3), (131, 3), (132, 5), (133, 5)] {
        site.borrow_mut().now = now;
        gave.extend(read_moving(&site, PAGES[0], &mut from).0);
        assert_eq!(gave.len(), count, "second {now}");
    }
    assert_eq!(last_given(&gave), (last_states(&site), false));
}
