//! The checks reader (10.2, the `checks` read): a commit's check runs
//! and status contexts over GitHub's rest API, as the factory's
//! `port/code_host/checks.rs` reads the REST half (`checks_of` and its
//! own helpers): the check runs page (`filter=all`, every run on the
//! commit) and the combined status page, a page of a hundred at a time,
//! the runs folded to the newest of each App, workflow and event and
//! name for GitHub Actions and of each App, check suite and name for
//! any other (Decided 129, as amended 2026-11-25), then the status
//! contexts, each one's newest state held as a run named by its context,
//! and `overall` of all of them. A failure of any read fails the whole:
//! the runs alone are never an answer, and the whole answer is bounded:
//! runs and contexts past [`tehas_ports::ALL_MAX`] together are the cut,
//! known from the two first pages' counts before any further page. The
//! workflow and event of each suite of GitHub Actions come from one
//! paged read of the commit's workflow runs, never one per suite, asked
//! only when a run of GitHub Actions is held; a refusal to read it says
//! the App lacks the `actions: read` permission, as
//! [`WORKFLOW_RUNS_FORBIDDEN`] words it, and the whole read is
//! `Forbidden` — a checks read that was not granted is a refusal, never
//! an empty answer and never a missing one.
//!
//! Like the other readers, this module builds no request and makes no
//! effect: each read names its operation and hands its call to an
//! [`Ask`], and a 2xx answer is read by the typed functions here — a
//! body that lacks a field every item has is `Unread(Malformed)`, a
//! list whose pages disagree is `Unread(Inconsistent)`, and the site's
//! failure passes on as it came (the status table, `src/status.rs`, is
//! the one owner of what a status reads as). The parity reference is
//! the factory's `checks_of`, `workflows_of`, `checks_page`,
//! `checks_whole`, `folded`, `newest_of_each`, `read_runs`,
//! `read_workflow_runs`, `read_statuses`, `run_status`, `status_state`
//! and `started`, each cited where its rule is kept. The GraphQL
//! branch-checks half is not here: it lives in `src/reads_graphql.rs`.
//! Nothing calls this reader yet; its method unit joins the export when
//! the table gains its routes (tehas-factory#3325).

use std::collections::{BTreeMap, BTreeSet};

use serde_json::Value;
use tehas_ports::{Outcome, Refusal, Unread};

use crate::bindings::exports::tehas::adapter::site as wit_site;
use crate::bindings::tehas::adapter::outcome as wit_out;
use crate::reads_rest::issue::Ask;
use crate::routes::{self, Call};

/// A page of the commit's check runs (`filter=all`, and `check_name`
/// where the read asks one name).
pub const CHECK_RUNS: &str = "commits.check_runs";

/// A page of the commit's combined status contexts.
pub const STATUSES: &str = "commits.statuses";

/// A page of the commit's workflow runs, the one read that says which
/// workflow and event each suite of GitHub Actions runs.
pub const WORKFLOW_RUNS: &str = "actions.workflow_runs";

/// The word the export gives the poll where the site refuses the
/// workflow runs read: an App made before the read needs `actions:
/// read`. The line of the factory's `workflows_of`, held here until the
/// method unit gives it.
pub const WORKFLOW_RUNS_FORBIDDEN: &str = "the App cannot read workflow runs (actions: read)";

/// The slug of GitHub Actions' App, the one App whose check suites are
/// workflow runs. The same on GitHub Enterprise Server, where the App's
/// id differs: so the App is known by its slug, never by its id.
const ACTIONS: &str = "github-actions";

/// The most a page of a list the site counts holds, and the most the
/// one question takes as whole: a list this long may hold more than it
/// gives, so the read asks the next page.
const ONE_PAGE: usize = 100;

/// One page of a list the site counts: its count, and each item with
/// the key that names it once in the list.
pub type Counted<K, T = wit_out::Check> = (u64, Vec<(K, T)>);

/// The workflow a suite of GitHub Actions runs, and the event that ran
/// it.
type Ran = (u64, String);

/// What names a check run: its id, the App that made it, whether that
/// App is GitHub Actions, its check suite (for GitHub Actions, one
/// workflow run) and when it started.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Run {
    /// The run's REST number.
    pub id: u64,
    /// The App that made it.
    pub app: u64,
    /// Whether that App is GitHub Actions, known by its slug.
    pub actions: bool,
    /// Its check suite: for GitHub Actions, one workflow run.
    pub suite: u64,
    /// When it started, as the site says it.
    pub started: Started,
}

/// When a check run started, as the site says it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Started {
    /// At this time, in Unix seconds.
    At(i64),
    /// Not yet: no `started_at`, or null, as a queued run (a fresh
    /// re-run) has.
    Not,
    /// A `started_at` that is not a time of the form GitHub writes.
    Bad,
}

/// What a check run is folded by. A run of GitHub Actions whose suite
/// the commit's workflow runs map is held by its App, workflow, event
/// and name, so a newer run of the same workflow and event, scheduled or
/// re-run, supersedes; any other by its App, suite and name, as Decided
/// 129 has it.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
enum Fold {
    Workflow {
        app: u64,
        workflow: u64,
        event: String,
        name: String,
    },
    Suite {
        app: u64,
        suite: u64,
        name: String,
    },
}

/// An unread answer as the ports' outcome.
fn unread(word: Unread) -> Outcome {
    Outcome::Unread(word)
}

/// The commit a read asks by, checked before any request by the table's
/// own `sha` rule: the runs and the statuses of a commit the table
/// cannot name are no read to make, `Refused(Invalid)`.
fn asked_commit(word: &str) -> Result<String, Outcome> {
    if routes::check_value("sha", word).is_ok() {
        Ok(word.to_string())
    } else {
        Err(Outcome::Refused(Refusal::Invalid))
    }
}

/// The words of one page call: the caller's arguments, the page size
/// and the page under the routes' `number` rule, and nothing else.
fn page_call(arguments: Vec<(String, String)>, query: Vec<(String, String)>) -> Call {
    Call {
        arguments,
        query,
        variables: Vec::new(),
        body: None,
        trigger: None,
    }
}

/// The paging pairs of one page: a hundred to a page, page `page`.
fn paging(page: usize) -> Vec<(String, String)> {
    vec![
        ("per_page".to_string(), ONE_PAGE.to_string()),
        ("page".to_string(), page.to_string()),
    ]
}

/// The checks read, as the factory reads it (`port/code_host/checks.rs`,
/// `checks_of`): every run on the commit (`filter=all`), folded by
/// `newest_of_each` — two Apps' runs of one name, or two workflows' jobs
/// of one name, stay apart whatever GitHub's own `latest` would keep
/// (Decided 129), and a newer run of the same workflow and event,
/// scheduled or re-run, supersedes an older one (amended 2026-11-25) —
/// then the combined status, the newest state of each context. Each list
/// is read whole, a page of a hundred at a time, and the answer is whole
/// up to `ALL_MAX` runs and contexts together: past it, `Unread(Cut)`,
/// known from the two first pages' counts before any further page. Asked
/// by name, the runs of that name (`check_name`) and the context of
/// that name; the bound holds every context read. The workflow runs come
/// only when a run of GitHub Actions is held, and a read of them that
/// the site refuses is `Forbidden`, words beside it given by
/// [`WORKFLOW_RUNS_FORBIDDEN`]; any other failure of it fails the whole
/// read, for the runs cannot be folded without it.
pub fn checks<A: Ask>(
    host: &mut A,
    at: &str,
    name: Option<&str>,
) -> Result<wit_site::Checks, Outcome> {
    let at = asked_commit(at)?;
    let runs_at = |page: usize| {
        let mut query = vec![("filter".to_string(), "all".to_string())];
        query.extend(paging(page));
        if let Some(name) = name {
            query.push(("check_name".to_string(), name.to_string()));
        }
        page_call(vec![("sha".to_string(), at.clone())], query)
    };
    let statuses_at = |page: usize| page_call(vec![("sha".to_string(), at.clone())], paging(page));
    let first_runs = checks_page(host, CHECK_RUNS, runs_at(1), read_runs)?;
    let first_statuses = checks_page(host, STATUSES, statuses_at(1), read_statuses)?;
    // The counts say the whole before any further page is read: past
    // `ALL_MAX` runs and contexts together is the cut, with no page
    // asked (`checks_of`).
    if first_runs.0.saturating_add(first_statuses.0) > u64::from(tehas_ports::ALL_MAX.get()) {
        return Err(unread(Unread::Cut));
    }
    let runs = checks_whole(host, CHECK_RUNS, runs_at, read_runs, first_runs)?;
    // Which workflow and event each suite of GitHub Actions runs comes
    // from one paged read of the commit's workflow runs, never one per
    // suite, asked only when a run of GitHub Actions is held
    // (`workflows_of`).
    let workflows = if runs.iter().any(|(run, _)| run.actions) {
        workflows_of(host, &at)?
    } else {
        BTreeMap::new()
    };
    let statuses = checks_whole(host, STATUSES, statuses_at, read_statuses, first_statuses)?;
    let statuses = statuses.into_iter().map(|(_, status)| status).collect();
    folded(runs, &workflows, statuses, name)
}

/// One page of a list the site counts, read. A count past `ALL_MAX` is
/// `Unread(Cut)`; a body that is not such a page is `Unread(Malformed)`
/// (`checks_page`).
fn checks_page<A: Ask, K, T>(
    host: &mut A,
    operation: &str,
    call: Call,
    read: fn(&[u8]) -> Option<Counted<K, T>>,
) -> Result<Counted<K, T>, Outcome> {
    let answer = host.ask(operation, call)?;
    let page = read(&answer.body).ok_or_else(|| unread(Unread::Malformed))?;
    if page.0 > u64::from(tehas_ports::ALL_MAX.get()) {
        return Err(unread(Unread::Cut));
    }
    Ok(page)
}

/// A list read whole from its first page on, from `call` of each next
/// page: the same count on every page, no key twice, and the items
/// adding up to the count. A page that moves under the read, or a short
/// page with more to come, is `Unread(Inconsistent)` (`checks_whole`).
fn checks_whole<A: Ask, K: Ord + Clone, T>(
    host: &mut A,
    operation: &str,
    call: impl Fn(usize) -> Call,
    read: fn(&[u8]) -> Option<Counted<K, T>>,
    first: Counted<K, T>,
) -> Result<Vec<(K, T)>, Outcome> {
    let total = first.0;
    let mut items = Vec::new();
    let mut keys = BTreeSet::new();
    let mut page = first;
    for next in 2usize.. {
        if page.0 != total {
            return Err(unread(Unread::Inconsistent));
        }
        let empty = page.1.is_empty();
        for (key, item) in page.1 {
            if !keys.insert(key.clone()) {
                return Err(unread(Unread::Inconsistent));
            }
            items.push((key, item));
        }
        let held = items.len() as u64;
        if held == total {
            return Ok(items);
        }
        if held > total || empty {
            return Err(unread(Unread::Inconsistent));
        }
        page = checks_page(host, operation, call(next), read)?;
    }
    Err(unread(Unread::Inconsistent))
}

/// The workflow and event of each check suite of GitHub Actions on the
/// commit: one paged read of the commit's workflow runs, whole up to
/// `ALL_MAX` workflow runs, past it `Unread(Cut)`. A call that fails
/// fails the checks read for this poll: the runs cannot be folded
/// without it. The site refusing it is `Forbidden`, as for an App
/// without `actions: read` (its word, [`WORKFLOW_RUNS_FORBIDDEN`]), and
/// any other failure `Unread(Inconsistent)`. Two workflow runs that give
/// one suite two workflows or events are `Unread(Inconsistent)`
/// (`workflows_of`).
fn workflows_of<A: Ask>(host: &mut A, at: &str) -> Result<BTreeMap<u64, Ran>, Outcome> {
    let call = |page: usize| {
        let mut query = vec![("head_sha".to_string(), at.to_string())];
        query.extend(paging(page));
        page_call(Vec::new(), query)
    };
    let runs = checks_page(host, WORKFLOW_RUNS, call(1), read_workflow_runs)
        .and_then(|first| checks_whole(host, WORKFLOW_RUNS, call, read_workflow_runs, first));
    let runs = match runs {
        Ok(runs) => runs,
        Err(Outcome::Forbidden) => return Err(Outcome::Forbidden),
        Err(why) => return Err(of_other(why)),
    };
    let mut of = BTreeMap::new();
    for (_, (suite, ran)) in runs {
        if *of.entry(suite).or_insert_with(|| ran.clone()) != ran {
            return Err(unread(Unread::Inconsistent));
        }
    }
    Ok(of)
}

/// A failure of the workflow runs read that is not a refusal: the ports'
/// unread words pass on, and anything else is `Unread(Inconsistent)`
/// (`workflows_of`).
fn of_other(why: Outcome) -> Outcome {
    match why {
        Outcome::Unread(word) => Outcome::Unread(word),
        _ => unread(Unread::Inconsistent),
    }
}

/// The checks: the newest run of each fold, then the statuses (of `name`
/// alone where it is given), and `overall` of all of them (`folded`).
fn folded(
    runs: Vec<(Run, wit_out::Check)>,
    workflows: &BTreeMap<u64, Ran>,
    statuses: Vec<wit_out::Check>,
    name: Option<&str>,
) -> Result<wit_site::Checks, Outcome> {
    let mut runs = newest_of_each(runs, workflows)?;
    runs.extend(
        statuses
            .into_iter()
            .filter(|status| name.is_none_or(|n| status.name == n)),
    );
    let overall = overall(&runs);
    Ok(wit_site::Checks { runs, overall })
}

/// The newest run of each fold, in the order the site listed the first
/// of each (`newest_of_each`). A run of GitHub Actions whose suite
/// `workflows` maps is folded by App, workflow, event and name, the
/// newest by `started_at`, then the larger id (Decided 129 as amended
/// 2026-11-25). The event keeps a `push` run, which tests the branch
/// alone, apart from a `pull_request` run, which tests its merge with
/// the base. A run not yet started is the newest of its fold, so its
/// own status (queued, so pending) decides; a start that is no time is
/// `Unread(Malformed)`, as the run cannot be placed. Every other run, of
/// another App or of a suite the workflow runs do not map, keeps 129's
/// fold: by App, suite and name, the newest the highest id. That can
/// make no false pass, and only that suite pays.
fn newest_of_each(
    runs: Vec<(Run, wit_out::Check)>,
    workflows: &BTreeMap<u64, Ran>,
) -> Result<Vec<wit_out::Check>, Outcome> {
    let mut at: BTreeMap<Fold, usize> = BTreeMap::new();
    let mut kept: Vec<((i64, u64), wit_out::Check)> = Vec::new();
    for (run, check) in runs {
        let name = check.name.clone();
        let (fold, newness) = match workflows.get(&run.suite).filter(|_| run.actions) {
            Some((workflow, event)) => {
                let started = match run.started {
                    Started::At(at) => at,
                    Started::Not => i64::MAX,
                    Started::Bad => return Err(unread(Unread::Malformed)),
                };
                let fold = Fold::Workflow {
                    app: run.app,
                    workflow: *workflow,
                    event: event.clone(),
                    name,
                };
                (fold, (started, run.id))
            }
            None => {
                let fold = Fold::Suite {
                    app: run.app,
                    suite: run.suite,
                    name,
                };
                (fold, (0, run.id))
            }
        };
        match at.get(&fold) {
            Some(&i) if kept[i].0 < newness => kept[i] = (newness, check),
            Some(_) => {}
            None => {
                at.insert(fold, kept.len());
                kept.push((newness, check));
            }
        }
    }
    Ok(kept.into_iter().map(|(_, check)| check).collect())
}

/// What the checks add up to, the ports' `Overall::of` as
/// `src/reads_graphql.rs` gives it: none is `None`, a failed one is
/// `Fail`, every one passed or skipped is `Pass`, every one done
/// otherwise is `Unknown`, and a run still open is `Pending`.
fn overall(checks: &[wit_out::Check]) -> wit_out::Overall {
    use wit_out::{CheckStatus, Conclusion, Overall};
    if checks.is_empty() {
        return Overall::None;
    }
    let done = |check: &wit_out::Check| match check.status {
        CheckStatus::Done(conclusion) => Some(conclusion),
        CheckStatus::Queued | CheckStatus::Running => None,
    };
    if checks.iter().any(|c| done(c) == Some(Conclusion::Failed)) {
        Overall::Fail
    } else if checks
        .iter()
        .all(|c| matches!(done(c), Some(Conclusion::Passed | Conclusion::Skipped)))
    {
        Overall::Pass
    } else if checks.iter().all(|c| done(c).is_some()) {
        Overall::Unknown
    } else {
        Overall::Pending
    }
}

/// A page of the check runs read: the count the site says it holds, and
/// each run with its id, App, check suite and start (`read_runs`). None
/// for an answer that lacks a field every run has. A start that is not
/// given, or null, is [`Started::Not`], and one that is not a time of
/// the form GitHub writes [`Started::Bad`] (`newest_of_each` refuses it
/// where it folds by start); an App with no slug is not GitHub Actions.
pub fn read_runs(body: &[u8]) -> Option<Counted<Run>> {
    let v: Value = serde_json::from_slice(body).ok()?;
    let count = v.get("total_count")?.as_u64()?;
    let mut runs = Vec::new();
    for r in v.get("check_runs")?.as_array()? {
        let text = |k: &str| r.get(k).and_then(Value::as_str);
        let status = run_status(text("status")?, text("conclusion"));
        let check = wit_out::Check {
            name: text("name")?.to_string(),
            status,
        };
        let started = match r.get("started_at") {
            None | Some(Value::Null) => Started::Not,
            Some(t) => started(t.as_str()),
        };
        let run = Run {
            id: r.get("id")?.as_u64()?,
            // A run whose App no longer exists answers `"app": null`:
            // the shape GitHub gives for a run of a deleted App. It is
            // no run of GitHub Actions (it names no slug), and its fold
            // stands by suite: zero is no App id GitHub gives (ids
            // stand above zero), so nameless runs fold among
            // themselves, apart from every App that stands. The key
            // whole being absent is another matter: an answer without
            // it is no check-run list, and the None fails it Malformed,
            // as ever.
            app: match r.get("app") {
                Some(Value::Null) => 0,
                Some(_) => r.pointer("/app/id")?.as_u64()?,
                None => return None,
            },
            actions: r.pointer("/app/slug").and_then(Value::as_str) == Some(ACTIONS),
            suite: r.pointer("/check_suite/id")?.as_u64()?,
            started,
        };
        runs.push((run, check));
    }
    Some((count, runs))
}

/// A check run's status and conclusion, in the site's words, as the
/// port's (`read_runs`): `success` and `neutral` pass, `skipped` is a
/// skip, `failure`, `timed_out` and `startup_failure` fail, `cancelled`
/// is cancelled, and any other word, or a finished run that names none,
/// is no known end and never a pass. A status that is not `in_progress`
/// or `completed` is queued.
pub(crate) fn run_status(status: &str, conclusion: Option<&str>) -> wit_out::CheckStatus {
    use wit_out::{CheckStatus, Conclusion};
    match status {
        "completed" => CheckStatus::Done(match conclusion {
            Some("success" | "neutral") => Conclusion::Passed,
            Some("skipped") => Conclusion::Skipped,
            Some("failure" | "timed_out" | "startup_failure") => Conclusion::Failed,
            Some("cancelled") => Conclusion::Cancelled,
            _ => Conclusion::Unknown,
        }),
        "in_progress" => CheckStatus::Running,
        _ => CheckStatus::Queued,
    }
}

/// When a check run started, from a `started_at` that is given and not
/// null, read by the crate's one strict time reader
/// ([`crate::reads_rest::epoch`]) (`started`): None is a run not yet
/// started, and a word that is no time of the form GitHub writes cannot
/// be placed.
fn started(at: Option<&str>) -> Started {
    at.and_then(crate::reads_rest::epoch)
        .map_or(Started::Bad, Started::At)
}

/// A page of the commit's workflow runs: the count the site says it
/// holds, and each run by its id with its check suite, workflow and
/// event (`read_workflow_runs`). None for an answer that lacks a field
/// every workflow run has.
pub fn read_workflow_runs(body: &[u8]) -> Option<Counted<u64, (u64, Ran)>> {
    let v: Value = serde_json::from_slice(body).ok()?;
    let count = v.get("total_count")?.as_u64()?;
    let mut runs = Vec::new();
    for r in v.get("workflow_runs")?.as_array()? {
        let id = r.get("id")?.as_u64()?;
        let suite = r.get("check_suite_id")?.as_u64()?;
        let workflow = r.get("workflow_id")?.as_u64()?;
        let event = r.get("event")?.as_str()?.to_string();
        runs.push((id, (suite, (workflow, event))));
    }
    Some((count, runs))
}

/// A page of the combined status: the count of contexts the site says it
/// holds, and each context's newest state as a run named by it
/// (`read_statuses`). None for an answer that lacks a field every status
/// has.
pub fn read_statuses(body: &[u8]) -> Option<Counted<String>> {
    let v: Value = serde_json::from_slice(body).ok()?;
    let count = v.get("total_count")?.as_u64()?;
    let mut statuses = Vec::new();
    for s in v.get("statuses")?.as_array()? {
        let context = s.get("context").and_then(Value::as_str)?.to_string();
        let status = status_state(s.get("state").and_then(Value::as_str)?);
        statuses.push((
            context.clone(),
            wit_out::Check {
                name: context,
                status,
            },
        ));
    }
    Some((count, statuses))
}

/// A status context's state, in the site's words, as a run's
/// (`read_statuses`): `success` passes, `failure` and `error` fail,
/// `pending` is running, and any other word is a finished run of no
/// known end, never a pass.
fn status_state(state: &str) -> wit_out::CheckStatus {
    use wit_out::{CheckStatus, Conclusion};
    match state {
        "success" => CheckStatus::Done(Conclusion::Passed),
        "failure" | "error" => CheckStatus::Done(Conclusion::Failed),
        "pending" => CheckStatus::Running,
        _ => CheckStatus::Done(Conclusion::Unknown),
    }
}
