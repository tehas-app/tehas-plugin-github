//! The laws of the runs port, over the handle, behind the host's gate of
//! each method. The project they ask is built here from the shape of
//! GitHub's answers (`Project`), so each case is one the law names;
//! where a law reads an answer GitHub gave, it says "recorded".

use std::num::NonZeroU32;

use serde_json::{json, Value};
use tehas_ports::laws::runs as laws;
use tehas_ports::{self as p, Conclusion};

use super::tests::{answered, answering, served_of, through, word};
use super::wit_site::{GuestRuns, RunFilter};
use super::*;
use crate::transport::{Answer as Given, Error, Rule};

const LIST: &str = "runs.list_runs";
const ONE: &str = "runs.run";

fn name_the_project() {
    <Site as wit_site::Guest>::configure_instance(wit_site::InstanceWords {
        owner: "acme".to_string(),
        name: "widget".to_string(),
    });
}

fn sha(c: char) -> String {
    c.to_string().repeat(40)
}

/// The run `id` of the push of `main`, made `id` seconds after ten, in
/// the shape GitHub answers: finished and passed, of the workflow `ci`.
fn run(id: u64) -> Value {
    json!({
        "id": id, "name": "ci", "head_branch": "main", "head_sha": sha('a'),
        "event": "push", "status": "completed", "conclusion": "success",
        "html_url": format!("https://github.com/acme/widget/actions/runs/{id}"),
        "created_at": format!("2026-12-22T10:{:02}:{:02}Z", id / 60, id % 60),
        "repository": {"id": 7001, "full_name": "acme/widget"},
        "head_repository": {"id": 7001, "full_name": "acme/widget"},
    })
}

/// The run `id` with each key of `words` in the place of its own.
fn with(id: u64, words: Value) -> Value {
    let mut run = run(id);
    for (key, value) in words.as_object().expect("the words") {
        run[key] = value.clone();
    }
    run
}

/// A run of GitHub's own workflows on the pull request `no`, as GitHub
/// answers some of them: it names the pull request's ref, and the project as its
/// head whether the pull request is of a fork or not.
fn of_githubs_own(id: u64, no: u64) -> Value {
    with(
        id,
        json!({"event": "dynamic", "name": "Copilot code review",
            "head_branch": format!("refs/pull/{no}/head")}),
    )
}

/// A pull request's run of the branch `branch` of a fork.
fn of_a_fork(id: u64, branch: &str) -> Value {
    with(
        id,
        json!({"event": "pull_request", "head_branch": branch,
            "head_repository": {"id": 9009, "full_name": "stranger/widget"}}),
    )
}

/// A project as GitHub answers for it: its runs, its tags and its
/// branches. The list is narrowed by the two keys GitHub has, a branch
/// by the bare name, and is newest first. A ref the host puts in no path
/// is refused before it is sent, as the host does.
#[derive(Clone, Default)]
struct Project {
    runs: Vec<Value>,
    tags: Vec<&'static str>,
    heads: Vec<&'static str>,
}

/// The header of a page that is not the last.
const NEXT: (&str, &str) = ("link", "<https://api.github.com/x?page=2>; rel=\"next\"");

fn body(value: &Value) -> Result<Given, Error> {
    answered(200, &[], &serde_json::to_vec(value).expect("JSON"))
}

/// The value `request` gives the query key or the path word `key`.
fn asks<'a>(request: &'a Outbound, key: &str) -> Option<&'a str> {
    (request.query.iter())
        .chain(&request.args)
        .find(|(k, _)| k == key)
        .map(|(_, v)| v.as_str())
}

impl Project {
    fn of(runs: Vec<Value>) -> Self {
        Project {
            runs,
            tags: Vec::new(),
            heads: vec!["main"],
        }
    }

    fn answer(&self, request: &Outbound) -> Result<Given, Error> {
        if let Some(asked) = asks(request, "ref") {
            if asked.contains('%') {
                return Err(Error::Refused(Rule::Path));
            }
            let (kind, name) = asked.split_once('/').expect("a kind and a name");
            let refs = if kind == "tags" {
                &self.tags
            } else {
                &self.heads
            };
            let found: Vec<Value> = (refs.iter().filter(|r| r.starts_with(name)))
                .map(|r| json!({"ref": format!("refs/{kind}/{r}")}))
                .collect();
            return body(&json!(found));
        }
        if let Some(id) = asks(request, "run_id") {
            return match self
                .runs
                .iter()
                .find(|r| r["id"].as_u64() == id.parse().ok())
            {
                Some(run) => body(run),
                None => answered(404, &[], br#"{"message":"Not Found"}"#),
            };
        }
        let number = |key| -> usize { asks(request, key).expect(key).parse().expect(key) };
        let (size, page) = (number("per_page"), number("page"));
        let mut runs: Vec<&Value> = (self.runs.iter())
            .filter(|r| asks(request, "head_sha").is_none_or(|w| r["head_sha"] == w))
            .filter(|r| asks(request, "branch").is_none_or(|w| r["head_branch"] == w))
            .collect();
        runs.sort_by_key(|r| {
            std::cmp::Reverse((
                r["created_at"].as_str().unwrap_or("").to_string(),
                r["id"].as_u64(),
            ))
        });
        let total = runs.len();
        let of_page: Vec<&Value> = (runs.into_iter().skip((page - 1) * size))
            .take(size)
            .collect();
        let page_of = json!({"total_count": total, "workflow_runs": of_page});
        let next: &[(&str, &str)] = if page * size < total { &[NEXT] } else { &[] };
        answered(200, next, &serde_json::to_vec(&page_of).expect("JSON"))
    }

    fn list(
        &self,
        filter: RunFilter,
        first: u32,
    ) -> (Answer<wit_site::TookRun>, Vec<Outbound>, Runs) {
        name_the_project();
        let (site, handle) = (self.clone(), Runs::default());
        let (got, asked) = answering(
            LIST,
            move |r| site.answer(r),
            || handle.list_runs(filter, first),
        );
        (got, asked, handle)
    }

    /// The numbers a list answers, and its `more`.
    fn ids(&self, filter: RunFilter, first: u32) -> (Vec<u64>, bool) {
        let took = self.list(filter, first).0.expect("the list answers");
        let ids = took.items.iter().map(|r| r.id.parse().expect("a number"));
        (ids.collect(), took.more)
    }

    fn one(&self, id: &str) -> (Answer<wit_site::Run>, Vec<Outbound>) {
        name_the_project();
        let site = self.clone();
        answering(
            ONE,
            move |r| site.answer(r),
            || Runs::default().run(id.to_string()),
        )
    }

    /// The branch the run `id` answers alone, held to the one the list
    /// gives it.
    fn branch_of(&self, id: u64) -> Option<String> {
        let one = self.one(&id.to_string()).0.expect("the run answers").branch;
        let list = self.list(every(), 100).0.expect("the list answers");
        let listed = (list.items.into_iter())
            .find(|r| r.id == id.to_string())
            .expect("the run is listed");
        assert_eq!(listed.branch, one, "the two reads agree");
        one
    }
}

fn every() -> RunFilter {
    RunFilter {
        head_commit: None,
        branch: None,
        workflow: None,
    }
}

fn on(branch: &str) -> RunFilter {
    RunFilter {
        branch: Some(branch.to_string()),
        ..every()
    }
}

fn named(workflow: &str) -> RunFilter {
    RunFilter {
        workflow: Some(workflow.to_string()),
        ..every()
    }
}

fn said(outcome: Outcome) -> String {
    word(&crate::bindings::outcome_to_world(outcome))
}

fn inconsistent() -> String {
    said(Outcome::Unread(Unread::Inconsistent))
}

fn failed<V: std::fmt::Debug>(answer: Answer<V>) -> String {
    word(&answer.expect_err("the read fails"))
}

/// The refs asked for, in order.
fn looks(asked: &[Outbound]) -> Vec<&str> {
    asked.iter().filter_map(|r| asks(r, "ref")).collect()
}

/// The answer of the list where the site gives `replies` in turn.
fn told(replies: Vec<Result<Given, Error>>, filter: RunFilter) -> (String, usize) {
    name_the_project();
    let (got, asked) = super::tests::behind(LIST, replies, || Runs::default().list_runs(filter, 5));
    (failed(got), asked.len())
}

// ------------------------------------------------- the ports' own laws

/// The handle as the ports' trait, each call behind its method's gate.
struct Port {
    project: Project,
    /// The site answers this and nothing else.
    failing: Option<Result<Given, Error>>,
}

impl Port {
    fn through<V>(&self, method: &'static str, call: impl FnOnce(&Runs) -> Answer<V>) -> p::Got<V> {
        name_the_project();
        let (site, failing) = (self.project.clone(), self.failing.clone());
        let handle = Runs::default();
        let (got, _) = answering(
            method,
            move |r| failing.clone().unwrap_or_else(|| site.answer(r)),
            || call(&handle),
        );
        got.map_err(crate::bindings::outcome_from_world)
    }
}

fn port_run(run: wit_site::Run) -> p::Run {
    use world::{CheckStatus as Status, Conclusion as End};
    let status = match run.status {
        Status::Queued => p::CheckStatus::Queued,
        Status::Running => p::CheckStatus::Running,
        Status::Done(end) => p::CheckStatus::Done(match end {
            End::Passed => Conclusion::Passed,
            End::Failed => Conclusion::Failed,
            End::Cancelled => Conclusion::Cancelled,
            End::Skipped => Conclusion::Skipped,
            End::Unknown => Conclusion::Unknown,
        }),
    };
    let mut out = p::Run::new(
        p::RunId::new(run.id.parse().expect("a number")).expect("not zero"),
        status,
        p::CommitId::new(run.head_commit).expect("a commit"),
    );
    out.branch = run.branch.map(|b| p::Branch::new(b).expect("a branch"));
    out.workflow = run.workflow;
    out.url = run.url.map(|l| p::WebLink::new(l).expect("a link"));
    out
}

impl p::Reports for Port {
    fn take_reports(&mut self) -> p::Got<Vec<p::Report>> {
        Ok(Vec::new())
    }
}

impl p::Runs for Port {
    fn runs(&mut self, filter: &p::RunFilter, first: NonZeroU32) -> p::Got<p::Took<p::Run>> {
        let filter = RunFilter {
            head_commit: filter.head_commit.as_ref().map(|c| c.as_str().to_string()),
            branch: filter.branch.as_ref().map(|b| b.as_str().to_string()),
            workflow: filter.workflow.clone(),
        };
        let took = self.through(LIST, |h| h.list_runs(filter, first.get()))?;
        let mut out = p::Took::default();
        out.items = took.items.into_iter().map(port_run).collect();
        out.more = took.more;
        Ok(out)
    }

    fn run(&mut self, id: p::RunId) -> p::Got<p::Run> {
        self.through(ONE, |h| h.run(id.get().to_string()))
            .map(port_run)
    }
}

/// A project of every kind of run: two branches, a tag, a fork's branch
/// named as ours, two workflows, and runs not finished or not passed.
fn mixed() -> Port {
    let topic = json!({"head_branch": "topic/one", "head_sha": sha('b'), "status": "in_progress", "conclusion": null});
    Port {
        project: Project {
            runs: vec![
                run(1),
                with(2, json!({"name": "release", "conclusion": "failure"})),
                of_a_fork(3, "main"),
                with(4, topic),
                with(5, json!({"head_branch": "v1.0"})),
                with(6, json!({"event": "schedule", "conclusion": "cancelled"})),
                with(
                    7,
                    json!({"name": null, "status": "queued", "conclusion": null}),
                ),
            ],
            tags: vec!["v1.0"],
            heads: vec!["main", "topic/one"],
        },
        failing: None,
    }
}

/// The four laws of the ports, over the handle.
#[test]
fn the_runs_keep_the_laws_of_their_port() {
    let ids = |ids: &[u64]| -> Vec<p::RunId> {
        ids.iter()
            .map(|n| p::RunId::new(*n).expect("not zero"))
            .collect()
    };
    let filter =
        |commit: Option<char>, branch: Option<&str>, workflow: Option<&str>| p::RunFilter {
            head_commit: commit.map(|c| p::CommitId::new(sha(c)).expect("a commit")),
            branch: branch.map(|b| p::Branch::new(b).expect("a branch")),
            workflow: workflow.map(str::to_string),
        };
    let mut port = mixed();
    for (f, want) in [
        (filter(None, None, None), &[7, 6, 5, 4, 3, 2, 1][..]),
        (filter(None, Some("main"), None), &[7, 6, 2, 1]),
        (filter(None, Some("topic/one"), None), &[4]),
        (filter(None, Some("v1.0"), None), &[]),
        (filter(None, Some("none"), None), &[]),
        (filter(Some('a'), None, None), &[7, 6, 5, 3, 2, 1]),
        (filter(None, None, Some("ci")), &[6, 5, 4, 3, 1]),
        (filter(None, None, Some("")), &[7]),
        (filter(Some('a'), Some("main"), Some("ci")), &[6, 1]),
    ] {
        let want = ids(want);
        let kept = laws::a_list_keeps_its_filter(&mut port, &f, &want);
        assert!(kept.is_ok(), "{f:?}: {kept:?}");
        if !want.is_empty() {
            let same = laws::a_listed_run_reads_back_the_same(&mut port, &f);
            assert!(same.is_ok(), "{f:?}: {same:?}");
        }
    }
    laws::an_unknown_run_is_not_found(&mut port, ids(&[8])[0]).expect("the law");
    for failing in [
        answered(
            403,
            &[],
            br#"{"message":"Resource not accessible by integration"}"#,
        ),
        answered(500, &[], b"{}"),
        answered(200, &[], b"{}"),
        Err(Error::Timeout(world::Sent::Maybe)),
    ] {
        port.failing = Some(failing);
        laws::a_failure_is_never_no_runs(&mut port).expect("the law");
    }
}

/// The served reads of the runs, whole.
#[test]
fn the_served_reads_of_the_runs() {
    assert_eq!(
        served_of("runs"),
        [
            ("runs", "list-runs", "actions.workflow_runs"),
            ("runs", "list-runs-refs", "git.matching_refs"),
            ("runs", "run", "actions.run"),
            ("runs", "run-refs", "git.matching_refs"),
        ]
    );
}

// ----------------------------------------------- the requests, exactly

/// The newest run of a branch, as a cycle asks it: one page under the
/// branch's key and one look at the tags.
#[test]
fn the_newest_run_of_a_branch_is_two_requests() {
    let (got, asked, _) = Project::of(vec![run(1), run(2)]).list(on("main"), 1);
    let took = got.expect("the list answers");
    assert_eq!((took.items.len(), took.more), (1, true));
    let newest = &took.items[0];
    assert_eq!(
        (newest.id.as_str(), newest.branch.as_deref()),
        ("2", Some("main"))
    );
    assert_eq!(
        newest.url.as_deref(),
        Some("https://github.com/acme/widget/actions/runs/2")
    );
    assert_eq!(
        (newest.workflow.as_str(), &newest.head_commit),
        ("ci", &sha('a'))
    );
    let pairs =
        |r: &Outbound| -> Vec<String> { r.query.iter().map(|(k, v)| format!("{k}={v}")).collect() };
    assert_eq!(asked.len(), 2);
    assert_eq!(asked[0].path, "/repos/{owner}/{repo}/actions/runs");
    assert_eq!(
        pairs(&asked[0]),
        [
            "branch=main",
            "exclude_pull_requests=true",
            "per_page=100",
            "page=1"
        ]
    );
    assert_eq!(
        asked[1].path,
        "/repos/{owner}/{repo}/git/matching-refs/{ref}"
    );
    assert_eq!(looks(&asked), ["tags/main"]);
}

/// Every page of a list, and one run, is asked for without the pull
/// requests of each run, which no answer here uses.
#[test]
fn the_runs_are_asked_for_without_their_pull_requests() {
    let without = |r: &&Outbound| asks(r, "exclude_pull_requests") == Some("true");
    let project = Project::of(many(250));
    let commit = RunFilter {
        head_commit: Some(sha('a')),
        ..every()
    };
    for filter in [every(), on("main"), commit, named("ci")] {
        let (got, asked, _) = project.list(filter, 250);
        assert_eq!(got.expect("the list answers").items.len(), 250);
        let pages: Vec<&Outbound> = (asked.iter())
            .filter(|r| asks(r, "page").is_some())
            .collect();
        assert_eq!(pages.len(), 3);
        assert!(pages.iter().all(without));
    }
    let (got, asked) = project.one("1");
    assert!(got.is_ok() && asked.first().is_some_and(|r| without(&r)));
}

/// Each request of the runs is guarded: its answer is measured before it
/// is parsed, and one past the line is never opened.
#[test]
fn an_answer_too_large_to_parse_is_refused_before_it_is() {
    let project = Project::of(vec![run(1)]);
    let (_, listed, _) = project.list(every(), 1);
    let (_, one) = project.one("1");
    assert_eq!((listed.len(), one.len()), (2, 2));
    assert!(listed.iter().chain(&one).all(reads_as_json));
    let huge = vec![b'{'; 100_000];
    assert_eq!(
        told(vec![answered(200, &[], &huge)], every()),
        (said(Outcome::Unread(Unread::TooLarge)), 1)
    );
}

/// Words no request can carry are refused with nothing sent, recorded.
#[test]
fn words_that_break_their_rule_are_refused_unasked() {
    let project = Project::of(vec![run(1)]);
    let commit = RunFilter {
        head_commit: Some("abc".to_string()),
        ..every()
    };
    let invalid = said(Outcome::Refused(Refusal::Invalid));
    for (filter, first) in [(every(), 0), (commit, 5), (on("a..b"), 5), (on(""), 5)] {
        let (got, asked, handle) = project.list(filter, first);
        assert_eq!((failed(got), asked.len()), (invalid.clone(), 0));
        let rows = handle.take_reports();
        assert_eq!((rows.len(), rows[0].calls), (1, 1));
    }
    for id in [
        "",
        "0",
        "07",
        "+7",
        "-1",
        "x",
        "1/2",
        "99999999999999999999",
    ] {
        let (got, asked) = project.one(id);
        assert_eq!((failed(got), asked.len()), (invalid.clone(), 0), "{id:?}");
    }
}

/// While the host names no project no run can be known as its own.
#[test]
fn with_no_project_named_the_runs_are_refused_unasked() {
    let unsupported = said(Outcome::Refused(Refusal::Unsupported));
    let (got, asked) = through(Vec::new(), || Runs::default().list_runs(every(), 1));
    assert_eq!((failed(got), asked.len()), (unsupported.clone(), 0));
    let (got, asked) = through(Vec::new(), || Runs::default().run("7".to_string()));
    assert_eq!((failed(got), asked.len()), (unsupported, 0));
}

// ------------------------------------------------------- list and more

fn many(n: u64) -> Vec<Value> {
    (1..=n).map(run).collect()
}

/// A `first` past one page reads the next pages, and `more` is told at
/// each edge.
#[test]
fn more_is_told_past_one_page() {
    let project = Project::of(many(250));
    for (first, want, more, pages) in [
        (99, 99, true, 1),
        (100, 100, true, 1),
        (101, 101, true, 2),
        (249, 249, true, 3),
        (250, 250, false, 3),
        (251, 250, false, 3),
        (u32::MAX, 250, false, 3),
    ] {
        let (got, asked, _) = project.list(every(), first);
        let took = got.expect("the list answers");
        assert_eq!((took.items.len(), took.more), (want, more), "first {first}");
        assert_eq!(took.items[0].id, "250");
        assert_eq!(asked.len() - looks(&asked).len(), pages, "first {first}");
    }
}

/// What a thousand runs do not settle is never a shortened list.
#[test]
fn a_list_ten_pages_do_not_settle_is_inconsistent() {
    let project = Project::of(many(1001));
    let (got, asked, _) = project.list(every(), 1000);
    let took = got.expect("the list answers");
    assert_eq!((took.items.len(), took.more), (1000, true));
    assert_eq!(asked.len(), 11);
    // Every run is taken: the first page says ten will not do.
    let (got, asked, _) = project.list(every(), 1001);
    assert_eq!((failed(got), asked.len()), (inconsistent(), 1));
    // The eleventh page may hold a match.
    let (got, asked, _) = project.list(named("release"), 1);
    assert_eq!((failed(got), asked.len()), (inconsistent(), 10));
    // A list of a thousand is whole.
    let (got, asked, _) = Project::of(many(1000)).list(named("release"), 1);
    let took = got.expect("the list answers");
    assert_eq!((took.items.len(), took.more, asked.len()), (0, false, 10));
}

/// GitHub may end a list by branch or commit at a thousand runs, so one
/// that long is never told as whole, whatever its count says.
#[test]
fn a_list_by_a_key_of_a_thousand_runs_is_never_whole() {
    let commit = || RunFilter {
        head_commit: Some(sha('a')),
        ..every()
    };
    let by_name = |filter| RunFilter {
        workflow: Some("release".to_string()),
        ..filter
    };
    let project = Project::of(many(1000));
    for filter in [commit(), on("main"), by_name(commit()), by_name(on("main"))] {
        let (got, asked, _) = project.list(filter, 1000);
        let pages = asked.len() - looks(&asked).len();
        assert_eq!((failed(got), pages), (inconsistent(), 10));
    }
    // One match more than was asked is proof enough.
    for filter in [commit(), on("main")] {
        let took = project.list(filter, 999).0.expect("the list answers");
        assert_eq!((took.items.len(), took.more), (999, true));
    }
    // A stranger's runs of a branch of that name hide none of ours.
    let strangers = (1..=1000).map(|id| of_a_fork(id, "main")).collect();
    let (got, _, _) = Project::of(strangers).list(on("main"), 1);
    assert_eq!(failed(got), inconsistent());
    // Below it the count is the end.
    let project = Project::of(many(999));
    for (filter, items) in [(commit(), 999), (on("main"), 999), (by_name(commit()), 0)] {
        let took = project.list(filter, 1000).0.expect("the list answers");
        assert_eq!((took.items.len(), took.more), (items, false));
    }
}

/// A page that names a next one is never the last, whatever the count
/// says.
#[test]
fn a_page_with_a_next_one_is_never_the_last() {
    let page = |runs: Vec<Value>| {
        let page = json!({"total_count": runs.len(), "workflow_runs": runs});
        answered(200, &[NEXT], &serde_json::to_vec(&page).expect("JSON"))
    };
    for n in [0, 1, 5, 100] {
        let got = told(vec![page(many(n))], named("release"));
        assert_eq!(got, (inconsistent(), 1), "{n}");
    }
    assert_eq!(told(vec![page(many(5))], every()), (inconsistent(), 1));
}

/// A workflow's match on a later page is found, and one more match than
/// asked is what says `more`.
#[test]
fn a_workflows_runs_are_found_past_the_first_page() {
    let mut runs = many(250);
    for i in [9, 119] {
        runs[i]["name"] = json!("release");
    }
    let project = Project::of(runs);
    assert_eq!(project.ids(named("release"), 1), (vec![120], true));
    assert_eq!(project.ids(named("release"), 2), (vec![120, 10], false));
    assert_eq!(project.ids(named("Release"), 2), (vec![], false));
}

/// Two runs of one second stand by the larger id, whatever the order
/// the site gave them in.
#[test]
fn runs_of_one_second_stand_by_their_id() {
    let at = |id| with(id, json!({"created_at": "2026-12-22T10:00:00Z"}));
    let page = json!({"total_count": 4, "workflow_runs": [run(1), at(5), at(9), at(7)]});
    name_the_project();
    let (got, _) = super::tests::behind(LIST, vec![body(&page), body(&json!([]))], || {
        Runs::default().list_runs(every(), 3)
    });
    let took = got.expect("the list answers");
    let ids: Vec<&str> = took.items.iter().map(|r| r.id.as_str()).collect();
    assert_eq!((ids, took.more), (vec!["1", "9", "7"], true));
}

/// Pages that disagree are no list.
#[test]
fn pages_that_disagree_are_inconsistent() {
    let page =
        |total: u64, runs: Vec<Value>| body(&json!({"total_count": total, "workflow_runs": runs}));
    let full = |total| page(total, many(100));
    for (why, replies, asked) in [
        ("fewer than the count", vec![page(3, many(2))], 1),
        ("none of a count", vec![page(3, Vec::new())], 1),
        ("more than the count", vec![page(1, many(2))], 1),
        ("one run twice", vec![page(2, vec![run(1), run(1)])], 1),
        (
            "one run twice, in a count of one",
            vec![page(1, vec![run(1), run(1)])],
            1,
        ),
        (
            "the count moves to what was read",
            vec![full(102), page(101, vec![run(101)])],
            2,
        ),
        (
            "the count moves",
            vec![full(101), page(102, vec![run(101)])],
            2,
        ),
        (
            "a run comes again",
            vec![full(101), page(101, vec![run(100)])],
            2,
        ),
        ("a page of none", vec![full(101), page(101, Vec::new())], 2),
    ] {
        assert_eq!(told(replies, named("x")), (inconsistent(), asked), "{why}");
    }
}

/// A run the site gives past the filter's own keys is no answer to it.
#[test]
fn a_run_the_keys_did_not_ask_for_is_inconsistent() {
    let page = || body(&json!({"total_count": 1, "workflow_runs": [run(1)]}));
    let commit = RunFilter {
        head_commit: Some(sha('b')),
        ..every()
    };
    for filter in [on("other"), commit] {
        assert_eq!(told(vec![page()], filter), (inconsistent(), 1));
    }
}

// ------------------------------------------------------ branch and tag

/// An event that runs for a branch alone needs no look, and neither does
/// a release, which is a tag's, or a run that names no ref.
#[test]
fn an_event_of_one_kind_is_told_with_no_look() {
    for (event, head, want) in [
        ("pull_request", json!("main"), Some("main")),
        ("schedule", json!("main"), Some("main")),
        ("workflow_run", json!("main"), Some("main")),
        ("release", json!("main"), None),
        ("push", json!(null), None),
        ("deployment", json!(""), None),
    ] {
        let project = Project::of(vec![with(1, json!({"event": event, "head_branch": head}))]);
        let (got, asked) = project.one("1");
        assert_eq!(
            got.expect("the run answers").branch.as_deref(),
            want,
            "{event}"
        );
        assert_eq!(asked.len(), 1, "{event}");
    }
}

/// Every other event, one this copy does not know among them, is told
/// by the refs the project holds now.
#[test]
fn an_either_way_event_is_told_by_the_refs() {
    for event in [
        "push",
        "workflow_dispatch",
        "create",
        "deployment",
        "merge_group",
        "deployment_status",
        "registry_package",
        "workflow_call",
        "dynamic",
        "new_one",
    ] {
        let mut project = Project::of(vec![with(1, json!({"event": event, "head_branch": "v1"}))]);
        // A name that only begins as the one asked is another ref.
        (project.tags, project.heads) = (vec!["v1.0"], vec!["v1.0"]);
        assert_eq!(
            project.branch_of(1).as_deref(),
            Some("v1"),
            "{event}: no tag"
        );
        assert_eq!(looks(&project.one("1").1), ["tags/v1"]);

        project.tags = vec!["v1", "v1.0"];
        assert_eq!(project.branch_of(1), None, "{event}: a tag alone");
        assert_eq!(looks(&project.one("1").1), ["tags/v1", "heads/v1"]);
        assert_eq!(project.ids(on("v1"), 5), (vec![], false));

        project.heads = vec!["v1"];
        for got in [
            failed(project.one("1").0),
            failed(project.list(every(), 5).0),
            failed(project.list(on("v1"), 5).0),
        ] {
            assert_eq!(got, inconsistent(), "{event}: both");
        }
    }
}

/// The ref of a pull request is no branch, whatever the event, and is
/// told with no look: more of them than the bound of names spoil no
/// list. A fork's pull request has the shape of the project's own.
#[test]
fn a_pull_requests_own_ref_is_no_branch() {
    let own = Project::of(vec![run(1), of_githubs_own(2, 13_916)]);
    let (got, asked) = own.one("2");
    assert_eq!(got.expect("the run answers").branch, None);
    assert_eq!(asked.len(), 1);
    assert_eq!(own.branch_of(2), None);
    assert_eq!(own.ids(on("main"), 5), (vec![1], false));
    for event in ["push", "pull_request", "deployment_status", "new_one"] {
        for name in ["refs/pull/7/head", "refs/pull/7/merge"] {
            let words = json!({"event": event, "head_branch": name});
            let (got, asked) = Project::of(vec![with(1, words)]).one("1");
            let branch = got.expect("the run answers").branch;
            assert_eq!((branch, asked.len()), (None, 1), "{event} {name}");
        }
    }
    let many = (1..=30).map(|id| of_githubs_own(id, id)).collect();
    let (got, asked, _) = Project::of(many).list(every(), 30);
    let took = got.expect("the list answers");
    assert!(took.items.iter().all(|run| run.branch.is_none()));
    assert_eq!((took.items.len(), took.more, asked.len()), (30, false, 1));
}

/// A name the host puts in no path cannot be told, and is never the
/// caller's fault; a run that needs no look is answered.
#[test]
fn a_name_no_path_can_carry_is_inconsistent() {
    let odd = |id, event| with(id, json!({"head_branch": "a%b", "event": event}));
    let project = Project::of(vec![run(1), odd(2, "push")]);
    let commit = RunFilter {
        head_commit: Some(sha('a')),
        ..every()
    };
    for filter in [every(), commit, named("ci"), on("a%b")] {
        assert_eq!(failed(project.list(filter, 5).0), inconsistent());
    }
    assert_eq!(failed(project.one("2").0), inconsistent());
    assert_eq!(project.ids(on("main"), 5), (vec![1], false));

    let project = Project::of(vec![run(1), odd(2, "pull_request"), of_a_fork(3, "a%b")]);
    assert_eq!(project.branch_of(2).as_deref(), Some("a%b"));
    assert_eq!(project.branch_of(3), None);
    assert_eq!(project.ids(on("a%b"), 5), (vec![2], false));
}

/// A look that fails is the read's own failure: never "no tag", and
/// never a run that is not found.
#[test]
fn a_look_that_fails_fails_the_read() {
    let forbidden = said(Outcome::Forbidden);
    let other = json!([{"ref": "refs/tags/other"}]);
    for (why, look, want) in [
        ("404", answered(404, &[], b"{}"), inconsistent()),
        ("403", answered(403, &[], b"{}"), forbidden),
        (
            "no list",
            body(&json!({})),
            said(Outcome::Unread(Unread::Malformed)),
        ),
        (
            "no ref",
            body(&json!([{}])),
            said(Outcome::Unread(Unread::Malformed)),
        ),
        ("another ref", body(&other), inconsistent()),
        ("cut", answered(200, &[NEXT], b"[]"), inconsistent()),
    ] {
        name_the_project();
        let (got, asked) = super::tests::behind(ONE, vec![body(&run(1)), look.clone()], || {
            Runs::default().run("1".to_string())
        });
        assert_eq!((failed(got), asked.len()), (want.clone(), 2), "{why}");
        let page = body(&json!({"total_count": 1, "workflow_runs": [run(1)]}));
        assert_eq!(told(vec![page, look], on("main")), (want, 2), "{why}");
    }
}

/// Each name is asked once, those of the runs answered alone, and past
/// the bound none is.
#[test]
fn the_looks_of_one_list_are_bounded() {
    let runs = |n: u64| -> Vec<Value> {
        (1..=n)
            .flat_map(|i| {
                let name = json!({"head_branch": format!("b{i:03}")});
                [with(2 * i, name.clone()), with(2 * i + 1, name)]
            })
            .collect()
    };
    let project = Project::of(runs(20));
    let (got, asked, _) = project.list(every(), 100);
    assert_eq!(got.expect("the list answers").items.len(), 40);
    assert_eq!(asked.len(), 21);
    let project = Project::of(runs(21));
    let (got, asked, _) = project.list(every(), 100);
    assert_eq!((failed(got), asked.len()), (inconsistent(), 1));
    let (got, asked, _) = project.list(every(), 4);
    assert!(got.expect("the list answers").more);
    assert_eq!(
        looks(&asked).len(),
        2,
        "the runs left out are not asked for"
    );
}

// ------------------------------------------------------ forks, projects

/// A fork's run of a branch named as ours is of no branch here, and the
/// newest run of `main` is never a stranger's.
#[test]
fn a_forks_run_is_of_no_branch_of_this_project() {
    let project = Project::of(vec![
        with(1, json!({"conclusion": "failure"})),
        of_a_fork(2, "main"),
        of_a_fork(3, "main"),
    ]);
    assert_eq!(project.ids(on("main"), 1), (vec![1], false));
    assert_eq!(project.ids(every(), 5), (vec![3, 2, 1], false));
    assert_eq!(project.branch_of(3), None);
    for event in [
        "pull_request",
        "pull_request_review",
        "pull_request_review_comment",
        "pull_request_target",
        "push",
    ] {
        let mut strangers = of_a_fork(2, "main");
        strangers["event"] = json!(event);
        let project = Project::of(vec![run(1), strangers]);
        assert_eq!(project.branch_of(2), None, "{event}");
        assert_eq!(project.ids(on("main"), 1), (vec![1], false), "{event}");
    }
}

/// GitHub's description lets no `head_repository` be null. A pull
/// request's null is a fork that is gone, and spoils no list; another
/// event's does not say whose the run is.
#[test]
fn a_head_repository_that_is_null_is_a_gone_forks_or_untold() {
    let gone = |id, event| with(id, json!({"event": event, "head_repository": null}));
    let project = Project::of(vec![run(1), gone(2, "pull_request")]);
    assert_eq!(project.branch_of(2), None);
    assert_eq!(project.ids(on("main"), 5), (vec![1], false));

    let project = Project::of(vec![run(1), gone(2, "push")]);
    assert_eq!(failed(project.one("2").0), inconsistent());
    assert_eq!(failed(project.list(on("main"), 5).0), inconsistent());
    // Where the answer does not depend on it, it is no failure.
    assert_eq!(project.ids(named("release"), 5), (vec![], false));
    assert_eq!(Project::of(vec![gone(1, "release")]).branch_of(1), None);
}

/// A run of another project, or a page of another run, is never taken.
#[test]
fn a_run_of_another_project_is_never_answered() {
    let elsewhere = json!({"repository": {"id": 8, "full_name": "acme/other"},
        "head_repository": {"id": 8, "full_name": "acme/other"},
        "html_url": "https://github.com/acme/other/actions/runs/1"});
    let page = json!({"html_url": "https://github.com/acme/widget/actions/runs/2"});
    for words in [elsewhere, page] {
        let project = Project::of(vec![with(1, words)]);
        assert_eq!(failed(project.one("1").0), inconsistent());
        assert_eq!(failed(project.list(every(), 5).0), inconsistent());
    }
    name_the_project();
    let (got, asked) = super::tests::behind(ONE, vec![body(&run(2))], || {
        Runs::default().run("1".to_string())
    });
    assert_eq!((failed(got), asked.len()), (inconsistent(), 1));
}

// --------------------------------------------- status, and what is unread

/// A run's status is a check's, and no word but the two that pass is a
/// pass.
#[test]
fn a_status_folds_as_a_checks_does() {
    for (status, conclusion, want) in [
        ("completed", json!("success"), "Done(Passed)"),
        ("completed", json!("neutral"), "Done(Passed)"),
        ("completed", json!("skipped"), "Done(Skipped)"),
        ("completed", json!("failure"), "Done(Failed)"),
        ("completed", json!("timed_out"), "Done(Failed)"),
        ("completed", json!("startup_failure"), "Done(Failed)"),
        ("completed", json!("cancelled"), "Done(Cancelled)"),
        ("completed", json!("action_required"), "Done(Unknown)"),
        ("completed", json!("stale"), "Done(Unknown)"),
        ("completed", json!("a_new_word"), "Done(Unknown)"),
        ("completed", json!(null), "Done(Unknown)"),
        ("in_progress", json!(null), "Running"),
        ("queued", json!(null), "Queued"),
        ("waiting", json!(null), "Queued"),
        ("in_progress", json!("success"), "Running"),
    ] {
        let words = json!({"status": status, "conclusion": conclusion});
        let got = Project::of(vec![with(1, words)]).one("1").0;
        let got = got.expect("the run answers").status;
        let short = format!("{got:?}")
            .replace("CheckStatus::", "")
            .replace("Conclusion::", "");
        assert_eq!(short, want, "{status} {conclusion}");
    }
}

/// An answer that lacks a word every run has does not read, and is never
/// an empty list or a default.
#[test]
fn a_run_that_lacks_a_word_is_malformed() {
    let malformed = said(Outcome::Unread(Unread::Malformed));
    for key in [
        "id",
        "head_branch",
        "head_sha",
        "event",
        "status",
        "html_url",
        "created_at",
        "repository",
        "head_repository",
    ] {
        let mut lacking = run(1);
        lacking.as_object_mut().expect("a run").remove(key);
        let page = body(&json!({"total_count": 1, "workflow_runs": [lacking]}));
        assert_eq!(told(vec![page], every()), (malformed.clone(), 1), "{key}");
    }
    for page in [
        &b"[]"[..],
        b"{}",
        b"not json",
        br#"{"total_count":0}"#,
        br#"{"workflow_runs":[]}"#,
    ] {
        let got = told(vec![answered(200, &[], page)], every());
        assert_eq!(got, (malformed.clone(), 1));
    }
    let over = json!({"total_count": 101, "workflow_runs": many(101)});
    assert_eq!(told(vec![body(&over)], every()), (malformed, 1));
}

/// A run without a name names no workflow.
#[test]
fn a_run_without_a_name_names_no_workflow() {
    let mut bare = run(1);
    bare.as_object_mut().expect("a run").remove("name");
    for run in [bare, with(1, json!({"name": null}))] {
        let got = Project::of(vec![run]).one("1").0;
        assert_eq!(got.expect("the run answers").workflow, "");
    }
}

/// A run the project does not hold is not found, and a token that may
/// not read runs is GitHub's refusal; each is one request, recorded.
#[test]
fn an_absent_run_and_a_refused_token_keep_their_words() {
    let (got, asked) = Project::of(vec![run(1)]).one("2");
    assert_eq!((failed(got), asked.len()), (said(Outcome::NotFound), 1));
    let refusal = || {
        answered(
            403,
            &[],
            br#"{"message":"Resource not accessible by integration"}"#,
        )
    };
    let forbidden = said(Outcome::Forbidden);
    assert_eq!(told(vec![refusal()], on("main")), (forbidden.clone(), 1));
    name_the_project();
    let handle = Runs::default();
    let (got, asked) = super::tests::behind(ONE, vec![refusal()], || handle.run("1".to_string()));
    assert_eq!((failed(got), asked.len()), (forbidden, 1));
    let rows = handle.take_reports();
    assert_eq!((rows.len(), rows[0].calls), (1, 1));
}

// ------------------------------------------------------------- recorded

/// GitHub's recorded list of a commit's runs. It was recorded without
/// the key `exclude_pull_requests`, which this read sends. The look at the tags has no recording, so its empty answer is
/// built here.
#[test]
fn a_recorded_list_of_a_commit_answers_its_runs() {
    let commit = "e1".repeat(20);
    let recorded: &[u8] = include_bytes!("../../tests/recorded/rec-widget/actions-runs-head-sha-e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1-per-page-100-page-1.json");
    name_the_project();
    let filter = RunFilter {
        head_commit: Some(commit.clone()),
        ..every()
    };
    let replies = vec![answered(200, &[], recorded), body(&json!([]))];
    let (got, asked) = super::tests::behind(LIST, replies, || Runs::default().list_runs(filter, 5));
    let took = got.expect("the list answers");
    let seen: Vec<_> = (took.items.iter())
        .map(|r| {
            (
                r.id.as_str(),
                r.workflow.as_str(),
                format!("{:?}", r.status),
            )
        })
        .collect();
    let shown = |id, name, end: world::Conclusion| {
        (id, name, format!("{:?}", world::CheckStatus::Done(end)))
    };
    assert_eq!(
        seen,
        [
            shown("50990815965", "build", world::Conclusion::Passed),
            shown("50990815931", "test-b", world::Conclusion::Passed),
            shown("50990815853", "test-a", world::Conclusion::Failed),
        ]
    );
    assert!(!took.more);
    assert!((took.items.iter())
        .all(|r| r.branch.as_deref() == Some("checks") && r.head_commit == commit));
    let keys: Vec<(&str, &str)> = (asked[0].query.iter())
        .map(|(k, v)| (k.as_str(), v.as_str()))
        .collect();
    assert_eq!(
        keys,
        [
            ("head_sha", commit.as_str()),
            ("exclude_pull_requests", "true"),
            ("per_page", "100"),
            ("page", "1")
        ]
    );
    assert_eq!(looks(&asked), ["tags/checks"]);
}
