use super::tests::{served_of, through};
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
        for word in [String::new(), "0".to_string(), "+7".to_string(), "7x".to_string()] {
            let handle = Tickets::default();
            let (got, asked) = through(Vec::new(), || handle.filed_by(word.clone(), FILED_SINCE, 30));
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
