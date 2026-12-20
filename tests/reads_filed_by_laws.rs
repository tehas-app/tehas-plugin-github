//! The laws of the filed read (`src/reads_filed_by.rs`): the issues an
//! account opened since a time, read from the rest list of the
//! repository's issues with the account's login under `creator`, the
//! account read by its stable id first since GitHub's filter takes a
//! login, every state, newest created first, page by page until one
//! older than the time, and answered oldest first. Each law drives the
//! reader over a
//! fake `Ask` keyed by operation name, which answers from its queue of
//! recorded answers and keeps what it was asked; the answers are
//! composed here in GitHub's list shape. The world's records answer
//! `Debug` and not `PartialEq`, so a whole value is held by its fields.

use std::collections::{BTreeMap, VecDeque};

mod real_table;

use github_adapter::bindings::exports::tehas::adapter::site as wit;
use github_adapter::reads_filed_by::{self, FILED_BY};
use github_adapter::reads_identity::ACCOUNT_BY_ID;
use github_adapter::reads_rest::issue::{Answered, Ask};
use github_adapter::routes::Call;
use serde_json::{json, Value};
use tehas_ports::{Outcome, Refusal, Unread};

/// The operations asked, with the arguments and query of each call.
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
        self.answer(operation, Ok(answered(Vec::new(), body)));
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
        self.asked.iter().map(|(op, _, _)| op.as_str()).collect()
    }

    /// The query pairs of the ask `at`, counted from the back: the
    /// query of the page a law reads last.
    fn last_query(&self) -> Vec<(String, String)> {
        self.asked
            .last()
            .map(|(_, _, query)| query.clone())
            .unwrap_or_default()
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
            return Err(Outcome::Refused(tehas_ports::Refusal::Invalid));
        };
        match queue.len() {
            0 => Err(Outcome::Refused(tehas_ports::Refusal::Invalid)),
            1 => again(&queue[0]),
            _ => queue
                .pop_front()
                .unwrap_or(Err(Outcome::Refused(tehas_ports::Refusal::Invalid))),
        }
    }
}

/// 2026-11-20T00:00:00Z, the day these laws stay inside.
const DAY: i64 = 1_795_132_800;
const SINCE: i64 = DAY + 3_600;
/// The account the list is asked for, GitHub's stable id of it.
const ID: u64 = 583_231;
const LOGIN: &str = "octo-person";

/// The account word, as the world gives it.
fn by() -> String {
    ID.to_string()
}

/// The account answer of `id`: the login it has now and the type
/// GitHub gives it.
fn account(id: u64, login: &str, kind: &str) -> Vec<u8> {
    json!({ "id": id, "login": login, "type": kind })
        .to_string()
        .into_bytes()
}

/// The fake of a law that only reads a page: the account read of `ID`
/// answered with its login, then the list answered with `body`. The
/// read asks the account first, GitHub's `creator` filter taking a
/// login (tehas-app/tehas-plugin-github#104).
fn asked_host(page: Vec<u8>) -> Fake {
    Fake::default()
        .with(ACCOUNT_BY_ID, account(ID, LOGIN, "User"))
        .with(FILED_BY, page)
}

/// `at` seconds as GitHub writes a time, within the day of `SINCE`.
fn stamp(at: i64) -> String {
    let day = at - DAY;
    assert!((0..86_400).contains(&day), "the laws stay in one day");
    format!(
        "2026-11-20T{:02}:{:02}:{:02}Z",
        day / 3_600,
        day / 60 % 60,
        day % 60
    )
}

/// An issue of the list, opened by `by` at `at` (seconds), a pull
/// request when `pull`. Its text is a first line and a second, so the
/// first line reads from a body the site gave.
fn listed(no: u64, at: i64, by: u64, pull: bool) -> Value {
    let mut v = json!({
        "number": no,
        "title": format!("Issue {no}"),
        "body": format!("Shaped with the ticket wizard.\n\nText of {no}"),
        "html_url": format!("https://github.com/acme/widget/issues/{no}"),
        "created_at": stamp(at),
        "user": {"login": LOGIN, "id": by, "type": "User"},
    });
    if pull {
        v["pull_request"] = json!({"url": "https://github.com/acme/widget/pull/9"});
    }
    v
}

/// The list's answer of these items, GitHub's own array of issues.
fn page(items: &[Value]) -> Vec<u8> {
    json!(items).to_string().into_bytes()
}

/// The numbers of the filed tickets, oldest first, as one comparable
/// list.
fn numbers(got: &[wit::Filed]) -> Vec<String> {
    got.iter()
        .map(|f| match &f.key {
            wit::TicketKey::Number(word) => word.clone(),
            wit::TicketKey::Key(word) => format!("key:{word}"),
        })
        .collect()
}

/// A full page of the list: `first` the highest number descending, each
/// opened by the account at or after `SINCE`, newest created first.
fn full_page(start: u64) -> Vec<Value> {
    (0..100u64)
        .map(|i| listed(start - i, SINCE + 1_000 - i as i64, ID, false))
        .collect()
}

/// One law's read: `by`'s issues since `SINCE`, held to `bound`.
fn read(host: &mut Fake, bound: u32) -> Result<wit::WholeFiled, Outcome> {
    reads_filed_by::filed_by(host, &by(), SINCE, bound)
}

/// A page of the account's issues, asked once and answered whole: every
/// item, oldest first, each with its key, its address, its title and
/// the first line of its text read through the marker reading, and the
/// two asks the read makes, the account by its id and the list under
/// the login it gave in `creator`, every state, newest created first,
/// a page of a hundred.
#[test]
fn the_whole_page_of_the_accounts_issues_is_answered_whole() {
    let mut body = json!([
        listed(12, SINCE + 30, ID, false),
        listed(11, SINCE + 20, ID, false),
    ]);
    // The newest issue's text opens on a marker of its own: the reading
    // takes it out of the text it hands on, as the other readers do.
    body[0]["body"] = json!(
        "<!-- tehas:question kind=plan issue=12 turn=1 -->\nWhich page, the settings or the help?"
    );
    let mut host = asked_host(page(body.as_array().expect("the page")));
    let got = read(&mut host, 30).expect("the account's issues");
    assert_eq!(host.operations(), vec![ACCOUNT_BY_ID, FILED_BY]);
    assert_eq!(
        host.last_query(),
        vec![
            ("creator".to_string(), LOGIN.to_string()),
            ("state".to_string(), "all".to_string()),
            ("sort".to_string(), "created".to_string()),
            ("direction".to_string(), "desc".to_string()),
            ("per_page".to_string(), "100".to_string()),
            ("page".to_string(), "1".to_string()),
        ]
    );
    assert_eq!(numbers(&got), ["11", "12"], "oldest first, as list is");
    assert_eq!(got[0].title, "Issue 11");
    assert_eq!(got[0].first_line, "Shaped with the ticket wizard.");
    assert_eq!(
        got[0].link, "https://github.com/acme/widget/issues/11",
        "the page the answer names, not one built here"
    );
    assert_eq!(
        got[1].first_line, "Which page, the settings or the help?",
        "the marker of this issue is read out of the text"
    );
}

/// The list is read newest created first and stopped at the first item
/// older than the time: its newer items answer, the older one and every
/// page after it stay unread.
#[test]
fn the_read_stops_at_the_first_item_older_than_the_time() {
    let items = vec![
        listed(9, SINCE + 2, ID, false),
        listed(8, SINCE + 1, ID, false),
        listed(7, SINCE - 1, ID, false),
    ];
    let mut host = asked_host(page(&items));
    let got = read(&mut host, 30).expect("the issues since the time");
    assert_eq!(
        numbers(&got),
        ["8", "9"],
        "oldest first, the older item left"
    );
    assert_eq!(
        host.operations(),
        vec![ACCOUNT_BY_ID, FILED_BY],
        "no second page is asked"
    );
}

/// A pull request is no ticket: the list answers it among the issues,
/// and the read leaves it out and answers the tickets around it.
#[test]
fn a_pull_request_in_the_list_is_left_out() {
    let items = vec![
        listed(6, SINCE + 3, ID, false),
        listed(5, SINCE + 2, ID, true),
        listed(4, SINCE + 1, ID, false),
    ];
    let mut host = asked_host(page(&items));
    let got = read(&mut host, 30).expect("the issues without the pull request");
    assert_eq!(numbers(&got), ["4", "6"]);
}

/// An item of another account is `Unread(Inconsistent)`: GitHub's own
/// filter did not hold, and no part of such a page answers.
#[test]
fn an_item_of_another_account_is_inconsistent() {
    let items = vec![
        listed(4, SINCE + 1, ID, false),
        listed(3, SINCE + 1, ID + 1, false),
    ];
    let mut host = asked_host(page(&items));
    assert_eq!(
        read(&mut host, 30).err(),
        Some(Outcome::Unread(Unread::Inconsistent))
    );
}

/// A list of nothing the account filed is the empty answer whole, one
/// page asked, no cut and no failure.
#[test]
fn the_empty_list_answers_the_empty_whole() {
    let mut host = asked_host(page(&[]));
    let got = read(&mut host, 30).expect("nothing filed is still a whole");
    assert!(got.is_empty(), "{:?}", numbers(&got));
    assert_eq!(host.operations(), vec![ACCOUNT_BY_ID, FILED_BY]);
}

/// Past the bound it is `Unread(Cut)`, never a short list: the item
/// that goes over the bound fails the whole read.
#[test]
fn a_filed_list_past_the_bound_is_cut() {
    let items = vec![
        listed(3, SINCE + 3, ID, false),
        listed(2, SINCE + 2, ID, false),
        listed(1, SINCE + 1, ID, false),
    ];
    let mut host = asked_host(page(&items));
    assert_eq!(read(&mut host, 2).err(), Some(Outcome::Unread(Unread::Cut)));
    let mut host = asked_host(page(&items));
    let got = read(&mut host, 3).expect("the bound held, for one item it fits");
    assert_eq!(numbers(&got), ["1", "2", "3"]);
}

/// A list of ten full pages that never turn older is `Unread(Cut)`:
/// the tenth page is the ceiling, and nothing past it is read.
#[test]
fn a_list_past_the_page_ceiling_is_cut() {
    let items = full_page(300);
    let mut host = asked_host(page(&items));
    assert_eq!(
        read(&mut host, 1_000).err(),
        Some(Outcome::Unread(Unread::Cut))
    );
    assert_eq!(
        host.operations().len(),
        11,
        "the account, then ten pages, never an eleventh"
    );
    let pages: Vec<String> = host
        .asked
        .iter()
        .filter(|(operation, _, _)| operation == FILED_BY)
        .map(|(_, _, query)| {
            query
                .iter()
                .find(|(key, _)| key == "page")
                .map(|(_, value)| value.clone())
                .unwrap_or_default()
        })
        .collect();
    assert_eq!(pages, (1..=10).map(|p| p.to_string()).collect::<Vec<_>>());
}

/// The whole answer is oldest first across the pages too: the full
/// newest-first page and the shorter one after it join into one list
/// that rises.
#[test]
fn the_answer_rises_oldest_first_across_pages() {
    let first = full_page(300);
    let second = page(&[
        listed(50, SINCE + 5, ID, false),
        listed(40, SINCE + 1, ID, false),
    ]);
    let mut host = Fake::default();
    host.answer(
        ACCOUNT_BY_ID,
        Ok(answered(Vec::new(), account(ID, LOGIN, "User"))),
    );
    host.answer(FILED_BY, Ok(answered(Vec::new(), page(&first))));
    host.answer(FILED_BY, Ok(answered(Vec::new(), second)));
    let got = read(&mut host, 200).expect("the pages join");
    assert_eq!(
        host.operations(),
        vec![ACCOUNT_BY_ID, FILED_BY, FILED_BY],
        "the account, then two pages, then the stop"
    );
    let want: Vec<String> = std::iter::once("40".to_string())
        .chain(std::iter::once("50".to_string()))
        .chain((201..=300).map(|n| n.to_string()))
        .collect();
    assert_eq!(numbers(&got), want, "oldest first, across both pages");
}

/// The account is read first, by the id under the route's one word,
/// and the list is asked by the login that read gave: GitHub's
/// `creator` filter takes a login, never the id
/// (tehas-app/tehas-plugin-github#104).
#[test]
fn the_account_is_read_by_the_id_and_the_list_asked_by_its_login() {
    let mut host = asked_host(page(&[listed(3, SINCE + 1, ID, false)]));
    read(&mut host, 30).expect("the account's issue");
    let (operation, arguments, _) = &host.asked[0];
    assert_eq!(operation, ACCOUNT_BY_ID, "the account is read first");
    assert_eq!(
        *arguments,
        vec![("id".to_string(), ID.to_string())],
        "the id rides the route's one word"
    );
    assert_eq!(
        host.last_query().first(),
        Some(&("creator".to_string(), LOGIN.to_string())),
        "the list is asked by the login, not the id"
    );
}

/// A bot files tickets too: its whole `<slug>[bot]` login stands as
/// the account read gives it, and the list is asked with it
/// (tehas-app/tehas-plugin-github#104).
#[test]
fn a_bot_is_asked_with_its_whole_bracketed_login() {
    let mut host = Fake::default()
        .with(ACCOUNT_BY_ID, account(ID, "octo-bot[bot]", "Bot"))
        .with(FILED_BY, page(&[listed(4, SINCE + 1, ID, false)]));
    let got = read(&mut host, 30).expect("the bot's issues");
    assert_eq!(numbers(&got), ["4"]);
    assert_eq!(
        host.last_query().first(),
        Some(&("creator".to_string(), "octo-bot[bot]".to_string())),
        "the bot's whole login, bracket and all"
    );
}

/// An account GitHub does not have refuses, never an empty answer:
/// the account read's `NotFound` is the ports' `Refused(Invalid)`,
/// with the account read the only request
/// (tehas-app/tehas-plugin-github#104).
#[test]
fn a_gone_account_is_refused_with_no_list_asked() {
    let mut host = Fake::default();
    host.answer(ACCOUNT_BY_ID, Err(Outcome::NotFound));
    assert_eq!(
        read(&mut host, 30).err(),
        Some(Outcome::Refused(Refusal::Invalid))
    );
    assert_eq!(
        host.operations(),
        vec![ACCOUNT_BY_ID],
        "a gone account asked no list"
    );
}

/// An account answer of another id is `Unread(Inconsistent)`: the
/// answer stands for no account, and no list is asked
/// (tehas-app/tehas-plugin-github#104).
#[test]
fn an_account_answer_of_another_id_is_inconsistent_with_no_list_asked() {
    let mut host = Fake::default()
        .with(ACCOUNT_BY_ID, account(ID + 1, LOGIN, "User"))
        .with(FILED_BY, page(&[listed(4, SINCE + 1, ID, false)]));
    assert_eq!(
        read(&mut host, 30).err(),
        Some(Outcome::Unread(Unread::Inconsistent))
    );
    assert_eq!(
        host.operations(),
        vec![ACCOUNT_BY_ID],
        "the list was asked under an answer that named another"
    );
}

/// An account answer whose login could never fill a path, and one
/// whose type GitHub never gives, are `Unread(Malformed)`: no value
/// is made up here, and no list is asked (tehas-app/tehas-plugin-github#104).
#[test]
fn an_account_answer_that_does_not_read_is_malformed_with_no_list_asked() {
    for (login, kind) in [
        ("", "User"),
        ("two words", "User"),
        ("-lead", "User"),
        (LOGIN, "Alien"),
    ] {
        let mut host = Fake::default()
            .with(ACCOUNT_BY_ID, account(ID, login, kind))
            .with(FILED_BY, page(&[listed(4, SINCE + 1, ID, false)]));
        assert_eq!(
            read(&mut host, 30).err(),
            Some(Outcome::Unread(Unread::Malformed)),
            "login {login:?}, type {kind:?}"
        );
        assert_eq!(
            host.operations(),
            vec![ACCOUNT_BY_ID],
            "login {login:?}, type {kind:?}: the list was asked"
        );
    }
}

/// The real-table law of the filed read: both its sends stand under
/// the entry that serves them, judged against the generated table.
/// The account goes by its id, the list under the login that answer
/// gave: every query pair stands in the route's own key rows, of the
/// kind the table names, and no word of the instance leaves with
/// them, the host filling those alone.
#[test]
fn the_filed_by_send_stands_under_the_table() {
    let items = vec![listed(12, SINCE + 30, ID, false)];
    let mut host = asked_host(page(&items));
    read(&mut host, 30).expect("the account's issues");
    let table = real_table::table();
    for (operation, arguments, query) in &host.asked {
        let send = real_table::Send {
            arguments,
            query,
            variables: &[],
        };
        real_table::judge(&table, "tickets.filed_by", operation, &send)
            .unwrap_or_else(|why| panic!("the filed read falls the table law: {why}"));
    }
    assert_eq!(
        host.last_query()[0],
        ("creator".to_string(), LOGIN.to_string()),
        "the list went under the login, the key row the table names"
    );
}
