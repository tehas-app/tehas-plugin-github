//! The search for a ticket by its marker, over a made site that changes
//! while it is read: what it finds, and when it says "not there".

use serde_json::{json, Value};

use super::*;

const QUESTION: &str = "<!-- tehas:question kind=plan issue=7 turn=1 -->";
const REPORT: &str = "<!-- tehas-om fingerprint=0123456789abcdef -->";
/// The key of a project's marker, which reads like one of ticket 8.
const PROJECTS: &str = "blueprint=8";
const TICKET: &str = "/repos/{owner}/{repo}/issues/{number}";

/// A site of tickets with one label, each its number and its notes, and of
/// pull requests with it. A note is its number and its text; the text of
/// our own has a marker.
#[derive(Clone, Default)]
struct Site {
    tickets: Vec<(u64, Vec<(u64, &'static str)>)>,
    pulls: Vec<u64>,
    /// The changes made so far: the time a ticket last changed.
    changes: u64,
    /// The notes each ticket counts beside those it lists.
    unlisted: usize,
    /// The last note of a ticket is counted and not listed yet.
    behind: bool,
    /// The `date` of a ticket's read, where it is not [`LATER`]; empty for
    /// none.
    sent: Option<&'static str>,
    /// The items that have their place in the list and are not given.
    gone: Vec<u64>,
    /// No page names the next one.
    unlinked: bool,
    /// The requests a call has, where they are counted.
    limit: Option<usize>,
}

/// More than an hour after the last change of a ticket.
const LATER: &str = "Fri, 20 Nov 2026 14:00:00 GMT";
/// The text of a note that has its place in the pages and is not given.
const HIDDEN: &str = "hidden";

/// What a request asks for.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Asks {
    List(usize),
    Ticket(u64),
    Notes(u64, usize),
    /// The edit history of a ticket's notes, asked of each note of ours
    /// whatever its stamps (tehas-app/tehas-plugin-github#320).
    Edits(u64),
}

impl Site {
    /// Tickets of these numbers of notes by another account, their text no
    /// marker.
    fn of(tickets: &[(u64, u64)]) -> Self {
        let notes = |count| (1..=count).map(|n| (n, "hi")).collect();
        let tickets = tickets.iter().map(|&(no, count)| (no, notes(count)));
        Self {
            tickets: tickets.collect(),
            ..Self::default()
        }
    }

    fn notes(&mut self, no: u64) -> &mut Vec<(u64, &'static str)> {
        self.changes += 1;
        let ticket = self.tickets.iter_mut().find(|(n, _)| *n == no);
        &mut ticket.expect("a ticket").1
    }

    /// This site with our note of the text `body` as the last of ticket `no`.
    fn ours(mut self, no: u64, body: &'static str) -> Self {
        self.notes(no).push((9_000, body));
        self
    }

    fn answer(&self, asks: Asks) -> Result<Answer, Error> {
        let page = |all: Vec<Value>, page: usize| {
            let next = "<https://api.github.com/x?page=9>; rel=\"next\"";
            let more = all.len() > page * 100 && !self.unlinked;
            let part = all.into_iter().skip((page - 1) * 100).take(100);
            let part: Vec<Value> = part.filter(|one| one["body"] != HIDDEN).collect();
            let headers = [("link", next)];
            let headers = if more { &headers[..] } else { &[] };
            answered(200, headers, Value::from(part).to_string().as_bytes())
        };
        match asks {
            Asks::List(at) => {
                let pulls = self.pulls.iter();
                let pulls = pulls.map(|no| json!({"number": no, "pull_request": {}}));
                let tickets = self.tickets.iter().map(|(no, _)| json!({"number": no}));
                let items = pulls.chain(tickets).map(|mut item| {
                    if self.gone.iter().any(|no| item["number"] == *no) {
                        item["body"] = HIDDEN.into();
                    }
                    item
                });
                page(items.collect(), at)
            }
            Asks::Ticket(no) => {
                let ticket = self.tickets.iter().find(|(n, _)| *n == no);
                let (_, notes) = ticket.expect("a ticket");
                let at = format!(
                    "2026-11-20T12:{:02}:{:02}Z",
                    self.changes / 60,
                    self.changes % 60
                );
                let issue = json!({"number": no, "title": "A ticket", "body": "No marker.",
                    "state": "open", "comments": notes.len() + self.unlisted, "updated_at": at,
                    "created_at": "2026-11-20T10:00:00Z",
                    "html_url": format!("https://github.com/acme/widget/issues/{no}"),
                    "user": {"login": "dev-42", "id": 42, "type": "User"}});
                let sent = [("date", self.sent.unwrap_or(LATER))];
                let sent = if self.sent == Some("") {
                    &[]
                } else {
                    &sent[..]
                };
                answered(200, sent, issue.to_string().as_bytes())
            }
            Asks::Notes(no, at) => {
                let ticket = self.tickets.iter().find(|(n, _)| *n == no);
                let notes = &ticket.expect("a ticket").1;
                let listed = notes.len() - usize::from(self.behind);
                let notes = notes[..listed].iter().map(|(id, body)| {
                    let (writer, kind) = if body.contains("<!--") { (43, "Bot") } else { (42, "User") };
                    let time = "2026-11-20T11:00:00Z";
                    json!({"id": id, "body": body, "created_at": time, "updated_at": time,
                        "user": {"login": format!("dev-{writer}"), "id": writer, "type": kind},
                        "html_url":
                            format!("https://github.com/acme/widget/issues/{no}#issuecomment-{id}")})
                });
                page(notes.collect(), at)
            }
            Asks::Edits(no) => {
                // Composed, not recorded at GitHub: each note of ours on
                // the ticket, never edited, on one page.
                let ticket = self.tickets.iter().find(|(n, _)| *n == no);
                let notes = &ticket.expect("a ticket").1;
                let nodes: Vec<Value> = notes
                    .iter()
                    .filter(|(_, body)| body.contains("<!--"))
                    .map(|(id, _)| {
                        json!({"databaseId": id, "lastEditedAt": null, "editor": null,
                            "userContentEdits": {"totalCount": 0, "nodes": []}})
                    })
                    .collect();
                let edits = json!({"data": {"repository": {"issueOrPullRequest": {
                    "__typename": "Issue",
                    "comments": {"totalCount": nodes.len(),
                        "pageInfo": {"hasNextPage": false, "endCursor": null},
                        "nodes": nodes}}}}});
                answered(200, &[], edits.to_string().as_bytes())
            }
        }
    }
}

fn asks(request: &Outbound) -> Asks {
    if request.path == "/graphql" {
        let body: Value =
            serde_json::from_slice(request.body.as_deref().expect("a body")).expect("JSON");
        let no = &body["variables"]["number"];
        let no = no
            .as_u64()
            .or_else(|| no.as_str().and_then(|n| n.parse().ok()));
        let no = no.expect("the ticket's number");
        return Asks::Edits(no);
    }
    let page = request.query.iter().find(|(name, _)| name == "page");
    let page = page.map(|(_, at)| at.parse().expect("a page"));
    let no = request
        .args
        .first()
        .map(|(_, no)| no.parse().expect("a number"));
    let asks = match (no, page) {
        (None, Some(at)) => Some(Asks::List(at)),
        (Some(no), Some(at)) => Some(Asks::Notes(no, at)),
        (Some(no), None) if request.path == TICKET => Some(Asks::Ticket(no)),
        _ => None,
    };
    asks.expect("a read of the search")
}

/// The tickets the search for the marker `text` finds on `site`, or the word
/// of its failure, and what it asked. After each answer `then` may change
/// the site; it is told what was asked and how often that was asked so far.
fn search(
    text: &str,
    mut site: Site,
    mut then: impl FnMut(&mut Site, Asks, usize) + 'static,
) -> (Result<Vec<String>, String>, Vec<Asks>) {
    let (kind, key) = match text {
        QUESTION => (wit_site::MarkerKind::Question, "blueprint=7.turn=1"),
        _ => (
            wit_site::MarkerKind::Project("industry:om".into()),
            match text {
                PROJECTS => PROJECTS,
                _ => "fingerprint=0123456789abcdef",
            },
        ),
    };
    let mut asked = Vec::new();
    let answers = move |request: &Outbound| {
        let one = asks(request);
        asked.push(one);
        if site.limit.is_some_and(|most| asked.len() > most) {
            return Err(Error::Spent);
        }
        let answer = site.answer(one);
        if !matches!(one, Asks::Edits(_)) {
            then(&mut site, one, asked.iter().filter(|a| **a == one).count());
        }
        answer
    };
    ANSWERING.with(|held| *held.borrow_mut() = Some(Box::new(answers)));
    let mark = wit_site::Mark::Project("needs-rework".into());
    let (got, sent) = through(Vec::new(), || {
        Tickets::default().find_marked(mark, kind, key.into(), None)
    });
    ANSWERING.with(|held| held.borrow_mut().take());
    let numbers = |found: Vec<wit_site::TicketKey>| {
        let number = |key| match key {
            wit_site::TicketKey::Number(no) => Some(no),
            wit_site::TicketKey::Key(_) => None,
        };
        let numbers: Option<_> = found.into_iter().map(number).collect();
        numbers.expect("tickets by their numbers")
    };
    let got = got.map(numbers).map_err(|why| format!("{why:?}"));
    (got, sent.iter().map(asks).collect())
}

fn still(_: &mut Site, _: Asks, _: usize) {}

fn found(numbers: &[&str]) -> Result<Vec<String>, String> {
    Ok(numbers.iter().map(|no| no.to_string()).collect())
}

fn is_unread(got: &Result<Vec<String>, String>, word: &str) {
    let why = got.as_ref().expect_err("the search does not know");
    assert!(why.contains(word), "{why}");
}

/// Our note is found though a note of the first page is deleted before the
/// second is read, also where another is written in its place, so that the
/// count is the same again.
#[test]
fn a_note_is_found_though_one_before_it_is_deleted_between_two_pages() {
    for writes_one in [false, true] {
        let site = Site::of(&[(7, 100)]).ours(7, QUESTION);
        let (got, _) = search(QUESTION, site, move |site, one, times| {
            if (one, times) == (Asks::Notes(7, 1), 1) {
                site.notes(7).remove(0);
                if writes_one {
                    site.notes(7).push((9_001, "hi"));
                }
            }
        });
        assert_eq!(got, found(&["7"]), "one written: {writes_one}");
    }
}

/// A note that the ticket's own read counts and its page does not give yet is
/// asked for once more. Where the page never gives it, the search does not
/// know.
#[test]
fn a_note_that_is_counted_and_not_given_is_no_not_there() {
    for late in [1, 2] {
        let site = Site {
            sent: Some("Fri, 20 Nov 2026 12:00:30 GMT"),
            ..Site::of(&[(7, 2)]).ours(7, QUESTION)
        };
        let (got, _) = search(QUESTION, site, move |site, one, times| match one {
            Asks::Ticket(_) if times <= late => drop(site.notes(7).pop()),
            Asks::Notes(..) if times <= late => site.notes(7).push((9_000, QUESTION)),
            _ => {}
        });
        match late {
            1 => assert_eq!(got, found(&["7"])),
            _ => is_unread(&got, "Inconsistent"),
        }
    }
}

/// A ticket that always counts more notes than it lists is no doubt for
/// ever: one page says at once what stands there, more pages once two
/// readings give the same. So it is where the notes not given have their
/// place in the pages, and a page of fewer than a hundred names a next one.
#[test]
fn a_ticket_that_counts_more_notes_than_it_lists_is_no_lasting_doubt() {
    let (list, ticket) = (Asks::List(1), Asks::Ticket(7));
    let notes = |at| Asks::Notes(7, at);
    let more = |count| Site {
        unlisted: 2,
        ..Site::of(&[(7, count)])
    };
    let hidden = |count| {
        let mut site = Site::of(&[(7, count)]);
        site.notes(7)[1].1 = HIDDEN;
        site
    };
    for site in [more(3), hidden(3)] {
        let (got, asked) = search(QUESTION, site, still);
        assert_eq!(got, found(&[]));
        assert_eq!(asked, [list, ticket, notes(1)]);
    }
    for site in [more(150), hidden(150)] {
        let (got, asked) = search(QUESTION, site, still);
        assert_eq!(got, found(&[]));
        let first = [list, ticket, notes(1), notes(2)];
        assert_eq!(asked[..4], first);
        assert_eq!(asked[4..], [ticket, notes(1), notes(2), ticket]);
    }
    // Our note stands on the page after the short one.
    let (got, _) = search(QUESTION, hidden(100).ours(7, QUESTION), still);
    assert_eq!(got, found(&["7"]));
}

/// With such a ticket, too, notes that moved are no "not there": what the
/// first reading passed over is found by the second, or the two differ.
#[test]
fn a_ticket_that_counts_more_notes_than_it_lists_is_a_doubt_where_it_moves() {
    let notes = |at| Asks::Notes(7, at);
    // Notes deleted without a word in the count or the time, between two
    // pages of each reading, so that ours is passed over in both.
    for deleted_again in [0, 100] {
        let site = Site {
            unlisted: 2,
            ..Site::of(&[(7, 200)]).ours(7, QUESTION)
        };
        let (got, _) = search(QUESTION, site, move |site, one, times| {
            let gone = match (one, times) {
                (one, 1) if one == notes(2) => 1,
                (one, 2) if one == notes(1) => deleted_again,
                _ => 0,
            };
            site.tickets[0].1.drain(..gone);
            site.unlisted += gone;
        });
        match deleted_again {
            0 => assert_eq!(got, found(&["7"])),
            _ => is_unread(&got, "Inconsistent"),
        }
    }
    // The count or the time of the ticket moves between the readings, or
    // after the last page.
    for (at, time) in [(notes(2), 1), (notes(2), 2)] {
        for counted in [false, true] {
            let site = Site {
                unlisted: 2,
                ..Site::of(&[(7, 150)])
            };
            let (got, _) = search(QUESTION, site, move |site, one, times| {
                if (one, times) == (at, time) {
                    site.unlisted += usize::from(counted);
                    site.changes += u64::from(!counted);
                }
            });
            is_unread(&got, "Inconsistent");
        }
    }
}

/// Our newest note may be counted before it is listed. It is found where the
/// second reading lists it. Where neither does, the search does not know
/// until the ticket's last change is a minute old by the site's own clock,
/// the time the manifest gives a write to be shown.
#[test]
fn a_note_that_is_not_listed_yet_is_no_not_there() {
    let site = |sent| Site {
        behind: true,
        sent,
        ..Site::of(&[(7, 2)]).ours(7, QUESTION)
    };
    // The ticket last changed at 12:00:01.
    let soon = Some("Fri, 20 Nov 2026 12:00:02 GMT");
    let (got, _) = search(QUESTION, site(soon), |site, one, _| {
        site.behind &= one != Asks::Notes(7, 1);
    });
    assert_eq!(got, found(&["7"]));
    for sent in [
        "",
        "Fri, 20 Nov 2026 12:00:02 GMT",
        "Fri, 20 Nov 2026 12:01:01 GMT",
    ] {
        let (got, _) = search(QUESTION, site(Some(sent)), still);
        is_unread(&got, "Inconsistent");
    }
    let (got, _) = search(QUESTION, site(Some("Fri, 20 Nov 2026 12:01:02 GMT")), still);
    assert_eq!(got, found(&[]));
    let manifest: Value =
        serde_json::from_str(include_str!("../../../tehas-plugin.json")).expect("reads");
    assert_eq!(manifest["adapter"]["settle_seconds"], 60);
}

/// "Not there" is said once the notes stood still: after one more reading
/// where they moved, with the ticket's own read again for its count. Notes
/// that move in both readings are no answer.
#[test]
fn a_marker_that_is_not_there_is_told_so_once_the_notes_stand_still() {
    let (list, ticket) = (Asks::List(1), Asks::Ticket(7));
    let notes = |at| Asks::Notes(7, at);
    // Nothing moves. One page is of one moment, more are held to a last read.
    let (got, asked) = search(QUESTION, Site::of(&[(7, 99)]), still);
    assert_eq!(got, found(&[]));
    assert_eq!(asked, [list, ticket, notes(1)]);
    let (got, asked) = search(QUESTION, Site::of(&[(7, 101)]), still);
    assert_eq!(got, found(&[]));
    assert_eq!(asked, [list, ticket, notes(1), notes(2), ticket]);
    // A note deleted between two pages, or after the count was read.
    let (got, asked) = search(QUESTION, Site::of(&[(7, 150)]), move |site, one, times| {
        if (one, times) == (notes(1), 1) {
            site.notes(7).remove(0);
        }
    });
    assert_eq!(got, found(&[]));
    let again = [ticket, notes(1), notes(2), ticket];
    assert_eq!(asked[4..], again);
    let (got, asked) = search(QUESTION, Site::of(&[(7, 3)]), move |site, one, times| {
        if (one, times) == (ticket, 1) {
            site.notes(7).remove(0);
        }
    });
    assert_eq!(got, found(&[]));
    assert_eq!(asked, [list, ticket, notes(1)]);
    // A note written to the one page there is hides none.
    let (got, asked) = search(QUESTION, Site::of(&[(7, 3)]), move |site, one, times| {
        if (one, times) == (ticket, 1) {
            site.notes(7).push((9_001, "hi"));
        }
    });
    assert_eq!((got, asked.len()), (found(&[]), 3));
    // Deletions in both readings.
    let (got, asked) = search(QUESTION, Site::of(&[(7, 150)]), move |site, one, _| {
        if one == notes(1) {
            site.notes(7).remove(0);
        }
    });
    is_unread(&got, "Inconsistent");
    assert_eq!(asked.iter().filter(|a| **a == notes(1)).count(), 2);
}

/// A ticket is found though an item before it leaves the list between two of
/// its pages. A list that moves in both readings is no answer, and one that
/// stands still is asked for each page but its last once more.
#[test]
fn a_ticket_is_found_though_an_item_leaves_the_list_between_two_pages() {
    let site = || Site {
        pulls: (100..200).collect(),
        ..Site::of(&[(7, 0)]).ours(7, QUESTION)
    };
    let leaves = |site: &mut Site| {
        site.pulls.remove(0);
    };
    let (got, _) = search(QUESTION, site(), move |site, one, times| {
        if (one, times) == (Asks::List(1), 1) {
            leaves(site);
        }
    });
    assert_eq!(got, found(&["7"]));
    let many = Site {
        pulls: (100..300).collect(),
        ..site()
    };
    let (got, _) = search(QUESTION, many, move |site, one, _| {
        if one == Asks::List(1) {
            leaves(site);
        }
    });
    is_unread(&got, "Inconsistent");
    let (got, asked) = search(QUESTION, site(), still);
    assert_eq!(got, found(&["7"]));
    let list = [1, 2, 1].map(Asks::List);
    assert_eq!(asked[..3], list);
    assert_eq!(
        asked[3..],
        [Asks::Ticket(7), Asks::Notes(7, 1), Asks::Edits(7)]
    );
}

/// A ticket whose notes are not read whole, for they are too many or move
/// twice, takes no answer from the search for a marker whose key names
/// another ticket, found there or not. For a marker that could stand on that
/// ticket the search does not know, also where it is found on another one.
#[test]
fn a_ticket_that_is_not_read_whole_is_a_doubt_for_its_own_markers_alone() {
    let moves = |site: &mut Site, one: Asks, _: usize| {
        if one == Asks::Notes(8, 1) {
            site.notes(8).remove(0);
        }
    };
    for (count, word) in [(1_001, "Cut"), (150, "Inconsistent")] {
        // Before the ticket of the marker in the list, and after it.
        for order in [[(8, count), (7, 1)], [(7, 1), (8, count)]] {
            let site = Site::of(&order).ours(7, QUESTION);
            assert_eq!(search(QUESTION, site, moves).0, found(&["7"]), "{word}");
            let site = Site::of(&order).ours(7, REPORT);
            is_unread(&search(REPORT, site, moves).0, word);
            // The question is one on ticket 7: on 8 it is no marker.
            let (got, _) = search(QUESTION, Site::of(&order), moves);
            assert_eq!(got, found(&[]), "{word}");
            is_unread(&search(REPORT, Site::of(&order), moves).0, word);
        }
        // The ticket the question names is the long one itself.
        let own = |site: &mut Site, one: Asks, _: usize| {
            if one == Asks::Notes(7, 1) {
                site.notes(7).remove(0);
            }
        };
        let (got, _) = search(QUESTION, Site::of(&[(7, count)]), own);
        is_unread(&got, word);
    }
    // One moves and another has too many: the word is of the latter.
    for order in [[(8, 150), (9, 1_001)], [(9, 1_001), (8, 150)]] {
        is_unread(&search(REPORT, Site::of(&order), moves).0, "Cut");
    }
}

/// The list goes on where a page names a next one, though the page gives
/// fewer than a hundred items, and such a page is read again at the end too.
#[test]
fn a_ticket_is_found_though_a_page_of_the_list_before_it_is_not_full() {
    let site = || Site {
        pulls: (100..200).collect(),
        gone: vec![150],
        ..Site::of(&[(7, 0)]).ours(7, QUESTION)
    };
    let list = [1, 2, 1].map(Asks::List);
    let (got, asked) = search(QUESTION, site(), still);
    assert_eq!(got, found(&["7"]));
    assert_eq!(asked[..3], list);
    // An item leaves that page before the next is read.
    let (got, asked) = search(QUESTION, site(), |site, one, times| {
        if (one, times) == (Asks::List(1), 1) {
            site.pulls.remove(0);
        }
    });
    assert_eq!(got, found(&["7"]));
    assert_eq!(asked[..3], list);
}

/// The list goes on after a full page, too, where none names a next one.
#[test]
fn a_ticket_is_found_after_a_full_page_of_the_list_that_names_no_next_one() {
    let site = Site {
        pulls: (100..200).collect(),
        unlinked: true,
        ..Site::of(&[(7, 0)]).ours(7, QUESTION)
    };
    let (got, asked) = search(QUESTION, site, still);
    assert_eq!(got, found(&["7"]));
    assert_eq!(asked[..3], [1, 2, 1].map(Asks::List));
}

/// Over three pages, too, a ticket is found though an item leaves the second
/// before the third is read: the first page stands as it was.
#[test]
fn a_ticket_is_found_though_an_item_leaves_a_middle_page_of_the_list() {
    let site = Site {
        pulls: (100..300).collect(),
        ..Site::of(&[(7, 0)]).ours(7, QUESTION)
    };
    let (got, _) = search(QUESTION, site, |site, one, times| {
        if (one, times) == (Asks::List(2), 1) {
            site.pulls.remove(150);
        }
    });
    assert_eq!(got, found(&["7"]));
}

/// Where the call has no requests left, the search does not know, also for a
/// marker that names another ticket than the one it was at. What it found
/// before is the answer where the marker names that ticket alone.
#[test]
fn a_search_with_no_requests_left_is_no_not_there() {
    // Two pages of the list and one again, then the four reads of ticket 8.
    let site = |most, tickets: &[(u64, u64)]| Site {
        pulls: (100..200).collect(),
        limit: Some(most),
        ..Site::of(tickets)
    };
    for most in 0..7 {
        let (got, asked) = search(QUESTION, site(most, &[(8, 101)]), still);
        is_unread(&got, "Cut");
        assert_eq!(asked.len(), most + 1, "nothing is asked after it");
    }
    let (got, _) = search(QUESTION, site(7, &[(8, 101)]), still);
    assert_eq!(got, found(&[]));
    // Ticket 7 has the marker, and is before ticket 8 or after it; the
    // history of our note on it is one request more
    // (tehas-app/tehas-plugin-github#320).
    for most in 3..10 {
        let first = site(most, &[(7, 0), (8, 101)]).ours(7, QUESTION);
        let last = site(most, &[(8, 101), (7, 0)]).ours(7, QUESTION);
        let (got, _) = search(QUESTION, first, still);
        match most {
            3..=5 => is_unread(&got, "Cut"),
            _ => assert_eq!(got, found(&["7"])),
        }
        let (got, asked) = search(QUESTION, last, still);
        is_unread(&got, "Cut");
        assert_eq!(asked.len(), most + 1, "no ticket after it is asked");
    }
}

/// A marker that may stand on more than one ticket is found on all of them or
/// not at all: the one filed first is the last in the list, and a search that
/// does not come to it does not know.
#[test]
fn a_search_that_does_not_come_to_every_ticket_gives_no_part_of_them() {
    let site = |most| Site {
        limit: Some(most),
        ..Site::of(&[(50, 0), (8, 101), (7, 0)])
            .ours(50, REPORT)
            .ours(7, REPORT)
    };
    // The two notes of ours cost a history each
    // (tehas-app/tehas-plugin-github#320).
    for most in 0..11 {
        let (got, asked) = search(REPORT, site(most), still);
        is_unread(&got, "Cut");
        assert_eq!(asked.len(), most + 1);
    }
    let (got, _) = search(REPORT, site(11), still);
    assert_eq!(got, found(&["50", "7"]));
}

/// Tickets that count more notes than they list cost a search no more than
/// others: with forty-eight of them, and the history of the one note of
/// ours (tehas-app/tehas-plugin-github#320), it answers within the 99
/// requests a call has.
#[test]
fn a_search_over_many_tickets_that_count_more_notes_than_they_list_has_an_answer() {
    let many: Vec<_> = (100..148).map(|no| (no, 1)).collect();
    let site = || Site {
        unlisted: 1,
        limit: Some(99),
        ..Site::of(&many)
    };
    let (got, asked) = search(REPORT, site(), still);
    assert_eq!((got, asked.len()), (found(&[]), 97));
    let (got, asked) = search(REPORT, site().ours(147, REPORT), still);
    assert_eq!((got, asked.len()), (found(&["147"]), 98));
}

/// The key of a project's marker names no ticket, though it reads like one
/// that does: a ticket whose notes are too many is a doubt for it.
#[test]
fn a_projects_key_that_reads_like_a_tickets_number_may_stand_on_any_ticket() {
    let (got, _) = search(PROJECTS, Site::of(&[(7, 1_001)]), still);
    is_unread(&got, "Cut");
}

/// What one ticket listed says nothing on the next one, though both count the
/// same, changed at the same time and give no note.
#[test]
fn a_reading_of_one_ticket_is_never_held_to_that_of_another() {
    let mut site = Site::of(&[(8, 101), (7, 100)]).ours(7, QUESTION);
    for ticket in &mut site.tickets {
        let others = ticket.1.iter_mut().filter(|note| note.1 != QUESTION);
        others.for_each(|note| note.1 = HIDDEN);
    }
    // Ours goes to the page before, without a word in the count or the time.
    let (got, _) = search(QUESTION, site, |site, one, times| {
        if (one, times) == (Asks::Notes(7, 1), 1) {
            site.tickets[1].1.remove(0);
            site.unlisted += 1;
        }
    });
    assert_eq!(got, found(&["7"]));
}
