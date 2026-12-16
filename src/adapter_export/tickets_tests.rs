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
        // lists, the vocabulary, the search and the closers.
        ("tickets", "history", "IssueEvents"),
        ("tickets", "blockers", "IssueBlockers"),
        ("tickets", "parts", "IssueParts"),
        ("tickets", "recent", "SearchIssues"),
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
        ("tickets", "ticket-beside", "IssueFirst"),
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
