//! What the reads answer of a ticket that more changes name than its page
//! gives, against one site that answers each document from the same changes
//! and links.

use super::*;

/// One change of the site: its number, state and account, and the issues
/// it closes.
#[derive(Clone)]
struct Pull {
    no: u64,
    state: &'static str,
    by: u64,
    closes: Vec<u64>,
}

fn pull(no: u64, state: &'static str, by: u64, closes: &[u64]) -> Pull {
    Pull {
        no,
        state,
        by,
        closes: closes.to_vec(),
    }
}

/// `count` open changes from forks for ticket `ticket`, numbered from 200.
fn forks(count: u64, ticket: u64) -> Vec<Pull> {
    (200..200 + count)
        .map(|no| pull(no, "OPEN", OTHER, &[ticket]))
        .collect()
}

/// Open changes of the repository for ticket 7.
fn own(numbers: impl IntoIterator<Item = u64>) -> Vec<Pull> {
    let of = |no| pull(no, "OPEN", OWN, &[7]);
    numbers.into_iter().map(of).collect()
}

/// `total` issues, the one of number `last` behind all others.
fn closing_last(last: u64, total: u64) -> Vec<u64> {
    (1..total).map(|n| 1000 + n).chain([last]).collect()
}

/// The link to an issue, past [`ELSEWHERE`] to one of another project.
fn link(number: &u64) -> serde_json::Value {
    if *number > ELSEWHERE {
        return serde_json::json!({"number": number - ELSEWHERE,
            "repository": {"databaseId": 8001, "nameWithOwner": "acme/other"}});
    }
    serde_json::json!({"number": number,
        "repository": {"databaseId": 7001, "nameWithOwner": "acme/widget"}})
}

/// The change as a list gives it, with fifty of its links.
fn node_of(pull: &Pull) -> serde_json::Value {
    let mut node = change_by(closing_link(pull.no, pull.state), pull.by);
    let nodes: Vec<_> = pull.closes.iter().take(50).map(link).collect();
    node["closingIssuesReferences"] =
        serde_json::json!({"totalCount": pull.closes.len(), "nodes": nodes});
    if pull.no >= ELSEWHERE {
        for project in ["repository", "baseRepository"] {
            node[project] = serde_json::json!({"databaseId": 8001, "nameWithOwner": "acme/other"});
        }
    }
    node
}

/// The changes numbered from here on are of another project.
const ELSEWHERE: u64 = 90_000;

/// The answer of a question in place of the site's own: by the name of the
/// question and how often it was asked before.
type Instead = fn(&str, usize) -> Option<Result<Answer, Error>>;

const AS_IT_IS: Instead = |_, _| None;

/// A site with these tickets and changes. A list gives the changes of a
/// ticket in the order they stand here.
fn site_of(
    tickets: Vec<u64>,
    pulls: Vec<Pull>,
    instead: Instead,
) -> impl FnMut(&Outbound) -> Result<Answer, Error> {
    let mut lists = lists_site(OTHER, 1, || None);
    let mut times: std::collections::BTreeMap<String, usize> = Default::default();
    let mut kept: std::collections::BTreeMap<String, Vec<serde_json::Value>> = Default::default();
    let of = move |pulls: &[Pull], ticket: u64, every: bool| -> Vec<Pull> {
        let names = |pull: &&Pull| pull.closes.contains(&ticket);
        let counted = |pull: &&Pull| every || pull.state != "CLOSED";
        pulls
            .iter()
            .filter(names)
            .filter(counted)
            .cloned()
            .collect()
    };
    move |request: &Outbound| {
        if request.path != "/graphql" {
            return lists(request);
        }
        let (name, words) = question(request);
        let before = times.entry(name.clone()).or_default();
        *before += 1;
        if let Some(answer) = instead(&name, *before - 1) {
            return answer;
        }
        let first = |ticket: u64, every: bool, size: usize| {
            let all = of(&pulls, ticket, every);
            let nodes: Vec<_> = all.iter().take(size).map(node_of).collect();
            serde_json::json!({"totalCount": all.len(), "nodes": nodes})
        };
        let row = |ticket: u64, state: &str, size: usize| {
            let mut row = twin_row(ticket, state, &[]);
            row["closes"] = serde_json::json!({"nodes": []});
            row["closers"] = first(ticket, true, 10);
            row["closedByPullRequestsReferences"] = first(ticket, false, size);
            row
        };
        let all_rows = |state: &str, size| -> Vec<_> {
            tickets.iter().map(|no| row(*no, state, size)).collect()
        };
        let page_info = |more: bool, end: Option<String>| serde_json::json!({"hasNextPage": more, "endCursor": end});
        let number = || words["number"].as_str().unwrap().parse::<u64>().unwrap();
        match name.as_str() {
            "OpenWorkChangesCounted"
            | "BoardTargetClosersCounted"
            | "BoardClosedClosersCounted"
            | "ClosedSince" => {
                let (state, mark, page, size) = match name.as_str() {
                    "OpenWorkChangesCounted" => ("OPEN", "cursor", 25, 10),
                    "BoardTargetClosersCounted" => ("OPEN", "after", 50, 10),
                    "BoardClosedClosersCounted" => ("CLOSED", "after", 25, 10),
                    _ => ("CLOSED", "cursor", 50, 20),
                };
                let rows = kept.entry(name).or_insert_with(|| all_rows(state, size));
                let (nodes, more, end) = part(rows, &words, mark, page);
                sent(queue_marked(
                    &nodes,
                    rows.len() as u64,
                    more,
                    end.as_deref(),
                ))
            }
            "OpenWorkChangesNotesCounted" => {
                let rows = kept.entry(name).or_insert_with(|| all_rows("OPEN", 10));
                for row in rows.iter_mut() {
                    row["comments"] = notes_conn(Vec::new(), 0, false, None);
                }
                let (nodes, more, end) = part(rows, &words, "cursor", 25);
                sent(queue_marked(
                    &nodes,
                    rows.len() as u64,
                    more,
                    end.as_deref(),
                ))
            }
            "IssuesWithClosers" => {
                let mut project = serde_json::json!({"databaseId": 7001});
                for (at, no) in tickets.iter().take(10).enumerate() {
                    project[format!("s{at}")] = row(*no, "OPEN", 20);
                }
                sent(
                    serde_json::json!({"data": {"repository": project}})
                        .to_string()
                        .into_bytes(),
                )
            }
            "WorkItemsCounted" => {
                super::super::work_items::GitHub::of_closers(request, |no, every| {
                    tickets.contains(&no).then(|| first(no, every, 20))
                })
            }
            "OneTicketNotes" => {
                let window = notes_conn(vec![a_note(900, "a note")], 1, false, None);
                sent(twin_answer(number(), window))
            }
            "OneTicketClosers" => {
                let mut body: serde_json::Value =
                    serde_json::from_slice(&closers_doc(number(), Vec::new())).unwrap();
                body["data"]["repository"]["s0"]["closedByPullRequestsReferences"] =
                    first(number(), true, 20);
                sent(body.to_string().into_bytes())
            }
            "OpenPulls" => {
                let open: Vec<_> = pulls
                    .iter()
                    .filter(|pull| pull.state == "OPEN" && pull.no < ELSEWHERE)
                    .map(|pull| {
                        let nodes: Vec<_> = pull.closes.iter().take(50).map(link).collect();
                        serde_json::json!({"number": pull.no, "isCrossRepository": by_fork(pull.by),
                            "closingIssuesReferences":
                                {"totalCount": pull.closes.len(), "nodes": nodes}})
                    })
                    .collect();
                let (nodes, more, end) = part(&open, &words, "after", 100);
                let body = serde_json::json!({"data": {"repository": {"databaseId": 7001,
                    "pullRequests": {"totalCount": open.len(),
                        "pageInfo": page_info(more, end), "nodes": nodes}}}});
                sent(body.to_string().into_bytes())
            }
            "TicketClosers" => {
                let every = words["every"] == true || words["every"] == "true";
                let all: Vec<_> = of(&pulls, number(), every).iter().map(node_of).collect();
                let (nodes, more, end) = part(&all, &words, "after", 100);
                let body = serde_json::json!({"data": {"repository": {"databaseId": 7001,
                    "issue": {"number": number(), "closedByPullRequestsReferences":
                        {"totalCount": all.len(), "pageInfo": page_info(more, end),
                            "nodes": nodes}}}}});
                sent(body.to_string().into_bytes())
            }
            "PullByNumber" => {
                let pull = pulls.iter().find(|pull| pull.no == number()).expect("one");
                let body = serde_json::json!({"data": {"viewer": {"databaseId": OWN},
                    "repository": {"databaseId": 7001, "s0": node_of(pull)}}});
                sent(body.to_string().into_bytes())
            }
            "ChangeCloses" => {
                let pull = pulls.iter().find(|pull| pull.no == number()).expect("one");
                let all: Vec<_> = pull.closes.iter().map(link).collect();
                let (nodes, more, end) = part(&all, &words, "after", 100);
                let body = serde_json::json!({"data": {"repository": {"databaseId": 7001,
                    "pullRequest": {"number": pull.no, "closingIssuesReferences":
                        {"totalCount": all.len(), "pageInfo": page_info(more, end),
                            "nodes": nodes}}}}});
                sent(body.to_string().into_bytes())
            }
            _ => lists(request),
        }
    }
}

/// What a read answers of one ticket: the numbers of its changes and
/// whether there are more, or that it is cut.
type Said = Option<(Vec<u64>, bool)>;

fn numbers(changes: &[wit_site::ChangeDigest]) -> Vec<u64> {
    let no = |change: &wit_site::ChangeDigest| change.no.parse().expect("a number");
    changes.iter().map(no).collect()
}

fn said_of(ticket: Result<wit_site::WorkItem, wit_site::Outcome>) -> Said {
    match ticket {
        Ok(work) => Some((numbers(&work.changes.items), work.changes.more)),
        got => {
            assert!(unread_of(&got, Unread::Cut), "{got:?}");
            None
        }
    }
}

/// A read of the tickets of the site by its method. The one of a single
/// ticket gives ticket 7.
type Reads = (&'static str, fn(wit_site::BoardAsk) -> Vec<Said>);

fn all_of(items: Result<Works, wit_site::Outcome>) -> Vec<Said> {
    let items = items.expect("the tickets").into_iter();
    items.map(|(_, ticket)| said_of(ticket)).collect()
}

const BOARD_READS: [Reads; 5] = [
    ("board.open_work", |ask| {
        all_of(Board::default().open_work(ask, 500).map(|open| open.items))
    }),
    ("board.work_item", |ask| vec![said_of(ticket_seven(ask))]),
    ("board.closed_work", |ask| {
        all_of(Board::default().closed_work(ask, 1_796_083_200, 500))
    }),
    ("board.target_work", |ask| {
        all_of(Board::default().target_work(ask, "3".to_string(), 500))
    }),
    // Those of tickets 7 to 16 that the site has.
    ("board.work_items", |ask| {
        let keys = (7..17u64).map(|no| wit_site::TicketKey::Number(no.to_string()));
        let told = Board::default().work_items(keys.collect(), ask).into_iter();
        told.map(|(_, ticket)| ticket)
            .filter(|ticket| !matches!(ticket, Err(wit_site::Outcome::NotFound)))
            .map(said_of)
            .collect()
    }),
];

/// The names of the persisted questions asked, in their order. None of those
/// for what a page did not give is the first request of a call.
fn names(asked: &[Outbound]) -> Vec<String> {
    let name = |request: &Outbound| match request.path.as_str() {
        "/graphql" => question(request).0,
        path => path.to_string(),
    };
    let names: Vec<String> = asked.iter().map(name).collect();
    let past = ["OpenPulls", "TicketClosers", "PullByNumber", "ChangeCloses"];
    assert!(!past.contains(&names[0].as_str()), "{names:?}");
    names
}

fn times(asked: &[Outbound], name: &str) -> usize {
    names(asked).iter().filter(|asked| *asked == name).count()
}

/// The lines of the log that speak of tickets.
fn ticket_lines() -> Vec<String> {
    let mut lines = crate::wit_shell::told_lines();
    lines.retain(|line| line.starts_with("tickets "));
    lines
}

/// `read` over a site of tickets 7 and 8, where 8 has change 4 of the
/// repository: what it says, what it asked and the lines of the log.
fn board_reads(
    read: &Reads,
    ask: wit_site::BoardAsk,
    mut pulls: Vec<Pull>,
    instead: Instead,
) -> (Vec<Said>, Vec<Outbound>, Vec<String>) {
    name_the_project();
    pulls.push(pull(4, "OPEN", OWN, &[8]));
    ticket_lines();
    let (said, asked) = answering(read.0, site_of(vec![7, 8], pulls, instead), || {
        (read.1)(ask)
    });
    (said, asked, ticket_lines())
}

fn open(last: u32) -> wit_site::BoardAsk {
    closers_board_ask(world::ChangeStates::Open, false, last)
}

/// Ticket 8 stands with its change, where the read gives it.
fn the_other_stands(said: &[Said]) -> bool {
    said.iter()
        .skip(1)
        .all(|other| *other == Some((vec![4], false)))
}

/// However many open changes from forks name a ticket, it answers with the
/// change of the repository first and those from forks behind it up to the
/// window and to ten, and does not say that there are more.
#[test]
fn eleven_changes_from_forks_leave_the_ticket_whole() {
    for read in &BOARD_READS {
        for count in [9, 10, 11, 19, 20, 21, 120, 500] {
            for (ours, before) in [
                (None, true),
                (Some(9), true),
                (Some(9), false),
                (Some(900), false),
            ] {
                for last in [5, 10] {
                    let mut pulls = forks(count, 7);
                    let at = if before { 0 } else { pulls.len() };
                    pulls.splice(at..at, own(ours));
                    let (said, _, _) = board_reads(read, open(last), pulls, AS_IT_IS);
                    let case = format!("{}: {count}, {ours:?}, {before}, {last}", read.0);
                    let (given, more) = said[0].clone().expect(&case);
                    let all = count as usize + usize::from(ours.is_some());
                    assert_eq!(given.len(), all.min(last as usize), "{case}");
                    assert!(!more, "{case}");
                    let from = usize::from(ours.is_some());
                    assert_eq!(
                        given[..from],
                        ours.into_iter().collect::<Vec<_>>(),
                        "{case}"
                    );
                    assert!(
                        given[from..].iter().all(|no| (200..700).contains(no)),
                        "{case}"
                    );
                    assert!(given[from..].is_sorted(), "{case}");
                    assert!(the_other_stands(&said), "{case}");
                }
            }
        }
    }
}

/// Asked for the whole of its open changes, a ticket gives ten at most.
#[test]
fn a_ticket_asked_for_all_its_open_changes_gives_ten() {
    let ask = || closers_board_ask(world::ChangeStates::Open, true, 1000);
    for read in &BOARD_READS[..2] {
        for count in [10, 11, 15, 20, 21, 300] {
            let mut pulls = forks(count, 7);
            pulls.extend(own([9]));
            let (said, _, _) = board_reads(read, ask(), pulls, AS_IT_IS);
            let (given, more) = said[0].clone().expect(read.0);
            assert_eq!((given.len(), given[0], more), (10, 9, false), "{}", read.0);
        }
    }
}

/// Ten and eleven changes from forks give the same answer, with and without
/// one of the repository, in a window of five and of ten.
#[test]
fn ten_and_eleven_from_forks_answer_alike() {
    for read in &BOARD_READS {
        for ours in [None, Some(9)] {
            for last in [5, 10] {
                let of = |count| {
                    let mut pulls = own(ours);
                    pulls.extend(forks(count, 7));
                    board_reads(read, open(last), pulls, AS_IT_IS).0
                };
                let ten = of(10);
                assert!(!ten[0].as_ref().expect("the ticket").0.is_empty());
                for more in [11, 12, 25] {
                    assert_eq!(of(more), ten, "{}, {ours:?}, {last}", read.0);
                }
            }
        }
    }
}

/// The changes of the repository that the page of a ticket did not give are
/// asked by their numbers, and stand first.
#[test]
fn a_change_of_the_repository_past_the_page_is_told() {
    for read in &BOARD_READS {
        let mut pulls = forks(25, 7);
        pulls.extend(own([901, 900]));
        let (said, asked, _) = board_reads(read, open(5), pulls, AS_IT_IS);
        let (given, more) = said[0].clone().expect(read.0);
        assert_eq!(given[..2], [900, 901], "{}", read.0);
        assert_eq!((given.len(), more), (5, false), "{}", read.0);
        assert_eq!(times(&asked, "PullByNumber"), 2, "{}", read.0);
        assert!(the_other_stands(&said));
        // Among those that the page gave it stands by its number.
        let mut pulls = own([30, 10]);
        pulls.extend(forks(25, 7));
        pulls.extend(own([20]));
        let (said, _, _) = board_reads(read, open(5), pulls, AS_IT_IS);
        assert_eq!(said[0].as_ref().expect(read.0).0[..3], [10, 20, 30]);
    }
}

/// More than ten open changes of the repository on one ticket cut it, and
/// so do more than its window takes. The other tickets stand.
#[test]
fn more_than_ten_of_the_repository_cut_their_ticket_alone() {
    for read in &BOARD_READS {
        for (count, last, whole) in [(10, 10, true), (11, 10, false), (5, 5, true), (6, 5, false)] {
            for behind in [0, 25] {
                let mut pulls = forks(behind, 7);
                pulls.extend(own(20..20 + count));
                // Five of them past the page is what one call asks for.
                pulls.rotate_right(count as usize - 5.min(count as usize));
                let (said, _, _) = board_reads(read, open(last), pulls, AS_IT_IS);
                let case = format!("{}: {count} of {last}, {behind}", read.0);
                assert_eq!(said[0].is_some(), whole, "{case}");
                if let Some((given, _)) = &said[0] {
                    assert_eq!(given.len(), count as usize, "{case}");
                }
                assert!(the_other_stands(&said), "{case}");
            }
        }
    }
}

/// An answer of the open changes: a page of these numbers, of so many.
fn open_page(total: u64, from: u64, count: u64, more: bool) -> Option<Result<Answer, Error>> {
    let nodes: Vec<_> = (from..from + count)
        .map(|no| {
            serde_json::json!({"number": no, "isCrossRepository": true,
                "closingIssuesReferences": {"totalCount": 1, "nodes": [link(&7)]}})
        })
        .collect();
    let body = serde_json::json!({"data": {"repository": {"databaseId": 7001, "pullRequests": {
        "totalCount": total, "nodes": nodes,
        "pageInfo": {"hasNextPage": more, "endCursor": format!("c{}", from + count)}}}}});
    Some(sent(body.to_string().into_bytes()))
}

/// The open changes prove which ones a page left out only where they were
/// read to their end: one count on all pages, none twice, as many as
/// counted. Else the ticket is cut, alone, and the log says why.
#[test]
fn a_list_not_read_to_its_end_proves_nothing() {
    let broken: [(Instead, &str); 9] = [
        (
            |name, _| (name == "OpenPulls").then_some(Err(Error::Refused(Rule::Route))),
            "refused",
        ),
        (
            |name, _| (name == "OpenPulls").then_some(Err(Error::Timeout(world::Sent::Maybe))),
            "no time left",
        ),
        (
            |name, _| (name == "OpenPulls").then(|| answered(502, &[], b"")),
            "could not be read",
        ),
        (
            |name, _| (name == "OpenPulls").then_some(Err(Error::TooLarge)),
            "could not be read",
        ),
        // It breaks off behind its first page.
        (
            |name, at| (name == "OpenPulls" && at == 1).then(|| answered(502, &[], b"")),
            "could not be read",
        ),
        // Its count moves, one stands twice, and fewer come than counted.
        (
            |name, at| match (name, at) {
                ("OpenPulls", 0) => open_page(250, 200, 100, true),
                ("OpenPulls", 1) => open_page(249, 300, 100, true),
                ("OpenPulls", 2) => open_page(250, 400, 50, false),
                _ => None,
            },
            "could not be read",
        ),
        (
            |name, at| match (name, at) {
                ("OpenPulls", 0) => open_page(149, 200, 100, true),
                ("OpenPulls", 1) => open_page(149, 299, 50, false),
                _ => None,
            },
            "could not be read",
        ),
        (
            |name, _| {
                if name == "OpenPulls" {
                    open_page(150, 200, 100, false)
                } else {
                    None
                }
            },
            "could not be read",
        ),
        // More open changes than one read takes: the first page says it.
        (
            |name, at| {
                if name == "OpenPulls" {
                    assert_eq!(at, 0, "one question is enough");
                    open_page(1001, 200, 100, true)
                } else {
                    None
                }
            },
            "more open changes than one call reads",
        ),
    ];
    for read in &BOARD_READS {
        for (instead, why) in broken {
            let (said, _, lines) = board_reads(read, open(5), forks(150, 7), instead);
            assert_eq!(said[0], None, "{}: {why}", read.0);
            assert!(the_other_stands(&said), "{}: {why}", read.0);
            assert_eq!(lines.len(), 1, "{lines:?}");
            assert!(
                lines[0].contains("1 (#7)") && lines[0].contains(why),
                "{why}: {lines:?}"
            );
        }
    }
}

/// A limit of the site that names its time, and a sign-in that is gone, fail
/// the read as on any page.
#[test]
fn a_question_for_the_open_changes_past_a_limit_fails_the_read() {
    let gone: Instead = |name, _| (name == "OpenPulls").then(|| answered(401, &[], b"{}"));
    let gone_later: Instead = |name, _| (name == "ChangeCloses").then(|| answered(401, &[], b"{}"));
    let spent: Instead = |name, _| {
        let limit = [
            ("x-ratelimit-remaining", "0"),
            ("x-ratelimit-reset", "12345"),
        ];
        (name == "OpenPulls").then(|| answered(403, &limit, b"{}"))
    };
    let failure = |method: &str| -> Option<wit_site::Outcome> {
        let board = Board::default();
        match method {
            "board.open_work" => board.open_work(open(5), 500).err(),
            "board.work_item" => ticket_seven(open(5)).err(),
            "board.closed_work" => board.closed_work(open(5), 1_796_083_200, 500).err(),
            _ => board.target_work(open(5), "3".to_string(), 500).err(),
        }
    };
    for (method, _) in &BOARD_READS[..4] {
        name_the_project();
        let run = |instead| {
            let mut pulls = forks(30, 7);
            pulls.push(pull(900, "OPEN", OWN, &closing_last(7, 60)));
            let site = site_of(vec![7, 8], pulls, instead);
            answering(method, site, || failure(method)).0
        };
        for instead in [gone, gone_later] {
            let got = run(instead);
            assert!(
                matches!(got, Some(wit_site::Outcome::SignedOut)),
                "{method}: {got:?}"
            );
        }
        let got = run(spent);
        assert!(
            matches!(got, Some(wit_site::Outcome::Spent(_))),
            "{method}: {got:?}"
        );
    }
}

/// A change of the repository that names more issues than a page gives may
/// name the ticket too: it is read to its end, and where it cannot be, the
/// ticket is cut. One that the page of the ticket names needs no question.
#[test]
fn an_own_change_of_many_links_leaves_no_ticket_certain() {
    let refused: Instead =
        |name, _| (name == "ChangeCloses").then_some(Err(Error::Refused(Rule::Route)));
    for read in &BOARD_READS {
        let with = |closes: Vec<u64>, first: bool, instead| {
            let mut pulls = forks(30, 7);
            let at = if first { 0 } else { 30 };
            pulls.insert(at, pull(900, "OPEN", OWN, &closes));
            board_reads(read, open(5), pulls, instead)
        };
        let (said, asked, _) = with(closing_last(7, 60), false, AS_IT_IS);
        assert_eq!(said[0].as_ref().expect(read.0).0[0], 900, "{}", read.0);
        assert_eq!(times(&asked, "ChangeCloses"), 1, "{}", read.0);
        let (said, _, _) = with(closing_last(1999, 60), false, AS_IT_IS);
        assert!(
            !said[0].as_ref().expect(read.0).0.contains(&900),
            "{}",
            read.0
        );
        let (said, asked, _) = with(closing_last(7, 60), true, AS_IT_IS);
        assert_eq!(said[0].as_ref().expect(read.0).0[0], 900, "{}", read.0);
        assert_eq!(times(&asked, "ChangeCloses"), 1, "{}", read.0);
        for last in [7, 1999] {
            let (said, _, lines) = with(closing_last(last, 60), false, refused);
            assert_eq!(said[0], None, "{}", read.0);
            assert!(the_other_stands(&said));
            assert!(lines[0].contains("1 (#7)"), "{lines:?}");
        }
    }
}

/// A change of more labels than a list gives stays one that is not whole,
/// also where its links were read.
#[test]
fn a_change_past_the_page_of_many_labels_cuts_the_ticket() {
    for read in &BOARD_READS {
        for (by, whole) in [(OWN, true), (OWN_LABELS, false)] {
            let mut pulls = forks(30, 7);
            pulls.push(pull(900, "OPEN", by, &closing_last(7, 60)));
            let (said, _, _) = board_reads(read, open(5), pulls, AS_IT_IS);
            assert_eq!(said[0].is_some(), whole, "{}: {by}", read.0);
            assert!(the_other_stands(&said));
        }
    }
}

/// A change that ended between the list and the question for it is no open
/// one: the ticket is cut this time.
#[test]
fn a_change_that_ended_while_it_was_asked_for_cuts_the_ticket() {
    let merged: Instead = |name, _| {
        let node = node_of(&pull(900, "MERGED", OWN, &[7]));
        let body = serde_json::json!({"data": {"viewer": {"databaseId": OWN},
            "repository": {"databaseId": 7001, "s0": node}}});
        (name == "PullByNumber").then(|| sent(body.to_string().into_bytes()))
    };
    for read in &BOARD_READS {
        let mut pulls = forks(30, 7);
        pulls.extend(own([900]));
        let (said, _, _) = board_reads(read, open(5), pulls, merged);
        assert_eq!(said[0], None, "{}", read.0);
        assert!(the_other_stands(&said));
    }
}

/// A change from a fork with more issues than the list gives does not
/// disagree with the page that names it.
#[test]
fn a_change_from_a_fork_of_many_links_cuts_no_ticket() {
    for read in &BOARD_READS {
        let mut pulls = forks(30, 7);
        pulls[0].closes = closing_last(7, 60);
        // One that the page did not give may be linked too: it is from a fork.
        pulls.push(pull(900, "OPEN", OTHER, &closing_last(7, 60)));
        let (said, asked, _) = board_reads(read, open(5), pulls, AS_IT_IS);
        assert_eq!(said[0].as_ref().expect(read.0).0[0], 200, "{}", read.0);
        assert!(times(&asked, "ChangeCloses") <= 1, "{}", read.0);
    }
}

/// The open changes on one page: 25 from forks that close ticket 7, and
/// behind them change 900, which closes it too, with these words, where there
/// are any. The page counts `total` and ends with `info`.
fn one_page(total: u64, own: &str, info: &str) -> Option<Result<Answer, Error>> {
    let closes = r#""closingIssuesReferences": {"totalCount": 1, "nodes": [{"number": 7,
        "repository": {"databaseId": 7001, "nameWithOwner": "acme/widget"}}]}"#;
    let mut nodes: Vec<String> = (200..225)
        .map(|no| format!(r#"{{"number": {no}, "isCrossRepository": true, {closes}}}"#))
        .collect();
    if !own.is_empty() {
        nodes.push(format!(r#"{{"number": 900, {own} {closes}}}"#));
    }
    let nodes = nodes.join(",");
    let body = format!(
        r#"{{"data": {{"repository": {{"databaseId": 7001, "pullRequests":
            {{"totalCount": {total}, "pageInfo": {info}, "nodes": [{nodes}]}}}}}}}}"#
    );
    Some(sent(body.into_bytes()))
}

const END: &str = r#"{"hasNextPage": false, "endCursor": null}"#;

/// Reads ticket 7 with 25 changes from forks on it and change 900 of the
/// repository past its page, the open changes answered as `instead` says: it
/// is whole with 900 first, or it is cut and the log says so.
fn nine_hundred_is_told(instead: Instead, whole: bool, case: &str) {
    for read in &BOARD_READS {
        let mut pulls = forks(25, 7);
        pulls.extend(own([900]));
        let (said, _, lines) = board_reads(read, open(5), pulls, instead);
        let first = said[0].as_ref().map(|(given, _)| given[0]);
        assert_eq!(first, whole.then_some(900), "{}: {case}", read.0);
        assert!(the_other_stands(&said), "{}: {case}", read.0);
        let cut = lines.iter().any(|line| line.contains("tickets cut"));
        assert_eq!(cut, !whole, "{}: {case}: {lines:?}", read.0);
    }
}

/// An open change whose origin the site does not say is not taken for one
/// from a fork: the ticket is cut, and the log says so.
#[test]
fn a_change_of_no_told_origin_is_none_from_a_fork() {
    let cases: [(Instead, bool, &str); 4] = [
        (
            |name, _| {
                (name == "OpenPulls")
                    .then(|| one_page(26, r#""isCrossRepository": false,"#, END))?
            },
            true,
            "of the repository",
        ),
        (
            |name, _| (name == "OpenPulls").then(|| one_page(26, r#""draft": false,"#, END))?,
            false,
            "no word",
        ),
        (
            |name, _| {
                (name == "OpenPulls").then(|| one_page(26, r#""isCrossRepository": null,"#, END))?
            },
            false,
            "null",
        ),
        (
            |name, _| {
                (name == "OpenPulls")
                    .then(|| one_page(26, r#""isCrossRepository": "false","#, END))?
            },
            false,
            "a text",
        ),
    ];
    for (instead, whole, case) in cases {
        nine_hundred_is_told(instead, whole, case);
    }
}

/// A page that says that more follow and does not say where is not the last
/// one, as many as it may count: the ticket is cut, and the log says so.
#[test]
fn a_page_with_more_behind_it_and_no_mark_is_not_the_end() {
    let cases: [(Instead, &str); 4] = [
        (
            |name, _| {
                (name == "OpenPulls")
                    .then(|| one_page(25, "", r#"{"hasNextPage": true, "endCursor": null}"#))?
            },
            "null, as many as counted",
        ),
        (
            |name, _| {
                (name == "OpenPulls").then(|| one_page(25, "", r#"{"hasNextPage": true}"#))?
            },
            "none, as many as counted",
        ),
        (
            |name, _| {
                (name == "OpenPulls")
                    .then(|| one_page(26, "", r#"{"hasNextPage": true, "endCursor": null}"#))?
            },
            "null, fewer than counted",
        ),
        (
            |name, _| (name == "OpenPulls").then(|| one_page(25, "", r#"{"endCursor": null}"#))?,
            "no word of more",
        ),
    ];
    for (instead, case) in cases {
        nine_hundred_is_told(instead, false, case);
    }
}

/// A page that names a change which the list of the open ones does not link
/// to the ticket, or does not have, makes the ticket not certain.
#[test]
fn a_page_and_a_list_that_disagree_cut_the_ticket() {
    for read in &BOARD_READS {
        // The list has 150 changes, but not the one of number 200.
        let without: Instead = |name, at| match (name, at) {
            ("OpenPulls", 0) => open_page(150, 201, 100, true),
            ("OpenPulls", 1) => open_page(150, 301, 50, false),
            _ => None,
        };
        // It has the changes of the page, and each closes ticket 7 alone.
        let elsewhere: Instead =
            |name, _| (name == "OpenPulls").then(|| open_page(30, 200, 30, false))?;
        for (ticket, instead) in [(7, without), (8, elsewhere)] {
            let mut pulls = forks(30, ticket);
            pulls.extend(own([5]));
            let (said, _, _) = reads_of(read, open(5), vec![7, 8], pulls, instead);
            // The read of one ticket gives ticket 7.
            if let Some(said) = said.get(ticket as usize - 7) {
                assert_eq!(*said, None, "{}", read.0);
            }
        }
    }
}

/// Fifty tickets with eleven changes from forks each are settled by one list
/// of the open changes.
#[test]
fn one_list_serves_every_ticket_of_the_call() {
    for read in [&BOARD_READS[0], &BOARD_READS[2], &BOARD_READS[3]] {
        name_the_project();
        let tickets: Vec<u64> = (1..=50).collect();
        // Each change names ten of the tickets.
        let pulls = (0..55).map(|n| {
            pull(
                200 + n,
                "OPEN",
                OTHER,
                tickets.chunks(10).nth(n as usize % 5).unwrap(),
            )
        });
        let pulls = pulls.collect();
        let site = site_of(tickets, pulls, AS_IT_IS);
        let (said, asked) = answering(read.0, site, || (read.1)(open(5)));
        assert_eq!(said.len(), 50);
        for ticket in said {
            assert_eq!(ticket.expect(read.0).0.len(), 5);
        }
        assert_eq!(times(&asked, "OpenPulls"), 1, "{}", read.0);
        let pages = if read.0 == "board.target_work" { 1 } else { 2 };
        assert_eq!(asked.len(), pages + 1, "{}", read.0);
    }
}

/// The open changes are asked for after everything the tickets themselves
/// need, and their pages do not count before the questions for links.
#[test]
fn the_open_changes_take_nothing_from_the_other_questions() {
    let deep = |last| wit_site::BoardAsk {
        depth: world::Depth::All,
        ..open(last)
    };
    for read in &BOARD_READS {
        let ask = match read.0 {
            "board.open_work" | "board.work_item" => deep(5),
            _ => open(5),
        };
        let mut pulls = own([9]);
        pulls[0].closes = [7].into_iter().chain(1001..1060).collect();
        pulls.extend(forks(850, 7));
        let (said, asked, _) = board_reads(read, ask, pulls, AS_IT_IS);
        assert_eq!(said[0].as_ref().expect(read.0).0[0], 9, "{}", read.0);
        let names = names(&asked);
        let first = names
            .iter()
            .position(|name| name == "OpenPulls")
            .expect("asked");
        let own_parts = [
            "OneTicketNotes",
            "IssueEventsLast",
            "OpenWorkChangesCounted",
        ];
        assert!(
            !names[first..]
                .iter()
                .any(|name| own_parts.contains(&name.as_str())),
            "{names:?}"
        );
        assert_eq!(times(&asked, "OpenPulls"), 9, "{}", read.0);
        assert_eq!(times(&asked, "ChangeCloses"), 1, "{names:?}");
    }
}

/// The questions by number and those for links are five together, and a
/// ticket that needs more is cut, alone.
#[test]
fn a_call_asks_five_questions_past_the_list_of_open_changes() {
    for (past, whole) in [(5, true), (6, false)] {
        for read in &BOARD_READS {
            let mut pulls = forks(20, 7);
            pulls.extend(own(900..900 + past));
            let (said, asked, _) = board_reads(read, open(10), pulls, AS_IT_IS);
            assert_eq!(said[0].is_some(), whole, "{}: {past}", read.0);
            assert!(times(&asked, "PullByNumber") <= 5, "{}", read.0);
            assert!(the_other_stands(&said));
        }
    }
    // The questions for links have what those by number leave.
    for read in &BOARD_READS {
        let mut pulls: Vec<_> = (30..34)
            .map(|no| pull(no, "OPEN", OTHER, &closing_last(7, 60)))
            .collect();
        pulls.extend(forks(20, 7));
        pulls.extend(own(900..903));
        let (said, asked, _) = board_reads(read, open(10), pulls, AS_IT_IS);
        assert!(said[0].is_some(), "{}", read.0);
        assert_eq!(times(&asked, "PullByNumber"), 3, "{}", read.0);
        assert_eq!(times(&asked, "ChangeCloses"), 2, "{}", read.0);
    }
}

/// `read` over a site of these tickets: what it says, what it asked and the
/// lines of the log.
fn reads_of(
    read: &Reads,
    ask: wit_site::BoardAsk,
    tickets: Vec<u64>,
    pulls: Vec<Pull>,
    instead: Instead,
) -> (Vec<Said>, Vec<Outbound>, Vec<String>) {
    name_the_project();
    ticket_lines();
    let (said, asked) = answering(read.0, site_of(tickets, pulls, instead), || (read.1)(ask));
    (said, asked, ticket_lines())
}

/// A ticket that needs many questions takes none from one that needs fewer,
/// a change under two tickets is asked for once, and after a question that
/// has no answer none goes out.
#[test]
fn the_questions_past_the_list_go_where_they_make_most_tickets_whole() {
    let read = &BOARD_READS[0];
    let on = |ticket: u64, numbers: std::ops::Range<u64>| -> Vec<Pull> {
        let base = 1000 * ticket;
        let forks = (0..20).map(move |n| pull(base + n, "OPEN", OTHER, &[ticket]));
        let own = numbers.map(move |no| pull(no, "OPEN", OWN, &[ticket]));
        forks.chain(own).collect()
    };
    // None goes to the links of a ticket that is cut already.
    let mut long: Vec<Pull> = (30..34)
        .map(|no| {
            let mut closes = closing_last(5000, 60);
            closes[0] = 7;
            pull(no, "OPEN", OWN, &closes)
        })
        .collect();
    long.extend((10_000..11_000).map(|no| pull(no, "OPEN", OTHER, &[7])));
    let mut closes = closing_last(5000, 60);
    closes[0] = 9;
    long.push(pull(900, "OPEN", OWN, &closes));
    let (said, asked, _) = reads_of(read, open(5), vec![7, 9], long, AS_IT_IS);
    assert_eq!(said, [None, Some((vec![900], false))]);
    assert_eq!(times(&asked, "ChangeCloses"), 1);
    let four_and_three = [on(7, 900..904), on(9, 910..913)].concat();
    let (said, _, _) = reads_of(read, open(5), vec![7, 9], four_and_three, AS_IT_IS);
    assert_eq!([said[0].is_some(), said[1].is_some()], [false, true]);
    let mut both = [on(7, 0..0), on(9, 0..0)].concat();
    both.push(pull(900, "OPEN", OWN, &[7, 9]));
    let (said, asked, _) = reads_of(read, open(5), vec![7, 9], both, AS_IT_IS);
    assert!(said.iter().flatten().all(|(given, _)| given[0] == 900));
    assert_eq!(
        (said.iter().flatten().count(), times(&asked, "PullByNumber")),
        (2, 1)
    );
    let refused: Instead =
        |name, _| (name == "PullByNumber").then_some(Err(Error::Refused(Rule::Route)));
    let one_each = [on(7, 900..901), on(9, 910..911)].concat();
    let (said, asked, lines) = reads_of(read, open(5), vec![7, 9], one_each, refused);
    assert_eq!(said, [None, None]);
    assert_eq!(times(&asked, "PullByNumber"), 1);
    assert!(
        lines[0].contains("2 (#7, #9): the question for them was refused"),
        "{lines:?}"
    );
}

/// With every ticket cut a read keeps to its bound: past the pages of its
/// tickets, those asked again smaller counted, ten pages of the open changes
/// and fourteen with its own, five questions for the changes of a ticket and
/// five by number or for links. Every ticket that these did not settle says
/// that it is cut.
#[test]
fn a_read_keeps_its_bound_of_requests_with_every_ticket_cut() {
    let states = [
        world::ChangeStates::Open,
        world::ChangeStates::Merged,
        world::ChangeStates::All,
    ];
    // The page is too large as it is, so it is asked again smaller.
    let large: Instead =
        |name, _| (name == "OpenWorkChangesCounted").then_some(Err(Error::TooLarge));
    for read in &BOARD_READS {
        let (one, several) = (read.0 == "board.work_item", read.0 == "board.work_items");
        for (tickets, instead) in [(1, AS_IT_IS), (40, AS_IT_IS), (40, large), (160, AS_IT_IS)] {
            for state in states {
                let takes = match read.0 {
                    "board.open_work" => matches!(state, world::ChangeStates::Open),
                    "board.work_item" | "board.work_items" => {
                        !matches!(state, world::ChangeStates::Merged)
                    }
                    _ => true,
                };
                if !takes {
                    continue;
                }
                let tickets: Vec<u64> = (7..7 + tickets).collect();
                // Twenty-one from forks and a merged one on each, and six of the
                // repository whose links the list does not give.
                let mut pulls: Vec<Pull> = Vec::new();
                for (at, some) in tickets.chunks(10).enumerate() {
                    let from = 1000 + 30 * at as u64;
                    pulls.extend((0..21).map(|n| pull(from + n, "OPEN", OTHER, some)));
                    pulls.push(pull(from + 21, "MERGED", OWN, some));
                }
                let elsewhere: Vec<u64> = (5000..5060).collect();
                pulls.extend((0..6).map(|n| pull(400 + n, "OPEN", OWN, &elsewhere)));
                let whole = matches!(state, world::ChangeStates::All) && !one && !several;
                let ask = closers_board_ask(state, whole, 10);
                let (said, asked, _) = reads_of(read, ask, tickets.clone(), pulls, instead);
                let past = ["OpenPulls", "TicketClosers", "PullByNumber", "ChangeCloses"];
                let more = names(&asked)
                    .iter()
                    .filter(|name| past.contains(&name.as_str()))
                    .count();
                let own = asked.len() - more;
                let case = format!("{}, {state:?}: {} tickets", read.0, tickets.len());
                assert!(
                    times(&asked, "OpenPulls") <= 10.min(14usize.saturating_sub(own)),
                    "{case}"
                );
                assert!(times(&asked, "TicketClosers") <= 5, "{case}");
                assert!(
                    times(&asked, "PullByNumber") + times(&asked, "ChangeCloses") <= 5,
                    "{case}"
                );
                assert!(asked.len() < 100, "{case}: {}", asked.len());
                let given = match (one, several) {
                    (true, _) => 1,
                    (_, true) => tickets.len().min(10),
                    _ => tickets.len(),
                };
                assert_eq!(said.len(), given, "{case}");
                // Each question for the changes of a ticket makes one whole.
                let given = said.iter().flatten().count();
                assert_eq!(given, times(&asked, "TicketClosers"), "{case}: {said:?}");
            }
        }
    }
}

/// The pages of the tickets and those of the open changes are fourteen
/// together: behind eight pages of a queue six hundred open changes are
/// read, and of more the first page alone is asked.
#[test]
fn the_open_changes_are_read_as_far_as_the_queue_leaves_pages() {
    for (read, tickets) in [(&BOARD_READS[0], 200u64), (&BOARD_READS[0], 201)] {
        for (count, pages) in [(500, 5), (600, 6), (601, 7)] {
            name_the_project();
            let site = site_of((1..=tickets).collect(), forks(count, 7), AS_IT_IS);
            let (said, asked) = answering(read.0, site, || (read.1)(open(5)));
            let left = 14 - tickets.div_ceil(25) as usize;
            let want = if pages <= left { pages } else { 1 };
            assert_eq!(times(&asked, "OpenPulls"), want, "{tickets}, {count}");
            assert_eq!(said[6].is_some(), pages <= left, "{tickets}, {count}");
            let others = said.iter().enumerate().filter(|(at, _)| *at != 6);
            assert!(others.map(|(_, ticket)| ticket).all(Option::is_some));
        }
    }
}

/// Where the page of every ticket gave all its changes, nothing more is
/// asked, also for one with more from forks than its window takes.
#[test]
fn nothing_more_is_asked_where_every_closer_was_given() {
    // Every ask of the board's changes: the pages of the tickets alone, and
    // of the one ticket its own three questions.
    for read in &BOARD_READS {
        let states = match read.0 {
            "board.open_work" => vec![world::ChangeStates::Open],
            "board.work_item" | "board.work_items" => {
                vec![world::ChangeStates::Open, world::ChangeStates::All]
            }
            _ => vec![
                world::ChangeStates::Open,
                world::ChangeStates::Merged,
                world::ChangeStates::All,
            ],
        };
        for state in states {
            let whole = matches!(state, world::ChangeStates::All)
                && !["board.work_item", "board.work_items"].contains(&read.0);
            let mut pulls = forks(4, 7);
            pulls.extend([pull(9, "MERGED", OWN, &[7]), pull(10, "OPEN", OWN, &[7])]);
            let ask = closers_board_ask(state, whole, 10);
            let (said, asked, _) = board_reads(read, ask, pulls, AS_IT_IS);
            assert!(said[0].is_some(), "{}", read.0);
            let requests = match read.0 {
                "board.work_item" => 3,
                "board.work_items" => 4,
                _ => 1,
            };
            assert_eq!(asked.len(), requests, "{}: {:?}", read.0, names(&asked));
        }
    }
    for read in &BOARD_READS {
        let most = match read.0 {
            "board.work_item" | "board.work_items" => 20,
            _ => 10,
        };
        for count in [0, 6, most] {
            let (said, asked, _) = board_reads(read, open(5), forks(count, 7), AS_IT_IS);
            assert_eq!(
                said[0].as_ref().expect(read.0).0.len(),
                5.min(count as usize)
            );
            for name in ["OpenPulls", "TicketClosers", "PullByNumber"] {
                assert_eq!(times(&asked, name), 0, "{}: {count}", read.0);
            }
        }
    }
}

/// Every state of a ticket's changes: the open ones, and behind them what
/// ended, as many as the window takes.
#[test]
fn a_ticket_of_every_state_counts_what_ended_beside_the_open_ones() {
    let ask = |last| closers_board_ask(world::ChangeStates::All, false, last);
    let read = &BOARD_READS[1];
    // The merged one stands on the page: one list proves it.
    let mut pulls = vec![pull(9, "MERGED", OWN, &[7])];
    pulls.extend(forks(25, 7));
    let (said, asked, _) = board_reads(read, ask(5), pulls.clone(), AS_IT_IS);
    assert_eq!(said[0], Some((vec![200, 201, 202, 203, 204], true)));
    assert_eq!(
        (times(&asked, "OpenPulls"), times(&asked, "TicketClosers")),
        (1, 0)
    );
    // It stands past the page: the changes of the ticket are read on.
    pulls.rotate_left(1);
    pulls.truncate(26);
    pulls.drain(3..5);
    let (said, asked, _) = board_reads(read, ask(5), pulls, AS_IT_IS);
    assert_eq!(said[0], Some((vec![200, 201, 202, 205, 206], true)));
    assert_eq!(times(&asked, "TicketClosers"), 1);
}

/// What a read of merged changes says of each ticket, what it asked and the
/// lines of the log, by its method.
type MergedRead = (
    &'static str,
    Vec<Option<Vec<u64>>>,
    Vec<Outbound>,
    Vec<String>,
);

/// The two reads of merged changes over tickets 11 and 12, where 12 was
/// closed by change 2: the merged changes of each, None where it is cut.
fn merged_reads(pulls: &[Pull], instead: Instead) -> [MergedRead; 2] {
    ["tickets.closed_since", "tickets.several_with_closers"].map(|method| {
        name_the_project();
        let mut pulls = pulls.to_vec();
        pulls.push(pull(2, "MERGED", OWN, &[12]));
        ticket_lines();
        let site = site_of(vec![11, 12], pulls, instead);
        let (said, asked) = answering(method, site, || match method {
            "tickets.closed_since" => {
                let closed = filter_of(Some(false), Vec::new(), Vec::new(), None, None);
                match Tickets::default().closed_since(closed, 1_796_083_200, 1000) {
                    Ok(list) => list.iter().map(|t| Some(numbers(&t.merged))).collect(),
                    got => {
                        assert!(unread_of(&got, Unread::Cut), "{got:?}");
                        vec![None]
                    }
                }
            }
            _ => {
                let keys = ["11", "12"].map(|no| wit_site::TicketKey::Number(no.to_string()));
                let got = Tickets::default().several_with_closers(keys.to_vec());
                got.into_iter()
                    .map(|(_, ticket)| match ticket {
                        Ok(ticket) => Some(numbers(&ticket.merged)),
                        got => {
                            assert!(unread_of(&got, Unread::Cut), "{got:?}");
                            None
                        }
                    })
                    .collect()
            }
        });
        (method, said, asked, ticket_lines())
    })
}

/// Many open changes from forks beside the merged one that closed a ticket
/// leave the list of the closed tickets, and several read together, whole.
#[test]
fn twenty_from_forks_leave_the_closed_list_whole() {
    for count in [18, 19, 20, 21, 500] {
        let mut pulls = vec![pull(1, "MERGED", OWN, &[11])];
        pulls.extend(forks(count, 11));
        for (method, said, asked, lines) in merged_reads(&pulls, AS_IT_IS) {
            assert_eq!(said, [Some(vec![1]), Some(vec![2])], "{method}: {count}");
            let pages = if count < 20 {
                0
            } else {
                count.div_ceil(100) as usize
            };
            assert_eq!(times(&asked, "OpenPulls"), pages, "{method}: {count}");
            assert_eq!(times(&asked, "TicketClosers"), 0, "{method}: {count}");
            assert!(lines.is_empty(), "{lines:?}");
        }
    }
}

/// The pages of the closed tickets count with those of the open changes:
/// behind eight of them the open changes take six at most, and of more the
/// ticket's own changes are read.
#[test]
fn the_pages_of_the_closed_list_count_with_those_of_the_open_changes() {
    for (open, pages, own) in [(600, 6, 0), (601, 1, 1)] {
        name_the_project();
        let mut pulls = vec![pull(1, "MERGED", OWN, &[11])];
        pulls.extend(forks(25, 11));
        pulls.extend((0..open - 25).map(|at| pull(3000 + at, "OPEN", OTHER, &[9000])));
        let site = site_of((11..411).collect(), pulls, AS_IT_IS);
        let (list, asked) = answering("tickets.closed_since", site, || {
            let closed = filter_of(Some(false), Vec::new(), Vec::new(), None, None);
            Tickets::default().closed_since(closed, 1_796_083_200, 1000)
        });
        let list = list.expect("the closed tickets");
        assert_eq!((list.len(), numbers(&list[0].merged)), (400, vec![1]));
        let given = ["ClosedSince", "OpenPulls", "TicketClosers"].map(|name| times(&asked, name));
        assert_eq!(given, [8, pages, own], "{open}");
    }
}

/// A merged change that the page of its ticket did not give is found in the
/// ticket's own changes, or the ticket is cut: it is never passed over.
#[test]
fn a_merged_change_past_the_page_is_never_passed_over() {
    let refused: Instead =
        |name, _| (name == "TicketClosers").then_some(Err(Error::Refused(Rule::Route)));
    let short: Instead = |name, at| match (name, at) {
        ("TicketClosers", 1) => Some(answered(502, &[], b"")),
        _ => None,
    };
    for count in [20, 25, 120, 499] {
        for by in [OWN, OTHER] {
            let mut pulls = forks(count, 11);
            pulls.push(pull(1, "MERGED", by, &[11]));
            for (method, said, asked, _) in merged_reads(&pulls, AS_IT_IS) {
                assert_eq!(said, [Some(vec![1]), Some(vec![2])], "{method}: {count}");
                let pages = (count + 1).div_ceil(100) as usize;
                assert_eq!(times(&asked, "TicketClosers"), pages, "{method}: {count}");
            }
            for instead in [refused, short] {
                if count < 100 && instead as usize == short as usize {
                    continue;
                }
                for (method, said, _, lines) in merged_reads(&pulls, instead) {
                    assert_eq!(said[0], None, "{method}: {count}");
                    assert!(said.get(1).is_none_or(|other| *other == Some(vec![2])));
                    assert!(lines[0].contains("1 (#11)"), "{lines:?}");
                }
            }
        }
    }
    // An open change with links that were not read hides no merged one.
    let mut pulls = forks(25, 11);
    pulls.insert(0, pull(1, "MERGED", OWN, &[11]));
    pulls.push(pull(900, "OPEN", OWN, &closing_last(5000, 60)));
    for (method, said, asked, _) in merged_reads(&pulls, AS_IT_IS) {
        assert_eq!(said[0], Some(vec![1]), "{method}");
        assert_eq!(asked.len(), 2, "{method}: {:?}", names(&asked));
    }
    // Changes closed without a merge are not among those counted.
    let mut pulls = forks(25, 11);
    pulls.extend((3000..3480).map(|no| pull(no, "CLOSED", OTHER, &[11])));
    pulls.push(pull(1, "MERGED", OWN, &[11]));
    for (method, said, asked, _) in merged_reads(&pulls, AS_IT_IS) {
        assert_eq!(said[0], Some(vec![1]), "{method}");
        assert_eq!(times(&asked, "TicketClosers"), 1, "{method}");
    }
    // A ticket of many changes takes no page from one of fewer.
    let mut pulls = forks(430, 11);
    pulls.push(pull(1, "MERGED", OWN, &[11]));
    pulls.extend((3000..3025).map(|no| pull(no, "OPEN", OTHER, &[12])));
    let (_, said, _, _) = &merged_reads(&pulls, AS_IT_IS)[1];
    assert_eq!(said, &[None, Some(vec![2])]);
    // After a list of the open changes that has no answer nothing is asked.
    let refused: Instead =
        |name, _| (name == "OpenPulls").then_some(Err(Error::Refused(Rule::Route)));
    for (method, said, asked, _) in merged_reads(&pulls, refused) {
        assert_eq!(said[0], None, "{method}");
        assert_eq!(asked.len(), 2, "{method}");
    }
    // Nor after a page of a ticket that has none.
    let mut pulls = forks(25, 11);
    pulls.push(pull(1, "MERGED", OWN, &[11]));
    pulls.extend((3000..3025).map(|no| pull(no, "OPEN", OTHER, &[12])));
    let refused: Instead =
        |name, _| (name == "TicketClosers").then_some(Err(Error::Refused(Rule::Route)));
    for (method, _, asked, lines) in merged_reads(&pulls, refused) {
        assert_eq!(times(&asked, "TicketClosers"), 1, "{method}");
        assert!(lines[0].contains("2 (#11, #12)"), "{lines:?}");
    }
    // Five pages of a ticket are read at most.
    let mut pulls = forks(500, 11);
    pulls.push(pull(1, "MERGED", OWN, &[11]));
    for (method, said, asked, _) in merged_reads(&pulls, AS_IT_IS) {
        assert_eq!(said[0], None, "{method}");
        assert_eq!(times(&asked, "TicketClosers"), 0, "{method}");
    }
}

/// A ticket may be linked to changes of another project. They are told with
/// none of its own and make it neither short nor cut.
#[test]
fn the_changes_of_another_project_are_none_of_the_ticket() {
    let elsewhere = |state: &'static str, ticket: u64| -> Vec<Pull> {
        let of = move |no| pull(no, state, OWN, &[ticket]);
        (ELSEWHERE..ELSEWHERE + 25).map(of).collect()
    };
    for read in &BOARD_READS {
        let mut pulls = elsewhere("OPEN", 7);
        pulls.extend(own([900]));
        let (said, _, _) = board_reads(read, open(5), pulls, AS_IT_IS);
        assert_eq!(said[0], Some((vec![900], false)), "{}", read.0);
        assert!(the_other_stands(&said));
    }
    // One that closes a ticket of the same number there closes none here.
    for read in &BOARD_READS {
        let mut pulls = forks(30, 7);
        pulls.push(pull(900, "OPEN", OWN, &[ELSEWHERE + 7]));
        let (said, asked, _) = board_reads(read, open(5), pulls, AS_IT_IS);
        assert_eq!(said[0].as_ref().expect(read.0).0[0], 200, "{}", read.0);
        assert_eq!(times(&asked, "PullByNumber"), 0, "{}", read.0);
    }
    let mut pulls = elsewhere("MERGED", 11);
    pulls.push(pull(1, "MERGED", OWN, &[11]));
    for (method, said, _, _) in merged_reads(&pulls, AS_IT_IS) {
        assert_eq!(said, [Some(vec![1]), Some(vec![2])], "{method}");
    }
}

/// Tickets 7 to 16 together over a site of them all: how the read of each
/// came out, and what was asked.
fn ten_together(
    pulls: Vec<Pull>,
    instead: Instead,
) -> (Vec<Result<Vec<u64>, wit_site::Outcome>>, Vec<Outbound>) {
    name_the_project();
    ticket_lines();
    let site = site_of((7..17).collect(), pulls, instead);
    answering("board.work_items", site, || {
        let keys = (7..17u64).map(|no| wit_site::TicketKey::Number(no.to_string()));
        let told = Board::default().work_items(keys.collect(), open(5));
        let told = told.into_iter().map(|(_, ticket)| ticket);
        told.map(|ticket| ticket.map(|work| numbers(&work.changes.items)))
            .collect()
    })
}

/// Where the read of several tickets fails behind their questions, a ticket
/// whose page did not give every change has that word and is never told as
/// whole. The others stand.
#[test]
fn a_failure_behind_the_question_is_the_word_of_each_short_ticket() {
    let gone: Instead = |name, _| (name == "OpenPulls").then(|| answered(401, &[], b"{}"));
    let gone_later: Instead = |name, _| (name == "ChangeCloses").then(|| answered(401, &[], b"{}"));
    // The second question of three tickets has no answer, so nothing further
    // is asked.
    let gone_before: Instead =
        |name, at| (name == "WorkItemsCounted" && at == 1).then(|| answered(401, &[], b"{}"));
    let away: Instead =
        |name, at| (name == "WorkItemsCounted" && at == 1).then(|| answered(502, &[], b""));
    let mut pulls = forks(30, 7);
    pulls.push(pull(900, "OPEN", OWN, &closing_last(7, 60)));
    pulls.push(pull(4, "OPEN", OWN, &[8]));
    for (instead, asked_on, signed_out) in [
        (gone, 1, true),
        (gone_later, 1, true),
        (gone_before, 0, true),
        (away, 0, false),
    ] {
        let (told, asked) = ten_together(pulls.clone(), instead);
        assert_eq!(times(&asked, "OpenPulls"), asked_on);
        assert!(told[0].is_err(), "{:?}", told[0]);
        let word = matches!(told[0], Err(wit_site::Outcome::SignedOut));
        assert_eq!(word, signed_out, "{:?}", told[0]);
        assert_eq!(told[1].as_ref().ok(), Some(&vec![4]));
    }
}

/// Ten tickets that are too large together take thirteen questions and leave
/// one page for the open changes. Where that is not all of them, the short
/// ticket is cut, alone, and the log names it.
#[test]
fn ten_tickets_too_large_together_leave_one_page_for_the_open_changes() {
    let large: Instead =
        |name, at| (name == "WorkItemsCounted" && at < 3).then_some(Err(Error::TooLarge));
    for (count, whole) in [(98, true), (99, false)] {
        let mut pulls = forks(count, 7);
        pulls.push(pull(900, "OPEN", OWN, &[7]));
        pulls.push(pull(4, "OPEN", OWN, &[8]));
        let (told, asked) = ten_together(pulls, large);
        let lines = ticket_lines();
        assert_eq!(times(&asked, "WorkItemsCounted"), 13);
        assert_eq!(times(&asked, "OpenPulls"), 1);
        match &told[0] {
            Ok(given) => assert!(whole && given[0] == 900, "{count}: {given:?}"),
            got => assert!(!whole && unread_of(got, Unread::Cut), "{count}: {got:?}"),
        }
        assert!(lines[0].contains("1 (#7)"), "{lines:?}");
        assert_eq!(told[1].as_ref().ok(), Some(&vec![4]));
        assert!(told[2..].iter().all(Result::is_ok));
    }
}

/// The changes that ended take no place from the open ones, however many a
/// ticket has: asked for the open ones, it gives the one of the repository
/// behind them, and says that it is cut where the open changes themselves are
/// too many to read. Asked for all, they count, and past the bound it is cut.
#[test]
fn the_changes_that_ended_take_no_place_from_the_open_ones() {
    let ended = |state: &'static str, count: u64| -> Vec<Pull> {
        let of = move |no| pull(no, state, if no % 2 == 0 { OWN } else { OTHER }, &[7]);
        (5000..5000 + count).map(of).collect()
    };
    let with = |mut pulls: Vec<Pull>, more: Vec<Pull>| {
        pulls.extend(more);
        pulls
    };
    for read in &BOARD_READS {
        for (state, count) in [("MERGED", 25), ("MERGED", 600), ("CLOSED", 25)] {
            let case = format!("{}: {count} {state}", read.0);
            let pulls = with(ended(state, count), own([900]));
            let (said, asked, lines) = board_reads(read, open(5), pulls, AS_IT_IS);
            assert_eq!(said[0], Some((vec![900], false)), "{case}");
            assert!(times(&asked, "OpenPulls") <= 1, "{case}");
            assert_eq!(times(&asked, "TicketClosers"), 0, "{case}");
            assert!(the_other_stands(&said) && lines.is_empty(), "{case}");
        }
        // Those from forks behind them are named in the log alone.
        let pulls = with(ended("MERGED", 25), forks(3, 7));
        let (said, _, lines) = board_reads(read, open(5), pulls, AS_IT_IS);
        assert_eq!(said[0], Some((vec![], false)), "{}", read.0);
        assert!(lines[0].ends_with("than are told: 1 (#7)"), "{lines:?}");
        // The open changes of the project are too many to find it.
        let mut pulls = with(ended("MERGED", 25), own([900]));
        pulls.extend((10_000..11_000).map(|no| pull(no, "OPEN", OTHER, &[])));
        let (said, _, _) = board_reads(read, open(5), pulls, AS_IT_IS);
        assert_eq!(said[0], None, "{}", read.0);
        assert!(the_other_stands(&said));
        if read.0 == "board.open_work" {
            continue;
        }
        for (state, count, whole) in [
            ("CLOSED", 25, true),
            ("MERGED", 25, true),
            ("MERGED", 499, true),
            ("MERGED", 500, false),
        ] {
            let pulls = with(ended(state, count), own([900]));
            let read_of = |state, whole, window| {
                let ask = closers_board_ask(state, whole, window);
                let (said, _, _) = board_reads(read, ask, pulls.clone(), AS_IT_IS);
                let tell = |(given, more): &(Vec<u64>, bool)| (given[0], given.len(), *more);
                said[0].as_ref().map(tell)
            };
            let case = format!("{}: {count} {state}", read.0);
            if ["board.work_item", "board.work_items"].contains(&read.0) {
                let given = read_of(world::ChangeStates::All, false, 5);
                assert_eq!(given, whole.then_some((900, 5, true)), "{case}");
                continue;
            }
            // The lists give ten of every state at most, or say that it is cut.
            let given = read_of(world::ChangeStates::All, true, 10);
            assert_eq!(given, None, "{case}");
            if state == "MERGED" {
                let given = read_of(world::ChangeStates::Merged, false, 5);
                let told = given.map(|(_, given, more)| (given, more));
                assert_eq!(told, whole.then_some((5, true)), "{case}");
            }
        }
    }
}

/// The log names the tickets with more changes from forks than are told, in
/// one line, the same as long as the tickets are.
#[test]
fn the_log_line_stays_the_same_while_the_tickets_do() {
    for read in &BOARD_READS[..1] {
        let mut lines = BTreeSet::new();
        for (count, turned) in [(6, false), (11, false), (12, true), (300, true)] {
            name_the_project();
            let mut pulls = forks(count, 7);
            pulls.extend((0..count).map(|n| pull(2000 + n, "OPEN", OTHER, &[9])));
            if turned {
                pulls.reverse();
            }
            ticket_lines();
            let site = site_of(vec![7, 8, 9], pulls, AS_IT_IS);
            answering(read.0, site, || (read.1)(open(5)));
            lines.insert(ticket_lines());
        }
        let line = "tickets with more changes from forks than are told: 2 (#7, #9)";
        assert_eq!(lines, BTreeSet::from([vec![line.to_string()]]));
    }
    // The first five of them, and how many more there are.
    let tickets: Vec<u64> = (7..14).collect();
    let pulls = (0..11).map(|n| pull(200 + n, "OPEN", OTHER, &tickets));
    let (_, _, lines) = reads_of(
        &BOARD_READS[0],
        open(5),
        tickets.clone(),
        pulls.collect(),
        AS_IT_IS,
    );
    assert!(
        lines[0].ends_with("7 (#7, #8, #9, #10, #11 and 2 more)"),
        "{lines:?}"
    );
    // None for a ticket whose changes are all told.
    let (_, _, lines) = board_reads(&BOARD_READS[0], open(5), forks(5, 7), AS_IT_IS);
    assert!(lines.is_empty(), "{lines:?}");
}

/// The changes past the page are given as far as the answer has room for
/// them: else their ticket is cut.
#[test]
fn the_changes_past_the_page_take_the_room_the_answer_has_left() {
    use crate::ticket_closers::{page_note, read_closers, Read, States, Ticket};
    let mut pulls = forks(20, 7);
    pulls.extend([pull(900, "OPEN", OWN, &[7]), pull(9, "MERGED", OWN, &[7])]);
    for states in [States::Open, States::Merged] {
        let run = |room: usize| {
            name_the_project();
            let site = site_of(vec![7], pulls.clone(), AS_IT_IS);
            let (left, _) = answering("board.work_item", site, || {
                let mut host = IssueAsk {
                    port: "board",
                    caller: None,
                };
                let nodes: Vec<_> = pulls.iter().take(10).map(node_of).collect();
                let page = serde_json::json!({"totalCount": pulls.len(), "nodes": nodes});
                let note = page_note(&page, Some(7001), 10, "baseRepository");
                let mut changes: Vec<_> =
                    note.expect("a page").expect("a note").into_iter().collect();
                let tickets = vec![Ticket {
                    number: 7,
                    changes: &mut changes,
                }];
                let read = Read {
                    states,
                    pages: 1,
                    before: 1,
                    every: true,
                    room,
                };
                let settled = read_closers(&mut host, tickets, &read).expect("settled");
                (settled.cut.is_empty(), changes)
            });
            left
        };
        let (whole, changes) = run(1_000_000);
        assert!(whole);
        assert_eq!(changes.len(), 1);
        let takes = held(&changes[0]);
        assert!(run(takes).0);
        assert!(!run(takes - 1).0);
    }
}

/// A page that gives a change twice does not add up, however many it says
/// there are.
#[test]
fn a_page_past_its_end_with_a_change_twice_does_not_add_up() {
    let node = node_of(&pull(9, "MERGED", OWN, &[7]));
    let page = |total: u64| serde_json::json!({"totalCount": total, "nodes": [node, node]});
    let note =
        |total| crate::ticket_closers::page_note(&page(total), Some(7001), 2, "baseRepository");
    assert_eq!(note(3).expect("a page").err(), Some(Unread::Inconsistent));
}

/// The links of a change are read as far as the tickets leave room in the
/// answer: else the ticket of a change of the repository is cut.
#[test]
fn the_links_past_the_list_take_the_room_the_tickets_leave() {
    use crate::answer_size::{CUT_ROOM, LIST_ROOM};
    for (left, cut) in [(100_000, false), (10, true)] {
        name_the_project();
        let pulls = vec![pull(900, "OPEN", OWN, &closing_last(7, 60))];
        let ask = open(5);
        let site = site_of(vec![7], pulls.clone(), AS_IT_IS);
        let work = answering("board.work_item", site, || ticket_seven(ask.clone())).0;
        let mut work = work.expect("the ticket");
        let page = closers_doc(7, vec![node_of(&pulls[0])]);
        let took = crate::reads_open_work::apart_closers(&page, "7", false);
        work.changes = took.expect("the answer").expect("the changes");
        // Most of the room first, so that the rest is measured as it is held.
        work.changes.items[0].title = "x".repeat(LIST_ROOM - 1_000_000);
        let rest = LIST_ROOM - CUT_ROOM - held(&work) - left;
        work.changes.items[0].title.push_str(&"x".repeat(rest));
        let mut links = |_: &str, _: crate::routes::Call| {
            let nodes: Vec<_> = pulls[0].closes.iter().map(link).collect();
            let body = serde_json::json!({"data": {"repository": {"databaseId": 7001,
                "pullRequest": {"number": 900, "closingIssuesReferences":
                    {"totalCount": 60, "nodes": nodes,
                        "pageInfo": {"hasNextPage": false, "endCursor": null}}}}}});
            Ok(crate::reads_rest::issue::Answered {
                headers: Vec::new(),
                body: body.to_string().into_bytes(),
            })
        };
        let got =
            super::super::super::board::works_settled(&mut links, 0, 0, &ask, vec![&mut work]);
        assert_eq!(got.expect("settled"), [cut], "{left}");
    }
}
