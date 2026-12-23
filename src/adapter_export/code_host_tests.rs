use super::recorded_transport::{answer_of, Form};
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
    assert_eq!(
        asked[0].path,
        "/repos/{owner}/{repo}/commits/{sha}/check-runs"
    );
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
    assert_eq!(
        word(&got.expect_err("the refusal passes on")),
        as_forbidden()
    );
    assert_eq!(asked.len(), 3, "runs, statuses, then the one workflow read");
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

/// The whole sha the contents answer of these laws names for its blob.
const BLOB_SHA: &str = "b7d41f2cb7d41f2cb7d41f2cb7d41f2cb7d41f2c";

/// A 2xx or failure answer of the site's status, this body, no header.
fn status(status: u16, body: &[u8]) -> Result<transport::Answer, transport::Error> {
    Ok(transport::Answer {
        status,
        headers: Vec::new(),
        body: body.to_vec(),
    })
}

/// The contents answer of one file: its kind, size and sha, and the
/// inline bytes where `inline` names them.
fn contents_of(kind: &str, size: u64, sha: &str, inline: Option<&str>) -> Vec<u8> {
    let mut v = serde_json::json!({"type": kind, "size": size, "sha": sha});
    if let Some(content) = inline {
        v["encoding"] = serde_json::json!("base64");
        v["content"] = serde_json::json!(content);
    }
    serde_json::to_vec(&v).expect("a contents answer")
}

/// The blob answer: its own sha, and the bytes where `content` names
/// them under the base64 encoding.
fn blob_of(sha: &str, content: Option<&str>) -> Vec<u8> {
    let mut v = serde_json::json!({"sha": sha, "size": 2});
    if let Some(content) = content {
        v["encoding"] = serde_json::json!("base64");
        v["content"] = serde_json::json!(content);
    }
    serde_json::to_vec(&v).expect("a blob answer")
}

/// The revision these laws ask: a branch's head.
fn head() -> wit_site::Rev {
    wit_site::Rev::Branch("main".to_string())
}

/// One call of the file method, as the port asks it.
fn file_at(path: &str, limit: &str) -> Answer<Vec<u8>> {
    CodeHost::default().file(path.to_string(), head(), limit.to_string())
}

/// The file of a branch head answers its inline bytes through the
/// funnel: one request, the contents template of the path, the
/// revision whole under the route's `ref` key, and the decoded bytes
/// of the answer — never a value made up at the seam.
#[test]
fn the_file_at_a_head_answers_its_inline_bytes_through_the_funnel() {
    let contents = contents_of("file", 2, BLOB_SHA, Some("aGk="));
    let (got, asked) = through(vec![ok(&contents)], || file_at("docs/notes.md", "1048576"));
    assert_eq!(got.expect("the inline answer"), b"hi");
    assert_eq!(asked.len(), 1, "no blob is asked of an inline answer");
    assert_eq!(asked[0].path, "/repos/{owner}/{repo}/contents/{path}");
    assert_eq!(asked[0].args, pairs(&[("path", "docs/notes.md")]));
    assert_eq!(asked[0].query, pairs(&[("ref", "refs/heads/main")]));
}

/// A folder, a symlink form and a submodule answer `NotFound` with the
/// one contents read, through the funnel as the port's own not found.
#[test]
fn no_file_at_the_path_is_not_found_with_one_request() {
    for (kind, body) in [
        ("folder", serde_json::json!([]).to_string().into_bytes()),
        ("symlink", contents_of("symlink", 0, BLOB_SHA, None)),
        ("submodule", contents_of("submodule", 0, BLOB_SHA, None)),
    ] {
        let (got, asked) = through(vec![ok(&body)], || file_at("docs/notes.md", "1048576"));
        assert_eq!(
            word(&got.expect_err("no file at that path")),
            word(&crate::bindings::outcome_to_world(Outcome::NotFound)),
            "{kind}"
        );
        assert_eq!(asked.len(), 1, "{kind}: one ask when one suffices");
    }
}

/// Past the caller's limit is the ports' `Unread(TooLarge)`, recorded,
/// with the second read never asked: the size the contents answer
/// gives says it alone.
#[test]
fn a_file_past_the_limit_is_too_large_with_the_one_read_it_answers() {
    let contents = contents_of("file", 3, BLOB_SHA, None);
    let blob = blob_of(BLOB_SHA, Some("YWJj"));
    let (got, asked) = through(vec![ok(&contents), ok(&blob)], || {
        file_at("docs/notes.md", "2")
    });
    assert_eq!(
        word(&got.expect_err("three bytes within a limit of two")),
        as_unread(Unread::TooLarge)
    );
    assert_eq!(
        asked.len(),
        1,
        "the limit is known from the first answer; no blob is asked"
    );
}

/// What the contents answer does not give inline, the blob answers by
/// the sha the first answer named, so both reads are of one moment:
/// two requests, the contents of the path at the revision beside the
/// blob by that one sha, and the bytes decoded and held to the size
/// the first answer gave.
#[test]
fn the_blob_follow_asks_the_sha_the_contents_answered() {
    let contents = contents_of("file", 2, BLOB_SHA, None);
    let blob = blob_of(BLOB_SHA, Some("aGk="));
    let (got, asked) = through(vec![ok(&contents), ok(&blob)], || {
        file_at("docs/notes.md", "1048576")
    });
    assert_eq!(got.expect("the blob answers the bytes"), b"hi");
    assert_eq!(asked.len(), 2, "the pair the industry's file_of takes");
    assert_eq!(asked[1].path, "/repos/{owner}/{repo}/git/blobs/{sha}");
    assert_eq!(asked[1].args, pairs(&[("sha", BLOB_SHA)]));
    assert!(asked[1].query.is_empty(), "the blob route lists no key");
}

/// A path the manager's law names is the ports' `Refused(Invalid)`,
/// recorded, before any request: no `..` segment, no leading slash, no
/// query mark and no fragment mark reaches the site.
#[test]
fn an_unreadable_path_is_refused_before_any_request() {
    for path in [
        "",
        "../secrets",
        "docs/../secrets",
        "/etc/passwd",
        "a?b",
        "a#b",
    ] {
        let (got, asked) = through(vec![ok(b"{}")], || file_at(path, "1048576"));
        assert_eq!(
            word(&got.expect_err("no path of the manager's law")),
            as_refused(Refusal::Invalid),
            "{path:?}"
        );
        assert!(asked.is_empty(), "{path:?}: a request was made");
    }
}

/// The refusal the checks work left owed, stated on this head: a 422
/// the site answers on these code host port reads takes the refusal
/// path of the status table, never the body arm — the answer reads as
/// the table's own outcome for the status, the read fails whole, and
/// no second read is asked of an answer already refused.
#[test]
fn a_refused_422_takes_the_refusal_path_with_no_second_read() {
    let (got, asked) = through(
        vec![status(422, b"{\"message\":\"Unprocessable\"}"), ok(b"{}")],
        || file_at("docs/notes.md", "1048576"),
    );
    assert_eq!(
        word(&got.expect_err("the site's 422 is no body to read")),
        as_refused(Refusal::Invalid),
        "the status table's own outcome for the calls pool"
    );
    assert_eq!(
        asked.len(),
        1,
        "a refused answer asks no blob beside itself"
    );
}

/// A 2xx answer of the recording `name` of `tests/recorded`, the body
/// alone, as the fake host gives it.
fn recording(name: &str) -> Result<transport::Answer, transport::Error> {
    Ok(answer_of(name, Form::Body))
}

/// The one ask every may-write law takes: the collaborator permission
/// route of the instance's own repository, the name the one word.
fn asked_permission(asked: &[Outbound], login: &str) {
    assert_eq!(asked.len(), 1, "{login}: the one permission read");
    assert_eq!(
        asked[0].path,
        "/repos/{owner}/{repo}/collaborators/{login}/permission"
    );
    assert_eq!(asked[0].args, pairs(&[("login", login)]));
    assert!(
        asked[0].query.is_empty(),
        "the permission route lists no key"
    );
}

/// Whether the account may write answers whole through the funnel: a
/// role of `admin`, `maintain` or `write` may, each on its one read of
/// the instance's own repository, the name the one word of the path.
#[test]
fn an_admin_a_maintainer_and_a_writer_may_write() {
    for (login, answer) in [
        ("alice", "identity/permission-alice.json"),
        ("carol", "identity/permission-carol.json"),
        ("Bob", "identity/permission-Bob.json"),
    ] {
        let (got, asked) = through(vec![recording(answer)], || {
            CodeHost::default().may_write(login.to_string())
        });
        assert!(got.expect("the role may write"), "{login}");
        asked_permission(&asked, login);
    }
}

/// A read-only role may not: `read` and `triage` answer false on their
/// one read each, the answer carried whole, no more.
#[test]
fn a_read_only_role_may_not_write() {
    for (login, answer) in [
        ("erin", "identity/permission-erin.json"),
        ("dave", "identity/permission-dave.json"),
    ] {
        let (got, asked) = through(vec![recording(answer)], || {
            CodeHost::default().may_write(login.to_string())
        });
        assert!(!got.expect("the role may not write"), "{login}");
        asked_permission(&asked, login);
    }
}

/// `role_name` answers and the legacy word does not: peggy's custom
/// role beside a word of `write` answers false, the word never
/// overriding it, and sybil's empty role beside the same word answers
/// false alike. Where `role_name` is null the word answers: trent's
/// word of `write` answers true, and victor's custom role with no word
/// at all answers false. Each on its one read, and no second.
#[test]
fn the_role_names_the_answer_and_the_legacy_word_follows_its_absence() {
    for (login, answer, may) in [
        ("peggy", "identity/permission-peggy.json", false),
        ("sybil", "identity/permission-sybil.json", false),
        ("trent", "identity/permission-trent.json", true),
        ("victor", "identity/permission-victor.json", false),
    ] {
        let (got, asked) = through(vec![recording(answer)], || {
            CodeHost::default().may_write(login.to_string())
        });
        assert_eq!(got.expect("the answer stands"), may, "{login}");
        asked_permission(&asked, login);
    }
}

/// A name of no login shape is the ports' `Refused(Invalid)`, recorded,
/// before any request: the name would stand in the path, so no such
/// name is ever asked of the site. The shapes refused are the ones the
/// site's published rule for an account name refuses: an underscore
/// outside a managed user's `<handle>_<shortcode>`, a hyphen at either
/// end or twice together, a space, a slash, a name past thirty-nine.
#[test]
fn a_name_of_no_login_shape_is_refused_before_any_request() {
    for login in [
        "",
        "-",
        "a_b",
        "-a",
        "a-",
        "a--b",
        "a b",
        "a/b",
        &"a".repeat(40),
    ] {
        let (got, asked) = through(vec![recording("identity/permission-alice.json")], || {
            CodeHost::default().may_write(login.to_string())
        });
        assert_eq!(
            word(&got.expect_err("no login of the table's shape")),
            as_refused(Refusal::Invalid),
            "{login:?}"
        );
        assert!(asked.is_empty(), "{login:?}: a request was made");
    }
}

/// The shapes the site's published rule for an account name allows
/// stand as names of the read too: a hyphen between letters, the
/// `[bot]` suffix a GitHub App carries — thirty-nine of the name held
/// with the suffix and without it alike — and the `<handle>_<shortcode>`
/// github.com names a managed user of an enterprise by, each asked of
/// the site on its one permission read.
#[test]
fn a_hyphen_between_and_the_bot_suffix_are_names_asked() {
    for login in [
        "a-bot",
        "octocat[bot]",
        "mona-cat_octo",
        &"a".repeat(39),
        &("a".repeat(39) + "[bot]"),
    ] {
        let (got, asked) = through(vec![recording("identity/permission-alice.json")], || {
            CodeHost::default().may_write(login.to_string())
        });
        assert!(got.expect("the name stands"), "{login:?}");
        asked_permission(&asked, login);
    }
}

/// A permission answer of neither word is no answer: an account the
/// site names with neither `role_name` nor a legacy word is
/// `Unread(Malformed)`, recorded, on its one read and no second.
#[test]
fn a_permission_answer_of_neither_word_is_malformed() {
    let (got, asked) = through(
        vec![recording("code-host/may-write/permission-no-words.json")],
        || CodeHost::default().may_write("walter".to_string()),
    );
    assert_eq!(
        word(&got.expect_err("no role word the answer gives")),
        as_unread(Unread::Malformed)
    );
    asked_permission(&asked, "walter");
}

/// A `first` of 0 is no ask the port has: asking for none of the
/// newest tags is the ports' `Refused(Invalid)`, recorded, before any
/// request — the time-ordered document is never asked for a list of
/// none, the ports' word as the siblings answer a bad argument.
#[test]
fn a_recent_tags_ask_of_none_is_refused_before_any_request() {
    let (got, asked) = through(vec![ok(b"{}")], || CodeHost::default().recent_tags(0));
    assert_eq!(
        word(&got.expect_err("none of the newest tags")),
        as_refused(Refusal::Invalid)
    );
    assert!(asked.is_empty(), "recent-tags asked the host for none");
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
        // The delta read, on the pull requests document beside the
        // comments list the two carrying deltas share.
        ("code_host", "delta", "DeltaPullsOldest"),
        ("code_host", "releases", "code_host.releases"),
        ("code_host", "branch", "Branch"),
        ("code_host", "resolve-tag", "OneTag"),
        ("code_host", "tags", "Tags"),
        ("code_host", "recent-tags", "TagsByTime"),
        ("code_host", "branch-checks", "BranchChecks"),
        // The board's files, which the code host answers.
        ("code_host", "changed-files", "BoardMoreFiles"),
        // The code host realm: the changes page on the document of
        // its filter, and the change's timeline.
        ("code_host", "changes", "PullsList"),
        ("code_host", "changes-viewer", "PullsListViewer"),
        ("code_host", "changes-numbers", "PullsByNumber"),
        ("code_host", "changes-numbers-viewer", "PullsByNumberViewer"),
        // The window last of the activity walks the last document
        // under its own mark, the events keeping the site's order.
        ("code_host", "activity-last", "PullEventsLast"),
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
        ("code_host", "delta-comments", "deltas.comments"),
        ("code_host", "change", "pulls.get"),
        ("code_host", "change-comments", "tickets.notes"),
        ("code_host", "change-files", "BoardMoreFiles"),
        ("code_host", "change-reviews", "pulls.reviews"),
        ("code_host", "change-notes", "pulls.review_comments"),
        ("code_host", "change-edits", "ChangeEdits"),
        // The comment edits walk, asked beside the change's own edit
        // words and beside the conversation, each on a row of its own.
        ("code_host", "change-comment-edits", "IssueCommentEdits"),
        ("code_host", "reviews", "pulls.reviews"),
        ("code_host", "review-comments", "pulls.review_comments"),
        ("code_host", "conversation", "tickets.notes"),
        ("code_host", "conversation-edits", "IssueCommentEdits"),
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
        // The contents of one file at one revision: the contents read
        // by path with the revision whole under `ref`, and the git
        // blob by the sha the first answer names, each on a row of
        // its own.
        ("code_host", "file", "contents.get"),
        ("code_host", "file-blob", "git.blob.get"),
        // Whether the account may write on the instance's own
        // repository, over the collaborator permission route the
        // identity realm registered.
        ("code_host", "may-write", "identity.permission"),
        // The diff of a change, a sink on the path of the change's own
        // read, and the ways of merging, off the repository's read.
        ("code_host", "diff", "code_host.diff"),
        ("code_host", "merge-ways", "repos.get"),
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

// ------------------------------------------- the activity window last
//
// The last window of a change's activity walks the last document back
// from the newest under the component's own mark: the first page asks
// with no word, only a continued page names the mark, the events keep
// the site's order across the pages, and the times never reorder them.

/// The answer of one page of the walked activity document: the change
/// `no`, the page's word on earlier events, its mark where named.
fn walked_activity(
    no: u64,
    earlier: bool,
    cursor: Option<&str>,
    nodes: Vec<serde_json::Value>,
) -> Vec<u8> {
    serde_json::json!({"data": {"repository": {"pullRequest": {
        "number": no,
        "events": {
            "pageInfo": {"hasPreviousPage": earlier, "startCursor": cursor},
            "nodes": nodes,
        },
    }}}})
    .to_string()
    .into_bytes()
}

/// One timeline node of a walked activity page.
fn walked_activity_node(kind: &str, at: &str, extra: serde_json::Value) -> serde_json::Value {
    let mut node = serde_json::json!({
        "__typename": kind,
        "actor": {"__typename": "User", "login": "octo-person", "databaseId": 11},
        "createdAt": at,
    });
    if let (Some(base), Some(more)) = (node.as_object_mut(), extra.as_object()) {
        for (key, value) in more {
            base.insert(key.clone(), value.clone());
        }
    }
    node
}

/// The body the walk sends: the document by name, and the mark of the
/// page it rides, none on the first.
fn walked_activity_wanted(variables: serde_json::Value) -> serde_json::Value {
    serde_json::json!({"operation": "PullEventsLast", "variables": variables})
}

/// The window last of the activity walks the last document back from
/// the newest: the pages carry the component's cursor, the events keep
/// the site's order across them, a review still pending is not listed,
/// and the walk that met the activity's beginning says no more.
#[test]
fn the_activity_last_window_walks_the_last_document_under_the_pages_marks() {
    let page_one = walked_activity(
        5,
        true,
        Some("Y3Vyc29yLXBwMQ"),
        vec![
            walked_activity_node("MergedEvent", "2026-11-20T11:00:00Z", serde_json::json!({})),
            walked_activity_node(
                "PullRequestReview",
                "2026-11-20T10:30:00Z",
                serde_json::json!({"state": "PENDING", "submittedAt": "2026-11-20T10:30:00Z"}),
            ),
            walked_activity_node(
                "IssueComment",
                "2026-11-20T10:00:00Z",
                serde_json::json!({}),
            ),
        ],
    );
    let page_two = walked_activity(
        5,
        false,
        None,
        vec![
            walked_activity_node(
                "PullRequestCommit",
                "2026-11-20T09:00:00Z",
                serde_json::json!({"commit": {"committedDate": "2026-11-20T08:00:00Z"}}),
            ),
            walked_activity_node(
                "LabeledEvent",
                "2026-11-20T09:30:00Z",
                serde_json::json!({"label": {"name": "tehas:doing", "id": "LA_1"}}),
            ),
        ],
    );
    let (got, asked) = through(vec![ok(&page_one), ok(&page_two)], || {
        CodeHost::default().activity("5".to_string(), wit_site::Window::Last(4))
    });
    assert_eq!(
        asked.len(),
        2,
        "the walk turns the two pages the activity holds"
    );
    let first: serde_json::Value =
        serde_json::from_slice(asked[0].body.as_ref().expect("a persisted body"))
            .expect("the body reads");
    assert_eq!(
        first,
        walked_activity_wanted(serde_json::json!({"number": "5"})),
        "the first page asks the walked document by its number alone, no mark"
    );
    let second: serde_json::Value =
        serde_json::from_slice(asked[1].body.as_ref().expect("a persisted body"))
            .expect("the body reads");
    assert_eq!(
        second,
        walked_activity_wanted(serde_json::json!({"number": "5", "cursor": "Y3Vyc29yLXBwMQ"})),
        "the continued page names its number and the mark alone"
    );
    let took = got.expect("the activity whole");
    assert!(!took.more, "the walk met the activity's beginning");
    let words = took
        .items
        .iter()
        .map(|event| match &event.what {
            world::ChangeHappened::Pushed => "pushed",
            world::ChangeHappened::Commented => "commented",
            world::ChangeHappened::Reviewed => "reviewed",
            world::ChangeHappened::Marked(_) => "marked",
            world::ChangeHappened::Unmarked(_) => "unmarked",
            world::ChangeHappened::Merged => "merged",
            world::ChangeHappened::Closed => "closed",
            world::ChangeHappened::Reopened => "reopened",
            world::ChangeHappened::Unknown => "unknown",
        })
        .collect::<Vec<_>>();
    assert_eq!(
        words,
        vec!["pushed", "marked", "merged", "commented"],
        "the site's order across the pages, the pending review not listed: {words:?}"
    );
    let push = &took.items[0];
    assert_eq!(
        push.committed,
        Some(1_795_161_600),
        "the push carries its commit's own time"
    );
}

// ------------------------------------------------------------- the delta

/// The seconds the composed answers stand at.
const DELTA_S0: &str = "2026-01-01T00:00:00Z";
const DELTA_S1: &str = "2026-01-01T01:00:00Z";

/// The naming every delta law stands on: the read answers for the
/// project the host has named and no other.
fn name_the_project() {
    <Site as wit_site::Guest>::configure_instance(wit_site::InstanceWords {
        owner: "acme".to_string(),
        name: "widget".to_string(),
    });
}

/// One page of the deltas' pull requests question, its next cursor
/// beside it, with the count the question selects: `total`, the count
/// of the whole connection, the same on every page of one listing (the
/// delta reads no count).
fn delta_changes_page(total: usize, nodes: Vec<serde_json::Value>, next: Option<&str>) -> Vec<u8> {
    serde_json::json!({"data": {"repository": {"databaseId": 7001, "pullRequests": {
        "totalCount": total,
        "pageInfo": {"hasNextPage": next.is_some(), "endCursor": next},
        "nodes": nodes,
    }}}})
    .to_string()
    .into_bytes()
}

/// One pull request node of it, with every field the question selects,
/// open on a clean merge from a branch of this repository by a member.
fn delta_pr_node(number: u64, updated: &str) -> serde_json::Value {
    serde_json::json!({"number": number, "title": format!("Change {number}"),
        "url": format!("https://github.com/acme/widget/pull/{number}"),
        "state": "OPEN", "isDraft": false, "isCrossRepository": false,
        "headRefName": format!("feature/issue-{number}"),
        "headRefOid": "0123456789abcdef0123456789abcdef01234567",
        "baseRefName": "main",
        "baseRefOid": "a0a0a0a0a0a0a0a0a0a0a0a0a0a0a0a0a0a0a0a0",
        "mergeable": "MERGEABLE", "mergeStateStatus": "CLEAN",
        "createdAt": DELTA_S0, "updatedAt": updated, "lastEditedAt": null,
        "mergedAt": null, "closedAt": null,
        "additions": 3, "deletions": 1, "changedFiles": 1,
        "author": {"__typename": "User", "login": "octo-person", "databaseId": 101},
        "authorAssociation": "MEMBER",
        "editor": null, "mergedBy": null, "mergeCommit": null,
        "headRepository": {"databaseId": 7001}, "renames": {"nodes": []},
        "body": format!("The work of change {number}."),
        "labels": {"totalCount": 0, "nodes": []},
        "closingIssuesReferences": {"totalCount": 0, "nodes": []}})
}

/// One comment row of the repository's comments list: the list carries
/// the issue link and no pull request link, whatever item the comment
/// stands on (tehas-factory#5006), so the changes read matches each
/// comment to a change by the number that link names.
fn delta_comment_row(id: u64, number: u64, text: &str, updated: &str) -> serde_json::Value {
    serde_json::json!({"id": id,
        "html_url": format!("https://github.com/acme/widget/issues/{number}#issuecomment-{id}"),
        "issue_url": format!("https://api.github.com/repos/acme/widget/issues/{number}"),
        "body": text,
        "user": {"login": "octo-person", "id": 101, "type": "User"},
        "created_at": DELTA_S0, "updated_at": updated})
}

/// The changes delta takes the pull requests and the comments on them:
/// the list carries the issue link alone, so a comment stands on a
/// change when that link names one this pass read, a comment of an
/// item the item read holds not is passed over by the probe, and a
/// cursor of another delta is refused before any ask.
#[test]
fn the_change_delta_takes_pull_requests_and_their_comments_alone() {
    name_the_project();
    let page = delta_changes_page(1, vec![delta_pr_node(9, DELTA_S0)], None);
    let comments = serde_json::Value::Array(vec![
        delta_comment_row(501, 7, "On an issue, not a change.", DELTA_S1),
        delta_comment_row(502, 9, "On the pull request.", DELTA_S1),
    ])
    .to_string()
    .into_bytes();
    // The probe of number 7: the site holds no pull request of it, so
    // the comment is passed over and the mark moves past it.
    let gone = Ok(transport::Answer {
        status: 404,
        headers: Vec::new(),
        body: b"{}".to_vec(),
    });
    let (got, asked) = through(
        vec![
            super::tests::answered(200, &[], &page),
            super::tests::answered(200, &[], &comments),
            gone,
        ],
        || CodeHost::default().delta(None, 10),
    );
    let delta = got.expect("the changes delta");
    assert_eq!(delta.changes.len(), 1, "the one change this pass read");
    assert_eq!(delta.changes[0].no, "9");
    assert_eq!(delta.comments.len(), 1, "only the comment on the change");
    assert_eq!(delta.comments[0].0, "9");
    assert_eq!(delta.comments[0].1.id, "502");
    assert_eq!(delta.comments[0].1.body, "On the pull request.");
    assert!(!delta.more, "both lists ended within the bound");
    assert!(delta.next.starts_with("v1 changes i="), "{}", delta.next);
    assert!(delta.next.contains("c="), "the comments mark stands too");
    assert_eq!(asked.len(), 3, "the page, the list, and one probe");
    assert_eq!(asked[0].path, "/graphql");
    assert!(
        asked[0]
            .body
            .as_deref()
            .is_some_and(|b| b.windows(16).any(|w| w == b"DeltaPullsOldest")),
        "the body names the persisted document, {:?}",
        asked[0].body
    );
    assert_eq!(
        asked[1].path, "/repos/{owner}/{repo}/issues/comments",
        "the comments ride their own rest route"
    );
    assert_eq!(
        asked[2].path, "/repos/{owner}/{repo}/pulls/{number}",
        "the probe rides the standing change read's row"
    );

    // A cursor this module did not write, of any list, is refused
    // before any ask.
    for bad in [
        "v1 tickets i=- c=- p=-",
        "v2 changes i=- c=- p=-",
        "v1 changes i=- c=-",
        "v1 changes i=- c=- q=-",
        "v1 changes i=x c=- p=-",
    ] {
        let (got, asked) = through(Vec::new(), || {
            CodeHost::default().delta(Some(bad.to_string()), 5)
        });
        assert!(
            matches!(
                got,
                Err(wit_site::Outcome::Refused(
                    crate::bindings::tehas::adapter::outcome::Refusal::Invalid
                ))
            ),
            "{bad} is no text this module wrote"
        );
        assert!(asked.is_empty(), "a refused cursor asks nothing: {bad}");
    }
}

/// The changes cursor holds the page of the site's list it resumes at,
/// and the next pass asks the document from it: the `after` the read
/// carries is the component's own word of the document's `$cursor`,
/// and a page word of a cursor of the changes list is kept whole.
#[test]
fn the_change_delta_resumes_at_the_page_its_cursor_holds() {
    name_the_project();
    let first = delta_changes_page(2, vec![delta_pr_node(9, DELTA_S0)], Some("Y3Vyc29yOjE="));
    let second = delta_changes_page(
        2,
        vec![delta_pr_node(9, DELTA_S0), delta_pr_node(10, DELTA_S1)],
        None,
    );
    let empty = b"[]".to_vec();
    // The first pass takes one change of the two-page list: the bound
    // holds the pass at one, `more` waits, and the cursor names the
    // page of the item the bound left.
    let (one, asked) = through(
        vec![
            super::tests::answered(200, &[], &first),
            super::tests::answered(200, &[], &second),
            super::tests::answered(200, &[], &empty),
        ],
        || CodeHost::default().delta(None, 1),
    );
    let one = one.expect("the first pass");
    assert_eq!(one.changes.len(), 1);
    assert!(one.more, "the page says more follows");
    assert!(
        one.next.ends_with(" p=Y3Vyc29yOjE="),
        "the cursor resumes at the page of the first change not taken: {}",
        one.next
    );
    let opened =
        String::from_utf8(asked[0].body.clone().expect("a persisted body")).expect("utf-8");
    assert!(
        !opened.contains("cursor"),
        "the first pass has no page to resume at: {opened}"
    );
    let (two, asked) = through(
        vec![
            super::tests::answered(200, &[], &second),
            super::tests::answered(200, &[], &empty),
        ],
        || CodeHost::default().delta(Some(one.next.clone()), 10),
    );
    let two = two.expect("the second pass");
    let nos: Vec<&str> = two.changes.iter().map(|c| c.no.as_str()).collect();
    assert_eq!(nos, ["10"], "nine was taken, ten was not, none twice");
    let body = String::from_utf8(asked[0].body.clone().expect("a persisted body")).expect("utf-8");
    assert!(
        body.contains("Y3Vyc29yOjE="),
        "the next pass asks the document from the page the cursor holds: {body}"
    );
}

// ------------------------------------------- the walked changes read
//
// The pulls list read to its end on the component's own cursor
// (`crate::reads_changes`): pages no recording of these keys holds,
// answers composed as the walks of the last window compose theirs.

/// 2026-01-03T00:00:00Z, the asked second the time laws stand at.
const WALK_JAN_3: i64 = 1_767_398_400;

/// A page cursor of the site's own alphabet, of the shape a page
/// hands to the next ask.
const WALK_CURSOR: &str = "Y3Vyc29yOnYyOpHOAAAAAg==";

/// One page of the walked pulls list: the project the answer answers,
/// the count the connection stands by, the page words, the nodes, and
/// the asking account where the document names the viewer.
fn walked_page(
    total: u64,
    more: bool,
    cursor: Option<&str>,
    nodes: Vec<serde_json::Value>,
) -> Vec<u8> {
    serde_json::json!({"data": {
        "repository": {
            "databaseId": 7,
            "pullRequests": {
                "totalCount": total,
                "pageInfo": {"hasNextPage": more, "endCursor": cursor},
                "nodes": nodes,
            },
        },
        "viewer": null,
    }})
    .to_string()
    .into_bytes()
}

/// One change node of a walked page: open, authored by `author`,
/// updated at the site's word `updated`.
fn walked_node(number: u64, author: Option<u64>, updated: &str) -> serde_json::Value {
    serde_json::json!({"number": number,
        "title": format!("Change {number}"),
        "url": format!("https://github.com/acme/widget/pull/{number}"),
        "state": "OPEN", "isDraft": false, "isCrossRepository": false,
        "headRefName": format!("feature/issue-{number}"),
        "headRefOid": "0123456789abcdef0123456789abcdef01234567",
        "baseRefName": "main",
        "baseRefOid": "a0a0a0a0a0a0a0a0a0a0a0a0a0a0a0a0a0a0a0a0",
        "mergeable": "MERGEABLE", "mergeStateStatus": "CLEAN",
        "createdAt": "2026-01-01T00:00:00Z", "updatedAt": updated,
        "lastEditedAt": null, "mergedAt": null, "closedAt": null,
        "additions": 1, "deletions": 0, "changedFiles": 1,
        "author": author.map(|id| serde_json::json!(
            {"__typename": "User", "login": format!("u{id}"), "databaseId": id})),
        "editor": null, "mergedBy": null, "mergeCommit": null,
        "renames": {"nodes": []},
        "labels": {"totalCount": 0, "nodes": []},
        "closingIssuesReferences": {"totalCount": 0, "nodes": []}})
}

/// The same node carrying every one of `marks`.
fn walked_marked_node(number: u64, marks: &[&str]) -> serde_json::Value {
    let mut node = walked_node(number, Some(101), "2026-01-02T00:00:00Z");
    node["labels"] = serde_json::json!({
        "totalCount": marks.len(),
        "nodes": marks
            .iter()
            .map(|m| serde_json::json!({"name": m, "id": format!("L-{m}")}))
            .collect::<Vec<_>>(),
    });
    node
}

/// The operation a walked request names and the variables its body
/// carries: the walk gives only the cursor the page before answered,
/// the first page asks with no word of its own.
fn walk_body(request: &transport::Outbound) -> (String, serde_json::Value) {
    let body: serde_json::Value =
        serde_json::from_slice(request.body.as_deref().expect("a graphql body"))
            .expect("the adapter's body is JSON");
    (
        body["operation"]
            .as_str()
            .expect("an operation")
            .to_string(),
        body["variables"].clone(),
    )
}

/// The changes of a project of a hundred and one: the walk turns both
/// pages on the cursor the first answered, asks the next document with
/// no word but that one, and hands back every change in the order of
/// its number, the plain read paging to the count at last.
#[test]
fn the_changes_walk_pages_a_busy_project_to_its_end() {
    name_the_project();
    let first = recording_of("many/changes-OPEN_CLOSED_MERGED-me.json");
    let second =
        recording_of("many/changes-OPEN_CLOSED_MERGED-me-after=Y3Vyc29yOnYyOpHOAAAAZA==.json");
    let (got, asked) = through(
        vec![
            super::tests::answered(200, &[], &first),
            super::tests::answered(200, &[], &second),
        ],
        || CodeHost::default().changes(walk_filter(world::ChangeStates::All), 200),
    );
    let changes = got.expect("the walked hundred and one");
    assert_eq!(changes.len(), 101, "the walk turns both pages");
    assert_eq!(changes.first().expect("the first").no, "1");
    assert_eq!(changes.last().expect("the last").no, "101");
    assert_eq!(asked.len(), 2);
    let (operation, variables) = walk_body(&asked[0]);
    assert_eq!(operation, "PullsList");
    assert_eq!(
        variables,
        serde_json::json!({}),
        "the first page asks no word of its own"
    );
    let (operation, variables) = walk_body(&asked[1]);
    assert_eq!(operation, "PullsList");
    assert_eq!(
        variables,
        serde_json::json!({"after": "Y3Vyc29yOnYyOpHOAAAAZA=="}),
        "the next page rides the cursor the first answered"
    );
}

/// A read the component filters itself follows a page that says more
/// follows at last: the ask that was refused is now the walk's second
/// page, and the keeps are the author's alone across both pages, in
/// the order of their numbers.
#[test]
fn a_filtered_changes_read_walks_a_page_that_says_more_follow() {
    name_the_project();
    let first = walked_page(
        3,
        true,
        Some(WALK_CURSOR),
        vec![
            walked_node(1, Some(102), "2026-01-02T00:00:00Z"),
            walked_node(2, Some(101), "2026-01-02T00:00:00Z"),
        ],
    );
    let second = walked_page(
        3,
        false,
        None,
        vec![walked_node(3, Some(102), "2026-01-02T00:00:00Z")],
    );
    let filter = wit_site::ChangeFilter {
        author: Some(world::Author::Account("102".to_string())),
        ..walk_filter(world::ChangeStates::All)
    };
    let (got, asked) = through(
        vec![
            super::tests::answered(200, &[], &first),
            super::tests::answered(200, &[], &second),
        ],
        || CodeHost::default().changes(filter, 100),
    );
    let changes = got.expect("the filtered walk");
    let nos: Vec<&str> = changes.iter().map(|c| c.no.as_str()).collect();
    assert_eq!(nos, ["1", "3"], "the author's own across both pages");
    assert_eq!(
        asked.len(),
        2,
        "the page that says more is asked, not refused"
    );
    let (operation, variables) = walk_body(&asked[1]);
    assert_eq!(operation, "PullsList");
    assert_eq!(variables, serde_json::json!({"after": WALK_CURSOR}));
}

/// A merge time asks the list newest-edits first: the walk pages past
/// the changes that stand at or after the stamp and ends at the first
/// older one, though the page it stopped on still says more follows.
#[test]
fn a_time_filtered_changes_read_walks_to_the_stamp_and_stops() {
    name_the_project();
    let mut merged = walked_node(21, Some(101), "2026-01-03T15:00:00Z");
    merged["state"] = serde_json::json!("MERGED");
    merged["mergedAt"] = serde_json::json!("2026-01-03T15:00:00Z");
    let first = walked_page(4, true, Some(WALK_CURSOR), vec![merged]);
    let second = walked_page(
        4,
        false,
        None,
        vec![walked_node(19, Some(101), "2026-01-01T12:00:00Z")],
    );
    let filter = wit_site::ChangeFilter {
        merged_since: Some(WALK_JAN_3),
        ..walk_filter(world::ChangeStates::All)
    };
    let (got, asked) = through(
        vec![
            super::tests::answered(200, &[], &first),
            super::tests::answered(200, &[], &second),
        ],
        || CodeHost::default().changes(filter, 100),
    );
    let changes = got.expect("the walked stamp");
    let nos: Vec<&str> = changes.iter().map(|c| c.no.as_str()).collect();
    assert_eq!(nos, ["21"], "the merge at or after the stamp, none older");
    assert_eq!(asked.len(), 2, "the walk pages before the stamp");
    let (operation, variables) = walk_body(&asked[1]);
    assert_eq!(operation, "PullsList");
    assert_eq!(variables, serde_json::json!({"after": WALK_CURSOR}));
}

/// A page that says more follows and names no cursor to continue from
/// is no answer the document gives: the read fails malformed with no
/// second ask.
#[test]
fn a_changes_page_saying_more_with_no_cursor_is_malformed() {
    name_the_project();
    let mut page: serde_json::Value = serde_json::from_slice(&walked_page(
        3,
        true,
        Some(WALK_CURSOR),
        vec![walked_node(1, None, "2026-01-02T00:00:00Z")],
    ))
    .expect("the page is JSON");
    page["data"]["repository"]["pullRequests"]["pageInfo"]["endCursor"] = serde_json::Value::Null;
    let body = page.to_string().into_bytes();
    let (got, asked) = through(vec![super::tests::answered(200, &[], &body)], || {
        CodeHost::default().changes(walk_filter(world::ChangeStates::Open), 100)
    });
    assert_eq!(
        word(&got.expect_err("no cursor to continue from")),
        as_unread(Unread::Malformed)
    );
    assert_eq!(asked.len(), 1);
}

/// More marks than one answer at last: the site narrows the pages by
/// any of them, and the component holds every page's changes to the
/// every-one the filter asks, so a change carrying one mark of two is
/// no change of the list.
#[test]
fn a_multi_mark_changes_read_holds_every_mark_across_the_pages() {
    name_the_project();
    let page = walked_page(
        2,
        false,
        None,
        vec![
            walked_marked_node(1, &["bug", "ready-for-review"]),
            walked_marked_node(2, &["bug"]),
        ],
    );
    let filter = wit_site::ChangeFilter {
        carrying: vec![
            wit_site::Mark::Project("bug".to_string()),
            wit_site::Mark::Project("ready-for-review".to_string()),
        ],
        ..walk_filter(world::ChangeStates::All)
    };
    let (got, asked) = through(vec![super::tests::answered(200, &[], &page)], || {
        CodeHost::default().changes(filter, 100)
    });
    let changes = got.expect("the multi-mark walk");
    let nos: Vec<&str> = changes.iter().map(|c| c.no.as_str()).collect();
    assert_eq!(nos, ["1"], "every mark asked, not any of them");
    assert_eq!(asked.len(), 1);
    let (operation, _) = walk_body(&asked[0]);
    assert_eq!(operation, "PullsList");
}

/// A filter of the states alone: the list the site filtered, no word
/// of its own asked.
fn walk_filter(states: world::ChangeStates) -> wit_site::ChangeFilter {
    wit_site::ChangeFilter {
        states,
        author: None,
        head: None,
        carrying: Vec::new(),
        closing: Vec::new(),
        merged_since: None,
        updated_since: None,
        numbers: Vec::new(),
        bodies: false,
    }
}

/// The bytes of a code host recording of the body form.
fn recording_of(name: &str) -> Vec<u8> {
    answer_of(&format!("code-host/{name}"), Form::Body).body
}

/// The closing filter and the author account id of the changes read are
/// words the component decides before any ask and holds by value: a
/// closing word or an account id that is no number is the ports'
/// `Refused(Invalid)` with nothing asked, and a word of leading zeros
/// names the number it stands for: a closing word of `07` takes the
/// change closing blueprint 7, and an account id of `0102` is the
/// author of id 102, never a word asked as it stands and answered with
/// an empty list.
#[test]
fn the_changes_filter_words_are_refused_unasked_or_taken_by_value() {
    name_the_project();
    let mut node = walked_node(21, Some(102), "2026-01-02T00:00:00Z");
    node["closingIssuesReferences"] = serde_json::json!({
        "totalCount": 1,
        "nodes": [{"number": 7,
                   "repository": {"databaseId": 7, "nameWithOwner": "acme/widget"}}],
    });
    let page = walked_page(1, false, None, vec![node]);
    let filter = |closing: &[&str], account: Option<&str>| wit_site::ChangeFilter {
        closing: closing.iter().map(|w| w.to_string()).collect(),
        author: account.map(|id| world::Author::Account(id.to_string())),
        ..walk_filter(world::ChangeStates::All)
    };
    let (got, asked) = through(vec![super::tests::answered(200, &[], &page)], || {
        CodeHost::default().changes(filter(&["07"], None), 100)
    });
    let nos: Vec<String> = got
        .expect("the 07 closing shape names the number it stands for")
        .into_iter()
        .map(|c| c.no)
        .collect();
    assert_eq!(nos, ["21"]);
    assert_eq!(asked.len(), 1);
    let (got, asked) = through(vec![super::tests::answered(200, &[], &page)], || {
        CodeHost::default().changes(filter(&[], Some("0102")), 100)
    });
    let nos: Vec<String> = got
        .expect("the 0102 account shape names the id it stands for")
        .into_iter()
        .map(|c| c.no)
        .collect();
    assert_eq!(nos, ["21"]);
    assert_eq!(asked.len(), 1);
    for (what, closing, account) in [
        ("a closing word of no number", &["7x"][..], None),
        ("an empty closing word", &[""][..], None),
        ("an account id of no number", &[][..], Some("10a")),
    ] {
        let (got, asked) = through(Vec::new(), || {
            CodeHost::default().changes(filter(closing, account), 100)
        });
        let refused = got.expect_err(what);
        assert!(
            matches!(refused, wit_site::Outcome::Refused(world::Refusal::Invalid)),
            "{what}: {refused:?}"
        );
        assert!(asked.is_empty(), "{what} asked the site");
    }
}

/// The notes reviewers left on a pull request's files are asked where
/// GitHub keeps them, under the pull request's `comments`: GitHub has no
/// `review-comments` path and answers 404 there. The list and the change
/// read ask the one route, so both are held to it here.
#[test]
fn the_notes_on_the_files_are_asked_where_github_keeps_them() {
    const NOTES: &str = "/repos/{owner}/{repo}/pulls/{number}/comments";
    let page = serde_json::json!([{
        "url": "https://api.github.com/repos/acme/widget/pulls/comments/5001",
        "pull_request_review_id": 3002,
        "id": 5001,
        "path": "a.rs",
        "line": 12,
        "original_line": 12,
        "body": "Rename this.",
        "created_at": "2026-11-20T10:00:00Z",
        "updated_at": "2026-11-20T10:00:00Z",
        "pull_request_url": "https://api.github.com/repos/acme/widget/pulls/7",
        "html_url": "https://github.com/acme/widget/pull/7#discussion_r5001",
        "user": {"login": "lee", "id": 9, "type": "User"},
    }])
    .to_string()
    .into_bytes();
    let (got, asked) = through(vec![ok(&page)], || {
        CodeHost::default().review_comments("7".to_string(), 100)
    });
    assert_eq!(asked.len(), 1);
    assert_eq!(asked[0].path, NOTES);
    assert_eq!(asked[0].query, page_one());
    let notes = got.expect("the notes read whole");
    assert_eq!(notes.len(), 1);
    assert_eq!(notes[0].body, "Rename this.");
    for row in SERVED_READS {
        if ["change-notes", "review-comments"].contains(&row.method) {
            let table = mapping().expect("the committed table reads");
            let route = table.routes.iter().find(|r| r.operation == row.operation);
            assert_eq!(
                route.and_then(|r| r.path.as_deref()),
                Some(NOTES),
                "{}",
                row.method
            );
        }
    }
}

/// A tag that names no commit is left out of the walked list, and the
/// count the site gives still holds the walk whole: the pages are
/// counted by the tags the site listed, not by the ones kept.
#[test]
fn the_tags_walk_leaves_out_a_tag_of_no_commit_and_stays_whole() {
    let page = |more: bool, cursor: Option<&str>, nodes: serde_json::Value| {
        serde_json::json!({"data": {"repository": {"refs": {
            "totalCount": 3,
            "pageInfo": {"hasNextPage": more, "endCursor": cursor},
            "nodes": nodes,
        }}}})
        .to_string()
        .into_bytes()
    };
    let first = page(
        true,
        Some("c1"),
        serde_json::json!([
            {"name": "v1", "target": {"__typename": "Commit", "oid": AT}},
            {"name": "data", "target": {"__typename": "Blob", "oid": AT}},
        ]),
    );
    let second = page(
        false,
        None,
        serde_json::json!([{"name": "v2", "target": {
            "__typename": "Tag",
            "oid": AT,
            "tagger": {"date": "2026-11-17T17:08:32+02:00"},
            "target": {"__typename": "Commit", "oid": AT},
        }}]),
    );
    let (got, asked) = through(vec![ok(&first), ok(&second)], || {
        CodeHost::default().tags(100)
    });
    assert_eq!(asked.len(), 2, "two pages, and no second walk");
    let tags = got.expect("the list reads whole");
    let names: Vec<&str> = tags.iter().map(|t| t.name.as_str()).collect();
    assert_eq!(names, ["v1", "v2"]);
    assert_eq!(tags[1].at, Some(1_794_928_112), "15:08:32 in UTC");
}
