//! The runs reader (10.2, the `runs` port): the newest runs of GitHub
//! Actions a filter takes, and one run by its number, over GitHub's
//! rest API. Read only: nothing here starts, cancels or reruns a run.
//!
//! A cycle acts on what this says about its CI, so nothing here is a
//! guess, and four rules follow from what GitHub's answers leave out.
//!
//! **The list and `more`.** GitHub narrows the list by commit and by
//! branch; it has no key for a workflow's name, so that filter is made
//! here, over the pages read, on the run's own `name`, the text a run is
//! answered with. The pages are read until they settle the answer: more
//! than `first` runs taken (`more`), or the whole list read (no more).
//! The list is whole where the count GitHub gives is read, no next page
//! is named, and, for a list by commit or branch, fewer than
//! [`CAPPED`] runs were read: GitHub's documentation ends such a list
//! there, so its count is not taken for the end of it. Where
//! [`PAGES_MAX`] pages settle neither, the answer is
//! `Unread(Inconsistent)`, the world's word for a site that cannot say
//! if there is more; never a shortened list. The runs are ordered by
//! `created_at`, then by the larger id. GitHub gives a list by branch by
//! time, with the runs of one second in any order, and the list of every
//! run by id, where two neighbours can stand a second out of time order:
//! over the edge between what was read and what was not, such runs may
//! stand swapped.
//!
//! **A branch or a tag.** GitHub gives the short name of a run's ref,
//! `head_branch`, and nothing in the answer says whether it names a
//! branch or a tag. The event says it where the event runs for one of
//! the two alone ([`of_event`]). For any other event the project's refs
//! are asked ([`Refs`]): no tag of that name, and it is the branch's; a
//! tag and no branch of that name, and the run is of no branch; both,
//! and nobody can tell: `Unread(Inconsistent)`. A name no request can
//! carry, as one with a percent sign, cannot be told either. One hole is
//! left, and GitHub gives no way to close it: a run of a tag that has
//! been deleted since reads as a run of a branch of that name.
//!
//! **A fork.** A run of a fork's pull request carries the name of the
//! fork's branch, and GitHub's filter by branch takes it with the
//! project's own. `branch` is a branch of this project, so such a run
//! has none, and the filter by branch does not take it. GitHub's own
//! workflows on a pull request (the event `dynamic`) name the project
//! itself, whoever the pull request is from. Some name the pull
//! request's own ref, `refs/pull/N/head`: that is no branch, and such a
//! run has none. Others name the pull request's branch, or `main`, and
//! are runs of it.
//!
//! **What a run does not prove.** The newest run of a branch is not a
//! verdict on the branch. A comment, an issue or a star of an outsider
//! can start a run of the default branch, and it is one; a fork's pull
//! request may start a passing one too, by GitHub's own workflows. Who
//! may push can tag a commit of their own with the branch's name, let it
//! run, and delete the tag. The name of a workflow is text its author
//! chose, an outsider for a fork's run. Who decides by a run names the
//! workflow, and holds the run's commit to the branch's tip; a merge
//! goes by the checks of the head.
//!
//! **Another project.** A run whose answer names another project than
//! the one asked is `Unread(Inconsistent)`.
//!
//! Like the other readers, this module builds no request and makes no
//! effect: it hands each call to an [`Ask`].

use std::collections::{BTreeMap, BTreeSet};

use serde_json::Value;
use tehas_ports::{Outcome, Refusal, Unread};

use crate::bindings::exports::tehas::adapter::site as wit_site;
use crate::reads_checks::{run_status, WORKFLOW_RUNS};
use crate::reads_rest::issue::Ask;
use crate::reads_rest::{epoch, has_next, web_link};
use crate::routes::{self, Call};

/// One run, by its number.
pub const RUN: &str = "actions.run";

/// The refs whose names begin with the one asked: a list, so a name the
/// project does not hold is an empty answer and not a status that a
/// refused read may give too.
pub const REFS: &str = "git.matching_refs";

/// The most runs GitHub gives on a page.
const PER_PAGE: usize = 100;

/// The most pages one list reads, the bound of its cost.
const PAGES_MAX: usize = 10;

/// The runs after which a list by commit or branch is never whole:
/// GitHub's documentation gives at most this many results of one, and
/// whether its count then says how many there are is not known.
const CAPPED: u64 = 1000;

/// The most names one list asks the refs for. Each costs one request,
/// and a second where a tag has the name; a list whose runs need more is
/// `Unread(Inconsistent)`, before any of them is asked.
pub const NAMES_MAX: usize = 20;

/// The site's page of a project.
const SITE: &str = "https://github.com/";

fn inconsistent() -> Outcome {
    Outcome::Unread(Unread::Inconsistent)
}

fn malformed() -> Outcome {
    Outcome::Unread(Unread::Malformed)
}

/// What a run's `head_branch` names.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Head {
    /// No branch of this project: the run names none, or it is a tag's,
    /// a fork's or a pull request's own ref.
    None,
    /// This branch.
    Branch(String),
    /// A branch or a tag of this name.
    Either(String),
    /// The answer does not say whose the name is.
    Untold,
}

/// What an event runs for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Of {
    Branch,
    Tag,
    /// Either, or the documentation does not say plainly.
    Either,
}

/// What a run of `event` runs for, by the `GITHUB_REF` row of each event
/// in GitHub's documentation, "Events that trigger workflows"
/// (docs.github.com/en/actions/reference/workflows-and-actions/events-that-trigger-workflows,
/// read 2026-12-23): `release` is of a tag ref; the events listed as a
/// branch's run on the default branch, or are of a pull request, whose
/// head is a branch (`pull_request_target` runs on the default branch,
/// and its run names the pull request's head). The rest are named there
/// as "branch or tag", or, as `merge_group`, with no plain word, and an
/// event this copy does not know is one of them.
fn of_event(event: &str) -> Of {
    match event {
        "release" => Of::Tag,
        "pull_request"
        | "pull_request_review"
        | "pull_request_review_comment"
        | "pull_request_target"
        | "branch_protection_rule"
        | "check_run"
        | "check_suite"
        | "delete"
        | "discussion"
        | "discussion_comment"
        | "fork"
        | "gollum"
        | "image_version"
        | "issue_comment"
        | "issues"
        | "label"
        | "milestone"
        | "page_build"
        | "public"
        | "repository_dispatch"
        | "schedule"
        | "status"
        | "watch"
        | "workflow_run" => Of::Branch,
        _ => Of::Either,
    }
}

/// Whether a run of `event` may be of a pull request, whose head may
/// stand in a fork. Every other event is the project's own.
fn of_a_pull_request(event: &str) -> bool {
    matches!(
        event,
        "pull_request"
            | "pull_request_review"
            | "pull_request_review_comment"
            | "pull_request_target"
    )
}

/// One run as the answer gives it, its branch not told yet.
struct Read {
    id: u64,
    /// When the site made it, in Unix seconds.
    made: i64,
    head: Head,
    /// `head_branch` as given, to hold a list by branch to its key.
    named: Option<String>,
    run: wit_site::Run,
}

/// The project's refs, each name asked once.
#[derive(Default)]
struct Refs {
    told: BTreeMap<String, bool>,
}

impl Refs {
    /// Whether `name`, which a branch or a tag has, is the branch's. A
    /// name both have cannot be told. A look that fails is the read's
    /// own failure, and never "no tag".
    fn is_a_branchs<A: Ask>(&mut self, host: &mut A, name: &str) -> Result<bool, Outcome> {
        if let Some(told) = self.told.get(name) {
            return Ok(*told);
        }
        let told = if !ref_stands(host, "tags", name)? {
            true
        } else if ref_stands(host, "heads", name)? {
            return Err(inconsistent());
        } else {
            false
        };
        self.told.insert(name.to_string(), told);
        Ok(told)
    }

    /// The branch `head` names, None for a run of no branch.
    fn branch_named<A: Ask>(
        &mut self,
        host: &mut A,
        head: &Head,
    ) -> Result<Option<String>, Outcome> {
        match head {
            Head::None => Ok(None),
            Head::Branch(name) => Ok(Some(name.clone())),
            Head::Either(name) => Ok(self.is_a_branchs(host, name)?.then(|| name.clone())),
            Head::Untold => Err(inconsistent()),
        }
    }
}

/// Whether the project holds the ref `name` of `kind`, `tags` or
/// `heads`, now. The site answers every ref whose name begins with the
/// one asked; a ref of another beginning is no answer to the question,
/// and neither is a page that lacks the name and says more follow. "Not
/// found" is no answer either: this list is empty where nothing matches.
/// Nor is a refusal to send it: the name is the site's word, one the
/// host cannot put in a path (it takes no percent sign), and never the
/// fault of the caller.
fn ref_stands<A: Ask>(host: &mut A, kind: &str, name: &str) -> Result<bool, Outcome> {
    let call = Call {
        arguments: vec![("ref".to_string(), format!("{kind}/{name}"))],
        query: Vec::new(),
        variables: Vec::new(),
        body: None,
        trigger: None,
    };
    let answer = host.ask(REFS, call).map_err(|why| match why {
        Outcome::NotFound | Outcome::Refused(Refusal::Invalid) => inconsistent(),
        other => other,
    })?;
    let list: Value = serde_json::from_slice(&answer.body).map_err(|_| malformed())?;
    let asked = format!("refs/{kind}/{name}");
    let mut found = false;
    for item in list.as_array().ok_or_else(malformed)? {
        let given = item
            .get("ref")
            .and_then(Value::as_str)
            .ok_or_else(malformed)?;
        if !given.starts_with(&asked) {
            return Err(inconsistent());
        }
        found |= given == asked;
    }
    if !found && has_next(&answer.headers) {
        return Err(inconsistent());
    }
    Ok(found)
}

/// One run read, of the project `ours` (`owner/name`). A field every run
/// has that is not there is `Unread(Malformed)`; a run of another
/// project, or a page of another run, `Unread(Inconsistent)`.
fn read_run(v: &Value, ours: &str) -> Result<Read, Outcome> {
    let text = |k: &str| v.get(k).and_then(Value::as_str).ok_or_else(malformed);
    // A key GitHub's description says may be null: null is None, and a
    // key that is not there, or holds something else, does not read.
    let or_null = |k: &str| match v.get(k) {
        Some(Value::Null) => Ok(None),
        Some(Value::String(s)) => Ok(Some(s.clone())),
        _ => Err(malformed()),
    };
    let id = v
        .get("id")
        .and_then(Value::as_u64)
        .filter(|id| *id != 0)
        .ok_or_else(malformed)?;
    let repository = v.get("repository").ok_or_else(malformed)?;
    let project = repository
        .get("full_name")
        .and_then(Value::as_str)
        .ok_or_else(malformed)?;
    let number = |r: &Value| r.get("id").and_then(Value::as_u64).ok_or_else(malformed);
    let ours_id = number(repository)?;
    let link = text("html_url")?;
    if !project.eq_ignore_ascii_case(ours)
        || !link.eq_ignore_ascii_case(&format!("{SITE}{project}/actions/runs/{id}"))
    {
        return Err(inconsistent());
    }
    if !web_link(link) {
        return Err(malformed());
    }
    let commit = text("head_sha")?;
    if routes::check_value("sha", commit).is_err() {
        return Err(malformed());
    }
    let event = text("event")?;
    let named = or_null("head_branch")?.filter(|name| !name.is_empty());
    let from = match v.get("head_repository").ok_or_else(malformed)? {
        Value::Null => None,
        r => Some(number(r)?),
    };
    let head = match (&named, of_event(event), from) {
        (None, _, _) | (_, Of::Tag, _) => Head::None,
        // The ref GitHub keeps of a pull request. Its own workflows name
        // it with the project as the head, a fork's pull request or not.
        (Some(name), _, _) if name.starts_with("refs/pull/") => Head::None,
        // GitHub's description lets no `head_repository` be null, so it
        // says nothing of what a null means. The project itself stands,
        // for this answer is its own; so a pull request whose head
        // stands nowhere came from a fork that is gone, and a run of any
        // other event, which is never a fork's, does not say whose it
        // is.
        (_, _, None) if of_a_pull_request(event) => Head::None,
        (_, _, None) => Head::Untold,
        (_, _, Some(from)) if from != ours_id => Head::None,
        (Some(name), Of::Branch, _) => Head::Branch(name.clone()),
        (Some(name), Of::Either, _) => Head::Either(name.clone()),
    };
    // `name` is the one key the description neither requires nor holds
    // from null: a run without it names no workflow.
    let workflow = match v.get("name") {
        None => String::new(),
        Some(_) => or_null("name")?.unwrap_or_default(),
    };
    let conclusion = v.get("conclusion").and_then(Value::as_str);
    Ok(Read {
        id,
        made: epoch(text("created_at")?).ok_or_else(malformed)?,
        head,
        named,
        run: wit_site::Run {
            id: id.to_string(),
            status: run_status(text("status")?, conclusion),
            head_commit: commit.to_string(),
            branch: None,
            workflow,
            link: Some(link.to_string()),
        },
    })
}

/// A page of the list: the count the site says it holds, and its runs.
fn read_page(body: &[u8], ours: &str) -> Result<(u64, Vec<Read>), Outcome> {
    let v: Value = serde_json::from_slice(body).map_err(|_| malformed())?;
    let total = v
        .get("total_count")
        .and_then(Value::as_u64)
        .ok_or_else(malformed)?;
    let runs = v
        .get("workflow_runs")
        .and_then(Value::as_array)
        .filter(|runs| runs.len() <= PER_PAGE)
        .ok_or_else(malformed)?
        .iter()
        .map(|run| read_run(run, ours))
        .collect::<Result<Vec<_>, _>>()?;
    Ok((total, runs))
}

/// The words of `filter` held to the table's rules before any request:
/// a commit or a branch the table cannot name is `Refused(Invalid)`, and
/// so is a list of no run.
pub fn askable(filter: &wit_site::RunFilter, first: u32) -> Result<(), Refusal> {
    let bad = |ty: &str, word: &Option<String>| {
        word.as_deref()
            .is_some_and(|word| routes::check_value(ty, word).is_err())
    };
    if first == 0 || bad("sha", &filter.head_commit) || bad("ref", &filter.branch) {
        return Err(Refusal::Invalid);
    }
    Ok(())
}

/// A run's number held to the world's rule, the decimal text of a number
/// that is never zero: another text is `Refused(Invalid)`, unasked.
pub fn askable_run(id: &str) -> Result<(), Refusal> {
    match id.parse::<u64>() {
        Ok(n) if n != 0 && n.to_string() == id => Ok(()),
        _ => Err(Refusal::Invalid),
    }
}

/// The newest `first` runs of the project `ours` that `filter` takes,
/// with `more` where the site holds more of them (the module's own words
/// say how each is told). The count is the same on every page, no run
/// stands twice, and each page but the last is full, or the list moved
/// under the read: `Unread(Inconsistent)`.
pub fn list<A: Ask>(
    host: &mut A,
    ours: &str,
    filter: &wit_site::RunFilter,
    first: u32,
) -> Result<wit_site::TookRun, Outcome> {
    askable(filter, first).map_err(Outcome::Refused)?;
    let first = first as usize;
    // With no filter of this side's own, each run read is a run taken.
    let every = filter.branch.is_none() && filter.workflow.is_none();
    let keyed = filter.branch.is_some() || filter.head_commit.is_some();
    let mut refs = Refs::default();
    let mut seen = BTreeSet::new();
    let mut taken: Vec<Read> = Vec::new();
    let mut count = None;
    for page in 1..=PAGES_MAX {
        let answer = host.ask(WORKFLOW_RUNS, page_call(filter, page))?;
        let (total, runs) = read_page(&answer.body, ours)?;
        let full = runs.len() == PER_PAGE;
        for run in runs {
            if !seen.insert(run.id) || !asked_for(&run, filter) {
                return Err(inconsistent());
            }
            if let Some(run) = kept(host, &mut refs, run, filter)? {
                taken.push(run);
            }
        }
        let read = seen.len() as u64;
        let counted = read == total;
        if *count.get_or_insert(total) != total || read > total || (!counted && !full) {
            return Err(inconsistent());
        }
        // The count alone is not the end of a list that names a next
        // page, or of one GitHub may have ended itself.
        let whole = counted && !has_next(&answer.headers) && !(keyed && read >= CAPPED);
        if counted && !whole && taken.len() <= first {
            return Err(inconsistent());
        }
        if whole || taken.len() > first || (every && taken.len() == first) {
            let more = !whole || taken.len() > first;
            taken.sort_by_key(|run| std::cmp::Reverse((run.made, run.id)));
            taken.truncate(first);
            let items = branches_told(host, &mut refs, taken)?;
            return Ok(wit_site::TookRun { items, more });
        }
        // Every run is taken, and the pages this read may ask hold too
        // few to settle it: said now, not nine pages later.
        if every && total.min(first as u64) > (PAGES_MAX * PER_PAGE) as u64 {
            return Err(inconsistent());
        }
    }
    Err(inconsistent())
}

/// The key that asks for runs without the pull requests of each, which
/// this read does not use.
fn without_pull_requests() -> (String, String) {
    ("exclude_pull_requests".to_string(), "true".to_string())
}

/// The call of one page: the commit and the branch the filter names,
/// each under its own key, and the paging as the checks read asks it.
/// The list is asked for without the pull requests of each run
/// ([`without_pull_requests`]).
fn page_call(filter: &wit_site::RunFilter, page: usize) -> Call {
    let mut query = Vec::new();
    if let Some(commit) = &filter.head_commit {
        query.push(("head_sha".to_string(), commit.clone()));
    }
    if let Some(branch) = &filter.branch {
        query.push(("branch".to_string(), branch.clone()));
    }
    query.push(without_pull_requests());
    query.push(("per_page".to_string(), PER_PAGE.to_string()));
    query.push(("page".to_string(), page.to_string()));
    Call {
        arguments: Vec::new(),
        query,
        variables: Vec::new(),
        body: None,
        trigger: None,
    }
}

/// Whether the site answered what it was asked: each run is of the
/// commit and of the ref's name its keys gave.
fn asked_for(run: &Read, filter: &wit_site::RunFilter) -> bool {
    filter
        .head_commit
        .as_ref()
        .is_none_or(|commit| *commit == run.run.head_commit)
        && (filter.branch.is_none() || filter.branch == run.named)
}

/// The run where the filter takes it. The workflow's name comes first: a
/// run it leaves out needs no word of its branch.
fn kept<A: Ask>(
    host: &mut A,
    refs: &mut Refs,
    run: Read,
    filter: &wit_site::RunFilter,
) -> Result<Option<Read>, Outcome> {
    if filter
        .workflow
        .as_ref()
        .is_some_and(|name| *name != run.run.workflow)
    {
        return Ok(None);
    }
    if filter.branch.is_some() && refs.branch_named(host, &run.head)? != filter.branch {
        return Ok(None);
    }
    Ok(Some(run))
}

/// The runs with the branch of each. The names the refs must be asked
/// for are counted first: past [`NAMES_MAX`] nothing is asked.
fn branches_told<A: Ask>(
    host: &mut A,
    refs: &mut Refs,
    runs: Vec<Read>,
) -> Result<Vec<wit_site::Run>, Outcome> {
    let names: BTreeSet<&String> = runs
        .iter()
        .filter_map(|run| match &run.head {
            Head::Either(name) => Some(name),
            _ => None,
        })
        .collect();
    if names.len() > NAMES_MAX {
        return Err(inconsistent());
    }
    runs.into_iter()
        .map(|run| {
            let branch = refs.branch_named(host, &run.head)?;
            Ok(wit_site::Run { branch, ..run.run })
        })
        .collect()
}

/// One run of the project `ours`, by its number. `NotFound` where the
/// project has none of it; an answer of another number is
/// `Unread(Inconsistent)`.
pub fn one<A: Ask>(host: &mut A, ours: &str, id: &str) -> Result<wit_site::Run, Outcome> {
    askable_run(id).map_err(Outcome::Refused)?;
    let call = Call {
        arguments: vec![("run_id".to_string(), id.to_string())],
        query: vec![without_pull_requests()],
        variables: Vec::new(),
        body: None,
        trigger: None,
    };
    let answer = host.ask(RUN, call)?;
    let v: Value = serde_json::from_slice(&answer.body).map_err(|_| malformed())?;
    let read = read_run(&v, ours)?;
    if read.run.id != id {
        return Err(inconsistent());
    }
    let branch = Refs::default().branch_named(host, &read.head)?;
    Ok(wit_site::Run { branch, ..read.run })
}
