use super::tests::{refused, served_of, through};
use super::*;
use wit_site::GuestCodeHost;

    /// The commit these laws ask: forty lowercase hex bytes, the shape
    /// the table's own `sha` rule names.
    const AT: &str = "3f2a9c1e3f2a9c1e3f2a9c1e3f2a9c1e3f2a9c1e";

    /// A 2xx answer of this body and no header.
    fn ok(body: &[u8]) -> Result<transport::Answer, transport::Error> {
        Ok(transport::Answer {
            status: 200,
            headers: Vec::new(),
            body: body.to_vec(),
        })
    }

    /// The site's denial: a 403 that is no rate limit, which the status
    /// table reads as the ports' `Forbidden`.
    fn denied() -> Result<transport::Answer, transport::Error> {
        Ok(transport::Answer {
            status: 403,
            headers: Vec::new(),
            body: b"{}".to_vec(),
        })
    }

    /// The pairs of a call, from readable words.
    fn pairs(list: &[(&str, &str)]) -> Vec<(String, String)> {
        list.iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect()
    }

    /// The paging words every page of these laws carries: a hundred,
    /// page one.
    fn page_one() -> Vec<(String, String)> {
        pairs(&[("per_page", "100"), ("page", "1")])
    }

    /// A page of the commit's check runs: each run `(name, status,
    /// conclusion)` of a plain App, each in its own suite, and the count
    /// the page says it holds.
    fn runs_page(total: u64, runs: &[(&str, &str, Option<&str>)]) -> Vec<u8> {
        let runs: Vec<serde_json::Value> = runs
            .iter()
            .enumerate()
            .map(|(i, (name, status, conclusion))| {
                serde_json::json!({"id": i + 1, "app": {"id": 99001}, "check_suite": {"id": 70_000_000 + i}, "name": name, "status": status, "conclusion": conclusion})
            })
            .collect();
        serde_json::to_vec(&serde_json::json!({"total_count": total, "check_runs": runs}))
            .expect("a page")
    }

    /// A page of the commit's check runs, every one of GitHub Actions,
    /// each in its own suite and started at one hour: `(name,
    /// conclusion)`, the count the list says it holds.
    fn actions_runs_page(total: u64, runs: &[(&str, &str)]) -> Vec<u8> {
        let runs: Vec<serde_json::Value> = runs
            .iter()
            .enumerate()
            .map(|(i, (name, conclusion))| {
                serde_json::json!({"id": i + 1, "name": name, "status": "completed", "conclusion": conclusion,
                    "started_at": "2026-02-01T10:00:00Z", "app": {"id": 15368, "slug": "github-actions"},
                    "check_suite": {"id": 70_000_000 + i}})
            })
            .collect();
        serde_json::to_vec(&serde_json::json!({"total_count": total, "check_runs": runs}))
            .expect("a page")
    }

    /// A page of the combined status: each context's newest state as
    /// `(context, state)`, and the count it says it holds.
    fn statuses_page(total: u64, contexts: &[(&str, &str)]) -> Vec<u8> {
        let statuses: Vec<serde_json::Value> = contexts
            .iter()
            .map(|(context, state)| serde_json::json!({"context": context, "state": state}))
            .collect();
        serde_json::to_vec(&serde_json::json!({"total_count": total, "statuses": statuses}))
            .expect("a page")
    }

    /// The checks answer as plain words: each run's name beside its
    /// status as the world writes it, and the overall word last (the
    /// world's records answer `Debug` and not `PartialEq`).
    fn words(checks: &wit_site::Checks) -> Vec<String> {
        checks
            .runs
            .iter()
            .map(|check| format!("{}:{:?}", check.name, check.status))
            .chain(std::iter::once(format!("overall:{:?}", checks.overall)))
            .collect()
    }

    /// The world's words of the ports' outcomes these laws hold to.
    fn word(outcome: &wit_site::Outcome) -> String {
        format!("{outcome:?}")
    }

    fn as_unread(why: Unread) -> String {
        word(&crate::bindings::outcome_to_world(Outcome::Unread(why)))
    }

    fn as_refused(why: Refusal) -> String {
        word(&crate::bindings::outcome_to_world(Outcome::Refused(why)))
    }

    fn as_forbidden() -> String {
        word(&crate::bindings::outcome_to_world(Outcome::Forbidden))
    }

    /// The checks of a commit answer through the port folded: every run
    /// of the commit (`filter=all`) folded to the newest of each fold
    /// beside the newest state of each status context, a context of a
    /// run's own name held beside it, and `overall` of all of them. Two
    /// requests when no run is GitHub Actions': the runs page first with
    /// `filter=all`, the combined status beside it, no workflow read.
    #[test]
    fn the_checks_of_a_commit_answer_the_runs_and_contexts_folded() {
        let runs = runs_page(
            2,
            &[
                ("build", "completed", Some("success")),
                ("test", "completed", Some("failure")),
            ],
        );
        let statuses = statuses_page(2, &[("build", "pending"), ("ci/legacy", "failure")]);
        let (got, asked) = through(vec![ok(&runs), ok(&statuses)], || {
            CodeHost::default().checks(AT.to_string(), None)
        });
        let got = got.expect("the checks of the commit");
        assert_eq!(
            words(&got),
            [
                "build:CheckStatus::Done(Conclusion::Passed)",
                "test:CheckStatus::Done(Conclusion::Failed)",
                "build:CheckStatus::Running",
                "ci/legacy:CheckStatus::Done(Conclusion::Failed)",
                "overall:Overall::Fail",
            ],
            "the fold holds each run, the status of the runs' name beside it"
        );
        assert_eq!(
            asked.len(),
            2,
            "no workflow read where no run is GitHub Actions'"
        );
        assert_eq!(asked[0].path, "/repos/{owner}/{repo}/commits/{sha}/check-runs");
        assert_eq!(asked[0].args, pairs(&[("sha", AT)]));
        assert_eq!(
            asked[0].query,
            pairs(&[("filter", "all"), ("per_page", "100"), ("page", "1")])
        );
        assert_eq!(asked[1].path, "/repos/{owner}/{repo}/commits/{sha}/status");
        assert_eq!(asked[1].args, pairs(&[("sha", AT)]));
        assert_eq!(asked[1].query, page_one());
    }

    /// Asked by name, both lists narrow to it: the runs page asked with
    /// `check_name` beside the filter and the paging, the statuses page
    /// asked with its paging alone and the contexts of the other names
    /// dropped from the answer.
    #[test]
    fn asked_by_name_the_runs_and_the_contexts_narrow_to_that_name() {
        let runs = runs_page(1, &[("build", "completed", Some("success"))]);
        let statuses = statuses_page(2, &[("build", "pending"), ("lint", "failure")]);
        let (got, asked) = through(vec![ok(&runs), ok(&statuses)], || {
            CodeHost::default().checks(AT.to_string(), Some("build".to_string()))
        });
        let got = got.expect("the checks of one name");
        assert_eq!(
            words(&got),
            [
                "build:CheckStatus::Done(Conclusion::Passed)",
                "build:CheckStatus::Running",
                "overall:Overall::Pending",
            ],
            "the lint context's failure is no word of build"
        );
        assert_eq!(
            asked[0].query,
            pairs(&[
                ("filter", "all"),
                ("per_page", "100"),
                ("page", "1"),
                ("check_name", "build"),
            ])
        );
        assert_eq!(
            asked[1].query,
            page_one(),
            "the bound holds every context read; the name narrows the answer here"
        );
    }

    /// A cut checks read fails the page with its word: a first page
    /// whose own count is past the ports' bound is `Unread(Cut)`, and
    /// the cut is known from that count alone — the statuses page is
    /// never asked once the runs page says it.
    #[test]
    fn a_cut_checks_read_fails_the_page_with_its_word() {
        let over = u64::from(tehas_ports::ALL_MAX.get()) + 1;
        let runs = runs_page(over, &[("build", "completed", Some("success"))]);
        let (got, asked) = through(vec![ok(&runs)], || {
            CodeHost::default().checks(AT.to_string(), None)
        });
        assert_eq!(
            word(&got.expect_err("a page past the bound is no answer")),
            as_unread(Unread::Cut)
        );
        assert_eq!(
            asked.len(),
            1,
            "the first page's count says the cut; no further page is asked"
        );
    }

    /// A workflow runs read the site refuses forbids the whole checks
    /// read: the runs cannot be folded without the workflows, so the
    /// answer is `Forbidden`, never the runs folded without them, never
    /// a missing answer; the word the export gives the poll is the
    /// reader's, naming the permission an App lacks.
    #[test]
    fn a_refused_workflow_read_forbids_the_checks_with_its_word_beside_it() {
        let runs = actions_runs_page(1, &[("test", "success")]);
        let statuses = statuses_page(0, &[]);
        let (got, asked) = through(vec![ok(&runs), ok(&statuses), denied()], || {
            CodeHost::default().checks(AT.to_string(), None)
        });
        assert_eq!(word(&got.expect_err("the refusal passes on")), as_forbidden());
        assert_eq!(
            asked.len(),
            3,
            "runs, statuses, then the one workflow read"
        );
        assert_eq!(asked[2].path, "/repos/{owner}/{repo}/actions/runs");
        assert!(asked[2].args.is_empty(), "the head sha rides the query");
        let mut query = pairs(&[("head_sha", AT)]);
        query.extend(page_one());
        assert_eq!(asked[2].query, query);
        assert_eq!(
            crate::reads_checks::WORKFLOW_RUNS_FORBIDDEN,
            "the App cannot read workflow runs (actions: read)",
            "the word the export gives the poll, naming the permission"
        );
    }

    /// A commit the table cannot name is refused before any request:
    /// the runs and contexts of no such commit are no read to make, the
    /// ports' `Refused(Invalid)`, recorded, with nothing asked.
    #[test]
    fn an_unreadable_commit_is_refused_before_any_request() {
        for at in [
            "",
            "abc",
            "3f2a9c1e3f2a9c1e3f2a9c1e3f2a9c1e3f2a9c1",
            "3f2a9c1e3f2a9c1e3f2a9c1e3f2a9c1e3f2a9c1e3f",
            "3F2A9C1E3F2A9C1E3F2A9C1E3F2A9C1E3F2A9C1E",
            "3f2a9c1e3f2a9c1e3f2a9c1e3f2a9c1e3f2a9c1g",
        ] {
            let (got, asked) = through(vec![ok(b"{}")], || {
                CodeHost::default().checks(at.to_string(), None)
            });
            assert_eq!(
                word(&got.expect_err("no commit of the table's shape")),
                as_refused(Refusal::Invalid),
                "{at:?}"
            );
            assert!(asked.is_empty(), "{at:?}: a request was made");
        }
    }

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
            ("code_host", "releases", "code_host.releases"),
            ("code_host", "branch", "Branch"),
            ("code_host", "resolve-tag", "OneTag"),
            ("code_host", "tags", "Tags"),
            ("code_host", "branch-checks", "BranchChecks"),
            // The board's files, which the code host answers.
            ("code_host", "changed-files", "BoardMoreFiles"),
            // The code host realm: the changes page on the document of
            // its filter, and the change's timeline.
            ("code_host", "changes", "PullsList"),
            ("code_host", "changes-viewer", "PullsListViewer"),
            ("code_host", "changes-numbers", "PullsByNumber"),
            ("code_host", "changes-numbers-viewer", "PullsByNumberViewer"),
            ("code_host", "activity", "PullEvents"),
            // The changes with their bodies.
            ("code_host", "changes-bodies", "PullsListBodies"),
            (
                "code_host",
                "changes-viewer-bodies",
                "PullsListViewerBodies",
            ),
            ("code_host", "changes-numbers-bodies", "PullsByNumberBodies"),
            (
                "code_host",
                "changes-numbers-viewer-bodies",
                "PullsByNumberViewerBodies",
            ),
            // The reads of one repository and one issue over rest.
            ("code_host", "facts", "repos.get"),
            ("code_host", "remote", "repos.get"),
            ("code_host", "change", "pulls.get"),
            ("code_host", "change-comments", "tickets.notes"),
            ("code_host", "change-files", "BoardMoreFiles"),
            ("code_host", "change-reviews", "pulls.reviews"),
            ("code_host", "change-notes", "pulls.review_comments"),
            ("code_host", "change-edits", "ChangeEdits"),
            ("code_host", "reviews", "pulls.reviews"),
            ("code_host", "review-comments", "pulls.review_comments"),
            ("code_host", "conversation", "tickets.notes"),
            // The releases singles, the file and the tarball the sinks
            // answer, and the board's work item under the board's name.
            ("code_host", "release", "code_host.release"),
            ("code_host", "latest-release", "code_host.latest_release"),
            ("code_host", "latest-release-seen", "repos.get"),
            ("code_host", "recent-releases", "code_host.recent_releases"),
            ("code_host", "download", "code_host.release"),
            ("code_host", "download-file", "code_host.release_file"),
            ("code_host", "archive", "code_host.source_archive"),
            // The checks of a commit over the rest API: the runs, the
            // statuses, and the one read of the workflow runs that
            // names the workflow and event of each suite of GitHub
            // Actions, each on a row of its own.
            ("code_host", "checks", "commits.check_runs"),
            ("code_host", "checks-statuses", "commits.statuses"),
            ("code_host", "checks-workflows", "actions.workflow_runs"),
        ];
        let got = served_of("code_host");
        assert_eq!(got, want);
    }

    /// The reads with no reader and no route answer the ports'
    /// `Refused(Unsupported)`, recorded, with nothing asked: the changes
    /// and their comments a cursor resumes after, the tickets closed
    /// since a time and a target's tickets, whose lists read no blocker,
    /// part or mention beside them.
    #[test]
    fn the_reads_without_a_reader_refuse() {
        let code = CodeHost::default();
        refused(
            &code
                .delta(None, 5)
                .expect_err("no document answers the changes a cursor resumes after"),
        );
    }
