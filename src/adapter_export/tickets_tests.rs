use super::blueprints_tests::{delta_issue_node, delta_issues_page};
use super::tests::{
    answered, answering, behind, full_text, name_the_project, part, question, refused, sent,
    served_of, through,
};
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
        // The delta read, on the issues document of the three deltas.
        ("tickets", "delta", "DeltaIssuesCounted"),
        // The ticket realm: the history, the edits, the links, the
        // lists, the vocabulary, the search and the closers. The
        // window last of the history walks the last document under
        // its own mark, and the window last of the notes starts on
        // the page the issue's count gives.
        ("tickets", "history", "IssueEvents"),
        ("tickets", "history-last", "IssueEventsLast"),
        // The two that select a ticket's move into the project too.
        ("tickets", "history-moved", "IssueEventsMoved"),
        ("tickets", "history-last-moved", "IssueEventsLastMoved"),
        ("tickets", "blockers", "IssueBlockersCounted"),
        ("tickets", "parts", "IssuePartsCounted"),
        ("tickets", "recent", "SearchIssues"),
        // The walked pages the recent read rides, registered beside the
        // one page it starts on.
        ("tickets", "recent-pages", "SearchIssuesPage"),
        ("tickets", "search", "SearchIssues"),
        ("tickets", "closed-since", "ClosedSince"),
        // The marked twins of the two walked reads, registered beside
        // the plain documents each rides with its one label word.
        ("tickets", "closed-since-marked", "ClosedSinceMarked"),
        ("tickets", "kinds", "IssueTypes"),
        ("tickets", "marks", "LabelsWithIds"),
        ("tickets", "label-names", "LabelsWithIds"),
        ("tickets", "parts-since", "PartsSince"),
        ("tickets", "list", "IssueList"),
        ("tickets", "list-marked", "IssueListMarked"),
        ("tickets", "count", "SearchCount"),
        ("tickets", "several-with-closers", "IssuesWithClosers"),
        // The links of a change past the page its list gave, and the
        // changes of a ticket that its page did not give.
        ("tickets", "change-links", "ChangeCloses"),
        ("tickets", "open-pulls", "OpenPulls"),
        ("tickets", "ticket-closers", "TicketClosers"),
        ("tickets", "several", "IssuesWithClosers"),
        // What a number names, and what each of several numbers
        // names, the one aliased question of the shared number space.
        ("tickets", "what-is", "Items"),
        ("tickets", "what-are", "Items"),
        ("tickets", "ticket", "issues.get"),
        ("tickets", "notes-last", "issues.get"),
        ("tickets", "ticket-beside", "IssueFirstCounted"),
        ("tickets", "delta-page", "DeltaIssuesPageCounted"),
        // The one pages answer beside the digest: the beside and the
        // first history page, whole and last, the walk carrying the
        // mark on the walked document.
        ("tickets", "ticket-pages-whole", "IssueFirstWholeCounted"),
        ("tickets", "ticket-pages-last", "IssueFirstLastCounted"),
        ("tickets", "ticket-seen", "repos.get"),
        // The targets, and the change whole and its three lists.
        ("tickets", "targets", "tickets.targets"),
        // What one account opened since a time: the account read by
        // its stable id first, then the rest list with that account's
        // login as its creator (tehas-app/tehas-plugin-github#104).
        ("tickets", "filed-by-account", "identity.user_by_id"),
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
        // The edited marker of the marked search, vouched by the
        // editor the two documents name and the standing of an
        // account that is not ours (tehas-app/tehas-plugin-github#196).
        ("tickets", "find-marked-edit", "IssueText"),
        // The edits of one note: the single comment read the method
        // rides, and the by-number document the walk turns page by
        // page until the comment's database id answers it.
        ("tickets", "note-edits", "IssueCommentEdits"),
        ("tickets", "note-edits-page", "IssueCommentEditsPage"),
        ("tickets", "find-marked-note-edits", "IssueCommentEdits"),
        ("tickets", "note-edits-comment", "comments.get"),
        ("tickets", "find-marked-standing", "identity.permission"),
    ];
    let got = served_of("tickets");
    assert_eq!(got, want);
}

/// The day the filed-by laws stay inside: 2026-11-20T00:00:00Z.
const FILED_DAY: i64 = 1_795_132_800;
const FILED_SINCE: i64 = FILED_DAY + 3_600;
/// The account the list is asked for, by the id the world gives.
const FILED_ID: u64 = 583_231;
/// The login that account has now, which the list is asked under.
const FILED_LOGIN: &str = "octo-person";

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
        "user": {"login": FILED_LOGIN, "id": opened, "type": "User"},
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

/// The account answer of the laws' id: the login it has now, of the
/// type GitHub gives a person. The read asks it before the list,
/// whose `creator` filter takes the login and not the id
/// (tehas-app/tehas-plugin-github#104).
fn filed_account_ok() -> Result<Answer, Error> {
    filed_ok(
        serde_json::json!({ "id": FILED_ID, "login": FILED_LOGIN, "type": "User" })
            .to_string()
            .into_bytes(),
    )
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

/// The account is read by its id, then the list is asked once, with
/// that login under `creator` and the words that take every state
/// newest created first, and the answer comes oldest first: the pull
/// request left out, the older item where the read stops, each ticket
/// with its key, its title, the first line of its text and the page
/// the answer names.
#[test]
fn filed_by_asks_the_rest_list_by_the_accounts_login_and_answers_oldest_first() {
    let items = vec![
        filed_listed(12, FILED_SINCE + 30, FILED_ID, false),
        filed_listed(11, FILED_SINCE + 20, FILED_ID, true),
        filed_listed(10, FILED_SINCE, FILED_ID, false),
        filed_listed(9, FILED_SINCE - 1, FILED_ID, false),
    ];
    let (got, asked) = through(
        vec![filed_account_ok(), filed_ok(filed_page(&items))],
        || Tickets::default().filed_by(FILED_ID.to_string(), FILED_SINCE, 30),
    );
    assert_eq!(asked.len(), 2, "the account, then the list");
    let account = &asked[0];
    assert_eq!(account.origin, "api");
    assert_eq!(account.method, "GET");
    assert_eq!(account.path, "/user/{id}");
    assert_eq!(
        account.args,
        vec![("id".to_string(), FILED_ID.to_string())],
        "the id rides the route's one word"
    );
    let asked = &asked[1];
    assert_eq!(asked.origin, "api");
    assert_eq!(asked.method, "GET");
    assert_eq!(asked.path, "/repos/{owner}/{repo}/issues");
    assert!(asked.args.is_empty(), "owner and repo are the host's");
    assert_eq!(
        asked.query,
        vec![
            ("creator".to_string(), FILED_LOGIN.to_string()),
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
    let (got, asked) = through(
        vec![filed_account_ok(), filed_ok(filed_page(&items))],
        || handle.filed_by(FILED_ID.to_string(), FILED_SINCE, 2),
    );
    assert_eq!(asked.len(), 2, "the account and the page before the cut");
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
    let (got, asked) = through(
        vec![filed_account_ok(), filed_ok(filed_page(&items))],
        || handle.filed_by(FILED_ID.to_string(), FILED_SINCE, 30),
    );
    assert_eq!(asked.len(), 2);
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

/// The history of note 900 that says it was never edited: no last edit
/// and no version. Composed, not recorded at GitHub.
fn never_edited_note() -> Vec<u8> {
    edits_body(vec![note_node(900, None, None, Vec::new())], false, None)
}

/// The marker stands only in one of our notes: the hit is kept where
/// the note is by the component's own account and its edit history
/// says it was never edited; its equal stamps alone prove nothing
/// (tehas-app/tehas-plugin-github#320).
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
            answered(200, &[], &never_edited_note()),
        ],
        || Tickets::default().find_marked(marked_mark(), marked_kind(), marked_key(), None),
    );
    assert_eq!(
        asked.len(),
        4,
        "the list, the whole read, the notes, the note's history"
    );
    assert_eq!(
        asked[2].path,
        "/repos/{owner}/{repo}/issues/{number}/comments"
    );
    assert_eq!(asked[2].args, vec![("number".to_string(), "7".to_string())]);
    let got = got.expect("the note marks the ticket");
    assert_eq!(marked_keys(&got), ["7"]);
}

/// A note of ours whose two stamps are equal is no proof that it was
/// never edited: an edit in the second it was made leaves them equal
/// (tehas-app/tehas-plugin-github#320). Its edit history is asked, and an
/// edit of that second by an account below triage marks nothing. The
/// history is composed, not recorded at GitHub.
#[test]
fn find_marked_asks_the_history_of_a_note_whose_stamps_are_equal() {
    let at = "2026-11-20T00:10:00Z";
    let stranger = marked_person("octo-stranger", 888);
    let version = json!({"editedAt": at, "deletedAt": null, "diff": MARKED_WORDS,
        "editor": stranger});
    let (got, asked) = through(
        vec![
            answered(200, &[], &marked_page(&[marked_listed(7, false)])),
            answered(200, &[], &marked_issue(7, "Text of 7", 1, false, false)),
            answered(
                200,
                &[],
                &marked_page(&[marked_note(900, MARKED_WORDS, true, false)]),
            ),
            answered(
                200,
                &[],
                &edits_body(
                    vec![note_node(900, Some(at), Some(stranger), vec![version])],
                    false,
                    None,
                ),
            ),
            answered(200, &[], &standing_of(888, "read")),
        ],
        || Tickets::default().find_marked(marked_mark(), marked_kind(), marked_key(), None),
    );
    let got = got.expect("a stranger's edit in the note's own second marks nothing");
    assert!(
        got.is_empty(),
        "equal stamps are never the author's own: {got:?}"
    );
    assert_eq!(
        asked.len(),
        5,
        "the history and the editor's standing are asked"
    );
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

/// The editor a by-number document names: a person the site knows by
/// login and number.
fn marked_person(login: &str, id: u64) -> serde_json::Value {
    json!({"__typename": "User", "login": login, "databaseId": id})
}

/// The answer of the text document for the hit, the marker in its body:
/// the body moved at its time when `moved` and the account `editor` moved
/// it, or nothing moved when the body never did, the two words the site
/// gives together or not at all.
fn body_moved(moved: bool, editor: Option<serde_json::Value>) -> Vec<u8> {
    json!({
        "data": {
            "repository": {
                "issue": {
                    "number": 7,
                    "title": "Issue 7",
                    "body": MARKED_WORDS,
                    "lastEditedAt": if moved {
                        serde_json::json!("2026-11-20T00:05:00Z")
                    } else {
                        serde_json::Value::Null
                    },
                    "editor": editor.unwrap_or(serde_json::Value::Null),
                },
            },
        },
    })
    .to_string()
    .into_bytes()
}

/// Note 900 in the by-number document, last edited by `editor` to the text
/// its page gives.
fn moved_note(editor: serde_json::Value) -> serde_json::Value {
    let at = "2026-11-20T00:20:00Z";
    let version = json!({"editedAt": at, "deletedAt": null, "diff": MARKED_WORDS,
        "editor": editor});
    note_node(900, Some(at), Some(editor), vec![version])
}

/// The standing the permission read answers for the account `id`: the
/// site's own word for what the account may do of the six.
fn standing_of(id: u64, role: &str) -> Vec<u8> {
    json!({"user": {"id": id}, "role_name": role})
        .to_string()
        .into_bytes()
}

/// The standing the permission read answers for the account `id` of a
/// role name beyond the six the site defines, with the old word
/// `word` beside it: the two words a custom role's answer carries.
fn standing_said(id: u64, role: &str, word: &str) -> Vec<u8> {
    json!({"user": {"id": id}, "role_name": role, "permission": word})
        .to_string()
        .into_bytes()
}

/// The path the standing of an editor is asked of.
const STANDING_PATH: &str = "/repos/{owner}/{repo}/collaborators/{login}/permission";

/// An edited marker on the body still marks when the answer says the
/// body itself never moved: the issue moved for a label or a
/// milestone, and the document of the body answers no edit at all.
/// The notes are never asked; the search goes on to the next hit.
#[test]
fn find_marked_serves_a_body_marker_whose_body_the_answer_says_never_moved() {
    let (got, asked) = through(
        vec![
            answered(
                200,
                &[],
                &marked_page(&[marked_listed(7, false), marked_listed(4, false)]),
            ),
            answered(200, &[], &marked_issue(7, MARKED_WORDS, 0, true, true)),
            answered(200, &[], &body_moved(false, None)),
            answered(200, &[], &marked_issue(4, "Text of 4", 0, false, false)),
            answered(200, &[], &marked_page(&[])),
        ],
        || Tickets::default().find_marked(marked_mark(), marked_kind(), marked_key(), None),
    );
    assert_eq!(
        asked.len(),
        5,
        "the body document settles the hit, no note and no standing asked"
    );
    assert_eq!(asked[2].method, "POST");
    assert_eq!(asked[2].path, "/graphql");
    let body: serde_json::Value =
        serde_json::from_slice(asked[2].body.as_ref().expect("a persisted body")).expect("reads");
    assert_eq!(
        body,
        json!({"operation": "IssueText", "variables": {"number": "7"}}),
        "the body document carries the hit's own number alone"
    );
    let got = got.expect("the unmoved body marks");
    assert_eq!(
        marked_keys(&got),
        ["7"],
        "the unmoved body marks and the search goes on"
    );
}

/// Our own account edited the body and the marker stands: the edit is
/// one of ours and no standing is asked of it.
#[test]
fn find_marked_serves_a_body_marker_that_our_own_account_edited() {
    let (got, asked) = through(
        vec![
            answered(200, &[], &marked_page(&[marked_listed(7, false)])),
            answered(200, &[], &marked_issue(7, MARKED_WORDS, 0, true, true)),
            answered(
                200,
                &[],
                &body_moved(
                    true,
                    Some(json!({
                        "__typename": "Bot",
                        "login": "Tehas-Factory[bot]",
                        "databaseId": 42
                    })),
                ),
            ),
        ],
        || Tickets::default().find_marked(marked_mark(), marked_kind(), marked_key(), None),
    );
    assert_eq!(
        asked.len(),
        3,
        "our own editor marks with no standing asked"
    );
    assert!(
        !asked.iter().any(|a| a.path == STANDING_PATH),
        "the component never asks its own standing"
    );
    let got = got.expect("our edit marks");
    assert_eq!(marked_keys(&got), ["7"]);
}

/// A maintainer mending a filed report is the ordinary case: an
/// editor of another account with a standing of write marks the body,
/// the standing asked once by the editor's own login.
#[test]
fn find_marked_serves_a_body_marker_a_maintainer_edited() {
    let (got, asked) = through(
        vec![
            answered(200, &[], &marked_page(&[marked_listed(7, false)])),
            answered(200, &[], &marked_issue(7, MARKED_WORDS, 0, true, true)),
            answered(
                200,
                &[],
                &body_moved(true, Some(marked_person("octo-maint", 777))),
            ),
            answered(200, &[], &standing_of(777, "write")),
        ],
        || Tickets::default().find_marked(marked_mark(), marked_kind(), marked_key(), None),
    );
    assert_eq!(asked.len(), 4, "the standing is asked once");
    assert_eq!(
        asked[3].path, STANDING_PATH,
        "the standing is asked of the editor"
    );
    assert_eq!(
        asked[3].args,
        vec![("login".to_string(), "octo-maint".to_string())]
    );
    let got = got.expect("the maintainer edit marks");
    assert_eq!(marked_keys(&got), ["7"]);
}

/// A standing the site answers below triage is an answer: the body
/// does not mark, and the notes are read yet, for a stranger could
/// have planted the marker on the body and a genuine marker stands in
/// a note.
#[test]
fn find_marked_a_body_editor_below_triage_does_not_mark_and_the_notes_are_read_yet() {
    let (got, asked) = through(
        vec![
            answered(200, &[], &marked_page(&[marked_listed(7, false)])),
            answered(200, &[], &marked_issue(7, MARKED_WORDS, 1, true, true)),
            answered(
                200,
                &[],
                &body_moved(true, Some(marked_person("octo-stranger", 888))),
            ),
            answered(200, &[], &standing_of(888, "read")),
            answered(
                200,
                &[],
                &marked_page(&[marked_note(900, MARKED_WORDS, true, false)]),
            ),
            answered(200, &[], &never_edited_note()),
        ],
        || Tickets::default().find_marked(marked_mark(), marked_kind(), marked_key(), None),
    );
    assert_eq!(
        asked.len(),
        6,
        "the notes are read after the body refused to mark, and the note's history"
    );
    assert_eq!(
        asked[4].path,
        "/repos/{owner}/{repo}/issues/{number}/comments"
    );
    let got = got.expect("the note marks what the body could not");
    assert_eq!(marked_keys(&got), ["7"]);
}

/// The same settles a note: our own account edited the note holding
/// the marker, and no standing is asked.
#[test]
fn find_marked_serves_a_note_marker_that_our_own_account_edited() {
    let (got, asked) = through(
        vec![
            answered(200, &[], &marked_page(&[marked_listed(7, false)])),
            answered(200, &[], &marked_issue(7, "Text of 7", 1, false, false)),
            answered(
                200,
                &[],
                &marked_page(&[marked_note(900, MARKED_WORDS, true, true)]),
            ),
            answered(
                200,
                &[],
                &edits_body(
                    vec![moved_note(json!({
                        "__typename": "Bot",
                        "login": "Tehas-Factory[bot]",
                        "databaseId": 42
                    }))],
                    false,
                    None,
                ),
            ),
        ],
        || Tickets::default().find_marked(marked_mark(), marked_kind(), marked_key(), None),
    );
    assert_eq!(
        asked.len(),
        4,
        "the document settles the note, no standing asked"
    );
    assert!(
        !asked.iter().any(|a| a.path == STANDING_PATH),
        "our own editor is asked no standing"
    );
    let got = got.expect("our edited note marks");
    assert_eq!(marked_keys(&got), ["7"]);
}

/// A note edited by a maintainer marks with the standing asked once.
#[test]
fn find_marked_serves_a_note_marker_a_triage_account_edited() {
    let (got, asked) = through(
        vec![
            answered(200, &[], &marked_page(&[marked_listed(7, false)])),
            answered(200, &[], &marked_issue(7, "Text of 7", 1, false, false)),
            answered(
                200,
                &[],
                &marked_page(&[marked_note(900, MARKED_WORDS, true, true)]),
            ),
            answered(
                200,
                &[],
                &edits_body(
                    vec![moved_note(marked_person("octo-tri", 999))],
                    false,
                    None,
                ),
            ),
            answered(200, &[], &standing_of(999, "triage")),
        ],
        || Tickets::default().find_marked(marked_mark(), marked_kind(), marked_key(), None),
    );
    assert_eq!(
        asked.len(),
        5,
        "the standing of the note's editor is asked once"
    );
    assert_eq!(
        asked[4].args,
        vec![("login".to_string(), "octo-tri".to_string())]
    );
    let got = got.expect("triage may save an issue");
    assert_eq!(marked_keys(&got), ["7"]);
}

/// A standing the site answers below triage marks nothing and the
/// search goes on over the rest of the page: a stranger could have
/// planted the note.
#[test]
fn find_marked_leaves_a_note_marker_a_stranger_edited_and_goes_on() {
    let (got, asked) = through(
        vec![
            answered(200, &[], &marked_page(&[marked_listed(7, false)])),
            answered(200, &[], &marked_issue(7, "Text of 7", 1, false, false)),
            answered(
                200,
                &[],
                &marked_page(&[marked_note(900, MARKED_WORDS, true, true)]),
            ),
            answered(
                200,
                &[],
                &edits_body(
                    vec![moved_note(marked_person("octo-stranger", 888))],
                    false,
                    None,
                ),
            ),
            answered(200, &[], &standing_of(888, "read")),
        ],
        || Tickets::default().find_marked(marked_mark(), marked_kind(), marked_key(), None),
    );
    assert_eq!(
        asked.len(),
        5,
        "the answered none is an answer and the page needs no second ask"
    );
    let got = got.expect("a stranger's edit marks nothing");
    assert!(got.is_empty(), "{got:?}");
}

/// Nothing known of the editor refuses the whole call, never a short
/// list: an edited body whose editor the site no longer names is the
/// site's ghost, of no number to ask by. The next hit of the list is
/// never read.
#[test]
fn find_marked_refuses_the_whole_call_when_an_edited_body_names_no_editor() {
    let handle = Tickets::default();
    let (got, asked) = through(
        vec![
            answered(
                200,
                &[],
                &marked_page(&[marked_listed(7, false), marked_listed(4, false)]),
            ),
            answered(200, &[], &marked_issue(7, MARKED_WORDS, 0, true, true)),
            answered(
                200,
                &[],
                &body_moved(
                    true,
                    Some(json!({"__typename": "User", "login": "ghost-deleted"})),
                ),
            ),
        ],
        || handle.find_marked(marked_mark(), marked_kind(), marked_key(), None),
    );
    assert_eq!(
        asked.len(),
        3,
        "the refusal is taken before any further ask"
    );
    let outcome = got.expect_err("an editor of no number is no answer");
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
}

/// A page of notes says the note was edited and the document's pages
/// end without ever answering that comment's own number: nothing
/// known, the whole call refuses, never a short list.
#[test]
fn find_marked_refuses_the_whole_call_when_the_note_pages_end_without_the_answer() {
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
            answered(
                200,
                &[],
                &edits_body(
                    vec![note_node(
                        901,
                        Some("2026-11-20T00:20:00Z"),
                        Some(marked_person("octo-x", 1)),
                        vec![],
                    )],
                    false,
                    None,
                ),
            ),
        ],
        || handle.find_marked(marked_mark(), marked_kind(), marked_key(), None),
    );
    assert_eq!(asked.len(), 4, "the second hit is never read");
    let outcome = got.expect_err("the pages gave no answer");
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

/// A note editor the document names with no number is an editor no
/// standing can be asked of: nothing known, the whole call refuses.
#[test]
fn find_marked_refuses_the_whole_call_on_a_note_editor_of_no_id() {
    let handle = Tickets::default();
    let (got, asked) = through(
        vec![
            answered(200, &[], &marked_page(&[marked_listed(7, false)])),
            answered(200, &[], &marked_issue(7, "Text of 7", 1, false, false)),
            answered(
                200,
                &[],
                &marked_page(&[marked_note(900, MARKED_WORDS, true, true)]),
            ),
            answered(
                200,
                &[],
                &edits_body(
                    vec![moved_note(
                        json!({"__typename": "User", "login": "octo-nameless"}),
                    )],
                    false,
                    None,
                ),
            ),
        ],
        || handle.find_marked(marked_mark(), marked_kind(), marked_key(), None),
    );
    assert_eq!(asked.len(), 4, "no standing is asked of a nameless editor");
    let outcome = got.expect_err("an editor of no number is no answer");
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

/// A standing question that gives no answer is nothing known: the
/// whole call refuses, never a short list, the caller not to take not
/// knowing for not there.
#[test]
fn find_marked_refuses_the_whole_call_when_the_standing_question_gives_no_answer() {
    let handle = Tickets::default();
    let (got, asked) = through(
        vec![
            answered(200, &[], &marked_page(&[marked_listed(7, false)])),
            answered(200, &[], &marked_issue(7, MARKED_WORDS, 0, true, true)),
            answered(
                200,
                &[],
                &body_moved(true, Some(marked_person("octo-maint", 777))),
            ),
            answered(200, &[], b"{}"),
        ],
        || handle.find_marked(marked_mark(), marked_kind(), marked_key(), None),
    );
    assert_eq!(asked.len(), 4, "the failed standing is the last ask");
    let outcome = got.expect_err("the standing was never answered");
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

/// A bot of the site as the last editor counts, ours or another,
/// with no standing asked: nobody edits the text of our bot but an
/// account with write on the project or an App the project gave write
/// on issues, and the standing of a bot protects nothing while its
/// login folds without the bracketed bot word, so a permission ask
/// would go to the wrong name (the ruled turn of
/// tehas-app/tehas-plugin-github#196).
#[test]
fn find_marked_counts_a_foreign_bot_that_edited_body_and_note() {
    let bot = || {
        json!({
            "__typename": "Bot",
            "login": "other-robot[bot]",
            "databaseId": 1234,
        })
    };
    let (got, asked) = through(
        vec![
            answered(200, &[], &marked_page(&[marked_listed(7, false)])),
            answered(200, &[], &marked_issue(7, MARKED_WORDS, 0, true, true)),
            answered(200, &[], &body_moved(true, Some(bot()))),
        ],
        || Tickets::default().find_marked(marked_mark(), marked_kind(), marked_key(), None),
    );
    assert_eq!(asked.len(), 3, "the body bot is asked no standing");
    assert!(
        !asked.iter().any(|a| a.path == STANDING_PATH),
        "the standing of a bot protects nothing"
    );
    let got = got.expect("the foreign bot's body edit marks");
    assert_eq!(marked_keys(&got), ["7"]);

    let (got, asked) = through(
        vec![
            answered(200, &[], &marked_page(&[marked_listed(7, false)])),
            answered(200, &[], &marked_issue(7, "Text of 7", 1, false, false)),
            answered(
                200,
                &[],
                &marked_page(&[marked_note(900, MARKED_WORDS, true, true)]),
            ),
            answered(200, &[], &edits_body(vec![moved_note(bot())], false, None)),
        ],
        || Tickets::default().find_marked(marked_mark(), marked_kind(), marked_key(), None),
    );
    assert_eq!(asked.len(), 4, "the note bot is asked no standing");
    assert!(
        !asked.iter().any(|a| a.path == STANDING_PATH),
        "the folded login would ask the wrong name"
    );
    let got = got.expect("the foreign bot's note edit marks");
    assert_eq!(marked_keys(&got), ["7"]);
}

/// An edit with no editor named is judged on the note this search
/// asks and on no other: the ghost of a deleted account on our own
/// note refuses the whole call, the same on another note means
/// nothing and the search reads on (the ruling
/// tehas-app/tehas-plugin-github#196, against the whole page going
/// inconsistent for a stranger's note).
#[test]
fn find_marked_judges_the_edit_without_an_editor_only_on_its_own_note() {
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
            answered(
                200,
                &[],
                &edits_body(vec![moved_note(json!(null))], false, None),
            ),
        ],
        || handle.find_marked(marked_mark(), marked_kind(), marked_key(), None),
    );
    assert_eq!(asked.len(), 4, "the second hit is never read");
    let outcome = got.expect_err("our own note edited by no one is no answer");
    assert!(
        matches!(
            outcome,
            wit_site::Outcome::Refused(world::Refusal::Unsupported)
        ),
        "{outcome:?}"
    );
    assert_eq!(
        handle.take_reports().len(),
        1,
        "the refusal is recorded once"
    );

    let (got, asked) = through(
        vec![
            answered(200, &[], &marked_page(&[marked_listed(7, false)])),
            answered(200, &[], &marked_issue(7, "Text of 7", 1, false, false)),
            answered(
                200,
                &[],
                &marked_page(&[marked_note(900, MARKED_WORDS, true, true)]),
            ),
            answered(
                200,
                &[],
                &edits_body(
                    vec![
                        note_node(901, Some("2026-11-20T00:15:00Z"), None, vec![]),
                        moved_note(marked_person("octo-tri", 999)),
                    ],
                    false,
                    None,
                ),
            ),
            answered(200, &[], &standing_of(999, "triage")),
        ],
        || Tickets::default().find_marked(marked_mark(), marked_kind(), marked_key(), None),
    );
    assert_eq!(
        asked.len(),
        5,
        "the stranger's ghost note spoiled nothing and the search read on"
    );
    let got = got.expect("the asked note still marks");
    assert_eq!(marked_keys(&got), ["7"]);
}

/// A role name beyond the six the site defines is read by its old
/// word for the marker (the ruling tehas-app/tehas-plugin-github#196,
/// the dispatcher's `read_permission` untouched): `write` beside a
/// custom name counts, `read` beside one leaves the standing not
/// known and refuses the whole search.
#[test]
fn find_marked_reads_a_custom_role_by_its_old_word() {
    let (got, asked) = through(
        vec![
            answered(200, &[], &marked_page(&[marked_listed(7, false)])),
            answered(200, &[], &marked_issue(7, MARKED_WORDS, 0, true, true)),
            answered(
                200,
                &[],
                &body_moved(true, Some(marked_person("octo-maint", 777))),
            ),
            answered(200, &[], &standing_said(777, "Release manager", "write")),
        ],
        || Tickets::default().find_marked(marked_mark(), marked_kind(), marked_key(), None),
    );
    assert_eq!(asked.len(), 4, "the custom role is asked like any role");
    let got = got.expect("write beside a custom name counts");
    assert_eq!(marked_keys(&got), ["7"]);

    let handle = Tickets::default();
    let (got, asked) = through(
        vec![
            answered(
                200,
                &[],
                &marked_page(&[marked_listed(7, false), marked_listed(4, false)]),
            ),
            answered(200, &[], &marked_issue(7, MARKED_WORDS, 0, true, true)),
            answered(
                200,
                &[],
                &body_moved(true, Some(marked_person("octo-maint", 777))),
            ),
            answered(200, &[], &standing_said(777, "Release manager", "read")),
        ],
        || handle.find_marked(marked_mark(), marked_kind(), marked_key(), None),
    );
    assert_eq!(
        asked.len(),
        4,
        "the unknown standing refuses before the next hit"
    );
    let outcome = got.expect_err("read beside a custom name is not known");
    assert!(
        matches!(
            outcome,
            wit_site::Outcome::Refused(world::Refusal::Unsupported)
        ),
        "{outcome:?}"
    );
    assert_eq!(
        handle.take_reports().len(),
        1,
        "the refusal is recorded once"
    );
}

/// A question that ends NotFound is no answer either, of the two edit
/// documents and of the standing alike: the whole search refuses,
/// never `NotFound` to the caller, who may read it as "there is
/// none" (the ruling tehas-app/tehas-plugin-github#196).
#[test]
fn find_marked_refuses_the_whole_call_when_an_edit_or_standing_ask_ends_not_found() {
    let not_found = || answered(404, &[], b"{\"message\":\"Not Found\"}");
    let handle = Tickets::default();
    let (got, asked) = through(
        vec![
            answered(
                200,
                &[],
                &marked_page(&[marked_listed(7, false), marked_listed(4, false)]),
            ),
            answered(200, &[], &marked_issue(7, MARKED_WORDS, 0, true, true)),
            not_found(),
        ],
        || handle.find_marked(marked_mark(), marked_kind(), marked_key(), None),
    );
    assert_eq!(asked.len(), 3, "the body document is the last ask");
    let outcome = got.expect_err("the body edit was not found, which is no answer");
    assert!(
        matches!(
            outcome,
            wit_site::Outcome::Refused(world::Refusal::Unsupported)
        ),
        "{outcome:?} must be a refusal, never NotFound"
    );
    assert_eq!(
        handle.take_reports().len(),
        1,
        "the refusal is recorded once"
    );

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
            not_found(),
        ],
        || handle.find_marked(marked_mark(), marked_kind(), marked_key(), None),
    );
    assert_eq!(asked.len(), 4, "the note document is the last ask");
    let outcome = got.expect_err("the note edit was not found, which is no answer");
    assert!(
        matches!(
            outcome,
            wit_site::Outcome::Refused(world::Refusal::Unsupported)
        ),
        "{outcome:?} must be a refusal, never NotFound"
    );
    assert_eq!(
        handle.take_reports().len(),
        1,
        "the refusal is recorded once"
    );

    let handle = Tickets::default();
    let (got, asked) = through(
        vec![
            answered(
                200,
                &[],
                &marked_page(&[marked_listed(7, false), marked_listed(4, false)]),
            ),
            answered(200, &[], &marked_issue(7, MARKED_WORDS, 0, true, true)),
            answered(
                200,
                &[],
                &body_moved(true, Some(marked_person("octo-maint", 777))),
            ),
            not_found(),
        ],
        || handle.find_marked(marked_mark(), marked_kind(), marked_key(), None),
    );
    assert_eq!(asked.len(), 4, "the second hit is never read");
    let outcome = got.expect_err("the standing was not found, which is no answer");
    assert!(
        matches!(
            outcome,
            wit_site::Outcome::Refused(world::Refusal::Unsupported)
        ),
        "{outcome:?} must be a refusal, never NotFound"
    );
    assert_eq!(
        handle.take_reports().len(),
        1,
        "the refusal is recorded once"
    );
}

/// The custom role answer is held to the id first, on every branch:
/// an answer naming another account, of a custom role with the old
/// word for write beside it, refuses the search, the login of the
/// editor having come to belong elsewhere (the ruling
/// tehas-app/tehas-plugin-github#196).
#[test]
fn find_marked_refuses_the_whole_call_on_a_custom_role_answer_of_another_account() {
    let handle = Tickets::default();
    let (got, asked) = through(
        vec![
            answered(
                200,
                &[],
                &marked_page(&[marked_listed(7, false), marked_listed(4, false)]),
            ),
            answered(200, &[], &marked_issue(7, MARKED_WORDS, 0, true, true)),
            answered(
                200,
                &[],
                &body_moved(true, Some(marked_person("octo-maint", 777))),
            ),
            answered(200, &[], &standing_said(888, "Release manager", "write")),
        ],
        || handle.find_marked(marked_mark(), marked_kind(), marked_key(), None),
    );
    assert_eq!(asked.len(), 4, "the second hit is never read");
    let outcome = got.expect_err("the answer named another account");
    assert!(
        matches!(
            outcome,
            wit_site::Outcome::Refused(world::Refusal::Unsupported)
        ),
        "{outcome:?}"
    );
    assert_eq!(
        handle.take_reports().len(),
        1,
        "the refusal is recorded once"
    );
}

/// Our own note settled by the page of edits the walk reached only on
/// its second page: the walk carries the mark the first page gave,
/// the author's own edit marks with no standing asked.
#[test]
fn find_marked_vouches_our_note_found_on_the_second_page_of_edits() {
    let (got, asked) = through(
        vec![
            answered(200, &[], &marked_page(&[marked_listed(7, false)])),
            answered(200, &[], &marked_issue(7, "Text of 7", 1, false, false)),
            answered(
                200,
                &[],
                &marked_page(&[marked_note(900, MARKED_WORDS, true, true)]),
            ),
            answered(
                200,
                &[],
                &edits_body(
                    vec![note_node(
                        555,
                        Some("2026-11-20T00:12:00Z"),
                        Some(marked_person("octo-x", 12)),
                        vec![],
                    )],
                    true,
                    Some("c1"),
                ),
            ),
            answered(
                200,
                &[],
                &edits_body(
                    vec![moved_note(json!({
                        "__typename": "Bot",
                        "login": "Tehas-Factory[bot]",
                        "databaseId": 42
                    }))],
                    false,
                    None,
                ),
            ),
        ],
        || Tickets::default().find_marked(marked_mark(), marked_kind(), marked_key(), None),
    );
    assert_eq!(
        asked.len(),
        5,
        "the walk carries the mark to the second page"
    );
    let body: serde_json::Value =
        serde_json::from_slice(asked[4].body.as_ref().expect("a persisted body")).expect("reads");
    assert_eq!(
        body["variables"]["cursor"], "c1",
        "the second ask carries the mark the first page gave"
    );
    assert!(
        !asked.iter().any(|a| a.path == STANDING_PATH),
        "the author's own edit is asked no standing"
    );
    let got = got.expect("our note on the second page marks");
    assert_eq!(marked_keys(&got), ["7"]);
}

/// The standing of an editor that is not ours is asked once per
/// account within one search: one hit whose body and note were both
/// moved by the same account costs one permission read, the second
/// document served from the cache, and below triage neither marks
/// (the marker of the question stands on this one hit: two hits of
/// one asked marker the site's own blueprint word forbids).
#[test]
fn find_marked_asks_one_standing_for_an_account_that_edits_body_and_note() {
    let (got, asked) = through(
        vec![
            answered(200, &[], &marked_page(&[marked_listed(7, false)])),
            answered(200, &[], &marked_issue(7, MARKED_WORDS, 1, true, true)),
            answered(
                200,
                &[],
                &body_moved(true, Some(marked_person("octo-maint", 777))),
            ),
            answered(200, &[], &standing_of(777, "read")),
            answered(
                200,
                &[],
                &marked_page(&[marked_note(900, MARKED_WORDS, true, true)]),
            ),
            answered(
                200,
                &[],
                &edits_body(
                    vec![moved_note(marked_person("octo-maint", 777))],
                    false,
                    None,
                ),
            ),
        ],
        || Tickets::default().find_marked(marked_mark(), marked_kind(), marked_key(), None),
    );
    assert_eq!(asked.len(), 6, "both documents were asked");
    let standings: Vec<_> = asked.iter().filter(|a| a.path == STANDING_PATH).collect();
    assert_eq!(
        standings.len(),
        1,
        "the account behind both documents is asked once"
    );
    let got = got.expect("the search reads on");
    assert!(got.is_empty(), "below triage neither marks: {got:?}");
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
            wit_site::Mark::Project("x".repeat(51)),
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

/// The version that wrote the words [`note_answer`] gives, by [`note_editor`].
fn own_version(at: &str) -> serde_json::Value {
    json!({"editedAt": at, "deletedAt": null, "diff": "Edited after thinking.",
        "editor": note_editor()})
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
fn edits_body(nodes: Vec<serde_json::Value>, more: bool, cursor: Option<&str>) -> Vec<u8> {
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
    assert_eq!(asked[0].path, "/repos/{owner}/{repo}/issues/comments/{id}");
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
        .map(|i| {
            note_version(
                &format!("2026-11-20T00:{:02}:{:02}Z", i / 60, i % 60),
                "octo-dev",
            )
        })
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
        matches!(outcome, wit_site::Outcome::Unread(world::Unread::Malformed)),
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
                        vec![own_version("2026-11-20T11:30:00Z")],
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
    assert_eq!(
        asked.len(),
        2,
        "one question an edited item, none a plain one"
    );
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
    let editor = took.items[0]
        .editor
        .as_ref()
        .expect("the edited note names its editor");
    assert_eq!(editor.login, "tehas-bot");
    assert_eq!(editor.id.as_deref(), Some("9"));
    assert!(
        took.items[1].editor.is_none(),
        "the plain note answers unedited"
    );
    assert_eq!(took.items[1].edited, Some(1_795_169_400));
}

/// A marked note whose two REST stamps are equal still has its edit
/// history asked. An edit in that same second is told with its editor,
/// not as the note's author (tehas-app/tehas-plugin-github#320).
#[test]
fn notes_ask_the_history_of_a_marked_note_with_equal_stamps() {
    let at = "2026-11-20T00:10:00Z";
    let editor = marked_person("octo-stranger", 888);
    let version = json!({"editedAt": at, "deletedAt": null, "diff": MARKED_WORDS,
        "editor": editor.clone()});
    let (got, asked) = through(
        vec![
            answered(
                200,
                &[],
                &marked_page(&[marked_note(NOTE, MARKED_WORDS, false, false)]),
            ),
            answered(
                200,
                &[],
                &edits_body(
                    vec![note_node(NOTE, Some(at), Some(editor), vec![version])],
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
    assert_eq!(asked.len(), 2, "the marked note's history is asked");
    let took = got.expect("the marked note's edit");
    let item = &took.items[0];
    assert_eq!(
        item.editor.as_ref().map(|editor| editor.login.as_str()),
        Some("octo-stranger")
    );
    assert_eq!(item.edited, crate::reads_rest::epoch(at));
}

/// A marked note with equal stamps and no edit in its history is really
/// unedited. The history clears the provisional edited stamp; its marker
/// stays with the text (tehas-app/tehas-plugin-github#320).
#[test]
fn notes_leave_a_marked_note_without_an_edit_unedited() {
    let (got, asked) = through(
        vec![
            answered(
                200,
                &[],
                &marked_page(&[marked_note(NOTE, MARKED_WORDS, false, false)]),
            ),
            answered(
                200,
                &[],
                &edits_body(vec![note_node(NOTE, None, None, Vec::new())], false, None),
            ),
        ],
        || {
            Tickets::default().notes(
                wit_site::TicketKey::Number(NOTE_ISSUE.to_string()),
                wit_site::Window::Whole(10),
            )
        },
    );
    assert_eq!(asked.len(), 2, "the marked note's history is asked");
    let took = got.expect("the unedited marked note");
    let item = &took.items[0];
    assert!(item.editor.is_none());
    assert!(item.edited.is_none(), "the history says never edited");
    assert!(!item.markers.is_empty(), "an unedited marker stays");
}

/// Where the history names no editor, the text may be read but its markers
/// may not be trusted. The note is given without its markers
/// (tehas-app/tehas-plugin-github#320).
#[test]
fn notes_strip_markers_of_a_marked_note_with_no_named_editor() {
    let at = "2026-11-20T00:10:00Z";
    let version = json!({"editedAt": at, "deletedAt": null, "diff": MARKED_WORDS,
        "editor": null});
    let (got, asked) = through(
        vec![
            answered(
                200,
                &[],
                &marked_page(&[marked_note(NOTE, MARKED_WORDS, false, false)]),
            ),
            answered(
                200,
                &[],
                &edits_body(
                    vec![note_node(NOTE, Some(at), None, vec![version])],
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
    assert_eq!(asked.len(), 2, "the marked note's history is asked");
    let took = got.expect("the text without its markers");
    let item = &took.items[0];
    assert!(item.markers.is_empty(), "no editor vouches for a marker");
    assert!(
        item.editor
            .as_ref()
            .is_none_or(|editor| editor.id.is_none()),
        "no numbered editor is named"
    );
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
fn walked_page(
    no: u64,
    earlier: bool,
    cursor: Option<&str>,
    nodes: Vec<serde_json::Value>,
) -> Vec<u8> {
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

/// The body the walk sends: the document by name, the issue's number, and
/// the mark of the page it rides, none on the first.
fn walked_wanted(variables: serde_json::Value) -> serde_json::Value {
    json!({"operation": "IssueEventsLast", "variables": variables})
}

/// The window last of the history walks the last document back from
/// the newest: the first page asks with the issue's number, the second
/// carries the mark the first answered beside it, the pages join oldest first,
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
        vec![answered(200, &[], &page_one), answered(200, &[], &page_two)],
        || {
            Tickets::default().history(
                wit_site::TicketKey::Number(NOTE_ISSUE.to_string()),
                wit_site::Window::Last(3),
                None,
            )
        },
    );
    assert_eq!(
        asked.len(),
        2,
        "the walk turns the two pages the history holds"
    );
    let first: serde_json::Value =
        serde_json::from_slice(asked[0].body.as_ref().expect("a persisted body"))
            .expect("the body reads");
    assert_eq!(
        first,
        walked_wanted(json!({"number": "7"})),
        "the first page asks the walked document with the number alone"
    );
    let second: serde_json::Value =
        serde_json::from_slice(asked[1].body.as_ref().expect("a persisted body"))
            .expect("the body reads");
    assert_eq!(
        second,
        walked_wanted(json!({"number": "7", "cursor": "Y3Vyc29yLXAx"})),
        "the continued page names the mark beside the number"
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

/// The window last stands behind the gate of its own method: the entry
/// takes both pages of the walk, the number given on each of them, and
/// the read answers the history they hold.
#[test]
fn the_history_last_window_stands_behind_its_own_gate() {
    let page = |mark: Option<&str>, id: &str, at: &str| {
        let node = walked_node("ReopenedEvent", id, at, json!({}));
        answered(
            200,
            &[],
            &walked_page(NOTE_ISSUE, mark.is_some(), mark, vec![node]),
        )
    };
    let (got, asked) = behind(
        "tickets.history",
        vec![
            page(Some("Y3Vyc29yLXAx"), "TE_B", "2026-11-20T11:00:00Z"),
            page(None, "TE_A", "2026-11-20T10:00:00Z"),
        ],
        || {
            Tickets::default().history(
                wit_site::TicketKey::Number(NOTE_ISSUE.to_string()),
                wit_site::Window::Last(5),
                None,
            )
        },
    );
    let took = got.expect("the gate takes every page of the walk");
    assert_eq!(took.items.len(), 2, "both pages are read");
    assert!(!took.more, "the walk met the history's beginning");
    for request in &asked {
        let body: serde_json::Value =
            serde_json::from_slice(request.body.as_ref().expect("a persisted body"))
                .expect("the body reads");
        assert_eq!(
            body["variables"]["number"],
            NOTE_ISSUE.to_string(),
            "every page gives the issue's number"
        );
    }
    assert_eq!(asked.len(), 2, "one ask a page");
}

/// The ticket read with a window of history walks on from its first page
/// by the same document, so it stands behind the gate of its own method
/// too.
#[test]
fn the_ticket_with_a_window_of_history_stands_behind_its_own_gate() {
    let mut first: serde_json::Value = serde_json::from_slice(include_bytes!(
        "../../tests/recorded/counted/reads_issue/issue-first-20.json"
    ))
    .expect("the recording reads");
    let node = |id: &str, at: &str| walked_node("ReopenedEvent", id, at, json!({}));
    first["data"]["repository"]["issue"]["events"] = json!({
        "pageInfo": {"hasPreviousPage": true, "startCursor": "Y3Vyc29yLWYx"},
        "nodes": [node("TE_1", "2026-11-20T11:00:00Z")],
    });
    let older = walked_page(20, false, None, vec![node("TE_0", "2026-11-20T09:00:00Z")]);
    let (got, asked) = behind(
        "tickets.ticket",
        vec![
            answered(200, &[], &marked_issue(20, "Text of 20", 3, false, false)),
            answered(200, &[], first.to_string().as_bytes()),
            answered(200, &[], &older),
        ],
        || {
            Tickets::default().ticket(
                wit_site::TicketKey::Number("20".to_string()),
                wit_site::Depth::Cut(world::DepthCut { notes: 0 }),
                Some(wit_site::Window::Last(3)),
            )
        },
    );
    let ticket = got.expect("the gate takes the walk on from the first page");
    assert_eq!(ticket.history.items.len(), 2, "both pages are read");
    let raw = ticket.raw.expect("the text whole beside the cut one");
    assert!(raw.contains("Text of 20"), "{raw}");
    assert_eq!(
        asked.len(),
        3,
        "the issue, its first page and the older one"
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
    let (got, asked) = through(vec![answered(200, &[], &page)], || {
        Tickets::default().history(
            wit_site::TicketKey::Number(NOTE_ISSUE.to_string()),
            wit_site::Window::Last(2),
            None,
        )
    });
    assert_eq!(
        asked.len(),
        1,
        "the overshoot ends the walk on the first page"
    );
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
        vec![answered(200, &[], &page), answered(200, &[], &page_two)],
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
    assert_eq!(
        asked[0].query,
        Vec::new(),
        "the count read asks no page words"
    );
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
        vec![answered(
            200,
            &[],
            &marked_issue(7, "Text of 7", 3, false, false),
        )],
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
        "../../tests/recorded/counted/reads_issue/issue-first-20.json"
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
        json!({"operation": "IssueFirstLastCounted", "variables": {}}),
        "the last window asks the back document with no word of its own"
    );
    let on: serde_json::Value =
        serde_json::from_slice(asked[2].body.as_ref().expect("a persisted body"))
            .expect("the body reads");
    assert_eq!(
        on,
        json!({"operation": "IssueEventsLast",
            "variables": {"number": "20", "cursor": "Y3Vyc29yLWYx"}}),
        "the walk carries the first page's mark beside the number"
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

/// The ticket with the whole window reads the history on from the page
/// beside its digest, on the history's own document, to its end; more
/// events than the window holds are the cut.
#[test]
fn the_ticket_with_the_whole_window_reads_its_history_to_the_end() {
    let event = |id: &str, at: &str| walked_node("ReopenedEvent", id, at, json!({}));
    let page = |more: bool, nodes: Vec<serde_json::Value>| {
        json!({
            "pageInfo": {"hasNextPage": more, "endCursor": "Y3Vyc29yLWYx"},
            "nodes": nodes,
        })
    };
    let mut first: serde_json::Value = serde_json::from_slice(include_bytes!(
        "../../tests/recorded/counted/reads_issue/issue-first-20.json"
    ))
    .expect("the recording reads");
    first["data"]["repository"]["issue"]["events"] =
        page(true, vec![event("TE_0", "2026-11-20T09:00:00Z")]);
    let on = json!({"data": {"repository": {"databaseId": 7001, "issue": {
        "number": 20, "milestone": null,
        "events": page(false, vec![event("TE_1", "2026-11-20T10:00:00Z")]),
    }}}});
    let read = |bound: u32| {
        through(
            vec![
                answered(200, &[], &marked_issue(20, "Text of 20", 3, false, false)),
                answered(200, &[], first.to_string().as_bytes()),
                answered(200, &[], on.to_string().as_bytes()),
            ],
            || {
                Tickets::default().ticket(
                    wit_site::TicketKey::Number("20".to_string()),
                    wit_site::Depth::Cut(world::DepthCut { notes: 0 }),
                    Some(wit_site::Window::Whole(bound)),
                )
            },
        )
    };
    let (got, asked) = read(2);
    let history = got.expect("the ticket with its whole history").history;
    assert!(!history.more);
    assert_eq!(
        history
            .items
            .iter()
            .map(|event| event.event_id.as_deref())
            .collect::<Vec<_>>(),
        [Some("TE_0"), Some("TE_1")]
    );
    let question: serde_json::Value =
        serde_json::from_slice(asked[2].body.as_ref().expect("a persisted body"))
            .expect("the body reads");
    assert_eq!(
        question,
        json!({"operation": "IssueEvents", "variables": {"cursor": "Y3Vyc29yLWYx"}})
    );
    let (got, _) = read(1);
    assert!(matches!(
        got.expect_err("two events past a window of one"),
        wit_site::Outcome::Unread(world::Unread::Cut)
    ));
}

// ---------------------------------------------- the site's own answers
//
// The five answers of the site answer from the text, the named
// instance and this copy's own tables, each whole and with no request:
// no number, name, page or address is made at this seam, and where the
// text or the naming says nothing the answer keeps its safe word. The
// four fields onto the reads keep the shapes the interface pass gave
// them, below.

/// The host names the instance whose project the site's short forms
/// and pages stand on; the first naming on a thread is the one that
/// holds.
fn name_the_instance(owner: &str, name: &str) {
    <Site as wit_site::Guest>::configure_instance(wit_site::InstanceWords {
        owner: owner.to_string(),
        name: name.to_string(),
    });
}

/// One account of the site: its login, and the stable id where the
/// site gives one.
fn site_account(login: &str, id: Option<&str>) -> wit_site::Account {
    wit_site::Account {
        realm: world::Realm::Tickets,
        login: login.to_string(),
        id: id.map(str::to_string),
        kind: world::AccountKind::Person,
    }
}

/// The named instance answers its five words: the items the text
/// names, in the order they stand, each with its page and byte range,
/// the project the site's remote spells, the project's own page, the
/// marker held and the text without one clean, and the noreply address
/// the site gives its accounts. None of the five asks the host: the
/// answers come from the text, the naming and the tables alone.
#[test]
fn the_site_answers_answer_from_the_text_and_the_naming_and_ask_no_one() {
    name_the_instance("acme", "widget");
    let (got, asked) = through(Vec::new(), || {
        (
            <Site as wit_site::Guest>::names_in(
                "See #3 and other/repo#7 at https://github.com/other/repo/pull/4.".to_string(),
            ),
            <Site as wit_site::Guest>::project_of(" git@github.com:acme/widget.git ".to_string()),
            <Site as wit_site::Guest>::page(wit_site::SitePage::Project),
            <Site as wit_site::Guest>::holds_marker("plain text, no marker".to_string()),
            <Site as wit_site::Guest>::holds_marker("a line <!-- tehas:running -->".to_string()),
            <Site as wit_site::Guest>::commit_email(site_account("octo-dev", Some("9"))),
        )
    });
    let words = || {
        got.0
            .iter()
            .map(|name| {
                (
                    name.project.as_str(),
                    name.here,
                    match &name.item {
                        wit_site::Item::Ticket(wit_site::TicketKey::Number(no)) => {
                            format!("ticket {no}")
                        }
                        wit_site::Item::Ticket(wit_site::TicketKey::Key(key)) => {
                            format!("key {key}")
                        }
                        wit_site::Item::Change(no) => format!("change {no}"),
                    },
                    name.link.as_str(),
                    name.at,
                    name.len,
                )
            })
            .collect::<Vec<_>>()
    };
    assert_eq!(
        words(),
        vec![
            (
                "acme/widget",
                true,
                "ticket 3".to_string(),
                "https://github.com/acme/widget/issues/3",
                4,
                2
            ),
            (
                "other/repo",
                false,
                "ticket 7".to_string(),
                "https://github.com/other/repo/issues/7",
                11,
                12
            ),
            (
                "other/repo",
                false,
                "change 4".to_string(),
                "https://github.com/other/repo/pull/4",
                27,
                36
            ),
        ],
        "the names the text gives, in the order they stand"
    );
    assert_eq!(
        got.1.as_deref(),
        Some("acme/widget"),
        "the site's own ssh form names its project, white space trimmed"
    );
    assert_eq!(
        got.2.as_deref(),
        Some("https://github.com/acme/widget"),
        "the project's own page"
    );
    assert!(!got.3, "a text of no wrapper and no marker is clean");
    assert!(got.4, "a wrapper of ours stands in the text, held");
    assert_eq!(
        got.5.as_deref(),
        Some("9+octo-dev@users.noreply.github.com"),
        "the site's noreply form, id and login joined as it spells them"
    );
    assert!(asked.is_empty(), "a site answer asks no host");
}

/// `holds_marker` tells an industry hold, om's fingerprint and a
/// millwright question as ours: every comment opening that white space
/// and then `tehas:`, `industry:` or `tehas-om` follows, either case,
/// an optional `/` first, holds one (v2.1.3 marker_write.rs:89-124, the
/// prefixes and the wrapper rule); an opening of no such prefix holds
/// none, and neither does a word of ours without an opening. The answer
/// asks no host.
#[test]
fn holds_marker_tells_the_industry_openers_as_ours() {
    let ours = [
        "a line <!-- tehas:blocked by=3 -->",
        "a line <!--tehas:hold-cleared -->",
        "a line <!-- /TEHAS:last-attempt -->",
        "a line <!-- industry:hold by=jules -->",
        "a line <!-- INDUSTRY:hold by=jules -->",
        "a line <!-- /industry:hold by=jules -->",
        "a line <!-- tehas-om fingerprint=0123456789abcdef -->",
        "a line <!--   TEHAS-OM fingerprint=0123456789abcdef -->",
        "a line <!--\t/tehas-om fingerprint=0123456789abcdef -->",
        "<!-- tehas:millwright asked=no-park -->",
        "a line <!-- tehas:millwright asked=no-park -->",
        "a line <!--  /TEHAS:Millwright asked=no-park -->",
    ];
    let ((), asked) = through(Vec::new(), || {
        for text in ours {
            assert!(
                <Site as wit_site::Guest>::holds_marker(text.to_string()),
                "{text}"
            );
        }
        for text in [
            "plain text, no marker",
            "a line <!-- industry-hold by=jules -->",
            "a line <!-- other:hold -->",
            "tehas:millwright asked=no-park -->",
        ] {
            assert!(
                !<Site as wit_site::Guest>::holds_marker(text.to_string()),
                "{text}"
            );
        }
    });
    assert!(asked.is_empty(), "a site answer asks no host");
}

/// A copy with no naming and a text of no own project answer their
/// safe words: a bare number names no project this copy does not
/// know, while an `owner/name#7` and a whole page name their own; a
/// remote of another host names no project; with no naming no page is
/// answered; and an account the site gives no id for has no address.
/// None of the five asks the host.
#[test]
fn the_site_answers_hold_their_safe_words_where_the_site_is_silent() {
    let (got, asked) = through(Vec::new(), || {
        (
            <Site as wit_site::Guest>::names_in("fix #3 in other/repo#7".to_string()),
            <Site as wit_site::Guest>::project_of("https://gitlab.com/acme/widget.git".to_string()),
            <Site as wit_site::Guest>::page(wit_site::SitePage::Project),
            <Site as wit_site::Guest>::commit_email(site_account("someone", None)),
        )
    });
    assert_eq!(
        got.0.len(),
        1,
        "a bare number names no project this copy is not told: {:?}",
        got.0
    );
    assert_eq!(
        got.0[0].project, "other/repo",
        "the short form names its own"
    );
    assert!(!got.0[0].here, "another project is never this site's own");
    assert!(got.1.is_none(), "a remote of another host names no project");
    assert!(got.2.is_none(), "with no naming there is no page to answer");
    assert!(
        got.3.is_none(),
        "an account the site gives no id for has no address"
    );
    assert!(asked.is_empty(), "a site answer asks no host");
}

/// A name inside a code span names nothing: the text is read outside
/// its code, GitHub's own rule.
#[test]
fn a_name_in_code_names_nothing() {
    name_the_instance("acme", "widget");
    assert!(
        <Site as wit_site::Guest>::names_in("run `gh issue view #5` now".to_string()).is_empty(),
        "a reference quoted in code names nothing"
    );
}

/// The five remote forms the site documents for itself each name their
/// project, one trailing slash and one `.git` taken off and the case of
/// the two words kept; another host, a host of another case, a path of
/// more than `owner/name` and an empty remote name none.
#[test]
fn project_of_reads_the_forms_the_site_documents() {
    for remote in [
        "https://github.com/acme/widget.git",
        "ssh://git@github.com/acme/widget",
        "git@github.com:acme/widget.git",
        "ssh://git@ssh.github.com:443/acme/widget.git",
        "ssh://git@ssh.github.com/acme/widget",
        "https://github.com/Acme/Widget.git",
    ] {
        let project = <Site as wit_site::Guest>::project_of(remote.to_string());
        let kept = if remote.contains("Acme") {
            "Acme/Widget"
        } else {
            "acme/widget"
        };
        assert_eq!(project.as_deref(), Some(kept), "{remote}");
    }
    for remote in [
        "https://gitlab.com/acme/widget.git",
        "https://GitHub.com/acme/widget",
        "https://github.com/acme/widget/extra",
        "https://github.com/",
        "https://github.com/acme/../widget",
        "",
    ] {
        assert!(
            <Site as wit_site::Guest>::project_of(remote.to_string()).is_none(),
            "{remote} names no project"
        );
    }
}

/// The project's own page, and its tickets narrowed as the filter
/// says, the filter spelled by the one search-word builder the list
/// reads use and carried by its percent escapes: the whole filter
/// alone, and the open state with the epic mark beside it. The page
/// this copy does not know answers none. None of it asks the host.
#[test]
fn page_answers_the_project_page_and_a_list_the_filter_can_say() {
    name_the_instance("acme", "widget");
    let mut narrowed = super::tests::any_filter();
    narrowed.open = Some(true);
    narrowed.carrying = vec![wit_site::Mark::Epic];
    let (got, asked) = through(Vec::new(), || {
        (
            <Site as wit_site::Guest>::page(wit_site::SitePage::Project),
            <Site as wit_site::Guest>::page(
                wit_site::SitePage::Tickets(super::tests::any_filter()),
            ),
            <Site as wit_site::Guest>::page(wit_site::SitePage::Tickets(narrowed)),
            <Site as wit_site::Guest>::page(wit_site::SitePage::Unknown),
        )
    });
    assert_eq!(
        got.0.as_deref(),
        Some("https://github.com/acme/widget"),
        "the project's own page"
    );
    assert_eq!(
        got.1.as_deref(),
        Some("https://github.com/acme/widget/issues?q=repo%3Aacme%2Fwidget%20is%3Aissue"),
        "the whole list of the project's issues"
    );
    assert_eq!(
        got.2.as_deref(),
        Some(
            "https://github.com/acme/widget/issues?q=repo%3Aacme%2Fwidget%20is%3Aissue%20\
             is%3Aopen%20label%3Aepic"
        ),
        "the open tickets carrying the epic mark"
    );
    assert!(
        got.3.is_none(),
        "a page this copy does not know answers none"
    );
    assert!(asked.is_empty(), "a page is no request");
}

/// A filter no page can say answers none: the tickets waiting on one
/// named ticket, the parts of one, the mentions of one, the tickets of
/// one milestone (whose page word is a title this copy holds no host to
/// look up), and a mark of no word the table cannot spell.
#[test]
fn page_refuses_a_filter_its_page_cannot_say() {
    name_the_instance("acme", "widget");
    for widen in ["blocker", "part", "mention", "target", "mark of no word"] {
        let mut filter = super::tests::any_filter();
        match widen {
            "blocker" => filter.blocker = Some(wit_site::TicketKey::Number("7".to_string())),
            "part" => filter.part = Some(wit_site::TicketKey::Number("7".to_string())),
            "mention" => filter.mention = Some(wit_site::TicketKey::Number("7".to_string())),
            "target" => filter.target = Some("3".to_string()),
            _ => filter.carrying = vec![wit_site::Mark::Unknown],
        }
        assert!(
            <Site as wit_site::Guest>::page(wit_site::SitePage::Tickets(filter)).is_none(),
            "no page of the site says the filter with its {widen}"
        );
    }
}

/// A part has its title and its link where the node carries them, and
/// neither where it carries none, as for a part the reader may not see;
/// a mark the project holds has the time it was made. The readers ask
/// no one: no request leaves while these read.
#[test]
fn a_part_has_its_title_and_a_held_mark_its_time() {
    let parts_body = json!({
        "data": {"repository": {"databaseId": 7001, "issue": {"number": 20, "subIssuesSummary": {"total": 2, "completed": 1}, "subIssues": {
            "totalCount": 2, "pageInfo": {"hasNextPage": false}, "nodes": [
                {"number": 21, "state": "OPEN", "title": "a part",
                 "url": "https://github.com/acme/widget/issues/21",
                 "repository": {"databaseId": 7001, "nameWithOwner": "acme/widget"}},
                {"number": 22, "state": "CLOSED",
                 "repository": {"databaseId": 7101, "nameWithOwner": "octo/tools"}},
            ],
        }}}}
    })
    .to_string()
    .into_bytes();
    let page = crate::reads_graphql::parts_page(&parts_body).expect("the parts answer reads");
    assert_eq!(page.number, 20, "the number the answer gave");
    let parts: Vec<wit_site::Part> = page
        .items
        .into_iter()
        .map(|(_, part)| part.expect("the part reads"))
        .collect();
    assert_eq!(parts.len(), 2, "both parts stand");
    let words: Vec<(Option<&str>, Option<&str>)> = parts
        .iter()
        .map(|part| (part.title.as_deref(), part.link.as_deref()))
        .collect();
    assert_eq!(
        words,
        [
            (
                Some("a part"),
                Some("https://github.com/acme/widget/issues/21")
            ),
            (None, None),
        ]
    );
    let marks_body = json!({
        "data": {"repository": {"labels": {
            "pageInfo": {"hasNextPage": false}, "nodes": [
                {"id": "LA_1", "name": "epic", "createdAt": "2026-02-02T09:00:00Z"},
            ],
        }}}
    })
    .to_string()
    .into_bytes();
    let page = crate::reads_graphql::marks_page(&marks_body).expect("the marks answer reads");
    let marks: Vec<crate::bindings::exports::tehas::adapter::site::MarkHeld> =
        page.nodes.into_iter().flatten().collect();
    assert_eq!(marks.len(), 1, "the mark stands");
    assert_eq!(marks[0].id, "LA_1", "the id the answer gave");
    assert_eq!(
        marks[0].created,
        Some(1_770_022_800),
        "2026-02-02T09:00:00Z, when the label was made"
    );
}

/// With no naming the delta answers the ports' `Refused(Unsupported)`
/// before any ask: a pass reads for the named project, and the copy
/// asks nothing of a site whose project it does not know. The realm
/// keeps the forty six served reads its table names, the delta read
/// among them since the three deltas landed, the account read the filed
/// read joins, the two marked twins the walked reads ride, the
/// smaller page of the note edits, the smaller page of the delta, the two
/// reads of the changes a page did not give, and the links of a change.
#[test]
fn the_tickets_realm_keeps_its_table_and_the_delta_waits_for_a_naming() {
    let (got, asked) = through(Vec::new(), || Tickets::default().delta(None, 100));
    refused(&got.expect_err("a delta of no named project answers as unwired, never half a pass"));
    assert!(asked.is_empty(), "a refused read asks no host");
    assert_eq!(
        served_of("tickets").len(),
        46,
        "the reads the realm keeps, the delta joined, the account joined and none left"
    );
}

// ------------------------------------------------------------- the delta

/// The seconds the composed answers stand at, and the epoch word the
/// cursor marks them by.
const DELTA_S0: &str = "2026-01-01T00:00:00Z";
const DELTA_S1: &str = "2026-01-01T01:00:00Z";

/// The seconds the cursor marks `at` by, as the site writes it.
fn delta_epoch(at: &str) -> i64 {
    crate::reads_rest::epoch(at).expect("the site's second")
}

/// The tickets delta reads its issues oldest first, carries the cursor
/// of the place it reached, gives the text apart from its markers and
/// the parts of each issue, none of which these nodes carry; and a
/// cursor it did not write is refused before any ask.
#[test]
fn the_ticket_delta_reads_its_issues_and_carries_the_cursor() {
    name_the_project();
    let page = delta_issues_page(
        vec![
            delta_issue_node(7, DELTA_S0, "Text of seven.", None),
            delta_issue_node(8, DELTA_S1, "Text of eight.", Some(DELTA_S1)),
        ],
        None,
    );
    let (got, asked) = through(vec![answered(200, &[], &page)], || {
        Tickets::default().delta(None, 10)
    });
    let delta = got.expect("the first pass of the tickets delta");
    let numbers: Vec<String> = delta
        .tickets
        .iter()
        .map(|t| match &t.digest.key {
            wit_site::TicketKey::Number(n) => n.clone(),
            wit_site::TicketKey::Key(word) => format!("key:{word}"),
        })
        .collect();
    assert_eq!(numbers, ["7", "8"], "oldest first, none lost");
    assert_eq!(delta.tickets[0].text, "Text of seven.");
    assert_eq!(
        delta.tickets[1].closed,
        Some(delta_epoch(DELTA_S1)),
        "the closed word crosses with the change"
    );
    assert!(
        delta.tickets.iter().all(|t| t.parts.is_empty()),
        "these issues carry no part: {delta:?}"
    );
    assert!(
        delta.notes.is_empty(),
        "a ticket's notes are the blueprint's comments"
    );
    assert!(!delta.more, "the list ended within the bound");
    assert_eq!(
        delta.next,
        format!("v1 tickets i={}:8 c=- p=-", delta_epoch(DELTA_S1)),
        "the cursor marks the second it got to, with the items taken in it"
    );
    assert_eq!(asked.len(), 1, "one question of the issues connection");
    assert_eq!(asked[0].path, "/graphql");
    assert!(
        asked[0]
            .body
            .as_deref()
            .is_some_and(|b| b.windows(18).any(|w| w == b"DeltaIssuesCounted")),
        "the body names the persisted document, {:?}",
        asked[0].body
    );

    // A cursor the module did not write is refused with nothing asked.
    let (got, asked) = through(Vec::new(), || {
        Tickets::default().delta(Some("v1 tickets i=12:1,1 c=- p=-".to_string()), 5)
    });
    assert!(
        matches!(
            got,
            Err(wit_site::Outcome::Refused(
                crate::bindings::tehas::adapter::outcome::Refusal::Invalid
            ))
        ),
        "a mark of the same id twice is no text this module wrote: {got:?}"
    );
    assert!(asked.is_empty(), "a refused cursor asks nothing");
    let (got, asked) = through(Vec::new(), || {
        Tickets::default().delta(Some("v1 changes i=- c=- p=-".to_string()), 5)
    });
    assert!(
        matches!(
            got,
            Err(wit_site::Outcome::Refused(
                crate::bindings::tehas::adapter::outcome::Refusal::Invalid
            ))
        ),
        "one delta's cursor is never read as another's: {got:?}"
    );
    assert!(asked.is_empty(), "a refused cursor asks nothing");
}

/// The bound cuts the pass, not the history: the take gives what it
/// can oldest first, says `more`, and the next pass reads the second
/// it got to again whole while skipping only the items taken in it, so
/// nothing is given twice and none is lost.
#[test]
fn the_ticket_delta_pages_on_by_its_cursor_with_none_given_twice() {
    name_the_project();
    let page = delta_issues_page(
        vec![
            delta_issue_node(7, DELTA_S0, "a", None),
            delta_issue_node(8, DELTA_S1, "b", None),
        ],
        None,
    );
    let (first, _) = through(vec![answered(200, &[], &page)], || {
        Tickets::default().delta(None, 1)
    });
    let first = first.expect("the first page");
    assert_eq!(first.tickets.len(), 1, "the bound holds the pass");
    assert!(
        matches!(&first.tickets[0].digest.key, wit_site::TicketKey::Number(no) if no == "7"),
        "the pass takes the first issue: {:?}",
        first.tickets[0].digest.key
    );
    assert!(first.more, "one stands past the bound");
    let (second, asked) = through(vec![answered(200, &[], &page)], || {
        Tickets::default().delta(Some(first.next.clone()), 1)
    });
    let second = second.expect("the second page");
    assert_eq!(
        second.tickets.len(),
        1,
        "the taken item is not given twice, and none is lost"
    );
    assert!(
        matches!(&second.tickets[0].digest.key, wit_site::TicketKey::Number(no) if no == "8"),
        "the taken item is not given twice: {:?}",
        second.tickets[0].digest.key
    );
    assert!(!second.more, "the list ended within the bound");
    // The second pass asks the document from the second its mark got to.
    let body = String::from_utf8(asked[0].body.clone().expect("a persisted body")).expect("utf-8");
    assert!(
        body.contains(DELTA_S0),
        "the since word crosses as the component's own variable: {body}"
    );
}

// The walked targets: the milestones of the project, page by page.

/// One milestone of the planted world, numbered `no`.
fn milestone_listed(no: u64) -> serde_json::Value {
    json!({
        "number": no,
        "title": format!("Milestone {no}"),
        "due_on": null,
        "created_at": "2026-11-01T09:00:00Z",
        "state": "open",
        "open_issues": 1,
        "closed_issues": 0,
    })
}

/// The pages of a world of `total` milestones, numbered 1 to `total`,
/// `size` of them to a page: every page but the last names a next page
/// in its Link header, the last names none.
fn targets_pages(total: u64, size: u64) -> Vec<Result<Answer, Error>> {
    let last_page = total.div_ceil(size.max(1));
    (1..=total)
        .collect::<Vec<u64>>()
        .chunks(size.max(1) as usize)
        .enumerate()
        .map(|(i, items)| {
            let page = i as u64 + 1;
            let headers: Vec<(&str, &str)> = if page < last_page {
                vec![(
                    "link",
                    "<https://api.github.com/repositories/1/milestones?per_page=100&page=2>; rel=\"next\"",
                )]
            } else {
                Vec::new()
            };
            let body = serde_json::Value::Array(items.iter().map(|n| milestone_listed(*n)).collect())
                .to_string()
                .into_bytes();
            answered(200, &headers, &body)
        })
        .collect()
}

/// The walked targets: a planted world of more milestones than one page
/// answers whole, page by page to the end: their number, their order,
/// nothing cut, and the request count named. The page number the
/// component gives rides the query as a key the route lists, beside the
/// per_page and state words, the twin of the releases read, and every
/// page asks the number of the page.
#[test]
fn the_targets_walk_answers_a_world_beyond_one_page_whole() {
    for (total, size, pages) in [(90u64, 90u64, 1usize), (250, 100, 3), (1000, 100, 10)] {
        let (got, asked) = through(targets_pages(total, size), || {
            Tickets::default().targets(total as u32)
        });
        assert!(got.is_ok(), "{total} milestones answer whole: {got:?}");
        let got = got.unwrap_or_default();
        assert_eq!(got.len(), total as usize, "all {total} milestones stand");
        assert_eq!(
            got.iter().map(|t| t.id.clone()).collect::<Vec<String>>(),
            (1..=total).map(|n| n.to_string()).collect::<Vec<String>>(),
            "the milestones stand in the site's order"
        );
        assert_eq!(asked.len(), pages, "one request per page, no more");
        for (i, outbound) in asked.iter().enumerate() {
            assert_eq!(outbound.origin, "api");
            assert_eq!(outbound.method, "GET");
            assert_eq!(outbound.path, "/repos/{owner}/{repo}/milestones");
            assert!(outbound.args.is_empty(), "owner and repo are the host's");
            assert_eq!(
                outbound.query,
                vec![
                    ("per_page".to_string(), size.to_string()),
                    ("state".to_string(), "all".to_string()),
                    ("page".to_string(), (i + 1).to_string()),
                ],
                "page {} asks the size, every state, and its own number",
                i + 1
            );
            assert!(outbound.body.is_none(), "a read sends no body");
        }
    }
}

/// The walked targets held to the caller's words: more milestones than
/// the bound is the cut with the page that crossed it already asked,
/// never a short list; a world still saying more at the page cap is the
/// cut too, at the cap's count of requests; and a milestone answered on
/// two pages is the inconsistent word, the second ask of the read.
#[test]
fn the_targets_walk_cuts_at_the_bound_and_the_cap_and_refuses_a_milestone_twice() {
    let (got, asked) = through(targets_pages(6, 5), || Tickets::default().targets(5));
    let outcome = got.expect_err("the bound does not hold");
    assert!(
        matches!(outcome, wit_site::Outcome::Unread(world::Unread::Cut)),
        "{outcome:?}"
    );
    assert_eq!(asked.len(), 2, "the page that crossed the bound was asked");
    let fat = (0..11u64)
        .map(|p| {
            let items: Vec<serde_json::Value> =
                (1..=100u64).map(|n| milestone_listed(p * 100 + n)).collect();
            answered(
                200,
                &[(
                    "link",
                    "<https://api.github.com/repositories/1/milestones?per_page=100&page=2>; rel=\"next\"",
                )],
                &serde_json::Value::Array(items).to_string().into_bytes(),
            )
        })
        .collect();
    let (got, asked) = through(fat, || Tickets::default().targets(1000));
    let outcome = got.expect_err("the cap cuts the world that says more");
    assert!(
        matches!(outcome, wit_site::Outcome::Unread(world::Unread::Cut)),
        "{outcome:?}"
    );
    assert_eq!(asked.len(), 10, "the walk stops at its own page cap");
    let first = serde_json::Value::Array((1..=100u64).map(milestone_listed).collect())
        .to_string()
        .into_bytes();
    let second =
        serde_json::Value::Array([100u64, 101].iter().map(|n| milestone_listed(*n)).collect())
            .to_string()
            .into_bytes();
    let (got, asked) = through(
        vec![
            answered(
                200,
                &[(
                    "link",
                    "<https://api.github.com/repositories/1/milestones?per_page=100&page=2>; rel=\"next\"",
                )],
                &first,
            ),
            answered(200, &[], &second),
        ],
        || Tickets::default().targets(200),
    );
    let outcome = got.expect_err("a milestone twice is no answer");
    assert!(
        matches!(
            outcome,
            wit_site::Outcome::Unread(world::Unread::Inconsistent)
        ),
        "{outcome:?}"
    );
    assert_eq!(asked.len(), 2, "the repeat shows on the second page");
}

// The walked parts: a ticket's parts, page by page.

/// A part of the planted world, numbered `no`, of the laws' project.
fn part_listed(no: u64) -> serde_json::Value {
    json!({
        "number": no,
        "title": format!("Part {no}"),
        "url": format!("https://github.com/acme/widget/issues/{no}"),
        "state": "OPEN",
        "repository": {"databaseId": 1, "nameWithOwner": "acme/widget"},
    })
}

/// The answer of one parts page: the issue seven, `items` under the
/// connection's `total`, the page word `more` and its mark to continue
/// from.
fn parts_body(total: u64, items: &[u64], more: bool, mark: Option<&str>) -> Vec<u8> {
    json!({ "data": { "repository": { "databaseId": 1, "issue": {
        "number": 7,
        "subIssuesSummary": {"total": total, "completed": 0},
        "subIssues": {
            "totalCount": total,
            "pageInfo": {
                "hasNextPage": more,
                "endCursor": mark.map(str::to_string),
            },
            "nodes": items.iter().map(|n| part_listed(*n)).collect::<Vec<_>>(),
        },
    }}}})
    .to_string()
    .into_bytes()
}

/// The pages of a world of `total` parts, numbered 1 to `total`,
/// `size` of them to a page, each page naming the mark the next asks
/// with, the last naming none.
fn parts_pages(total: u64, size: usize) -> Vec<Result<Answer, Error>> {
    (1..=total)
        .collect::<Vec<u64>>()
        .chunks(size)
        .enumerate()
        .map(|(i, items)| {
            let page = i + 1;
            let more = page * size < total as usize;
            let mark = format!("mark{page}");
            answered(200, &[], &parts_body(total, items, more, Some(&mark)))
        })
        .collect()
}

/// The part's own word: the ticket it is, named here or there.
fn part_word(part: &wit_site::Part) -> String {
    match &part.key {
        world::RefTicketKey::Here(wit_site::TicketKey::Number(word)) => word.clone(),
        world::RefTicketKey::Here(wit_site::TicketKey::Key(word)) => format!("key:{word}"),
        world::RefTicketKey::Elsewhere(at) => format!("{}#{}", at.project, at.item),
    }
}

/// The walked parts: a planted world of more parts than one page
/// answers whole: their number, their order, nothing cut, and the
/// request count named. The first page names no word of its own, the
/// number of the issue being the host's from the call in flight; each
/// page after carries the mark the page before answered, the one
/// cursor word the route holds as the component's own.
#[test]
fn the_parts_walk_answers_a_world_beyond_one_page_whole() {
    for (total, size, pages) in [(90u64, 90usize, 1usize), (250, 100, 3), (1000, 100, 10)] {
        let (got, asked) = through(parts_pages(total, size), || {
            Tickets::default().parts(wit_site::TicketKey::Number("7".to_string()))
        });
        assert!(got.is_ok(), "{total} parts answer whole: {got:?}");
        let got = got.unwrap_or_default();
        assert_eq!(got.len(), total as usize, "all {total} parts stand");
        assert_eq!(
            got.iter().map(part_word).collect::<Vec<String>>(),
            (1..=total).map(|n| n.to_string()).collect::<Vec<String>>(),
            "the parts stand in the site's order"
        );
        assert_eq!(asked.len(), pages, "one request per page, no more");
        for (i, outbound) in asked.iter().enumerate() {
            assert_eq!(outbound.origin, "api");
            assert_eq!(outbound.method, "POST");
            assert_eq!(outbound.path, "/graphql");
            assert!(outbound.args.is_empty() && outbound.query.is_empty());
            let body =
                String::from_utf8(outbound.body.clone().expect("a persisted body")).expect("utf-8");
            assert!(body.contains("IssuePartsCounted"), "{body}");
            if i == 0 {
                assert!(
                    body.contains("\"variables\":{}"),
                    "the first page names no word of the component's: {body}"
                );
            } else {
                assert!(
                    body.contains(&format!("\"cursor\":\"mark{i}\"")),
                    "page {} rides the mark the page before answered: {body}",
                    i + 1
                );
            }
        }
    }
}

/// The walked parts held to the one walker's rules: a count that
/// disagrees page to page is asked once more and the second such word
/// stands; a mark answered twice is the inconsistent word; a page that
/// says more and names no mark is malformed; a full page under a count
/// past the port's whole bound is the cut, never a short list.
#[test]
fn the_parts_walk_asks_a_moved_count_once_more_and_holds_the_walk_to_its_words() {
    // The count moves between the pages: the read is made once more,
    // the pages asked again in their order, and the move stands.
    let moved = vec![
        answered(200, &[], &parts_body(250, &[1], true, Some("mark1"))),
        answered(200, &[], &parts_body(251, &[2], true, Some("mark2"))),
        answered(200, &[], &parts_body(250, &[1], true, Some("mark1"))),
        answered(200, &[], &parts_body(251, &[2], true, Some("mark2"))),
    ];
    let (got, asked) = through(moved, || {
        Tickets::default().parts(wit_site::TicketKey::Number("7".to_string()))
    });
    let outcome = got.expect_err("a count that moved is no answer");
    assert!(
        matches!(
            outcome,
            wit_site::Outcome::Unread(world::Unread::Inconsistent)
        ),
        "{outcome:?}"
    );
    assert_eq!(asked.len(), 4, "the read is made once more, pages and all");
    // A mark answered twice: the walk meets the same page again.
    let again = vec![
        answered(200, &[], &parts_body(2, &[1], true, Some("mark1"))),
        answered(200, &[], &parts_body(2, &[2], true, Some("mark1"))),
    ];
    let (got, asked) = through(again, || {
        Tickets::default().parts(wit_site::TicketKey::Number("7".to_string()))
    });
    let outcome = got.expect_err("a mark answered twice is no answer");
    assert!(
        matches!(
            outcome,
            wit_site::Outcome::Unread(world::Unread::Inconsistent)
        ),
        "{outcome:?}"
    );
    assert_eq!(
        asked.len(),
        2,
        "the walk meets the repeat on the second page"
    );
    // A page that says more and names no mark to continue from.
    let (got, asked) = through(
        vec![answered(200, &[], &parts_body(200, &[1], true, None))],
        || Tickets::default().parts(wit_site::TicketKey::Number("7".to_string())),
    );
    let outcome = got.expect_err("more with no mark is no answer");
    assert!(
        matches!(outcome, wit_site::Outcome::Unread(world::Unread::Malformed)),
        "{outcome:?}"
    );
    assert_eq!(asked.len(), 1, "the wordless page ends the read");
    // A world past the ports' whole bound of a thousand: the walk cuts
    // on the page that crosses it, the pages before it all asked.
    let (got, asked) = through(parts_pages(1001, 100), || {
        Tickets::default().parts(wit_site::TicketKey::Number("7".to_string()))
    });
    let outcome = got.expect_err("a thousand and one parts past the whole bound");
    assert!(
        matches!(outcome, wit_site::Outcome::Unread(world::Unread::Cut)),
        "{outcome:?}"
    );
    assert_eq!(asked.len(), 11, "the page that crossed the bound was asked");
}

/// The comments of the by-number document with histories: `count`
/// versions of a long text each, the newest at the comment's change.
/// The page and its versions are what the question asks for, and an answer
/// of more texts than the host takes is too large without being written.
fn histories_site(
    ids: Vec<u64>,
    versions: fn(u64) -> usize,
) -> impl FnMut(&crate::transport::Outbound) -> Result<Answer, Error> {
    move |request| {
        if request.path != "/graphql" {
            let notes: Vec<_> = ids
                .iter()
                .map(|id| note_answer(*id, "2026-11-20T10:00:00Z", "2026-11-20T23:59:00Z"))
                .collect();
            let one = request.args.iter().find(|(name, _)| name == "id");
            return match one {
                Some((_, id)) => answered(
                    200,
                    &[],
                    note_answer(
                        id.parse().unwrap(),
                        "2026-11-20T10:00:00Z",
                        "2026-11-20T23:59:00Z",
                    )
                    .to_string()
                    .as_bytes(),
                ),
                None => answered(200, &[], json!(notes).to_string().as_bytes()),
            };
        }
        let (operation, words) = question(request);
        assert_eq!(
            operation == "IssueCommentEdits",
            words["first"].is_null(),
            "the size is a word of the smaller pages alone"
        );
        let (page, more, next) = part(&ids, &words, "cursor", 100);
        let held = words["versions"]
            .as_str()
            .map_or(100, |n| n.parse().unwrap());
        let texts: usize = page.iter().map(|id| versions(*id).min(held)).sum();
        if texts > 63 {
            return Err(Error::TooLarge);
        }
        let nodes = page
            .iter()
            .map(|id| {
                let whole = versions(*id);
                let kept = (0..whole.min(held))
                    .map(|n| {
                        let at = format!("2026-11-20T{:02}:{:02}:00Z", 23 - n / 60, 59 - n % 60);
                        let mut version = note_version(&at, "octo-dev");
                        version["diff"] = full_text().into();
                        match n {
                            0 => own_version(&at),
                            _ => version,
                        }
                    })
                    .collect();
                let mut node =
                    note_node(*id, Some("2026-11-20T23:59:00Z"), Some(note_editor()), kept);
                node["userContentEdits"]["totalCount"] = whole.into();
                node
            })
            .collect();
        sent(edits_body(nodes, more, next.as_deref()))
    }
}

/// The page sizes the by-number document was asked at, the whole
/// document's own hundred where a question names none.
fn edits_sizes(asked: &[crate::transport::Outbound]) -> Vec<(String, String)> {
    let word =
        |words: &serde_json::Value, name: &str| words[name].as_str().unwrap_or("whole").to_string();
    asked
        .iter()
        .filter(|request| request.path == "/graphql")
        .map(|request| question(request).1)
        .map(|words| (word(&words, "first"), word(&words, "versions")))
        .collect()
}

/// Edited notes with long histories: every one answers with its editor, read on the smaller pages of the by-number
/// document, and none is told as unedited.
#[test]
fn the_editors_of_notes_with_long_histories_are_all_named() {
    let ids: Vec<u64> = (1..=40).collect();
    let handle = Tickets::default();
    let (got, asked) = answering("tickets.notes", histories_site(ids, |_| 100), || {
        handle.notes(
            wit_site::TicketKey::Number(NOTE_ISSUE.to_string()),
            wit_site::Window::Whole(100),
        )
    });
    let got = got.expect("the notes with their editors");
    let ids: Vec<_> = got.items.iter().map(|item| item.id.clone()).collect();
    assert_eq!(
        ids,
        (1..=40).map(|n: u64| n.to_string()).collect::<Vec<_>>()
    );
    for item in &got.items {
        let editor = item
            .editor
            .as_ref()
            .expect("the edited note names its editor");
        assert_eq!(editor.login, "tehas-bot", "{}", item.id);
    }
    let sizes = [("whole", "whole"), ("100", "3"), ("25", "3"), ("12", "3")];
    let mut want: Vec<_> = sizes.map(|(a, b)| (a.to_string(), b.to_string())).to_vec();
    want.extend(vec![want[3].clone(); 3]);
    assert_eq!(edits_sizes(&asked), want, "the size that answered holds");
    assert!(Tickets::take_reports(&handle).is_empty());
}

/// Where the smallest page is too large as well the read is the error,
/// recorded once: no note is handed over as never edited.
#[test]
fn editors_too_large_at_the_smallest_page_are_an_error() {
    let mut pages = histories_site(vec![1, 2], |_| 0);
    let site = move |request: &crate::transport::Outbound| match request.path.as_str() {
        "/graphql" => Err(Error::TooLarge),
        _ => pages(request),
    };
    let handle = Tickets::default();
    let (got, asked) = answering("tickets.notes", site, || {
        handle.notes(
            wit_site::TicketKey::Number(NOTE_ISSUE.to_string()),
            wit_site::Window::Whole(100),
        )
    });
    let failed = got.map(|took| took.items.len()).expect_err("no part of it");
    let want = crate::bindings::outcome_to_world(Outcome::Unread(Unread::TooLarge));
    assert_eq!(format!("{failed:?}"), format!("{want:?}"));
    assert_eq!(edits_sizes(&asked).len(), 4);
    assert_eq!(Tickets::take_reports(&handle).len(), 1);
}

/// The history of one note, asked by itself after a page that is too
/// large: a history that fits
/// an answer comes back with every version, and one that does not is the
/// cut of that note alone, never an empty or a shortened history.
#[test]
fn a_note_with_too_long_a_history_is_cut_and_the_note_beside_it_answers() {
    let versions = |id: u64| if id == 17 { 30 } else { 100 };
    for (id, held) in [(17u64, Some(30usize)), (13, None), (18, None), (1, None)] {
        let handle = Tickets::default();
        let site = histories_site((1..=30).collect(), versions);
        let (got, asked) = answering("tickets.note_edits", site, || {
            handle.note_edits(id.to_string(), 100)
        });
        match held {
            Some(held) => {
                let got = got.expect("the whole history");
                assert_eq!(got.len(), held);
                let text = full_text();
                let (newest, older) = got.split_last().expect("a version");
                assert!(older.iter().all(|edit| edit.after == text));
                assert_eq!(newest.after, "Edited after thinking.");
                assert!(got.windows(2).all(|pair| pair[0].at < pair[1].at));
                assert!(Tickets::take_reports(&handle).is_empty());
            }
            None => {
                let cut = crate::bindings::outcome_to_world(Outcome::Unread(Unread::Cut));
                let failed = got.map(|edits| edits.len()).expect_err("cut");
                assert_eq!(format!("{failed:?}"), format!("{cut:?}"));
                assert_eq!(Tickets::take_reports(&handle).len(), 1);
            }
        }
        let last = edits_sizes(&asked).pop();
        assert_eq!(last, Some(("1".to_string(), "100".to_string())));
    }
}
