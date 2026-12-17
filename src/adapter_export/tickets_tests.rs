use super::tests::{answered, served_of, through};
use super::*;
use crate::transport::{Answer, Error};
use serde_json::json;
use wit_site::GuestTickets;

/// The served reads, whole: the two rest reads, the viewer read,
/// the persisted code host reads, the ticket realm's reads, the
/// blueprint realm's edits and the board's files, each named beside the
/// port and method it answers and the operation of the mapping it
/// calls. A read joins [`SERVED_READS`] only when the component
/// answers it whole: its method gives the call (a persisted read
/// gives no word, the host fills every variable of a persisted
/// operation), the mapping names its route, its document stands in
/// the corpus, and a typed reader reads its answer into the ports'
/// value. This law is the list the registration must match.
#[test]
fn the_served_reads_are_the_reads_the_component_answers() {
    let want: Vec<(&str, &str, &str)> = vec![
        ("tickets", "notes", "tickets.notes"),
        // The ticket realm: the history, the edits, the links, the
        // lists, the vocabulary, the search and the closers. The
        // window last of the history walks the last document under
        // its own mark, and the window last of the notes starts on
        // the page the issue's count gives.
        ("tickets", "history", "IssueEvents"),
        ("tickets", "history-last", "IssueEventsLast"),
        ("tickets", "blockers", "IssueBlockers"),
        ("tickets", "parts", "IssueParts"),
        ("tickets", "recent", "SearchIssues"),
        // The walked pages of the recent read ride the page document,
        // its cursor and search string words the component's own.
        ("tickets", "recent-pages", "SearchIssuesPage"),
        ("tickets", "search", "SearchIssues"),
        ("tickets", "closed-since", "ClosedSince"),
        ("tickets", "kinds", "IssueTypes"),
        ("tickets", "marks", "LabelsWithIds"),
        ("tickets", "list", "IssueList"),
        ("tickets", "count", "SearchCount"),
        ("tickets", "several-with-closers", "IssuesWithClosers"),
        ("tickets", "several", "IssuesWithClosers"),
        // What a number names, and what each of several numbers
        // names, the one aliased question of the shared number space.
        ("tickets", "what-is", "Items"),
        ("tickets", "what-are", "Items"),
        ("tickets", "ticket", "issues.get"),
        ("tickets", "notes-last", "issues.get"),
        ("tickets", "ticket-beside", "IssueFirst"),
        // The one pages answer beside the digest: the beside and the
        // first history page, whole and last, the walk carrying the
        // mark on the walked document.
        ("tickets", "ticket-pages-whole", "IssueFirstWhole"),
        ("tickets", "ticket-pages-last", "IssueFirstLast"),
        ("tickets", "ticket-seen", "repos.get"),
        // The targets, and the change whole and its three lists.
        ("tickets", "targets", "tickets.targets"),
        // What one account opened since a time, the rest list with
        // the account's word as its creator.
        ("tickets", "filed-by", "tickets.filed_by"),
        // What carries a mark and holds the marker, ours: the list by
        // the mark's word, each hit whole, and its notes.
        ("tickets", "find-marked", "tickets.find_marked"),
        ("tickets", "find-marked-issue", "tickets.find_marked_issue"),
        (
            "tickets",
            "find-marked-comments",
            "tickets.find_marked_comments",
        ),
        // The edits of one note: the single comment read the method
        // rides, and the by-number document the walk turns page by
        // page until the comment's database id answers it.
        ("tickets", "note-edits", "IssueCommentEdits"),
        ("tickets", "note-edits-comment", "comments.get"),
    ];
    let got = served_of("tickets");
    assert_eq!(got, want);
}

/// The day the filed-by laws stay inside: 2026-11-20T00:00:00Z.
const FILED_DAY: i64 = 1_795_132_800;
const FILED_SINCE: i64 = FILED_DAY + 3_600;
/// The account the list is asked for, by the id the world gives.
const FILED_ID: u64 = 583_231;

/// `at` seconds as GitHub writes a time, within the day.
fn filed_stamp(at: i64) -> String {
    let day = at - FILED_DAY;
    assert!((0..86_400).contains(&day), "the laws stay in one day");
    format!(
        "2026-11-20T{:02}:{:02}:{:02}Z",
        day / 3_600,
        day / 60 % 60,
        day % 60
    )
}

/// An issue of the rest list, opened by `opened` at `at` (seconds),
/// a pull request when `pull`.
fn filed_listed(no: u64, at: i64, opened: u64, pull: bool) -> serde_json::Value {
    let mut v = json!({
        "number": no,
        "title": format!("Issue {no}"),
        "body": format!("Shaped with the ticket wizard.\n\nText of {no}"),
        "html_url": format!("https://github.com/acme/widget/issues/{no}"),
        "created_at": filed_stamp(at),
        "user": {"login": "octo-person", "id": opened, "type": "User"},
    });
    if pull {
        v["pull_request"] = json!({"url": "https://github.com/acme/widget/pull/9"});
    }
    v
}

/// The list's answer of these items: a page of few is short, and
/// the read stops there without asking the next.
fn filed_page(items: &[serde_json::Value]) -> Vec<u8> {
    serde_json::Value::Array(items.to_vec())
        .to_string()
        .into_bytes()
}

/// A 2xx answer of the fake host, no headers.
fn filed_ok(body: Vec<u8>) -> Result<Answer, Error> {
    Ok(Answer {
        status: 200,
        headers: Vec::new(),
        body,
    })
}

/// The numbers of the filed tickets, oldest first.
fn filed_numbers(got: &[wit_site::Filed]) -> Vec<String> {
    got.iter()
        .map(|f| match &f.key {
            wit_site::TicketKey::Number(word) => word.clone(),
            wit_site::TicketKey::Key(word) => format!("key:{word}"),
        })
        .collect()
}

/// The list is asked once, with the account's word under `creator`
/// and the words that take every state newest created first, and
/// the answer comes oldest first: the pull request left out, the
/// older item where the read stops, each ticket with its key, its
/// title, the first line of its text and the page the answer names.
#[test]
fn filed_by_asks_the_rest_list_with_the_accounts_word_and_answers_oldest_first() {
    let items = vec![
        filed_listed(12, FILED_SINCE + 30, FILED_ID, false),
        filed_listed(11, FILED_SINCE + 20, FILED_ID, true),
        filed_listed(10, FILED_SINCE, FILED_ID, false),
        filed_listed(9, FILED_SINCE - 1, FILED_ID, false),
    ];
    let (got, asked) = through(vec![filed_ok(filed_page(&items))], || {
        Tickets::default().filed_by(FILED_ID.to_string(), FILED_SINCE, 30)
    });
    assert_eq!(asked.len(), 1, "the list stops at the older item");
    let asked = &asked[0];
    assert_eq!(asked.origin, "api");
    assert_eq!(asked.method, "GET");
    assert_eq!(asked.path, "/repos/{owner}/{repo}/issues");
    assert!(asked.args.is_empty(), "owner and repo are the host's");
    assert_eq!(
        asked.query,
        vec![
            ("creator".to_string(), FILED_ID.to_string()),
            ("state".to_string(), "all".to_string()),
            ("sort".to_string(), "created".to_string()),
            ("direction".to_string(), "desc".to_string()),
            ("per_page".to_string(), "100".to_string()),
            ("page".to_string(), "1".to_string()),
        ]
    );
    assert!(asked.body.is_none(), "a read sends no body");
    let got = got.expect("the issues the account opened");
    assert_eq!(
        filed_numbers(&got),
        ["10", "12"],
        "oldest first, the pull request left out"
    );
    assert_eq!(got[0].title, "Issue 10");
    assert_eq!(got[0].first_line, "Shaped with the ticket wizard.");
    assert_eq!(got[0].link, "https://github.com/acme/widget/issues/10");
    assert_eq!(got[1].link, "https://github.com/acme/widget/issues/12");
}

/// An account word GitHub never gives as an account id is the
/// ports' `Refused(Invalid)`, recorded once on the handle's tally,
/// with no host asked.
#[test]
fn filed_by_of_an_account_word_github_never_gives_is_refused_with_no_request() {
    for word in [
        String::new(),
        "0".to_string(),
        "+7".to_string(),
        "7x".to_string(),
    ] {
        let handle = Tickets::default();
        let (got, asked) = through(Vec::new(), || {
            handle.filed_by(word.clone(), FILED_SINCE, 30)
        });
        assert!(asked.is_empty(), "{word:?}: the host was asked");
        let outcome = got.expect_err("no such account id");
        assert!(
            matches!(outcome, wit_site::Outcome::Refused(world::Refusal::Invalid)),
            "{word:?}: {outcome:?}"
        );
        let rows = handle.take_reports();
        assert_eq!(rows.len(), 1, "{word:?}: the tally");
        assert_eq!(rows[0].calls, 1);
        assert!(
            matches!(
                rows[0].outcome,
                wit_site::Outcome::Refused(world::Refusal::Invalid)
            ),
            "{word:?}: {:?}",
            rows[0].outcome
        );
    }
}

/// More items than the bound is `Unread(Cut)`, never a short list,
/// recorded once on the handle's tally.
#[test]
fn filed_by_past_the_bound_is_cut_and_recorded() {
    let items = vec![
        filed_listed(3, FILED_SINCE + 3, FILED_ID, false),
        filed_listed(2, FILED_SINCE + 2, FILED_ID, false),
        filed_listed(1, FILED_SINCE + 1, FILED_ID, false),
    ];
    let handle = Tickets::default();
    let (got, asked) = through(vec![filed_ok(filed_page(&items))], || {
        handle.filed_by(FILED_ID.to_string(), FILED_SINCE, 2)
    });
    assert_eq!(asked.len(), 1, "the page read before the cut");
    let outcome = got.expect_err("the bound does not hold");
    assert!(
        matches!(outcome, wit_site::Outcome::Unread(world::Unread::Cut)),
        "{outcome:?}"
    );
    let rows = handle.take_reports();
    assert_eq!(rows.len(), 1, "the cut is recorded once");
    assert!(
        matches!(
            rows[0].outcome,
            wit_site::Outcome::Unread(world::Unread::Cut)
        ),
        "{:?}",
        rows[0].outcome
    );
}

/// An item of another account in the list is GitHub's own filter
/// having failed: `Unread(Inconsistent)`, recorded, no part of the
/// page answering.
#[test]
fn filed_by_of_an_item_of_another_account_is_inconsistent() {
    let items = vec![
        filed_listed(4, FILED_SINCE + 1, FILED_ID, false),
        filed_listed(3, FILED_SINCE + 1, FILED_ID + 1, false),
    ];
    let handle = Tickets::default();
    let (got, asked) = through(vec![filed_ok(filed_page(&items))], || {
        handle.filed_by(FILED_ID.to_string(), FILED_SINCE, 30)
    });
    assert_eq!(asked.len(), 1);
    let outcome = got.expect_err("the list held another account");
    assert!(
        matches!(
            outcome,
            wit_site::Outcome::Unread(world::Unread::Inconsistent)
        ),
        "{outcome:?}"
    );
    let rows = handle.take_reports();
    assert_eq!(rows.len(), 1, "the failure is recorded once");
    assert!(
        matches!(
            rows[0].outcome,
            wit_site::Outcome::Unread(world::Unread::Inconsistent)
        ),
        "{:?}",
        rows[0].outcome
    );
}

// ----------------------------------------------- the marked read
//
// The laws of `find-marked`, beside the filed-by laws above, over the
// same rest rails: the list by the mark's word, each hit read whole,
// and its notes, every marker asked of the seam (its own two laws stand
// in `markers_edit`). The asked marker is the question of blueprint 7,
// turn 1, which reads as the key `blueprint=7.turn=1`.

/// The mark the laws ask with: a project's own word the list takes
/// under `labels`.
fn marked_mark() -> wit_site::Mark {
    wit_site::Mark::Project("needs-rework".to_string())
}

/// The kind the laws ask the marker by.
fn marked_kind() -> wit_site::MarkerKind {
    wit_site::MarkerKind::Question
}

/// The key the laws ask the marker by: the question of blueprint 7,
/// turn 1.
fn marked_key() -> wit_site::MarkerKey {
    "blueprint=7.turn=1".to_string()
}

/// The question of blueprint 7, turn 1, as its words stand in a body
/// or a note of issue 7.
const MARKED_WORDS: &str = "<!-- tehas:question kind=plan issue=7 turn=1 -->";

/// An item of the marked list, a pull request when `pull`. The marked
/// read asks the whole of every hit, so the list gives it no more than
/// the number and the pull request flag it leaves out.
fn marked_listed(no: u64, pull: bool) -> serde_json::Value {
    let mut v = json!({
        "number": no,
        "title": format!("Issue {no}"),
        "body": format!("Text of {no}"),
        "html_url": format!("https://github.com/acme/widget/issues/{no}"),
        "created_at": "2026-11-20T00:00:01Z",
        "user": {"login": "octo-person", "id": 555, "type": "User"},
    });
    if pull {
        v["pull_request"] = json!({"url": "https://github.com/acme/widget/pull/9"});
    }
    v
}

/// The whole read of issue `no`: its text `body`, the site's count of
/// its notes `comments`, opened by the component's own bot when `ours`
/// (the App rule: a bot with a stable id), its body edited since it was
/// opened when `edited`.
fn marked_issue(no: u64, body: &str, comments: u64, ours: bool, edited: bool) -> Vec<u8> {
    let (login, id, kind) = if ours {
        ("tehas-factory", 42, "Bot")
    } else {
        ("octo-person", 555, "User")
    };
    json!({
        "number": no,
        "title": format!("Issue {no}"),
        "body": body,
        "html_url": format!("https://github.com/acme/widget/issues/{no}"),
        "state": "open",
        "user": {"login": login, "id": id, "type": kind},
        "created_at": "2026-11-20T00:00:00Z",
        "updated_at": if edited { "2026-11-20T00:05:00Z" } else { "2026-11-20T00:00:00Z" },
        "comments": comments,
    })
    .to_string()
    .into_bytes()
}

/// A note of issue 7: `body` as its text, written by the component's
/// own bot when `ours`, edited after it was posted when `edited` (its
/// `updated_at` moved, the one word of an edit a rest answer carries).
fn marked_note(id: u64, body: &str, ours: bool, edited: bool) -> serde_json::Value {
    let (login, user_id, kind) = if ours {
        ("tehas-factory", 42, "Bot")
    } else {
        ("octo-person", 555, "User")
    };
    json!({
        "id": id,
        "html_url": format!("https://github.com/acme/widget/issues/7#issuecomment-{id}"),
        "user": {"login": login, "id": user_id, "type": kind},
        "created_at": "2026-11-20T00:10:00Z",
        "updated_at": if edited { "2026-11-20T00:20:00Z" } else { "2026-11-20T00:10:00Z" },
        "body": body,
    })
}

/// A page's answer of these items.
fn marked_page(items: &[serde_json::Value]) -> Vec<u8> {
    serde_json::Value::Array(items.to_vec())
        .to_string()
        .into_bytes()
}

/// The keys of the found tickets, in the answer's order.
fn marked_keys(got: &[wit_site::TicketKey]) -> Vec<String> {
    got.iter()
        .map(|k| match k {
            wit_site::TicketKey::Number(n) => n.clone(),
            wit_site::TicketKey::Key(w) => format!("key:{w}"),
        })
        .collect()
}

/// The words the list is asked with: the mark's own word, the state
/// word, and the size of the page and its number.
fn marked_list_query(state: &str, page: u32) -> Vec<(String, String)> {
    vec![
        ("labels".to_string(), "needs-rework".to_string()),
        ("state".to_string(), state.to_string()),
        ("per_page".to_string(), "100".to_string()),
        ("page".to_string(), page.to_string()),
    ]
}

/// The body's own marker vouches for the hit before its notes are
/// asked: the list read with the mark's word under `labels` and the
/// state word `all`, pull requests left out; the marked hit's whole
/// read asked, its notes never; an unmarked hit read whole and its
/// notes too, and left out; the found keys in list order.
#[test]
fn find_marked_asks_the_list_with_the_marks_word_and_the_body_vouches_first() {
    let items = vec![
        marked_listed(7, false),
        marked_listed(6, true),
        marked_listed(5, false),
    ];
    let (got, asked) = through(
        vec![
            answered(200, &[], &marked_page(&items)),
            answered(200, &[], &marked_issue(7, MARKED_WORDS, 3, true, false)),
            answered(200, &[], &marked_issue(5, "Text of 5", 0, false, false)),
            answered(200, &[], &marked_page(&[])),
        ],
        || Tickets::default().find_marked(marked_mark(), marked_kind(), marked_key(), None),
    );
    assert_eq!(asked.len(), 4, "the marked hit's notes are never asked");
    assert_eq!(asked[0].origin, "api");
    assert_eq!(asked[0].method, "GET");
    assert_eq!(asked[0].path, "/repos/{owner}/{repo}/issues");
    assert!(asked[0].args.is_empty(), "owner and repo are the host's");
    assert_eq!(asked[0].query, marked_list_query("all", 1));
    assert!(asked[0].body.is_none(), "a read sends no body");
    assert_eq!(asked[1].path, "/repos/{owner}/{repo}/issues/{number}");
    assert_eq!(asked[1].args, vec![("number".to_string(), "7".to_string())]);
    assert!(asked[1].query.is_empty(), "the whole read asks plain");
    assert_eq!(asked[2].args, vec![("number".to_string(), "5".to_string())]);
    assert_eq!(
        asked[3].path,
        "/repos/{owner}/{repo}/issues/{number}/comments"
    );
    assert_eq!(
        asked[3].query,
        vec![
            ("per_page".to_string(), "100".to_string()),
            ("page".to_string(), "1".to_string()),
        ]
    );
    let got = got.expect("the marked tickets");
    assert_eq!(
        marked_keys(&got),
        ["7"],
        "in list order, the pull request left out"
    );
}

/// The marker stands only in one of our notes: the hit is kept where
/// the note is by the component's own account and the answer carries
/// no word of an edit.
#[test]
fn find_marked_vouches_a_marker_standing_in_one_of_our_notes() {
    let (got, asked) = through(
        vec![
            answered(200, &[], &marked_page(&[marked_listed(7, false)])),
            answered(200, &[], &marked_issue(7, "Text of 7", 1, false, false)),
            answered(
                200,
                &[],
                &marked_page(&[marked_note(900, MARKED_WORDS, true, false)]),
            ),
        ],
        || Tickets::default().find_marked(marked_mark(), marked_kind(), marked_key(), None),
    );
    assert_eq!(asked.len(), 3, "the list, the whole read, the notes");
    assert_eq!(
        asked[2].path,
        "/repos/{owner}/{repo}/issues/{number}/comments"
    );
    assert_eq!(asked[2].args, vec![("number".to_string(), "7".to_string())]);
    let got = got.expect("the note marks the ticket");
    assert_eq!(marked_keys(&got), ["7"]);
}

/// The same marker by another account does not mark: a note by a
/// person holding it simply leaves the ticket out.
#[test]
fn find_marked_leaves_a_marker_by_another_account_unmarked() {
    let (got, asked) = through(
        vec![
            answered(200, &[], &marked_page(&[marked_listed(7, false)])),
            answered(200, &[], &marked_issue(7, "Text of 7", 1, false, false)),
            answered(
                200,
                &[],
                &marked_page(&[marked_note(900, MARKED_WORDS, false, false)]),
            ),
        ],
        || Tickets::default().find_marked(marked_mark(), marked_kind(), marked_key(), None),
    );
    assert_eq!(asked.len(), 3, "the short page is the last ask");
    let got = got.expect("another account's note marks nothing");
    assert!(got.is_empty(), "{got:?}");
}

/// An edited answer refuses the whole call, `Refused(Unsupported)`,
/// the refusal recorded once, taken before any further ask: the body
/// marker of our own account with the body's own time moved past its
/// making; the editor no rest answer names, and the edit questions
/// this call carries no word of. The next hit of the list is never
/// read.
#[test]
fn find_marked_refuses_the_whole_call_on_an_edited_body_marker() {
    let handle = Tickets::default();
    let (got, asked) = through(
        vec![
            answered(
                200,
                &[],
                &marked_page(&[marked_listed(7, false), marked_listed(4, false)]),
            ),
            answered(200, &[], &marked_issue(7, MARKED_WORDS, 0, true, true)),
        ],
        || handle.find_marked(marked_mark(), marked_kind(), marked_key(), None),
    );
    assert_eq!(
        asked.len(),
        2,
        "the refusal is taken before any further ask"
    );
    let outcome = got.expect_err("the editor cannot be told");
    assert!(
        matches!(
            outcome,
            wit_site::Outcome::Refused(world::Refusal::Unsupported)
        ),
        "{outcome:?}"
    );
    let rows = handle.take_reports();
    assert_eq!(rows.len(), 1, "the refusal is recorded once");
    assert_eq!(rows[0].calls, 1);
    assert!(
        matches!(
            rows[0].outcome,
            wit_site::Outcome::Refused(world::Refusal::Unsupported)
        ),
        "{:?}",
        rows[0].outcome
    );
}

/// The same refusal for an edited note: our own note holding the
/// marker with its time moved past its making refuses the whole call
/// before any further ask.
#[test]
fn find_marked_refuses_the_whole_call_on_an_edited_note_marker() {
    let handle = Tickets::default();
    let (got, asked) = through(
        vec![
            answered(
                200,
                &[],
                &marked_page(&[marked_listed(7, false), marked_listed(4, false)]),
            ),
            answered(200, &[], &marked_issue(7, "Text of 7", 1, false, false)),
            answered(
                200,
                &[],
                &marked_page(&[marked_note(900, MARKED_WORDS, true, true)]),
            ),
        ],
        || handle.find_marked(marked_mark(), marked_kind(), marked_key(), None),
    );
    assert_eq!(
        asked.len(),
        3,
        "the refusal is taken before any further ask"
    );
    let outcome = got.expect_err("the editor cannot be told");
    assert!(
        matches!(
            outcome,
            wit_site::Outcome::Refused(world::Refusal::Unsupported)
        ),
        "{outcome:?}"
    );
    let rows = handle.take_reports();
    assert_eq!(rows.len(), 1, "the refusal is recorded once");
}

/// The body-only cut fallback, from the whole read's own words before
/// the notes were asked: past the notes' bound the body vouching keeps
/// the hit with no note asked, and the body not vouching answers
/// `Unread(Cut)`, never a short answer.
#[test]
fn find_marked_past_the_notes_bound_falls_back_to_the_body_words() {
    let (got, asked) = through(
        vec![
            answered(200, &[], &marked_page(&[marked_listed(7, false)])),
            answered(200, &[], &marked_issue(7, MARKED_WORDS, 1_001, true, false)),
        ],
        || Tickets::default().find_marked(marked_mark(), marked_kind(), marked_key(), None),
    );
    assert_eq!(asked.len(), 2, "the body's words answer before the notes");
    let got = got.expect("the body vouches for the hit");
    assert_eq!(marked_keys(&got), ["7"]);

    let handle = Tickets::default();
    let (got, asked) = through(
        vec![
            answered(200, &[], &marked_page(&[marked_listed(7, false)])),
            answered(200, &[], &marked_issue(7, "Text of 7", 1_001, false, false)),
        ],
        || handle.find_marked(marked_mark(), marked_kind(), marked_key(), None),
    );
    assert_eq!(asked.len(), 2, "the notes are never asked past the bound");
    let outcome = got.expect_err("the body does not vouch");
    assert!(
        matches!(outcome, wit_site::Outcome::Unread(world::Unread::Cut)),
        "{outcome:?}"
    );
    let rows = handle.take_reports();
    assert_eq!(rows.len(), 1, "the cut is recorded once");
    assert!(
        matches!(
            rows[0].outcome,
            wit_site::Outcome::Unread(world::Unread::Cut)
        ),
        "{:?}",
        rows[0].outcome
    );
}

/// More hits than the bound is `Unread(Cut)` with none read: no hit is
/// read whole, and no note is asked.
#[test]
fn find_marked_past_the_list_bound_is_cut_with_none_read() {
    let full: Vec<serde_json::Value> = (1..=100).map(|no| marked_listed(no, false)).collect();
    let handle = Tickets::default();
    let (got, asked) = through(
        vec![
            answered(200, &[], &marked_page(&full)),
            answered(200, &[], &marked_page(&full)),
            answered(200, &[], &marked_page(&[marked_listed(1000, false)])),
        ],
        || handle.find_marked(marked_mark(), marked_kind(), marked_key(), None),
    );
    assert_eq!(asked.len(), 3, "the bound is met on the third page");
    let outcome = got.expect_err("more tickets than the bound");
    assert!(
        matches!(outcome, wit_site::Outcome::Unread(world::Unread::Cut)),
        "{outcome:?}"
    );
    let rows = handle.take_reports();
    assert_eq!(rows.len(), 1, "the cut is recorded once");
}

/// A list past the page cap is `Unread(Cut)`, never a short list: the
/// tenth full page says the site holds more, and nothing is read.
#[test]
fn find_marked_past_the_page_cap_is_cut() {
    let full: Vec<serde_json::Value> = (1..=100).map(|no| marked_listed(no, true)).collect();
    let handle = Tickets::default();
    let (got, asked) = through(vec![answered(200, &[], &marked_page(&full))], || {
        handle.find_marked(marked_mark(), marked_kind(), marked_key(), None)
    });
    assert_eq!(asked.len(), 10, "the page cap is the last page read");
    let outcome = got.expect_err("the list runs past the page cap");
    assert!(
        matches!(outcome, wit_site::Outcome::Unread(world::Unread::Cut)),
        "{outcome:?}"
    );
    let rows = handle.take_reports();
    assert_eq!(rows.len(), 1, "the cut is recorded once");
}

/// A marker of another kind or key never counts: the question of turn
/// 1 is not the question of turn 2 asked, whatever its author; the
/// seam's own two laws stand in `markers_edit`.
#[test]
fn find_marked_never_counts_a_marker_of_another_kind_or_key() {
    let (got, asked) = through(
        vec![
            answered(200, &[], &marked_page(&[marked_listed(7, false)])),
            answered(200, &[], &marked_issue(7, MARKED_WORDS, 1, true, false)),
            answered(
                200,
                &[],
                &marked_page(&[marked_note(900, MARKED_WORDS, true, false)]),
            ),
        ],
        || {
            Tickets::default().find_marked(
                marked_mark(),
                marked_kind(),
                "blueprint=7.turn=2".to_string(),
                None,
            )
        },
    );
    assert_eq!(asked.len(), 3, "the body not vouching, the notes are read");
    let got = got.expect("another key marks nothing");
    assert!(got.is_empty(), "{got:?}");

    let (got, _asked) = through(
        vec![
            answered(200, &[], &marked_page(&[marked_listed(7, false)])),
            answered(200, &[], &marked_issue(7, MARKED_WORDS, 0, true, false)),
            answered(200, &[], &marked_page(&[])),
        ],
        || {
            Tickets::default().find_marked(
                marked_mark(),
                wit_site::MarkerKind::Park,
                marked_key(),
                None,
            )
        },
    );
    let got = got.expect("another kind marks nothing");
    assert!(got.is_empty(), "{got:?}");
}

/// The open word crosses to the state word as the world gives it:
/// `open`, `closed`, and `all` where the call names neither.
#[test]
fn find_marked_crosses_the_open_word_to_the_state_word() {
    for (open, state) in [(Some(true), "open"), (Some(false), "closed"), (None, "all")] {
        let (got, asked) = through(vec![answered(200, &[], &marked_page(&[]))], || {
            Tickets::default().find_marked(marked_mark(), marked_kind(), marked_key(), open)
        });
        assert_eq!(
            asked.len(),
            1,
            "state {state:?}: the empty page is the only ask"
        );
        assert_eq!(
            asked[0].query,
            marked_list_query(state, 1),
            "the open word {open:?} crosses to {state:?}"
        );
        assert!(got.expect("no ticket carries the mark").is_empty());
    }
}

/// A read that fails is the answer: a ticket not read is never left
/// out. The list, a whole read and a notes page each fail the whole
/// call with their own outcome, recorded once.
#[test]
fn find_marked_a_failed_read_fails_the_whole() {
    for (name, replies) in [
        ("the list", vec![answered(404, &[], b"{}")]),
        (
            "a whole read",
            vec![
                answered(200, &[], &marked_page(&[marked_listed(7, false)])),
                answered(404, &[], b"{}"),
            ],
        ),
        (
            "a notes page",
            vec![
                answered(200, &[], &marked_page(&[marked_listed(7, false)])),
                answered(200, &[], &marked_issue(7, "Text of 7", 1, false, false)),
                answered(404, &[], b"{}"),
            ],
        ),
    ] {
        let handle = Tickets::default();
        let (got, asked) = through(replies, || {
            handle.find_marked(marked_mark(), marked_kind(), marked_key(), None)
        });
        let want_asks = [1, 2, 3][match name {
            "the list" => 0,
            "a whole read" => 1,
            _ => 2,
        }];
        assert_eq!(asked.len(), want_asks, "{name} failed past its ask");
        let outcome = got.expect_err("{name} fails the whole");
        assert!(
            matches!(outcome, wit_site::Outcome::NotFound),
            "{name}: {outcome:?}"
        );
        let rows = handle.take_reports();
        assert_eq!(rows.len(), 1, "{name}: the failure is recorded once");
        assert!(
            matches!(rows[0].outcome, wit_site::Outcome::NotFound),
            "{name}: {:?}",
            rows[0].outcome
        );
    }
}

/// Every argument is validated before any call: the mark of no word,
/// a mark word the route will not take, and an asked key outside the
/// ports' form are the ports' `Refused(Invalid)`, recorded once, with
/// zero asks.
#[test]
fn find_marked_refuses_bad_words_before_any_call() {
    for (mark, kind, key) in [
        (
            wit_site::Mark::Project(String::new()),
            marked_kind(),
            marked_key(),
        ),
        (
            wit_site::Mark::Project("a/b".to_string()),
            marked_kind(),
            marked_key(),
        ),
        (marked_mark(), marked_kind(), String::new()),
        (marked_mark(), marked_kind(), "gate 7".to_string()),
        (marked_mark(), marked_kind(), "x".repeat(129)),
    ] {
        let handle = Tickets::default();
        let (got, asked) = through(Vec::new(), || {
            handle.find_marked(mark.clone(), kind.clone(), key.clone(), None)
        });
        assert!(asked.is_empty(), "{mark:?} {key:?}: the host was asked");
        let outcome = got.expect_err("no such words");
        assert!(
            matches!(outcome, wit_site::Outcome::Refused(world::Refusal::Invalid)),
            "{mark:?} {key:?}: {outcome:?}"
        );
        let rows = handle.take_reports();
        assert_eq!(rows.len(), 1, "{mark:?} {key:?}: the tally");
        assert_eq!(rows[0].calls, 1);
        assert!(
            matches!(
                rows[0].outcome,
                wit_site::Outcome::Refused(world::Refusal::Invalid)
            ),
            "{mark:?} {key:?}: {:?}",
            rows[0].outcome
        );
    }
}

// The edits of one note (port method 13), and the editors the notes
// page answers.

/// The comment the laws read, by its REST number.
const NOTE: u64 = 2501240001;
/// Another comment of the same issue, a foreign answer's stand-in.
const OTHER_NOTE: u64 = 2501240002;
/// The issue the notes of these laws stand on.
const NOTE_ISSUE: u64 = 7;

/// One comment as the rest answer of `comments.get` gives it, written
/// at `made` and last changed at `changed`.
fn note_answer(id: u64, made: &str, changed: &str) -> serde_json::Value {
    json!({
        "id": id,
        "url": format!("https://api.github.com/repos/acme/widget/issues/comments/{id}"),
        "html_url": format!(
            "https://github.com/acme/widget/issues/{NOTE_ISSUE}#issuecomment-{id}"
        ),
        "issue_url": format!(
            "https://api.github.com/repos/acme/widget/issues/{NOTE_ISSUE}"
        ),
        "user": {"login": "octo-dev", "id": 5, "type": "User"},
        "body": "Edited after thinking.",
        "created_at": made,
        "updated_at": changed,
    })
}

/// One version of a comment as the by-number document gives it, the
/// text after the edit `diff`ed in at `at` by `who`.
fn note_version(at: &str, who: &str) -> serde_json::Value {
    json!({
        "editedAt": at,
        "deletedAt": null,
        "diff": format!("Text as of {at}"),
        "editor": {"__typename": "User", "login": who, "databaseId": 77},
    })
}

/// One node of the by-number document: the comment `id`, last edited
/// at `at` by `editor` (never edited where both are null), with its
/// versions as the site gives them newest first.
fn note_node(
    id: u64,
    at: Option<&str>,
    editor: Option<serde_json::Value>,
    versions: Vec<serde_json::Value>,
) -> serde_json::Value {
    json!({
        "databaseId": id,
        "lastEditedAt": at,
        "editor": editor,
        "userContentEdits": {
            "totalCount": versions.len() as u64,
            "nodes": versions,
        },
    })
}

/// The body of one page of the by-number document: the nodes it holds,
/// whether more comments follow and the mark of the next page.
fn edits_body(
    nodes: Vec<serde_json::Value>,
    more: bool,
    cursor: Option<&str>,
) -> Vec<u8> {
    json!({
        "data": {
            "repository": {
                "issueOrPullRequest": {
                    "__typename": "Issue",
                    "comments": {
                        "totalCount": nodes.len() as u64,
                        "pageInfo": {"hasNextPage": more, "endCursor": cursor},
                        "nodes": nodes,
                    },
                },
            },
        },
    })
    .to_string()
    .into_bytes()
}

/// The body a by-number question must be sent with: the operation and
/// the component's own words, nothing else.
fn edits_wanted(variables: serde_json::Value) -> serde_json::Value {
    json!({"operation": "IssueCommentEdits", "variables": variables})
}

/// The editor the by-number document names for these laws.
fn note_editor() -> serde_json::Value {
    json!({"__typename": "Bot", "login": "Tehas-Bot[bot]", "databaseId": 9})
}

/// The rest answer of one note page of the notes read: comments on
/// issue seven, the first made at ten and changed at half past eleven,
/// the second never changed after its making.
fn notes_page_two() -> Vec<u8> {
    json!([
        {
            "id": NOTE,
            "html_url": format!(
                "https://github.com/acme/widget/issues/{NOTE_ISSUE}#issuecomment-{NOTE}"
            ),
            "user": {"login": "octo-dev", "id": 5, "type": "User"},
            "body": "Edited after thinking.",
            "created_at": "2026-11-20T10:00:00Z",
            "updated_at": "2026-11-20T11:30:00Z",
        },
        {
            "id": OTHER_NOTE,
            "html_url": format!(
                "https://github.com/acme/widget/issues/{NOTE_ISSUE}#issuecomment-{OTHER_NOTE}"
            ),
            "user": {"login": "octo-dev", "id": 5, "type": "User"},
            "body": "Plain and whole.",
            "created_at": "2026-11-20T10:10:00Z",
            "updated_at": "2026-11-20T10:10:00Z",
        },
    ])
    .to_string()
    .into_bytes()
}

/// A comment the ports name by no rest number is the ports'
/// `Refused(Unsupported)`, recorded once, with nothing asked: a global
/// id of the site, and every word that is no decimal of at most twenty
/// digits, each refused before any call.
#[test]
fn note_edits_of_a_comment_id_that_is_no_rest_number_is_refused_with_no_request() {
    for word in [
        String::new(),
        "0".to_string(),
        "07".to_string(),
        "12a".to_string(),
        "-1".to_string(),
        "IC_kwDOV9AT5c8AAAABrNMQ6A".to_string(),
        "1".repeat(21),
    ] {
        let handle = Tickets::default();
        let (got, asked) = through(Vec::new(), || handle.note_edits(word.clone(), 10));
        assert!(asked.is_empty(), "{word:?}: the host was asked");
        let outcome = got.expect_err("no such comment id");
        assert!(
            matches!(
                outcome,
                wit_site::Outcome::Refused(world::Refusal::Unsupported)
            ),
            "{word:?}: {outcome:?}"
        );
        let rows = handle.take_reports();
        assert_eq!(rows.len(), 1, "{word:?}: the tally");
        assert_eq!(rows[0].calls, 1);
        assert!(
            matches!(
                rows[0].outcome,
                wit_site::Outcome::Refused(world::Refusal::Unsupported)
            ),
            "{word:?}: {:?}",
            rows[0].outcome
        );
    }
}

/// The asked sequence, exactly: the single comment read first, the
/// rest route of the comment's own number, held to the comment asked;
/// then the by-number document with the component's one word, the issue
/// number, and nothing else; and the whole history oldest first, its
/// newest version stamped at the last edit the document names.
#[test]
fn note_edits_asks_the_single_comment_read_then_the_document_by_the_number() {
    let (got, asked) = through(
        vec![
            answered(
                200,
                &[],
                &note_answer(NOTE, "2026-11-20T10:00:00Z", "2026-11-20T11:30:00Z")
                    .to_string()
                    .into_bytes(),
            ),
            answered(
                200,
                &[],
                &edits_body(
                    vec![note_node(
                        NOTE,
                        Some("2026-11-20T11:30:00Z"),
                        Some(note_editor()),
                        vec![
                            note_version("2026-11-20T11:30:00Z", "Tehas-Bot[bot]"),
                            note_version("2026-11-20T10:30:00Z", "octo-dev"),
                        ],
                    )],
                    false,
                    None,
                ),
            ),
        ],
        || Tickets::default().note_edits(NOTE.to_string(), 10),
    );
    assert_eq!(asked.len(), 2, "the rest read and the one document page");
    assert_eq!(asked[0].method, "GET");
    assert_eq!(
        asked[0].path,
        "/repos/{owner}/{repo}/issues/comments/{id}"
    );
    assert_eq!(asked[0].args, vec![("id".to_string(), NOTE.to_string())]);
    assert!(asked[0].body.is_none(), "a read sends no body");
    assert_eq!(asked[1].method, "POST");
    assert_eq!(asked[1].path, "/graphql");
    let body: serde_json::Value =
        serde_json::from_slice(asked[1].body.as_ref().expect("a persisted body"))
            .expect("the body reads");
    assert_eq!(
        body,
        edits_wanted(json!({"number": NOTE_ISSUE.to_string()})),
        "the document with the number alone and nothing else"
    );
    let history = got.expect("the whole history");
    assert_eq!(history.len(), 2, "the whole history, never a short list");
    assert_eq!(history[0].at, 1_795_170_600, "2026-11-20T10:30:00Z");
    assert_eq!(history[1].at, 1_795_174_200, "2026-11-20T11:30:00Z");
    assert_eq!(history[1].after, "Text as of 2026-11-20T11:30:00Z");
    let by = history[1].by.as_ref().expect("the editor is named");
    assert_eq!(by.login, "tehas-bot", "the login is folded");
    assert_eq!(by.id.as_deref(), Some("77"), "the version names its editor");
    assert!(
        matches!(
            by.kind,
            crate::bindings::tehas::adapter::outcome::AccountKind::Person
        ),
        "{:?}",
        by.kind
    );
}

/// A comment the site says was never edited answers an empty history:
/// the node with no last edit and no versions is the whole answer, the
/// document still asked once.
#[test]
fn note_edits_answers_an_empty_history_for_a_comment_never_edited() {
    let (got, asked) = through(
        vec![
            answered(
                200,
                &[],
                &note_answer(NOTE, "2026-11-20T10:00:00Z", "2026-11-20T10:00:00Z")
                    .to_string()
                    .into_bytes(),
            ),
            answered(
                200,
                &[],
                &edits_body(vec![note_node(NOTE, None, None, Vec::new())], false, None),
            ),
        ],
        || Tickets::default().note_edits(NOTE.to_string(), 10),
    );
    assert_eq!(asked.len(), 2);
    let history = got.expect("unedited answers empty");
    assert!(history.is_empty(), "{history:?}");
}

/// The walk carries the cursor: a page whose comment answers not, with
/// the site saying more follow, is asked on under the mark the same
/// page gave — the component's two words, the number and the cursor.
#[test]
fn note_edits_carries_the_cursor_to_the_page_that_answers_the_comment() {
    let (got, asked) = through(
        vec![
            answered(
                200,
                &[],
                &note_answer(NOTE, "2026-11-20T10:00:00Z", "2026-11-20T11:30:00Z")
                    .to_string()
                    .into_bytes(),
            ),
            answered(
                200,
                &[],
                &edits_body(
                    vec![note_node(OTHER_NOTE, None, None, Vec::new())],
                    true,
                    Some("c1"),
                ),
            ),
            answered(
                200,
                &[],
                &edits_body(
                    vec![note_node(
                        NOTE,
                        Some("2026-11-20T11:30:00Z"),
                        Some(note_editor()),
                        vec![note_version("2026-11-20T11:30:00Z", "Tehas-Bot[bot]")],
                    )],
                    true,
                    Some("c2"),
                ),
            ),
        ],
        || Tickets::default().note_edits(NOTE.to_string(), 10),
    );
    assert_eq!(asked.len(), 3, "the walk stops where the comment answers");
    let first: serde_json::Value =
        serde_json::from_slice(asked[1].body.as_ref().expect("a body")).expect("reads");
    assert_eq!(
        first,
        edits_wanted(json!({"number": NOTE_ISSUE.to_string()}))
    );
    let next: serde_json::Value =
        serde_json::from_slice(asked[2].body.as_ref().expect("a body")).expect("reads");
    assert_eq!(
        next,
        edits_wanted(json!({"number": NOTE_ISSUE.to_string(), "cursor": "c1"})),
        "the mark the page gave, and nothing else beside it"
    );
    let history = got.expect("the answered history");
    assert_eq!(history.len(), 1);
}

/// A comment the pages do not answer is refused with its word: an
/// answer that says the comment was touched stands on the single
/// comment read's own refusal, `Refused(Unsupported)`, and an answer
/// that says it never moved disagrees with the pages that hold it not,
/// `Unread(Inconsistent)`; the nodes of foreign comments answer no
/// read, each recorded once.
#[test]
fn note_edits_refuses_a_comment_the_pages_do_not_answer() {
    for (made, changed, want) in [
        (
            "2026-11-20T10:00:00Z",
            "2026-11-20T11:30:00Z",
            wit_site::Outcome::Refused(world::Refusal::Unsupported),
        ),
        (
            "2026-11-20T10:00:00Z",
            "2026-11-20T10:00:00Z",
            wit_site::Outcome::Unread(world::Unread::Inconsistent),
        ),
    ] {
        let handle = Tickets::default();
        let (got, asked) = through(
            vec![
                answered(
                    200,
                    &[],
                    &note_answer(NOTE, made, changed).to_string().into_bytes(),
                ),
                answered(
                    200,
                    &[],
                    &edits_body(
                        vec![note_node(OTHER_NOTE, None, None, Vec::new())],
                        false,
                        None,
                    ),
                ),
            ],
            || handle.note_edits(NOTE.to_string(), 10),
        );
        assert_eq!(asked.len(), 2, "{made}..{changed}: the pages ended");
        let outcome = got.expect_err("no page answers the comment");
        assert_eq!(
            format!("{outcome:?}"),
            format!("{want:?}"),
            "{made}..{changed}: {outcome:?}"
        );
        let rows = handle.take_reports();
        assert_eq!(rows.len(), 1, "{made}..{changed}: the tally");
        assert_eq!(
            format!("{:?}", rows[0].outcome),
            format!("{want:?}"),
            "{made}..{changed}: the tally row"
        );
    }
}

/// A history past the hundred the document holds is the ports' cut,
/// recorded once, and none of the further pages is asked: the cut is
/// taken where the comment answers, whatever the page says after it.
#[test]
fn note_edits_cuts_a_history_past_the_hundred_the_document_holds() {
    let versions: Vec<serde_json::Value> = (0..100)
        .map(|i| note_version(&format!("2026-11-20T00:{:02}:{:02}Z", i / 60, i % 60), "octo-dev"))
        .collect();
    let mut node = note_node(
        NOTE,
        Some("2026-11-20T11:30:00Z"),
        Some(note_editor()),
        versions,
    );
    node["userContentEdits"]["totalCount"] = json!(101);
    let handle = Tickets::default();
    let (got, asked) = through(
        vec![
            answered(
                200,
                &[],
                &note_answer(NOTE, "2026-11-20T10:00:00Z", "2026-11-20T11:30:00Z")
                    .to_string()
                    .into_bytes(),
            ),
            answered(200, &[], &edits_body(vec![node], true, Some("c1"))),
        ],
        || handle.note_edits(NOTE.to_string(), 10),
    );
    assert_eq!(asked.len(), 2, "the cut asks no further page");
    let outcome = got.expect_err("the history runs past the page");
    assert!(
        matches!(outcome, wit_site::Outcome::Unread(world::Unread::Cut)),
        "{outcome:?}"
    );
    let rows = handle.take_reports();
    assert_eq!(rows.len(), 1, "the cut is recorded once");
    assert!(
        matches!(
            rows[0].outcome,
            wit_site::Outcome::Unread(world::Unread::Cut)
        ),
        "{:?}",
        rows[0].outcome
    );
}

/// A page that says more follow and gives no mark is the ports' cut,
/// nothing half read: the walk cannot carry a cursor the answer
/// withholds, and no further page is asked.
#[test]
fn note_edits_a_page_that_says_more_and_gives_no_mark_is_cut() {
    let handle = Tickets::default();
    let (got, asked) = through(
        vec![
            answered(
                200,
                &[],
                &note_answer(NOTE, "2026-11-20T10:00:00Z", "2026-11-20T11:30:00Z")
                    .to_string()
                    .into_bytes(),
            ),
            answered(
                200,
                &[],
                &edits_body(
                    vec![note_node(OTHER_NOTE, None, None, Vec::new())],
                    true,
                    None,
                ),
            ),
        ],
        || handle.note_edits(NOTE.to_string(), 10),
    );
    assert_eq!(asked.len(), 2, "the walk ends where the mark is missing");
    let outcome = got.expect_err("more follows and no mark tells the way");
    assert!(
        matches!(outcome, wit_site::Outcome::Unread(world::Unread::Cut)),
        "{outcome:?}"
    );
    let rows = handle.take_reports();
    assert_eq!(rows.len(), 1);
}

/// A failing read is the answer, never a short list: a page that does
/// not read fails the whole read, recorded once, and no further page
/// is asked; a single comment the site holds not is `NotFound` with
/// the document never asked.
#[test]
fn note_edits_a_failing_read_is_the_answer_and_no_further_page_is_asked() {
    let handle = Tickets::default();
    let (got, asked) = through(
        vec![
            answered(
                200,
                &[],
                &note_answer(NOTE, "2026-11-20T10:00:00Z", "2026-11-20T11:30:00Z")
                    .to_string()
                    .into_bytes(),
            ),
            answered(200, &[], b"[]"),
            answered(
                200,
                &[],
                &edits_body(
                    vec![note_node(
                        NOTE,
                        Some("2026-11-20T11:30:00Z"),
                        Some(note_editor()),
                        vec![note_version("2026-11-20T11:30:00Z", "Tehas-Bot[bot]")],
                    )],
                    false,
                    None,
                ),
            ),
        ],
        || handle.note_edits(NOTE.to_string(), 10),
    );
    assert_eq!(asked.len(), 2, "the failing page is the last ask");
    let outcome = got.expect_err("the page does not read");
    assert!(
        matches!(
            outcome,
            wit_site::Outcome::Unread(world::Unread::Malformed)
        ),
        "{outcome:?}"
    );
    let rows = handle.take_reports();
    assert_eq!(rows.len(), 1, "the failure is recorded once");

    let handle = Tickets::default();
    let (got, asked) = through(
        vec![Ok(Answer {
            status: 404,
            headers: Vec::new(),
            body: Vec::new(),
        })],
        || handle.note_edits(NOTE.to_string(), 10),
    );
    assert_eq!(asked.len(), 1, "the document is never asked");
    let outcome = got.expect_err("no such comment");
    assert!(
        matches!(outcome, wit_site::Outcome::NotFound),
        "{outcome:?}"
    );
    let rows = handle.take_reports();
    assert_eq!(rows.len(), 1, "the absence is recorded once");
}

/// The notes page answers its edited items their editors: the one
/// edited note of the page asks the by-number document once, matched
/// by the comment's database id, and comes back with its editor; the
/// untouched note asks nothing and answers unedited.
#[test]
fn notes_answers_each_edited_item_its_editor_by_one_question_an_item() {
    let (got, asked) = through(
        vec![
            answered(200, &[], &notes_page_two()),
            answered(
                200,
                &[],
                &edits_body(
                    vec![note_node(
                        NOTE,
                        Some("2026-11-20T11:30:00Z"),
                        Some(note_editor()),
                        vec![note_version("2026-11-20T11:30:00Z", "Tehas-Bot[bot]")],
                    )],
                    false,
                    None,
                ),
            ),
        ],
        || {
            Tickets::default().notes(
                wit_site::TicketKey::Number(NOTE_ISSUE.to_string()),
                wit_site::Window::Whole(10),
            )
        },
    );
    assert_eq!(asked.len(), 2, "one question an edited item, none a plain one");
    let body: serde_json::Value =
        serde_json::from_slice(asked[1].body.as_ref().expect("a persisted body"))
            .expect("the body reads");
    assert_eq!(
        body,
        edits_wanted(json!({"number": NOTE_ISSUE.to_string()})),
        "the edited item asked by the issue's number alone"
    );
    let took = got.expect("the notes with their editors");
    assert_eq!(took.items.len(), 2);
    let editor = took.items[0].editor.as_ref().expect("the edited note names its editor");
    assert_eq!(editor.login, "tehas-bot");
    assert_eq!(editor.id.as_deref(), Some("9"));
    assert!(took.items[1].editor.is_none(), "the plain note answers unedited");
    assert_eq!(took.items[1].edited, Some(1_795_169_400));
}

// ------------------------------------------- the windows last
//
// The last windows ask the walked documents, whose pages the component
// carries the cursor of itself: the first page asks with no word of its
// own, only a continued page names the mark the page before answered,
// and the pages join oldest first. The notes window first asks the
// issue's own count, and the count says which page to start on.

/// One timeline node of a walked page: the item type, the event id, the
/// site's time, and the node's own extra words.
fn walked_node(kind: &str, id: &str, at: &str, extra: serde_json::Value) -> serde_json::Value {
    let mut node = json!({
        "__typename": kind,
        "actor": {"__typename": "User", "login": "octo-person", "databaseId": 11},
        "createdAt": at,
        "id": id,
    });
    if let (Some(base), Some(more)) = (node.as_object_mut(), extra.as_object()) {
        for (key, value) in more {
            base.insert(key.clone(), value.clone());
        }
    }
    node
}

/// The answer of one page of the walked history document: the issue
/// `no`, the page's word on earlier events, its mark where named.
fn walked_page(no: u64, earlier: bool, cursor: Option<&str>, nodes: Vec<serde_json::Value>) -> Vec<u8> {
    json!({"data": {"repository": {"databaseId": 7001, "issue": {
        "number": no,
        "milestone": null,
        "events": {
            "pageInfo": {"hasPreviousPage": earlier, "startCursor": cursor},
            "nodes": nodes,
        },
    }}}})
    .to_string()
    .into_bytes()
}

/// The body the walk sends: the document by name, and the mark of the
/// page it rides, none on the first.
fn walked_wanted(variables: serde_json::Value) -> serde_json::Value {
    json!({"operation": "IssueEventsLast", "variables": variables})
}

/// The window last of the history walks the last document back from
/// the newest: the first page asks with no word of its own, the second
/// carries the mark the first answered, the pages join oldest first,
/// and the walk that met the history's beginning says no more.
#[test]
fn the_history_last_window_walks_the_last_document_under_the_pages_marks() {
    let page_one = walked_page(
        NOTE_ISSUE,
        true,
        Some("Y3Vyc29yLXAx"),
        vec![
            walked_node("ReopenedEvent", "TE_B", "2026-11-20T11:00:00Z", json!({})),
            walked_node("ReopenedEvent", "TE_A", "2026-11-20T10:00:00Z", json!({})),
        ],
    );
    let page_two = walked_page(
        NOTE_ISSUE,
        false,
        None,
        vec![walked_node(
            "ReopenedEvent",
            "TE_0",
            "2026-11-20T09:00:00Z",
            json!({}),
        )],
    );
    let (got, asked) = through(
        vec![
            answered(200, &[], &page_one),
            answered(200, &[], &page_two),
        ],
        || {
            Tickets::default().history(
                wit_site::TicketKey::Number(NOTE_ISSUE.to_string()),
                wit_site::Window::Last(3),
                None,
            )
        },
    );
    assert_eq!(asked.len(), 2, "the walk turns the two pages the history holds");
    let first: serde_json::Value =
        serde_json::from_slice(asked[0].body.as_ref().expect("a persisted body"))
            .expect("the body reads");
    assert_eq!(
        first,
        walked_wanted(json!({})),
        "the first page asks the walked document with no word of its own"
    );
    let second: serde_json::Value =
        serde_json::from_slice(asked[1].body.as_ref().expect("a persisted body"))
            .expect("the body reads");
    assert_eq!(
        second,
        walked_wanted(json!({"cursor": "Y3Vyc29yLXAx"})),
        "the continued page names the mark alone"
    );
    let took = got.expect("the history whole");
    assert!(!took.more, "the walk met the history's beginning");
    assert_eq!(
        took.items
            .iter()
            .map(|event| event.event_id.as_deref())
            .collect::<Vec<_>>(),
        vec![Some("TE_0"), Some("TE_A"), Some("TE_B")],
        "the pages join oldest first"
    );
}

/// The overshoot ends the walk where it stands: a page already holding
/// more than the window asked needs no second page, the newest of the
/// found answer, and `more` says the whole holds more.
#[test]
fn the_history_last_window_says_more_on_the_overshoot_and_asks_no_second_page() {
    let page = walked_page(
        NOTE_ISSUE,
        true,
        Some("Y3Vyc29yLXAx"),
        vec![
            walked_node("ReopenedEvent", "TE_C", "2026-11-20T12:00:00Z", json!({})),
            walked_node("ReopenedEvent", "TE_B", "2026-11-20T11:00:00Z", json!({})),
            walked_node("ReopenedEvent", "TE_A", "2026-11-20T10:00:00Z", json!({})),
        ],
    );
    let (got, asked) = through(
        vec![answered(200, &[], &page)],
        || {
            Tickets::default().history(
                wit_site::TicketKey::Number(NOTE_ISSUE.to_string()),
                wit_site::Window::Last(2),
                None,
            )
        },
    );
    assert_eq!(asked.len(), 1, "the overshoot ends the walk on the first page");
    let took = got.expect("the window from one page");
    assert!(took.more, "the found past the window is the word of more");
    assert_eq!(
        took.items
            .iter()
            .map(|event| event.event_id.as_deref())
            .collect::<Vec<_>>(),
        vec![Some("TE_B"), Some("TE_C")],
        "the newest of the found are the window's"
    );
}

/// `only` stands on the last arm as it does on the whole one: events
/// of an item type the ask does not name are passed over, and the
/// count of what the read keeps alone decides when the window is full.
#[test]
fn the_history_last_window_keeps_only_the_kinds_asked() {
    let page = walked_page(
        NOTE_ISSUE,
        true,
        Some("Y3Vyc29yLXAx"),
        vec![
            walked_node("ReopenedEvent", "TE_R2", "2026-11-20T12:00:00Z", json!({})),
            walked_node(
                "LabeledEvent",
                "TE_L",
                "2026-11-20T11:00:00Z",
                json!({"label": {"name": "tehas:doing", "id": "LA_1"}}),
            ),
            walked_node("ReopenedEvent", "TE_R1", "2026-11-20T10:00:00Z", json!({})),
        ],
    );
    let page_two = walked_page(
        NOTE_ISSUE,
        false,
        None,
        vec![walked_node(
            "ReopenedEvent",
            "TE_R0",
            "2026-11-20T09:00:00Z",
            json!({}),
        )],
    );
    let (got, asked) = through(
        vec![
            answered(200, &[], &page),
            answered(200, &[], &page_two),
        ],
        || {
            Tickets::default().history(
                wit_site::TicketKey::Number(NOTE_ISSUE.to_string()),
                wit_site::Window::Last(2),
                Some(vec![wit_site::HappenedKind::Reopened]),
            )
        },
    );
    assert_eq!(
        asked.len(),
        2,
        "the labeling does not count toward the window of two reopenings"
    );
    let took = got.expect("the kinds asked, whole");
    assert!(took.more, "the third kept reopening stands past the window");
    assert_eq!(
        took.items
            .iter()
            .map(|event| event.event_id.as_deref())
            .collect::<Vec<_>>(),
        vec![Some("TE_R1"), Some("TE_R2")],
        "the markings the page held beside them are passed over"
    );
}

/// One note of a walked page, the fields the rest list reads.
fn walked_note(id: u64) -> serde_json::Value {
    json!({
        "id": id,
        "user": {"login": "octo-person", "type": "User"},
        "body": format!("note {id}"),
        "created_at": "2026-11-20T09:00:00Z",
        "updated_at": "2026-11-20T09:00:00Z",
        "html_url": format!("https://github.com/acme/widget/issues/{NOTE_ISSUE}#issuecomment-{id}"),
    })
}

/// The answer of one page of the issue's notes.
fn walked_notes(ids: impl IntoIterator<Item = u64>) -> Vec<u8> {
    serde_json::Value::Array(ids.into_iter().map(walked_note).collect())
        .to_string()
        .into_bytes()
}

/// The window last of the notes reads the issue's count first and
/// walks the rest pages from the page the count gives: the page number
/// rides the query, the number rides the path, and the newest of what
/// the pages held answer oldest first, `more` beside them.
#[test]
fn the_notes_last_window_reads_the_count_and_walks_from_its_page() {
    let (got, asked) = through(
        vec![
            answered(200, &[], &marked_issue(7, "Text of 7", 250, false, false)),
            answered(200, &[], &walked_notes(201..=250)),
        ],
        || {
            Tickets::default().notes(
                wit_site::TicketKey::Number("7".to_string()),
                wit_site::Window::Last(3),
            )
        },
    );
    assert_eq!(asked.len(), 2, "the count, then the page the count names");
    assert_eq!(
        asked[0].path, "/repos/{owner}/{repo}/issues/{number}",
        "the count is the issue's own rest read"
    );
    assert_eq!(asked[0].query, Vec::new(), "the count read asks no page words");
    assert_eq!(
        asked[1].query,
        vec![
            ("per_page".to_string(), "100".to_string()),
            ("page".to_string(), "3".to_string()),
        ],
        "a count of 250 starts the walk on the third page"
    );
    assert_eq!(asked[1].args, vec![("number".to_string(), "7".to_string())]);
    assert!(asked[1].body.is_none(), "a rest page sends no payload");
    let took = got.expect("the window from the count's page");
    assert!(took.more, "two hundred notes stood before the window");
    assert_eq!(
        took.items
            .iter()
            .map(|note| note.id.as_str())
            .collect::<Vec<_>>(),
        vec!["248", "249", "250"],
        "the newest three, oldest first"
    );
}

/// At zero asked the notes window reads no page at all: the items are
/// empty and `more` is the count's own word.
#[test]
fn the_notes_last_window_of_zero_asks_reads_no_page() {
    let (got, asked) = through(
        vec![answered(200, &[], &marked_issue(7, "Text of 7", 3, false, false))],
        || {
            Tickets::default().notes(
                wit_site::TicketKey::Number("7".to_string()),
                wit_site::Window::Last(0),
            )
        },
    );
    assert_eq!(asked.len(), 1, "only the count is read");
    let took = got.expect("an empty window");
    assert!(took.items.is_empty());
    assert!(took.more, "the count says the issue holds notes");
}

/// The ticket with a window of history asks the pages document beside
/// its digest: the count read, the one question of the digest and the
/// first history page together, and the walk on from that page's mark;
/// the history of the ticket answers oldest first.
#[test]
fn the_ticket_with_a_window_of_history_pages_beside_the_digest() {
    let mut first: serde_json::Value = serde_json::from_slice(include_bytes!(
        "../../tests/recorded/reads_issue/issue-first-20.json"
    ))
    .expect("the recording reads");
    first["data"]["repository"]["issue"]["events"] = json!({
        "pageInfo": {"hasPreviousPage": true, "startCursor": "Y3Vyc29yLWYx"},
        "nodes": [
            walked_node("ReopenedEvent", "TE_1", "2026-11-20T11:00:00Z", json!({})),
            walked_node("ReopenedEvent", "TE_0", "2026-11-20T10:00:00Z", json!({})),
        ],
    });
    let continuation = walked_page(
        20,
        false,
        None,
        vec![walked_node(
            "ReopenedEvent",
            "TE_M",
            "2026-11-20T09:00:00Z",
            json!({}),
        )],
    );
    let (got, asked) = through(
        vec![
            answered(200, &[], &marked_issue(20, "Text of 20", 3, false, false)),
            answered(200, &[], first.to_string().as_bytes()),
            answered(200, &[], &continuation),
        ],
        || {
            Tickets::default().ticket(
                wit_site::TicketKey::Number("20".to_string()),
                wit_site::Depth::Cut(world::DepthCut { notes: 0 }),
                Some(wit_site::Window::Last(3)),
            )
        },
    );
    assert_eq!(
        asked.len(),
        3,
        "the count, the one question beside the digest, the walk on"
    );
    let question: serde_json::Value =
        serde_json::from_slice(asked[1].body.as_ref().expect("a persisted body"))
            .expect("the body reads");
    assert_eq!(
        question,
        json!({"operation": "IssueFirstLast", "variables": {}}),
        "the last window asks the back document with no word of its own"
    );
    let on: serde_json::Value =
        serde_json::from_slice(asked[2].body.as_ref().expect("a persisted body"))
            .expect("the body reads");
    assert_eq!(
        on,
        json!({"operation": "IssueEventsLast", "variables": {"cursor": "Y3Vyc29yLWYx"}}),
        "the walk carries the first page's mark alone"
    );
    let ticket = got.expect("the ticket with its window");
    assert!(!ticket.history.more, "the walk met the history's beginning");
    assert_eq!(
        ticket
            .history
            .items
            .iter()
            .map(|event| event.event_id.as_deref())
            .collect::<Vec<_>>(),
        vec![Some("TE_M"), Some("TE_0"), Some("TE_1")],
        "the pages join oldest first"
    );
    assert!(
        matches!(&ticket.digest.key, wit_site::TicketKey::Number(no) if no == "20"),
        "the digest is the ticket asked: {:?}",
        ticket.digest.key
    );
    assert_eq!(ticket.digest.title, "Issue 20");
    assert_eq!(ticket.text, "Text of 20");
}

/// A filter of the realm's own words for these laws: the every-marks,
/// the any-marks, the kind and the target, each as given.
fn walk_filter(
    open: Option<bool>,
    carrying: Vec<wit_site::Mark>,
    carrying_any: Vec<wit_site::Mark>,
    kind: Option<wit_site::Kind>,
    target: Option<String>,
) -> wit_site::Filter {
    wit_site::Filter {
        open,
        carrying,
        carrying_any,
        kind,
        target,
        blocker: None,
        part: None,
        mention: None,
    }
}

/// Whether an outcome is the ports' `Refused(Invalid)`.
fn refused_invalid(outcome: &wit_site::Outcome) -> bool {
    matches!(
        outcome,
        wit_site::Outcome::Refused(crate::bindings::tehas::adapter::outcome::Refusal::Invalid)
    )
}

/// Whether an outcome is the ports' `Refused(Unsupported)`.
fn refused_unsupported(outcome: &wit_site::Outcome) -> bool {
    matches!(
        outcome,
        wit_site::Outcome::Refused(crate::bindings::tehas::adapter::outcome::Refusal::Unsupported)
    )
}

/// The mark of no word is the invalid word before any request of the
/// four filtered reads: what no document and no string can name a
/// mark of is no answer the walks could keep either.
#[test]
fn the_filtered_walks_refuse_a_mark_of_no_word_before_any_request() {
    let nameless = vec![wit_site::Mark::Unknown];
    for filter in [
        walk_filter(None, nameless.clone(), Vec::new(), None, None),
        walk_filter(None, Vec::new(), nameless.clone(), None, None),
    ] {
        let handle = Tickets::default();
        let (got, asked) = through(Vec::new(), || handle.list(filter.clone(), 50));
        assert!(asked.is_empty(), "the list asked the host: {asked:?}");
        assert!(refused_invalid(&got.expect_err("a mark of no word")), "list");
        let handle = Tickets::default();
        let (got, asked) = through(Vec::new(), || handle.recent(filter.clone(), 10));
        assert!(asked.is_empty(), "the recent read asked the host");
        assert!(refused_invalid(&got.expect_err("a mark of no word")), "recent");
        let handle = Tickets::default();
        let (got, asked) = through(Vec::new(), || handle.count(filter.clone()));
        assert!(asked.is_empty(), "the count asked the host");
        assert!(refused_invalid(&got.expect_err("a mark of no word")), "count");
        let handle = Tickets::default();
        let (got, asked) = through(Vec::new(), || handle.closed_since(filter, 1_795_165_200, 50));
        assert!(asked.is_empty(), "the closed read asked the host");
        assert!(refused_invalid(&got.expect_err("a mark of no word")), "closed-since");
    }
}

/// A target that is no number is the invalid word before any request:
/// the milestone word of the string and the number of the document
/// alike take digits alone.
#[test]
fn the_filtered_walks_refuse_a_target_of_no_number_before_any_request() {
    for word in ["", "7x", "-1", "1.5", "12345678901"] {
        let filter = walk_filter(None, Vec::new(), Vec::new(), None, Some(word.to_string()));
        let handle = Tickets::default();
        let (got, asked) = through(Vec::new(), || handle.list(filter.clone(), 50));
        assert!(asked.is_empty(), "{word:?}: the list asked the host");
        assert!(refused_invalid(&got.expect_err("no such target")), "list {word:?}");
        let handle = Tickets::default();
        let (got, asked) = through(Vec::new(), || handle.recent(filter.clone(), 10));
        assert!(asked.is_empty(), "{word:?}: the recent read asked the host");
        assert!(refused_invalid(&got.expect_err("no such target")), "recent {word:?}");
        let handle = Tickets::default();
        let (got, asked) = through(Vec::new(), || handle.count(filter.clone()));
        assert!(asked.is_empty(), "{word:?}: the count asked the host");
        assert!(refused_invalid(&got.expect_err("no such target")), "count {word:?}");
        let handle = Tickets::default();
        let (got, asked) =
            through(Vec::new(), || handle.closed_since(filter, 1_795_165_200, 50));
        assert!(asked.is_empty(), "{word:?}: the closed read asked the host");
        assert!(refused_invalid(&got.expect_err("no such target")), "closed-since {word:?}");
    }
}

/// Open tickets asked of the closed walk stay the invalid word before
/// any request: the walk lists closed tickets alone.
#[test]
fn the_closed_walk_refuses_open_tickets_before_any_request() {
    let handle = Tickets::default();
    let (got, asked) = through(Vec::new(), || {
        handle.closed_since(walk_filter(Some(true), Vec::new(), Vec::new(), None, None), 1_795_165_200, 50)
    });
    assert!(asked.is_empty(), "the closed read asked the host");
    assert!(refused_invalid(&got.expect_err("open of the closed read")));
}

/// The unknown kind asks no string the search could carry: the two
/// search reads answer the unsupported word before any request, and
/// the count is asked only where the string expresses the whole
/// filter. The list keeps a kind from every page and never refuses
/// one: what it cannot keep it answers as none.
#[test]
fn the_search_walks_refuse_a_kind_of_no_word_before_any_request() {
    let filter = walk_filter(None, Vec::new(), Vec::new(), Some(wit_site::Kind::Unknown), None);
    let handle = Tickets::default();
    let (got, asked) = through(Vec::new(), || handle.recent(filter.clone(), 10));
    assert!(asked.is_empty(), "the recent read asked the host");
    assert!(refused_unsupported(&got.unwrap_err()), "recent");
    let handle = Tickets::default();
    let (got, asked) = through(Vec::new(), || handle.count(filter));
    assert!(asked.is_empty(), "the count asked the host");
    assert!(refused_unsupported(&got.unwrap_err()), "count");
}

/// What the widened documents carry is now asked, not refused: the
/// list of two every-marks, an any-of several, a kind and a target
/// asks its one page and keeps what the filter takes; the recent read
/// of the same filter asks its first page and answers.
#[test]
fn the_filtered_walks_answer_what_the_documents_now_carry() {
    let page = json!({
        "data": { "repository": {
            "databaseId": 7,
            "issues": {
                "totalCount": 2,
                "pageInfo": { "hasNextPage": false, "endCursor": null },
                "nodes": [
                    {
                        "number": 21, "title": "One", "body": "text",
                        "state": "OPEN", "stateReason": "COMPLETED",
                        "url": "https://github.com/acme/widget/issues/21",
                        "createdAt": "2026-11-20T08:00:00Z",
                        "updatedAt": "2026-11-20T09:00:00Z",
                        "author": null,
                        "issueType": { "name": "Bug" },
                        "milestone": { "number": 3, "title": "the target" },
                        "labels": { "totalCount": 2, "nodes": [
                            { "name": "acme:triage", "id": "L-a" },
                            { "name": "acme:ready", "id": "L-b" },
                        ] },
                        "parent": null,
                    },
                    {
                        "number": 22, "title": "Two", "body": "text",
                        "state": "OPEN", "stateReason": "COMPLETED",
                        "url": "https://github.com/acme/widget/issues/22",
                        "createdAt": "2026-11-20T08:30:00Z",
                        "updatedAt": "2026-11-20T09:30:00Z",
                        "author": null,
                        "issueType": { "name": "Story" },
                        "milestone": { "number": 3, "title": "the target" },
                        "labels": { "totalCount": 1, "nodes": [
                            { "name": "acme:triage", "id": "L-a" },
                        ] },
                        "parent": null,
                    },
                ],
            },
        } },
    });
    let filter = walk_filter(
        Some(true),
        vec![
            wit_site::Mark::Project("acme:triage".to_string()),
            wit_site::Mark::Project("acme:ready".to_string()),
        ],
        vec![wit_site::Mark::Project("acme:triage".to_string())],
        Some(wit_site::Kind::Bug),
        Some("3".to_string()),
    );
    let handle = Tickets::default();
    let (got, asked) = through(
        vec![answered(200, &[], &page.to_string().into_bytes())],
        || handle.list(filter.clone(), 50),
    );
    let whole = got.expect("the list stands");
    assert_eq!(whole.len(), 1, "the one ticket carrying both marks and of the kind");
    assert_eq!(asked.len(), 1, "the whole list is one page");
}
