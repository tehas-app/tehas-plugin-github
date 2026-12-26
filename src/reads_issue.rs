//! The reads of one repository and one issue over GitHub's rest API: the
//! code host's facts and git remote (`repos.get`), a blueprint and a
//! ticket (`issues.get`, with the questions the factory asks beside it),
//! and a blueprint's comments (`issues.get`, then `tickets.notes`). Each
//! read names the operations it asks by their names in the route table,
//! never a path, and hands them to an [`Ask`]: the export's handle in the
//! component, a fake keyed by operation name in the laws. The readers of
//! the answers are pure, and nothing here is made up: a field every
//! answer has that does not read is `Unread(Malformed)`, an answer of
//! another item or one that disagrees with itself is
//! `Unread(Inconsistent)`, and a part of a read this component cannot
//! ask whole is the ports' `Refused(Unsupported)`, never a guess.
//!
//! The parity reference is the factory's built-in adapter: its
//! `port/code_host.rs` (`read_facts`), `port/code_host/remote.rs`,
//! `port/blueprints.rs` (`blueprint`, `comments`, `issue_of`,
//! `last_comments`, `whole_comments`, `comments_from`) and `ticket.rs`
//! (`GitHub::ticket`), each cited where its rule is kept.

use std::collections::BTreeSet;

use serde_json::Value;
use tehas_ports::{Outcome, Refusal, Unread};

use crate::bindings::exports::tehas::adapter::site as wit_site;
use crate::bindings::tehas::adapter::outcome as wit_out;
use crate::reads_graphql;
use crate::reads_rest;
use crate::routes::{self, Call};
use crate::web_words::Instance;

/// The repository's rest read.
pub const REPOS_GET: &str = "repos.get";

/// The issue's rest read.
pub const ISSUES_GET: &str = "issues.get";

/// A page of the issue's comments, the rest read the notes read serves.
pub const NOTES: &str = "tickets.notes";

/// An issue's text and its last edit, one persisted question.
pub const ISSUE_TEXT: &str = "IssueText";

/// What stands beside a ticket, one persisted question.
pub const ISSUE_FIRST: &str = "IssueFirstCounted";

/// The read of one comment by its REST number.
pub const COMMENT_GET: &str = "comments.get";

/// The rest read of the site's latest release.
pub const LATEST_RELEASE: &str = "code_host.latest_release";

/// The comments a page of GitHub's rest list holds at most.
const PER_PAGE: usize = 100;

/// The most pages of comments one read turns, the factory's bound
/// (`port/blueprints.rs`, `COMMENT_PAGES_MAX`).
const COMMENT_PAGES_MAX: usize = 100;

/// How much of a text depth cut keeps, in characters (`ticket.rs`,
/// `CUT_TEXT`).
const CUT_TEXT: usize = 200;

/// A 2xx answer of the site: its headers and its body.
pub struct Answered {
    /// The headers on the host's allow-list.
    pub headers: Vec<(String, String)>,
    /// The body.
    pub body: Vec<u8>,
}

/// The one way the reads here ask the site: an operation of the route
/// table by its name, with the call's words, answered by its 2xx answer
/// or by the outcome the status or the host's error reads as (a 404 or a
/// 410 the ports' `NotFound`, by the status table).
pub trait Ask {
    /// Ask `operation` once with `call`.
    fn ask(&mut self, operation: &str, call: Call) -> Result<Answered, Outcome>;

    /// [`Ask::ask`] beside the word whether the site may answer a smaller
    /// question: an asker that sees the outcome alone knows it of an answer
    /// too large, one that sees the status of more.
    fn ask_told(&mut self, operation: &str, call: Call) -> (Result<Answered, Outcome>, bool) {
        let told = self.ask(operation, call);
        let large = matches!(told, Err(Outcome::Unread(Unread::TooLarge)));
        (told, large)
    }
}

impl<F: FnMut(&str, Call) -> Result<Answered, Outcome>> Ask for F {
    fn ask(&mut self, operation: &str, call: Call) -> Result<Answered, Outcome> {
        self(operation, call)
    }
}

/// An unread answer as the ports' outcome.
fn unread(word: Unread) -> Outcome {
    Outcome::Unread(word)
}

/// The words of a call that asks one issue by number, and maybe a page
/// of its comments: the number under the routes' `number` and the query
/// pairs given.
fn issue_call(number: u64, query: Vec<(String, String)>) -> Call {
    Call {
        arguments: vec![("number".to_string(), number.to_string())],
        query,
        variables: Vec::new(),
        body: None,
        trigger: None,
    }
}

/// The words of a persisted question: none. The host fills every
/// variable of a persisted operation, the owner and the name from the
/// instance and the number from the port call in flight.
fn question() -> Call {
    Call {
        arguments: Vec::new(),
        query: Vec::new(),
        variables: Vec::new(),
        body: None,
        trigger: None,
    }
}

/// The words of a persisted question that names its change: the number
/// stands as the component's own word, and past the first page the mark
/// the page before gave stands beside it, the two words the board
/// document's route lets the component give; the host fills the
/// repository's words from the instance alone, and the first page names
/// no mark.
fn files_question(number: u64, mark: Option<&str>) -> Call {
    let mut variables = vec![("number".to_string(), number.to_string())];
    if let Some(mark) = mark {
        variables.push(("files".to_string(), mark.to_string()));
    }
    Call {
        arguments: Vec::new(),
        query: Vec::new(),
        variables,
        body: None,
        trigger: None,
    }
}

/// The number a read asks by, checked before any request by the routes'
/// own `number` rule: a number that breaks it is `Refused(Invalid)`.
fn asked_number(word: &str) -> Result<u64, Outcome> {
    match (routes::check_value("number", word), word.parse::<u64>()) {
        (Ok(()), Ok(number)) if number > 0 => Ok(number),
        _ => Err(Outcome::Refused(Refusal::Invalid)),
    }
}

/// The number a ticket key asks by: a key that is no number cannot be
/// asked by number, `Refused(Unsupported)`.
fn ticket_number(key: &wit_site::TicketKey) -> Result<u64, Outcome> {
    match key {
        wit_site::TicketKey::Number(word) => asked_number(word),
        wit_site::TicketKey::Key(_) => Err(Outcome::Refused(Refusal::Unsupported)),
    }
}

// The facts and the remote.

/// The facts read: the repository's rest read, every field the world's
/// record names read from it. See [`read_facts`].
pub fn facts<A: Ask>(host: &mut A) -> Result<wit_site::Facts, Outcome> {
    let answer = host.ask(REPOS_GET, question())?;
    read_facts(&answer.body).map_err(unread)
}

/// The facts of the repository's rest read, as the factory reads them
/// (`port/code_host.rs`, `read_facts`): the id the repository's own
/// number, the one a rename and a move keep and the pin of a write handle
/// holds (shim.rs, `confirm`), which is the same number the graphql
/// documents answer as the repository's `databaseId`; the name the site's
/// `full_name`, folded as the world asks; public where it is not private;
/// the tracker on where it has issues; archived; and the default branch.
/// A field every repository has that does not read is `Unread(Malformed)`.
/// An answer whose `full_name` is not its own owner and name, or whose
/// page is not that name's on github.com, is of no one repository:
/// `Unread(Inconsistent)`.
pub fn read_facts(body: &[u8]) -> Result<wit_site::Facts, Unread> {
    let v: Value = serde_json::from_slice(body).map_err(|_| Unread::Malformed)?;
    let read = repository_of(&v).ok_or(Unread::Malformed)?;
    if !read.whole {
        return Err(Unread::Inconsistent);
    }
    Ok(read.facts)
}

/// The repository an answer names, read.
struct Repository<'a> {
    facts: wit_site::Facts,
    /// The site's own spelling of `owner/name`.
    full_name: &'a str,
    /// The answer agrees with itself: `full_name` is its owner and name,
    /// and its page that name's on github.com.
    whole: bool,
}

/// The repository of a rest answer, None where a field does not read.
fn repository_of(v: &Value) -> Option<Repository<'_>> {
    let flag = |k: &str| v.get(k).and_then(Value::as_bool);
    let text = |k: &str| v.get(k).and_then(Value::as_str);
    let id = v.get("id").and_then(Value::as_u64).filter(|id| *id > 0)?;
    let full_name = text("full_name").filter(|n| !n.is_empty())?;
    let name = text("name").filter(|n| !n.is_empty())?;
    let owner = v
        .get("owner")
        .and_then(|o| o.get("login"))
        .and_then(Value::as_str)
        .filter(|o| !o.is_empty())?;
    let page = text("html_url")?;
    let default_branch = text("default_branch").filter(|b| !b.is_empty())?;
    let facts = wit_site::Facts {
        id: Some(id.to_string()),
        name: full_name.to_ascii_lowercase(),
        public: !flag("private")?,
        tracker_on: flag("has_issues")?,
        archived: flag("archived")?,
        default_branch: default_branch.to_string(),
    };
    let whole = full_name.eq_ignore_ascii_case(&format!("{owner}/{name}"))
        && page.eq_ignore_ascii_case(&format!("https://github.com/{full_name}"));
    Some(Repository {
        facts,
        full_name,
        whole,
    })
}

/// The remote read: the repository's rest read, and its https clone
/// link as the site gives it. See [`read_remote`]. Both accesses read the
/// one link: the remote carries no credential, in its text or beside it,
/// and git authenticates a push through the credential its host gives it,
/// as the factory's remote does (`port/code_host/remote.rs`).
pub fn remote<A: Ask>(host: &mut A, _access: wit_site::Access) -> Result<String, Outcome> {
    let answer = host.ask(REPOS_GET, question())?;
    read_remote(&answer.body)
}

/// The https clone link of the repository's rest read, read from the
/// answer and never built from words: `clone_url`, which must be
/// `https://github.com/<full_name>.git` of the answer's own name. A link
/// that names a user or a password, a port, or anything but that path is
/// `Unread(Malformed)`; one of another name is `Unread(Inconsistent)`; a
/// host other than github.com is a site this component does not serve,
/// `Refused(Unsupported)`. An answer whose facts do not read reads as
/// [`read_facts`] says.
pub fn read_remote(body: &[u8]) -> Result<String, Outcome> {
    let v: Value = serde_json::from_slice(body).map_err(|_| unread(Unread::Malformed))?;
    let read = repository_of(&v).ok_or(unread(Unread::Malformed))?;
    if !read.whole {
        return Err(unread(Unread::Inconsistent));
    }
    let link = v
        .get("clone_url")
        .and_then(Value::as_str)
        .ok_or(unread(Unread::Malformed))?;
    let rest = strip_folded(link, "https://").ok_or(unread(Unread::Malformed))?;
    let (host, path) = rest.split_once('/').ok_or(unread(Unread::Malformed))?;
    if host.is_empty()
        || host.contains(['@', ':'])
        || !reads_rest::web_link(link)
        || link.contains(['?', '#'])
    {
        return Err(unread(Unread::Malformed));
    }
    if !host.eq_ignore_ascii_case("github.com") {
        return Err(Outcome::Refused(Refusal::Unsupported));
    }
    if !path.eq_ignore_ascii_case(&format!("{}.git", read.full_name)) {
        return Err(unread(Unread::Inconsistent));
    }
    Ok(link.to_string())
}

/// The merge ways read: the repository's rest read, and the three
/// settings of it that say how a change may merge. See
/// [`read_merge_ways`].
pub fn merge_ways<A: Ask>(
    host: &mut A,
    project: &Instance,
) -> Result<wit_site::MergeWays, Outcome> {
    let answer = host.ask(REPOS_GET, question())?;
    read_merge_ways(&answer.body, project)
}

/// The ways the settings of `project` let a change merge, from the
/// repository's rest read. GitHub leaves `allow_merge_commit`,
/// `allow_squash_merge` and `allow_rebase_merge` out for an account that
/// may not see them, so an answer without all three cannot tell, the
/// ports' `Refused(Unsupported)`, and no missing word is read as a way
/// turned off. One that stands and is no bool is `Unread(Malformed)`. An
/// answer whose facts do not read reads as [`read_facts`] says, and one
/// of another repository than `project` is `Unread(Inconsistent)`.
pub fn read_merge_ways(body: &[u8], project: &Instance) -> Result<wit_site::MergeWays, Outcome> {
    let v: Value = serde_json::from_slice(body).map_err(|_| unread(Unread::Malformed))?;
    let read = repository_of(&v).ok_or(unread(Unread::Malformed))?;
    let (owner, name) = project.words();
    if !read.whole
        || !read
            .full_name
            .eq_ignore_ascii_case(&format!("{owner}/{name}"))
    {
        return Err(unread(Unread::Inconsistent));
    }
    let way = |key: &str| match v.get(key) {
        None => Ok(None),
        Some(Value::Bool(on)) => Ok(Some(*on)),
        Some(_) => Err(unread(Unread::Malformed)),
    };
    match (
        way("allow_merge_commit")?,
        way("allow_squash_merge")?,
        way("allow_rebase_merge")?,
    ) {
        (Some(merge), Some(squash), Some(rebase)) => Ok(wit_site::MergeWays {
            merge,
            squash,
            rebase,
        }),
        _ => Err(Outcome::Refused(Refusal::Unsupported)),
    }
}

/// `text` after `prefix`, the prefix's ASCII case folded.
fn strip_folded<'a>(text: &'a str, prefix: &str) -> Option<&'a str> {
    let head = text.get(..prefix.len())?;
    head.eq_ignore_ascii_case(prefix)
        .then(|| &text[prefix.len()..])
}

// The issue.

/// One issue of the rest read, as the blueprint and the ticket read it.
pub struct Issue {
    /// Its number.
    pub number: u64,
    /// Its title.
    pub title: String,
    /// Its body as the site holds it, markers in; empty for a null body.
    pub raw: String,
    /// The answer has a body, null or not.
    pub body_given: bool,
    /// It is open.
    pub open: bool,
    /// Why it closed, the site's word, where it is closed.
    pub reason: Option<String>,
    /// When it closed, where it is closed.
    pub closed: Option<i64>,
    /// Who opened it; None where the site names nobody.
    pub author: Option<wit_site::Account>,
    /// How its author stands to the project, where the site says.
    pub relation: Option<wit_out::Relation>,
    /// When it was opened.
    pub created: i64,
    /// When the site last saw it change.
    pub updated: i64,
    /// The site's count of its comments.
    pub comments: usize,
    /// Its labels: each name, and the node id where the answer gives one.
    pub labels: Vec<(String, Option<String>)>,
    /// The accounts it is assigned to.
    pub assignees: Vec<wit_site::Account>,
    /// The site's type of it, by name, where it has one.
    pub kind: Option<String>,
    /// Its milestone: number, title, open, due.
    pub milestone: Option<wit_out::TargetName>,
    /// Where a person opens it.
    pub link: String,
}

impl Issue {
    /// Its `updated_at` moved from its `created_at`: its body may have
    /// been edited since it was opened (`port/blueprints.rs`, `Stamp`).
    fn touched(&self) -> bool {
        self.updated != self.created
    }
}

/// The issue of the rest read of issue `number`, as the factory reads it
/// (`port/blueprint_writes.rs`, `read_issue`; `port/blueprints.rs`,
/// `issue_of`): a pull request, which GitHub answers at an issue's path
/// too, is no issue, `NotFound`; an answer of another number, or whose
/// link is not the issue's own page on github.com, is
/// `Unread(Inconsistent)`; a field every issue has that does not read is
/// `Unread(Malformed)`.
pub fn read_issue(number: u64, body: &[u8]) -> Result<Issue, Outcome> {
    let v: Value = serde_json::from_slice(body).map_err(|_| unread(Unread::Malformed))?;
    if !v.is_object() {
        return Err(unread(Unread::Malformed));
    }
    if v.get("pull_request").is_some_and(|p| !p.is_null()) {
        return Err(Outcome::NotFound);
    }
    let issue = issue_of(&v).ok_or(unread(Unread::Malformed))?;
    let own = format!("/issues/{number}");
    if issue.number != number
        || !issue.link.starts_with("https://github.com/")
        || !issue.link.ends_with(&own)
    {
        return Err(unread(Unread::Inconsistent));
    }
    Ok(issue)
}

/// The issue of a rest answer, None where a field does not read.
fn issue_of(v: &Value) -> Option<Issue> {
    let text = |k: &str| v.get(k).and_then(Value::as_str);
    let number = v.get("number").and_then(Value::as_u64).filter(|n| *n > 0)?;
    let link = text("html_url").filter(|l| reads_rest::web_link(l))?;
    let body_given = v.get("body").is_some();
    let raw = match v.get("body") {
        None | Some(Value::Null) => String::new(),
        Some(body) => body.as_str()?.to_string(),
    };
    let open = match text("state")? {
        "open" => true,
        "closed" => false,
        _ => return None,
    };
    let closed = match v.get("closed_at") {
        None | Some(Value::Null) => None,
        Some(at) => Some(reads_rest::epoch(at.as_str()?)?),
    };
    let author = match v.get("user") {
        None | Some(Value::Null) => None,
        Some(user) => reads_rest::rest_account(user)?,
    };
    let labels = match v.get("labels") {
        None | Some(Value::Null) => Vec::new(),
        Some(labels) => labels
            .as_array()?
            .iter()
            .map(|label| {
                let name = label.get("name")?.as_str()?.to_string();
                let id = match label.get("node_id") {
                    None | Some(Value::Null) => None,
                    Some(id) => Some(id.as_str().filter(|i| !i.is_empty())?.to_string()),
                };
                Some((name, id))
            })
            .collect::<Option<Vec<_>>>()?,
    };
    let assignees = match v.get("assignees") {
        None | Some(Value::Null) => Vec::new(),
        Some(list) => list
            .as_array()?
            .iter()
            .map(reads_rest::rest_account)
            .collect::<Option<Vec<_>>>()?
            .into_iter()
            .flatten()
            .collect(),
    };
    let kind = match v.get("type") {
        None | Some(Value::Null) => None,
        Some(t) => Some(t.get("name")?.as_str()?.to_string()),
    };
    let milestone = match v.get("milestone") {
        None | Some(Value::Null) => None,
        Some(m) => Some(milestone_of(m)?),
    };
    Some(Issue {
        number,
        title: text("title")?.to_string(),
        raw,
        body_given,
        open,
        reason: text("state_reason").map(str::to_string),
        closed,
        author,
        relation: text("author_association").map(reads_graphql::relation_of),
        created: reads_rest::epoch(text("created_at")?)?,
        updated: reads_rest::epoch(text("updated_at")?)?,
        comments: usize::try_from(v.get("comments")?.as_u64()?).ok()?,
        labels,
        assignees,
        kind,
        milestone,
        link: link.to_string(),
    })
}

/// A milestone of the rest read, in the ports' target words: its number
/// is the id, its title the site's, open from its state and due from its
/// date where the answer gives them.
fn milestone_of(m: &Value) -> Option<wit_out::TargetName> {
    let open = match m.get("state") {
        None | Some(Value::Null) => None,
        Some(state) => match state.as_str()? {
            "open" => Some(true),
            "closed" => Some(false),
            _ => return None,
        },
    };
    let due = match m.get("due_on") {
        None | Some(Value::Null) => None,
        Some(at) => Some(reads_rest::epoch(at.as_str()?)?),
    };
    Some(wit_out::TargetName {
        id: m
            .get("number")
            .and_then(Value::as_u64)
            .filter(|n| *n > 0)?
            .to_string(),
        title: m.get("title")?.as_str()?.to_string(),
        open,
        due,
    })
}

/// The issue `number`, asked once and read.
fn ask_issue<A: Ask>(host: &mut A, number: u64) -> Result<Issue, Outcome> {
    let answer = host.ask(ISSUES_GET, issue_call(number, Vec::new()))?;
    read_issue(number, &answer.body)
}

/// The outcome of a ticket's read that failed, judged for absence, as the
/// factory judges it (console/github/src/tickets.rs:213-247, `visible_or`
/// and `repository_seen`; tehas-app/tehas-factory#4083): GitHub answers
/// 404 to a credential that cannot see the repository, and that refusal
/// is no answer that the issue is gone. One read of the repository tells
/// them apart: where it answers, the 404 is the issue's own, `NotFound`;
/// where it is absent too, the read was refused, `Forbidden`; a read that
/// could not be had passes its own failure on. Every other failure is
/// passed on as it came, with nothing asked.
fn visible_or<A: Ask>(host: &mut A, why: Outcome) -> Outcome {
    if why != Outcome::NotFound {
        return why;
    }
    match host.ask(REPOS_GET, question()) {
        Ok(_) => Outcome::NotFound,
        Err(Outcome::NotFound) => Outcome::Forbidden,
        Err(other) => other,
    }
}

/// A persisted question of one issue, asked once: the site's word that
/// it holds no such issue is `NotFound`, any other answer read by `read`.
fn ask_question<A: Ask, V>(
    host: &mut A,
    operation: &str,
    read: fn(&[u8]) -> Result<V, Unread>,
) -> Result<V, Outcome> {
    let answer = host.ask(operation, question())?;
    if reads_graphql::holds_none(&answer.body, reads_graphql::ASKED_ISSUE) {
        return Err(Outcome::NotFound);
    }
    read(&answer.body).map_err(unread)
}

/// The text of issue `number` and its last edit, one question asked by the
/// component's own number: the document holds its number as the adapter's
/// word, so a read that knows the number carries it with the question (the
/// marked search asks it per hit and carries no call's number beside,
/// tehas-app/tehas-plugin-github#196). The site's word that it holds no
/// such issue is `NotFound`, as for every question of one issue; an answer
/// of another number is `Unread(Inconsistent)`.
///
/// We take it that GitHub gives the title, the body and the body's last
/// edit of one moment within one answer; it is not shown.
pub(crate) fn ask_issue_text<A: Ask>(
    host: &mut A,
    number: u64,
) -> Result<reads_graphql::IssueText, Outcome> {
    let answer = host.ask(
        ISSUE_TEXT,
        Call {
            arguments: Vec::new(),
            query: Vec::new(),
            variables: vec![("number".to_string(), number.to_string())],
            body: None,
            trigger: None,
        },
    )?;
    if reads_graphql::holds_none(&answer.body, reads_graphql::ASKED_ISSUE) {
        return Err(Outcome::NotFound);
    }
    let text = reads_graphql::issue_text(&answer.body).map_err(unread)?;
    match text.number == number {
        true => Ok(text),
        false => Err(unread(Unread::Inconsistent)),
    }
}

/// The issue as a read gives it with its last edit, and that edit: when,
/// and by whom. An issue that did not change since it was opened was never
/// edited, and is given as it came. One that did takes its title and its
/// body from the answer that gives the edit ([`ask_issue_text`]), so
/// whatever is made of the two (text, markers, revision) is of the edit's
/// moment; where that question has no answer, the read has none.
fn with_last_edit<A: Ask>(
    host: &mut A,
    issue: Issue,
) -> Result<(Issue, Option<i64>, Option<wit_site::Account>), Outcome> {
    if !issue.touched() {
        return Ok((issue, None, None));
    }
    let text = ask_issue_text(host, issue.number)?;
    let issue = Issue {
        title: text.title,
        raw: text.raw,
        body_given: true,
        ..issue
    };
    Ok((issue, text.edited, text.editor))
}

/// A read made once more when it comes out `Unread(Inconsistent)`: the
/// issue changed under it (`port/blueprints.rs`, `twice`).
pub(crate) fn twice<A: Ask, T>(
    host: &mut A,
    mut read: impl FnMut(&mut A) -> Result<T, Outcome>,
) -> Result<T, Outcome> {
    match read(host) {
        Err(Outcome::Unread(Unread::Inconsistent)) => read(host),
        other => other,
    }
}

// The blueprint and its comments.

/// The blueprint read, as the factory's (`port/blueprints.rs`,
/// `blueprint`): the issue's rest read; where the issue changed since it
/// was opened, its text and its last edit in one question (`IssueText`),
/// unedited otherwise;
/// then the pages of its comments the depth takes (`tickets.notes`),
/// none at depth cut of no notes, where `more` is the issue's own count's.
/// A read of comments that comes out `Unread(Inconsistent)` is made once
/// more, whole. The comments are read as [`comments`] reads them.
pub fn blueprint<A: Ask>(
    host: &mut A,
    no: &str,
    depth: &wit_site::Depth,
) -> Result<wit_site::Blueprint, Outcome> {
    let host = &mut Counted {
        inner: host,
        spent: 0,
    };
    let number = asked_number(no)?;
    let notes = match depth {
        wit_site::Depth::Cut(cut) => Some(u32::from(cut.notes)),
        wit_site::Depth::Last(last) => Some(last.notes),
        wit_site::Depth::All => None,
    };
    let read = |host: &mut Counted<A>| -> Result<wit_site::Blueprint, Outcome> {
        let issue = ask_issue(host, number)?;
        let (issue, edited, editor) = with_last_edit(host, issue)?;
        let comments = match notes {
            Some(n) => last_comments(host, &issue, n as usize)?,
            None => wit_site::TookComment {
                items: whole_comments(host, &issue, tehas_ports::ALL_MAX.get() as usize)?,
                more: false,
            },
        };
        Ok(blueprint_of(&issue, edited, editor, comments, depth))
    };
    match notes {
        Some(0) => read(host),
        _ => twice(host, read),
    }
}

/// The blueprint of an issue read, its edit and its comments: the body
/// through the marker reading as a text of the blueprint, the raw text
/// where the answer has a body, the revision of the title and the raw
/// body (`port/blueprint_writes.rs`, `revision`), and at depth cut each
/// comment's text cut.
fn blueprint_of(
    issue: &Issue,
    edited: Option<i64>,
    editor: Option<wit_site::Account>,
    mut comments: wit_site::TookComment,
    depth: &wit_site::Depth,
) -> wit_site::Blueprint {
    if matches!(depth, wit_site::Depth::Cut(_)) {
        for comment in &mut comments.items {
            comment.body = comment.body.chars().take(CUT_TEXT).collect();
        }
    }
    let (body, markers) = reads_rest::read_markers_of(&issue.raw, Some(issue.number));
    wit_site::Blueprint {
        no: issue.number.to_string(),
        revision: reads_graphql::revision_of(&issue.title, &issue.raw),
        title: issue.title.clone(),
        body,
        raw: issue.body_given.then_some(issue.raw.clone()),
        open: issue.open,
        author: issue.author.clone(),
        author_relation: issue.relation,
        editor,
        created: issue.created,
        edited,
        markers,
        comments,
        link: issue.link.clone(),
    }
}

/// The comments read: the issue's rest read, so a pull request's number
/// is `NotFound` and a count past `bound` is `Unread(Cut)` with no page
/// read (`port/blueprints.rs`, `comments`, `whole_comments`); then the
/// pages of its comments (`tickets.notes`), the route's own fixed
/// hundred a page, turned under [`comments_whole`] until a page says
/// nothing follows it, the walk cutting at the bound and its own page
/// cap and never handing over a part as the whole. A read that comes
/// out `Unread(Inconsistent)` is made once more, whole, the way
/// [`twice`] runs the reads of a changing issue. Each comment is read
/// as [`reads_rest::issue_comments`] reads it; a comment the page says
/// was touched asks the by-number document beside the page (tehas-app/
/// tehas-plugin-github#133): its editor and edit stamp come from that
/// answer, never from the page alone, and a touched comment the walk
/// holds not, or holds in a shape that answers no editor, is the
/// read's `Refused(Unsupported)`. The read shares one request count
/// ([`Counted`]) over its pages and walks: the further read of the
/// call keeps what the walk leaves, and the read that would issue the
/// hundredth answers `Unread(Cut)` before the host cuts it off.
pub fn comments<A: Ask>(
    host: &mut A,
    no: &str,
    bound: u32,
) -> Result<wit_site::WholeComment, Outcome> {
    let number = asked_number(no)?;
    let bound = bound as usize;
    let host = &mut Counted {
        inner: host,
        spent: 0,
    };
    twice(host, |host| {
        let issue = ask_issue(host, number)?;
        if issue.comments > bound {
            return Err(unread(Unread::Cut));
        }
        comments_whole(host, number, bound)
    })
}

/// The pages of the issue's comments, the route's own fixed hundred a
/// page and the page numbers rising, turned until a page says nothing
/// follows it (the Link header's word, the way the rest answers a
/// list): every comment held once, its number rising from the one
/// before and its time not going back, or `Unread(Inconsistent)`; a
/// page holding more than its size is the read's own word too; more
/// taken than the bound is `Unread(Cut)`, never a short list handed
/// over, and a list still saying more at [`COMMENT_PAGES_MAX`] pages
/// is the cut. The pages draw on the call's one [`Counted`], so the
/// hundredth request is never issued.
fn comments_whole<A: Ask>(
    host: &mut A,
    number: u64,
    bound: usize,
) -> Result<wit_site::WholeComment, Outcome> {
    let mut all: wit_site::WholeComment = Vec::new();
    let mut before: Option<(u64, i64)> = None;
    let mut pages = 0usize;
    loop {
        let page = notes_page(host, number, PER_PAGE, pages + 1)?;
        pages += 1;
        if page.comments.len() > PER_PAGE {
            return Err(unread(Unread::Inconsistent));
        }
        for comment in page.comments {
            let id = comment
                .id
                .parse::<u64>()
                .map_err(|_| unread(Unread::Inconsistent))?;
            if before.is_some_and(|(prev, at)| id <= prev || comment.created < at) {
                return Err(unread(Unread::Inconsistent));
            }
            before = Some((id, comment.created));
            all.push(comment);
        }
        if all.len() > bound {
            return Err(unread(Unread::Cut));
        }
        if !page.next {
            break;
        }
        if pages >= COMMENT_PAGES_MAX {
            return Err(unread(Unread::Cut));
        }
    }
    Ok(all)
}

/// `blueprints.comments-by-id`: each comment read by its REST number,
/// one `comments.get` each, in the order asked, each with its own
/// answer ([`comment_by_id`]): an id that is no REST number (a decimal
/// of at most 20 digits, no leading zero, never 0; a node id among them)
/// is `NotFound` with no request, as the comment writes take it; the
/// site's failure is that comment's outcome. A touched comment costs
/// its issue's edits walk too (two requests, the rule of
/// tehas-app/tehas-plugin-github#133): the call's one [`Counted`] runs
/// out near the fiftieth touched id and the ids past it answer
/// `Unread(Cut)`, the caller's word and not a refusal in the middle.
/// No id is skipped. One call asks at most [`PER_PAGE`] ids, what one
/// page of the blueprint's comments holds: past that, each id answers
/// `Refused(Invalid)` and no request is made.
pub fn comments_by_id<A: Ask>(
    host: &mut A,
    ids: &[String],
) -> Vec<(String, Result<wit_site::Comment, Outcome>)> {
    if ids.len() > PER_PAGE {
        return ids
            .iter()
            .map(|id| (id.clone(), Err(Outcome::Refused(Refusal::Invalid))))
            .collect();
    }
    let host = &mut Counted {
        inner: host,
        spent: 0,
    };
    ids.iter()
        .map(|id| (id.clone(), comment_by_id(host, id)))
        .collect()
}

/// One comment of [`comments_by_id`]: its `comments.get` whole, and
/// where the answer says the comment was touched, the by-number walk
/// of its issue answering the editor and the edit stamp
/// (tehas-app/tehas-plugin-github#133): two requests for such a
/// comment, one for an untouched one. A touched comment the walk holds
/// not, or holds in a shape that answers no editor, is
/// `Refused(Unsupported)` for this id alone, the other ids of the call
/// answering their own, so the answer says which comment.
fn comment_by_id<A: Ask>(host: &mut A, id: &str) -> Result<wit_site::Comment, Outcome> {
    if !crate::markers_edit::number(id, 20) {
        return Err(Outcome::NotFound);
    }
    let n = id.parse::<u64>().map_err(|_| Outcome::NotFound)?;
    let answer = host.ask(COMMENT_GET, comment_get_call(id))?;
    let (number, touched, _moved, updated, comment) = reads_rest::comment_answer(n, &answer.body)?;
    if !touched {
        return Ok(comment);
    }
    let mut comments = vec![comment];
    answer_touched(host, number, &mut comments, &[(n, updated)], |host| {
        let answer = host.ask(COMMENT_GET, comment_get_call(id))?;
        let (_, again_touched, _, again_updated, again) =
            reads_rest::comment_answer(n, &answer.body)?;
        let again_owed = if again_touched {
            vec![(n, again_updated)]
        } else {
            Vec::new()
        };
        Ok((vec![again], again_owed))
    })?;
    comments.pop().ok_or_else(|| unread(Unread::Inconsistent))
}

/// The words of the one `comments.get` by REST number.
fn comment_get_call(id: &str) -> Call {
    Call {
        arguments: vec![("id".to_string(), id.to_string())],
        query: Vec::new(),
        variables: Vec::new(),
        body: None,
        trigger: None,
    }
}

/// The by-number document that answers who edited a comment
/// (tehas-app/tehas-plugin-github#133): asked by the issue's own number,
/// its pages run over the comments' connection from the start.
///
/// We take it that GitHub gives a comment's last edit, the account of it and
/// the versions of its text of one moment within one answer; it is not
/// shown. If it does not, a stranger's text can be given with a trusted
/// account as its editor.
const COMMENT_EDITS: &str = "IssueCommentEdits";

/// The same question with the comments of a page and the versions of each
/// comment words of the component, asked where the document's own hundred
/// comments of a hundred versions are too large an answer.
pub(crate) const COMMENT_EDITS_PAGE: &str = "IssueCommentEditsPage";

/// The comments a page of [`COMMENT_EDITS_PAGE`] asks for, in order: an
/// answer that is too large is asked again from the same cursor at the
/// next size.
const EDITS_LADDER: [usize; 3] = [100, 25, 12];

/// The newest versions of each comment a walk of small pages asks for.
/// What a walk reads of a history is its version at the last edit; three
/// hold two edits of one second and the version before them, and where
/// all three are of that second the hold is no answer
/// ([`reads_graphql::newest_holds`]).
const NEWEST_VERSIONS: usize = 3;

/// The versions a document holds of one comment, the history as a read
/// gives it whole.
const WHOLE_HISTORY: usize = 100;

/// The requests one port call may issue in all: the host's own limit of
/// a call (its `limits().call`, tehas-app/tehas-factory#2508), held here
/// so the component stops itself one request before the host cuts it
/// off: the hundredth request of the call is never issued, and the read
/// that would ask it answers `Unread(Cut)`, the caller's word and not a
/// refusal in the middle. The count is one for the whole read: its
/// pages and the edits walks of its touched comments alike.
const CALLS_MAX: usize = 100;

/// The count of the one port call beside its host: every shape of the
/// comment reads draws on it, so the walk of the last page and the
/// pages before it cannot pass the hundredth request between them.
pub(crate) struct Counted<'a, A> {
    pub(crate) inner: &'a mut A,
    pub(crate) spent: usize,
}

impl<A: Ask> Ask for Counted<'_, A> {
    fn ask(&mut self, operation: &str, call: Call) -> Result<Answered, Outcome> {
        if self.spent + 1 >= CALLS_MAX {
            return Err(unread(Unread::Cut));
        }
        self.spent += 1;
        self.inner.ask(operation, call)
    }
}

/// The words of the by-number edits ask: the issue's number and, past
/// the first page, the cursor the last page gave.
fn edits_call(number: u64, cursor: Option<&str>) -> Call {
    let mut variables = vec![("number".to_string(), number.to_string())];
    if let Some(cursor) = cursor {
        variables.push(("cursor".to_string(), cursor.to_string()));
    }
    Call {
        arguments: Vec::new(),
        query: Vec::new(),
        variables,
        body: None,
        trigger: None,
    }
}

/// The words of the by-number edits ask of `first` comments and the
/// newest `versions` of each.
fn edits_page_call(number: u64, cursor: Option<&str>, first: usize, versions: usize) -> Call {
    let mut call = edits_call(number, cursor);
    call.variables
        .push(("first".to_string(), first.to_string()));
    call.variables
        .push(("versions".to_string(), versions.to_string()));
    call
}

/// One page of a walk that reads the last editor of comments, or the
/// version at their last edit: the whole document, and past a too large
/// answer the smaller pages of [`EDITS_LADDER`], from the same cursor and
/// with the newest versions alone. `rung` is what the walk holds between
/// its pages, nought the whole document. Too large at the smallest page
/// is the answer.
pub(crate) fn ask_comment_edits<A: Ask>(
    host: &mut A,
    number: u64,
    cursor: Option<&str>,
    rung: &mut usize,
) -> Result<Answered, Outcome> {
    loop {
        let met = match rung.checked_sub(1) {
            None => host.ask(COMMENT_EDITS, edits_call(number, cursor)),
            Some(at) => host.ask(
                COMMENT_EDITS_PAGE,
                edits_page_call(number, cursor, EDITS_LADDER[at], NEWEST_VERSIONS),
            ),
        };
        match met {
            Err(Outcome::Unread(Unread::TooLarge)) if *rung < EDITS_LADDER.len() => *rung += 1,
            met => return met,
        }
    }
}

/// The page of the by-number document that holds comment `asked` alone
/// with its whole history, for a read whose page after `cursor` was too
/// large: the comment is found on the small pages, and then asked by
/// itself after the mark of the comment before it. Its history too large
/// even alone is `Unread(Cut)`. A list that ends without the comment
/// gives its last page, and an issue the site holds not gives None, as
/// the whole document does.
pub(crate) fn comment_alone<A: Ask>(
    host: &mut A,
    number: u64,
    asked: u64,
    cursor: Option<String>,
) -> Result<Option<reads_graphql::EditsPage>, Outcome> {
    let mut before = cursor;
    let mut rung = 1usize;
    for _page in 1..=CALLS_MAX {
        let answer = ask_comment_edits(host, number, before.as_deref(), &mut rung)?;
        let Some(page) = reads_graphql::edits_page(&answer.body).map_err(unread)? else {
            return Ok(None);
        };
        let Some(at) = page.nodes.iter().position(|node| node.id == asked) else {
            if !page.more {
                return Ok(Some(page));
            }
            before = Some(page.next.ok_or_else(|| unread(Unread::Cut))?);
            continue;
        };
        if at > 0 {
            // The mark of the comment before it: a page of the `at` first
            // ones ends there.
            let call = edits_page_call(number, before.as_deref(), at, NEWEST_VERSIONS);
            let answer = host.ask(COMMENT_EDITS_PAGE, call)?;
            before = reads_graphql::edits_page(&answer.body)
                .map_err(unread)?
                .and_then(|page| page.next);
            if before.is_none() {
                return Err(unread(Unread::Inconsistent));
            }
        }
        let call = edits_page_call(number, before.as_deref(), 1, WHOLE_HISTORY);
        let page = match host.ask(COMMENT_EDITS_PAGE, call) {
            Err(Outcome::Unread(Unread::TooLarge)) => return Err(unread(Unread::Cut)),
            met => reads_graphql::edits_page(&met?.body).map_err(unread)?,
        };
        return match page {
            // Another comment stands there now: the list moved.
            Some(page) if page.nodes.iter().all(|node| node.id != asked) => {
                Err(unread(Unread::Inconsistent))
            }
            page => Ok(page),
        };
    }
    Err(unread(Unread::Cut))
}

/// What one walk of the by-number document owed the comments it walked
/// for: the touched comments it could not answer, or an edit whose newest
/// version is deleted or names no body, or whose versions stand none at the
/// last edit (these words refuse the read, and the law of each names
/// the comment), and those whose last edit stands later than the stamp
/// the page itself gave, or that hold no last edit yet hold versions,
/// or whose versions do not carry the page's raw words, markers and
/// all, or do not agree on the editor (the read's one re-read of both
/// judges them; a second such is `Unread(Inconsistent)`).
#[derive(Default)]
struct FillWord {
    refused: Vec<u64>,
    suspect: Vec<u64>,
}

/// What the by-number document says of a comment's last edit, held to the
/// comment as its page gave it.
pub(crate) enum LastEdit {
    /// The comment was never edited: no last edit and no versions.
    Never,
    /// The page's words are the ones this account wrote at this time.
    By(wit_site::Account, wit_site::At),
    /// The two answers do not agree ([`FillWord`]).
    Suspect,
    /// The answer names no editor for the words ([`reads_graphql::Hold`]).
    Refused,
}

/// The last edit of the comment of `node`, whose page gave it the stamp
/// `updated` and the text `raw`.
pub(crate) fn last_edit(
    node: &reads_graphql::EditsNode,
    updated: i64,
    raw: Option<&str>,
) -> LastEdit {
    let Some(at) = node.last_edited else {
        return match reads_graphql::versions_holds_none(&node.versions) {
            true => LastEdit::Never,
            false => LastEdit::Suspect,
        };
    };
    if at > updated {
        return LastEdit::Suspect;
    }
    let editor = node.editor.clone().unwrap_or_else(reads_graphql::ghost);
    match reads_graphql::newest_holds(&node.versions, at, &editor, raw) {
        reads_graphql::Hold::Held => LastEdit::By(editor, at),
        reads_graphql::Hold::Suspect => LastEdit::Suspect,
        reads_graphql::Hold::Refuse => LastEdit::Refused,
    }
}

/// The touched comments of a comment read, answered by the by-number
/// document. Body and editor come from the two reads and a stranger's
/// text is never credited to an editor: a last edit later than the
/// comment's own stamp on the page is a suspect, and so is an edit
/// whose versions disagree with the page's words. Stamps alone cannot
/// tell an edit of one second from another's, so the hold is the whole
/// text of the version the walk stamps at the comment's last edit,
/// our markers and all, against the raw body the page gave before it
/// was read, carriage returns dropped on both sides
/// ([`reads_graphql::newest_holds`]; the markers are the very thing a
/// program trusts, and a page holding one marker more than the newest
/// version is words that disagree with themselves). A comment the page
/// calls touched that the walk gives with no last edit is unedited,
/// both words None, only where its node holds no versions; no last
/// edit beside versions is a suspect. An edit that names no editor is
/// told as made by the site's ghost, the one `versions_of` gives a
/// version that names nobody, and the hold judges a deleted account's
/// versions as it judges any other; a marker inside such a comment
/// counts for no account. A comment edited in the second it was made
/// keeps the page's two stamps equal, so the page calls it untouched:
/// that second leaves its edit untold, its editor unnamed. A node of a
/// comment the read did not ask says nothing: the page's nodes are
/// judged for the asked ids alone. The walk asks from the start of the
/// list and stops as soon as every touched id asked for stands
/// answered, so the newest tail of a long issue costs its pages and no
/// more. An empty `owed` asks nothing at all. A fault of the site
/// passes as it came; only the not held, the newest version gone,
/// wordless, or standing with none of its versions at the last edit
/// are refusals (tehas-app/tehas-plugin-github#133).
fn comment_edits_fill<A: Ask>(
    host: &mut A,
    number: u64,
    comments: &mut [wit_site::Comment],
    owed: &[(u64, i64)],
    word: &mut FillWord,
) -> Result<(), Outcome> {
    let mut waiting: Vec<(u64, i64)> = owed.to_vec();
    let mut cursor: Option<String> = None;
    let mut rung = 0usize;
    loop {
        if waiting.is_empty() {
            return Ok(());
        }
        let asked: Vec<u64> = waiting.iter().map(|(id, _)| *id).collect();
        let answer = ask_comment_edits(host, number, cursor.as_deref(), &mut rung)?;
        let Some(page) = reads_graphql::edits_page_walk(&answer.body, &asked).map_err(unread)?
        else {
            break; // the site holds no issue of that number: all not held
        };
        for (asked, updated) in waiting.clone() {
            let Some(node) = page.nodes.iter().find(|n| n.id == asked) else {
                continue;
            };
            if let Some(item) = comments.iter_mut().find(|c| c.id == asked.to_string()) {
                match last_edit(node, updated, item.raw.as_deref()) {
                    LastEdit::Never => {
                        item.editor = None;
                        item.edited = None;
                    }
                    LastEdit::By(editor, at) => {
                        item.editor = Some(editor);
                        item.edited = Some(at);
                    }
                    LastEdit::Suspect => word.suspect.push(asked),
                    LastEdit::Refused => word.refused.push(asked),
                }
            }
            waiting.retain(|(id, _)| *id != asked);
        }
        if waiting.is_empty() || !page.more {
            break;
        }
        match page.next {
            Some(next) => cursor = Some(next),
            None => break,
        }
    }
    word.refused.extend(waiting.into_iter().map(|(id, _)| id));
    Ok(())
}

/// The touched comments of one read, answered whole: the walk once;
/// where it left a suspect, the pages and the walk made once more
/// together — the second fill runs on the FRESH page's own touched
/// list, so an honest edit between the two reads recovers and a
/// comment first touched between them is answered too — and a suspect
/// after that is `Unread(Inconsistent)`; a comment the walk holds not,
/// or with a newest version gone or wordless, or with none of its
/// versions standing at the last edit,
/// refuses the whole read, and the answer of the by-id read tells
/// which comment by refusing that id alone (`comment_by_id`,
/// tehas-app/tehas-plugin-github#133).
fn answer_touched<A: Ask>(
    host: &mut A,
    number: u64,
    comments: &mut Vec<wit_site::Comment>,
    owed: &[(u64, i64)],
    mut again: impl FnMut(&mut A) -> Result<(Vec<wit_site::Comment>, Vec<(u64, i64)>), Outcome>,
) -> Result<(), Outcome> {
    if owed.is_empty() {
        return Ok(());
    }
    let mut word = FillWord::default();
    comment_edits_fill(host, number, comments, owed, &mut word)?;
    if word.suspect.is_empty() {
        return if word.refused.is_empty() {
            Ok(())
        } else {
            Err(Outcome::Refused(Refusal::Unsupported))
        };
    }
    let (mut fresh, fresh_owed) = again(host)?;
    let mut word = FillWord::default();
    comment_edits_fill(host, number, &mut fresh, &fresh_owed, &mut word)?;
    if !word.suspect.is_empty() {
        return Err(unread(Unread::Inconsistent));
    }
    if !word.refused.is_empty() {
        return Err(Outcome::Refused(Refusal::Unsupported));
    }
    *comments = fresh;
    Ok(())
}

/// One page of issue `number`'s comments, `size` a page, page `page`
/// (1 the oldest), read as [`reads_rest::issue_comments`] reads it,
/// its touched comments answered by the by-number walk ([`answer_touched`],
/// tehas-app/tehas-plugin-github#133): the touched refusal of the
/// standing read is gone, a page whose touched comment the walk cannot
/// answer is `Refused(Unsupported)` and the read that made it tells the
/// law which comment.
fn notes_page<A: Ask>(
    host: &mut A,
    number: u64,
    size: usize,
    page: usize,
) -> Result<reads_rest::IssueComments, Outcome> {
    let mut read = notes_page_once(host, number, size, page)?;
    let mut comments = std::mem::take(&mut read.comments);
    answer_touched(host, number, &mut comments, &read.touched_items, |host| {
        let again = notes_page_once(host, number, size, page)?;
        Ok((again.comments, again.touched_items))
    })?;
    read.comments = comments;
    Ok(read)
}

/// One page of the issue's comments as the rest answer stands, before
/// the walk of [`notes_page`] answers its touched comments.
fn notes_page_once<A: Ask>(
    host: &mut A,
    number: u64,
    size: usize,
    page: usize,
) -> Result<reads_rest::IssueComments, Outcome> {
    let query = vec![
        ("per_page".to_string(), size.to_string()),
        ("page".to_string(), page.to_string()),
    ];
    let answer = host.ask(NOTES, issue_call(number, query))?;
    reads_rest::issue_comments(number, &answer.headers, &answer.body).map_err(unread)
}

/// The newest `n` of the issue's comments, oldest first, with `more`
/// when it holds more than `n`, as the factory reads them
/// (`port/blueprints.rs`, `last_comments`): at `n` 0 no page is read and
/// `more` is the count's; else the issue's count says which page to
/// start on, and where the pages from there hold fewer than `n`, the
/// count ran past the list and the read starts again from the first page.
fn last_comments<A: Ask>(
    host: &mut A,
    issue: &Issue,
    n: usize,
) -> Result<wit_site::TookComment, Outcome> {
    if n == 0 {
        return Ok(wit_site::TookComment {
            items: Vec::new(),
            more: issue.comments > 0,
        });
    }
    let first = issue.comments.saturating_sub(n) / PER_PAGE + 1;
    let mut read = comments_from(host, issue, first, None)?;
    let mut before = (first - 1) * PER_PAGE;
    if first > 1 && read.len() < n {
        read = comments_from(host, issue, 1, None)?;
        before = 0;
    }
    let more = before + read.len() > n;
    let items = read.split_off(read.len().saturating_sub(n));
    Ok(wit_site::TookComment { items, more })
}

/// Every one of the issue's comments, or `Unread(Cut)` past `bound`, with
/// no page read when the issue's own count is past it
/// (`port/blueprints.rs`, `whole_comments`).
fn whole_comments<A: Ask>(
    host: &mut A,
    issue: &Issue,
    bound: usize,
) -> Result<Vec<wit_site::Comment>, Outcome> {
    if issue.comments > bound {
        return Err(unread(Unread::Cut));
    }
    comments_from(host, issue, 1, Some(bound))
}

/// The issue's comments on page `first` and every page after it, until a
/// page holds fewer than a full page, as the factory reads them
/// (`port/blueprints.rs`, `comments_from`): more than `bound`, or more
/// than [`COMMENT_PAGES_MAX`] pages, is `Unread(Cut)`; each comment once,
/// its number and time rising from the one before, or the read is
/// `Unread(Inconsistent)`; and over more than one page the issue is read
/// again after the last and must still hold the count and the time it
/// was read with.
fn comments_from<A: Ask>(
    host: &mut A,
    issue: &Issue,
    first: usize,
    bound: Option<usize>,
) -> Result<Vec<wit_site::Comment>, Outcome> {
    let last = issue.comments.saturating_sub(1) / PER_PAGE + 1;
    if last.saturating_sub(first) + 1 > COMMENT_PAGES_MAX {
        return Err(unread(Unread::Cut));
    }
    let mut all: Vec<wit_site::Comment> = Vec::new();
    let mut before: Option<(u64, i64)> = None;
    let mut pages = 0;
    loop {
        if pages == COMMENT_PAGES_MAX {
            return Err(unread(Unread::Cut));
        }
        let page = notes_page(host, issue.number, PER_PAGE, first + pages)?;
        pages += 1;
        let full = page.comments.len() == PER_PAGE;
        if page.comments.len() > PER_PAGE {
            return Err(unread(Unread::Inconsistent));
        }
        for comment in page.comments {
            let id = comment
                .id
                .parse::<u64>()
                .map_err(|_| unread(Unread::Inconsistent))?;
            if before.is_some_and(|(i, at)| id <= i || comment.created < at) {
                return Err(unread(Unread::Inconsistent));
            }
            before = Some((id, comment.created));
            all.push(comment);
        }
        if bound.is_some_and(|b| all.len() > b) {
            return Err(unread(Unread::Cut));
        }
        if !full {
            break;
        }
    }
    if pages > 1 {
        let again = ask_issue(host, issue.number)?;
        if again.comments != issue.comments || again.updated != issue.updated {
            return Err(unread(Unread::Inconsistent));
        }
    }
    Ok(all)
}

// The ticket.

/// The ticket read, as the factory's (`ticket.rs`, `GitHub::ticket`):
/// the issue's rest read for its digest, text, assignees and close, and
/// one question (`IssueFirstCounted`) for what stands beside them: its parent,
/// the closer of its newest close, what it waits on, its parts and the
/// changes that name it, each whole in that one answer.
///
/// The history is the window the depth gives, or `history` where given
/// (wit/adapter.wit, `tickets.ticket` and `depth`): depth cut gives none,
/// "a ticket's is empty, with `more`", which is what the factory answers
/// with no window (`ticket.rs`: `cut.more = true`). A window of history,
/// depth last or all or `history` given, asks the history's pages, which
/// this read does not ask yet: `Refused(Unsupported)`, before any request.
/// At depth cut the text is cut to the factory's bound.
pub fn ticket<A: Ask>(
    host: &mut A,
    key: &wit_site::TicketKey,
    depth: &wit_site::Depth,
    history: Option<&wit_site::Window>,
) -> Result<wit_site::Ticket, Outcome> {
    let number = ticket_number(key)?;
    let window = history.is_some() || !matches!(depth, wit_site::Depth::Cut(_));
    if window {
        return Err(Outcome::Refused(Refusal::Unsupported));
    }
    let answer = host
        .ask(ISSUES_GET, issue_call(number, Vec::new()))
        .map_err(|why| visible_or(host, why))?;
    let issue = read_issue(number, &answer.body)?;
    let (answered, beside) = ask_question(host, ISSUE_FIRST, reads_graphql::issue_first)?;
    if answered != number {
        return Err(unread(Unread::Inconsistent));
    }
    let beside = beside.map_err(unread)?;
    Ok(ticket_of(&issue, beside, depth))
}

/// The ticket of an issue read and what stands beside it.
fn ticket_of(
    issue: &Issue,
    beside: reads_graphql::Beside,
    depth: &wit_site::Depth,
) -> wit_site::Ticket {
    let state = match issue.open {
        true => wit_out::TicketState::Open,
        false => wit_out::TicketState::Closed(match issue.reason.as_deref() {
            // No original of a duplicate is asked: it reads as the
            // digest's (`ticket.rs`, `reason`).
            Some("not_planned" | "duplicate") => wit_out::CloseReason::NotPlanned,
            _ => wit_out::CloseReason::Done,
        }),
    };
    let mut marks = Vec::new();
    let mut labels = Vec::new();
    let mut marks_held = Vec::new();
    for (name, id) in &issue.labels {
        labels.push(name.clone());
        if let Some(mark) = reads_graphql::mark_of(name) {
            if let Some(id) = id {
                marks_held.push(wit_site::MarkHeld {
                    mark: mark.clone(),
                    id: id.clone(),
                    // The making time is the site's to keep; the read
                    // does not ask for it and never holds one.
                    created: None,
                });
            }
            marks.push(mark);
        }
    }
    let digest = digest_of(issue, state, marks, labels, marks_held, beside.parent);
    let (text, markers) = reads_rest::read_markers_of(&issue.raw, Some(issue.number));
    let text = match depth {
        wit_site::Depth::Cut(_) => text.chars().take(CUT_TEXT).collect(),
        _ => text,
    };
    wit_site::Ticket {
        digest,
        text,
        raw: Some(issue.raw.clone()),
        closed: issue.closed,
        closer: match issue.open {
            true => None,
            false => beside.closer,
        },
        parts: beside.parts,
        blockers: beside.blockers,
        assignees: issue.assignees.clone(),
        markers,
        mentioned_by: beside.mentioned_by,
        history: wit_site::TookTicketEvent {
            items: Vec::new(),
            more: true,
        },
    }
}

/// The digest of an issue read: what one rest read of the issue vouches.
/// The state, marks and labels stand as the one answer gave them, and
/// what stands beside the ticket stands as the read that holds it gives
/// it: the rest answer names no parent of an issue, and the question
/// that asks one (`IssueFirstCounted`) stands beside the ticket reads alone.
/// GitHub has no priority: every ticket is `Normal`; the revision is the
/// sum of the title and the body as GitHub holds them, markers in, and
/// `updated` is the time it last changed (the factory's `tickets.rs`
/// rule, held once for both reads of an issue's answer).
fn digest_of(
    issue: &Issue,
    state: wit_out::TicketState,
    marks: Vec<wit_site::Mark>,
    labels: Vec<String>,
    marks_held: Vec<wit_site::MarkHeld>,
    parent: Option<crate::bindings::tehas::adapter::outcome::RefTicketKey>,
) -> wit_site::TicketDigest {
    wit_site::TicketDigest {
        key: wit_site::TicketKey::Number(issue.number.to_string()),
        title: issue.title.clone(),
        state,
        kind: issue.kind.as_deref().map(reads_graphql::kind_of),
        priority: wit_out::Priority::Normal,
        marks,
        labels,
        marks_held,
        target: issue.milestone.clone(),
        author: issue.author.clone(),
        author_relation: issue.relation,
        parent,
        stable_id: None,
        url: Some(issue.link.clone()),
        parent_stable_id: None,
        created: issue.created,
        updated: issue.updated,
        revision: reads_graphql::revision_of(&issue.title, &issue.raw),
        link: issue.link.clone(),
    }
}

/// The blueprint `no` as [`blueprint`] reads it at a cut of no note,
/// and its ticket's digest, from one rest read of the issue: where
/// ticket and blueprint are one item, both are of the one answer
/// (`port/blueprints.rs`, `blueprint_and_digest`, the factory's own at
/// the tag). Both words of the body's last edit are left empty, edited
/// or not: the one reader of this pair, the board's closers, reads no
/// word of them, so no second question goes out for them and
/// `edited` and `editor` stand empty, which is what the standing
/// blueprint read answers for a body never edited; the standing
/// blueprint and ticket reads ask the edit themselves where the site
/// says the body was changed ([`ask_issue_text`]). Its comments are asked none, the
/// site's own count standing in `more`. The digest holds what the one
/// rest read saw: an issue's parent is no word of that read, so a
/// closer's digest carries none, asked of no question beyond the one.
/// A pull request, which GitHub answers at an issue's path too, is
/// `NotFound` ([`read_issue`]).
pub fn blueprint_and_digest<A: Ask>(
    host: &mut A,
    no: &str,
) -> Result<(wit_site::Blueprint, wit_site::TicketDigest), Outcome> {
    let number = asked_number(no)?;
    // The 404 of the closer is judged for absence by the one read of
    // the repository, as every other ticket read judges it: where the
    // repository answers, the closer is gone, its `NotFound`; where it
    // is absent too, the whole read was refused.
    let issue = ask_issue(host, number).map_err(|why| visible_or(host, why))?;
    let (edited, editor) = (None, None);
    let depth = wit_site::Depth::Cut(wit_out::DepthCut { notes: 0 });
    let comments = wit_site::TookComment {
        items: Vec::new(),
        more: issue.comments > 0,
    };
    let blueprint = blueprint_of(&issue, edited, editor, comments, &depth);
    let state = match issue.open {
        true => wit_out::TicketState::Open,
        false => wit_out::TicketState::Closed(match issue.reason.as_deref() {
            Some("not_planned" | "duplicate") => wit_out::CloseReason::NotPlanned,
            _ => wit_out::CloseReason::Done,
        }),
    };
    let mut marks = Vec::new();
    let mut labels = Vec::new();
    let mut marks_held = Vec::new();
    for (name, id) in &issue.labels {
        labels.push(name.clone());
        if let Some(mark) = reads_graphql::mark_of(name) {
            if let Some(id) = id {
                marks_held.push(wit_site::MarkHeld {
                    mark: mark.clone(),
                    id: id.clone(),
                    created: None,
                });
            }
            marks.push(mark);
        }
    }
    // The parent stands none: the one rest read names none, and the
    // read that would ask it stands beside the ticket reads alone.
    let digest = digest_of(&issue, state, marks, labels, marks_held, None);
    Ok((blueprint, digest))
}

// The change, whole, and its three lists.

/// The pull request's rest read.
pub const PULLS_GET: &str = "pulls.get";

/// A page of the pull request's reviews.
pub const PULL_REVIEWS: &str = "pulls.reviews";

/// A page of the pull request's review comments.
pub const PULL_NOTES: &str = "pulls.review_comments";

/// A change's files, a page of the board document, asked with the
/// change's own number: the route's `number` is a word of this
/// component, of the kind the table names number and not optional, and
/// its `files` is the mark of the page before, which the first page of
/// the walk does not name.
pub const BOARD_FILES: &str = "BoardMoreFiles";

/// What the pull request's rest read does not give, one persisted
/// question beside the change read. Its `number` is of the route's
/// argument: the host fills it from the port call in flight, so this
/// question carries no word of its own.
pub const CHANGE_EDITS: &str = "ChangeEdits";

/// The change `no`, read whole, and once more when the read comes out
/// `Unread(Inconsistent)`: the pull request changed under it (`port/
/// code_host/change.rs`, `change_whole`). No other failure is retried.
pub fn change<A: Ask>(host: &mut A, no: &str, bound: u32) -> Result<wit_site::Change, Outcome> {
    let number = asked_number(no)?;
    let host = &mut Counted {
        inner: host,
        spent: 0,
    };
    twice(host, |host| change_once(host, number, bound as usize))
}

/// The most pages one of the three list reads turns, the factory's
/// bound (`port/code_host/reviews.rs`, `PAGES_MAX`): a list still
/// running at the bound is no answer, and the read is the cut.
const LIST_PAGES_MAX: usize = 10;

/// The most pages of review notes one change read turns, the factory's
/// bound (`port/code_host/change.rs`, `NOTE_PAGES_MAX`).
const NOTE_PAGES_MAX: usize = 30;

/// The most files GitHub lists of a pull request: its REST description
/// says a list of files holds at most 3000. A list that is that long may
/// hide the rest of it, so it is the cut, never the whole
/// (`port/code_host/change.rs`, `FILES_MAX`).
const FILES_MAX: usize = 3000;

/// The most pages of files one walk turns: as many as hold the most
/// files the site lists.
const FILE_PAGES_MAX: usize = FILES_MAX.div_ceil(PER_PAGE);

/// Where the files document asks its one change.
const ASKED_PULL: reads_graphql::Asked =
    reads_graphql::Asked::Vouched(&["repository", "pullRequest"]);

/// The words of a call that asks one page of a numbered list: the page
/// size and the page, both under the routes' `number` rule.
fn page_query(page: usize) -> Vec<(String, String)> {
    vec![
        ("per_page".to_string(), PER_PAGE.to_string()),
        ("page".to_string(), page.to_string()),
    ]
}

/// The pull request of the change read, by its rest read: its digest
/// with no marks and none of what only the question gives, and its
/// stamp.
fn ask_pull<A: Ask>(
    host: &mut A,
    number: u64,
) -> Result<(reads_rest::Pull, reads_rest::Stamp), Outcome> {
    let answer = host.ask(PULLS_GET, issue_call(number, Vec::new()))?;
    reads_rest::pull_read(number, &answer.body)
}

/// The change read made once: the pull request, its counts as the
/// bounds of every page, the conversation, the files, the reviews, the
/// notes, the counts asked again when the read spread over pages, and
/// the question last (`port/code_host/change.rs`, `change_once`).
fn change_once<A: Ask>(
    host: &mut A,
    number: u64,
    bound: usize,
) -> Result<wit_site::Change, Outcome> {
    let (pull, stamp) = ask_pull(host, number)?;
    // The counts say the whole before any page is read: past the
    // bound, or past what the site's files answer ever holds in reach
    // of one read, is the cut, and no page is asked
    // (`port/code_host/change.rs`, `change_once`).
    if stamp.comments > bound || stamp.files > bound {
        return Err(unread(Unread::Cut));
    }
    if stamp.files >= FILES_MAX {
        return Err(unread(Unread::Cut));
    }
    let mut spread = false;
    // The conversation: count-driven pages, each holding exactly the
    // number the count says it must, each comment once, its id rising
    // and its time never falling from the one before
    // (`port/code_host/change.rs`, `change_comments`); a comment whose
    // `updated_at` moved asks the by-number document with its own
    // stamp (tehas-app/tehas-plugin-github#133), and a touched comment
    // the walk holds not, or holds in a shape that answers no editor,
    // is the read's `Refused(Unsupported)`.
    spread |= stamp.comments > PER_PAGE;
    let (mut comments, owed) = change_conversation(host, number, &stamp)?;
    answer_touched(host, number, &mut comments, &owed, |host| {
        change_conversation(host, number, &stamp)
    })?;
    // The files: the pages of the board document to the last one, which
    // together must hold the count.
    spread |= stamp.files > PER_PAGE;
    let files = files_whole(host, number, bound)?;
    if files.len() != stamp.files {
        return Err(unread(Unread::Inconsistent));
    }
    // The reviews the site gave, oldest first: pages to the first
    // short one, each given review once, its id rising, the pending
    // review left out with its notes; the read's text of each given
    // review is its first note, as the factory keeps it
    // (`port/code_host/change.rs`, `reviews`).
    let mut reviews: Vec<(u64, wit_out::Review)> = Vec::new();
    let mut review_pages = 0;
    loop {
        if review_pages > bound / PER_PAGE + 2 {
            return Err(unread(Unread::Cut));
        }
        review_pages += 1;
        let answer = host.ask(PULL_REVIEWS, issue_call(number, page_query(review_pages)))?;
        let (rows, full) =
            reads_rest::reviews_page(number, true, PER_PAGE, &answer.body).map_err(unread)?;
        for row in rows {
            if reviews.last().is_some_and(|(i, _)| row.id <= *i) {
                return Err(unread(Unread::Inconsistent));
            }
            let mut notes = Vec::new();
            if !row.body.is_empty() {
                notes.push(wit_out::ReviewNote {
                    by: row.by.clone(),
                    path: None,
                    body: row.body.clone(),
                });
            }
            reviews.push((
                row.id,
                wit_out::Review {
                    by: row.by,
                    verdict: row.verdict,
                    at: row.at,
                    notes,
                },
            ));
            if reviews.len() > bound {
                return Err(unread(Unread::Cut));
            }
        }
        spread |= review_pages > 1;
        if !full {
            break;
        }
    }
    // The notes reviewers left on the files, as many as the count
    // says: each page holds the count's number, ids rising, each note
    // joining the review it was left on; a note of a review the site
    // did not give is left out with it
    // (`port/code_host/change.rs`, `notes`).
    let note_pages = stamp.notes.div_ceil(PER_PAGE);
    if note_pages > NOTE_PAGES_MAX {
        return Err(unread(Unread::Cut));
    }
    spread |= note_pages > 1;
    let mut given: Vec<(u64, Option<u64>)> = Vec::new();
    for page in 1..=note_pages {
        let held = (stamp.notes - (page - 1) * PER_PAGE).min(PER_PAGE);
        let answer = host.ask(PULL_NOTES, issue_call(number, page_query(page)))?;
        let (rows, _) =
            reads_rest::notes_page(number, true, PER_PAGE, &answer.body).map_err(unread)?;
        if rows.len() != held {
            return Err(unread(Unread::Inconsistent));
        }
        for row in rows {
            if given.last().is_some_and(|(i, _)| row.id <= *i) {
                return Err(unread(Unread::Inconsistent));
            }
            given.push((row.id, row.review));
            for (id, review) in reviews.iter_mut() {
                if Some(*id) == row.review {
                    review.notes.push(wit_out::ReviewNote {
                        by: row.by.clone(),
                        path: row.path.clone(),
                        body: row.body.clone(),
                    });
                }
            }
        }
    }
    // Over more than one page the pull request is read again after
    // the last, and its counts must be what they were: a count that
    // moved while the pages were read is no whole read
    // (`port/code_host/change.rs`, the spread re-read).
    if spread {
        let (_, again) = ask_pull(host, number)?;
        if again != stamp {
            return Err(unread(Unread::Inconsistent));
        }
    }
    // The question, asked last so every part of the answer is of one
    // moment: its head and time must still be the first read's
    // (`port/code_host/change.rs`, the last question). Its route takes
    // its number from the argument, which the host fills from the call
    // in flight, so this question carries no word, unlike the board's
    // files above, whose number is the component's own to give.
    let answer = host.ask(CHANGE_EDITS, question())?;
    let gives = reads_graphql::change_edits(&answer.body).map_err(unread)?;
    if gives.no != number || gives.head != stamp.head || gives.updated != stamp.updated {
        return Err(unread(Unread::Inconsistent));
    }
    // The marks are the labels the word table spells, the text is the
    // body read of our markers as a text of this change, and the
    // blueprints it says it closes are what that text names
    // (`port/code_host/change.rs`, `change_once`).
    let (body, _) = reads_rest::read_markers_of(&pull.raw, Some(number));
    let says_closes = crate::closing::says_closes(&body)
        .into_iter()
        .map(|n| wit_out::RefBlueprintNo::Here(n.to_string()))
        .collect();
    let marks = pull
        .labels
        .iter()
        .filter_map(|label| crate::reads_graphql::mark_of(label))
        .collect();
    let digest = wit_site::ChangeDigest {
        marks,
        merge_state: gives.merge_state,
        closes: gives.closes,
        says_closes,
        body: Some(body.clone()),
        edited: gives.edited,
        editor: gives.editor,
        ..pull.digest(gives.from_fork)
    };
    Ok(wit_site::Change {
        digest,
        body,
        files,
        reviews: reviews.into_iter().map(|(_, review)| review).collect(),
        comments,
    })
}

/// The files pull request `no` changes, whole up to `bound`
/// ([`files_whole`]); the number is checked before any request.
pub fn changed_files<A: Ask>(
    host: &mut A,
    no: &str,
    bound: u32,
) -> Result<wit_site::WholeChangedFile, Outcome> {
    files_whole(host, asked_number(no)?, bound as usize)
}

/// The files of a change, every page of the board document, each after
/// the first asked by the mark the page before gave
/// (tehas-app/tehas-plugin-github#316). The first page says the count:
/// more files than `bound`, or as many as the site lists at most
/// ([`FILES_MAX`]), is `Unread(Cut)` with no page after it, and so is a
/// page that says more and names no mark. Every page must say the same
/// count, every path and every mark stands once, and the pages together
/// hold the count, or the read is `Unread(Inconsistent)`; a change that
/// went between two pages is the same word. A mark that breaks the
/// mapping's rule is `Refused(Invalid)` before the ask that would carry
/// it. A page that fails fails the read: no part of the list is ever
/// handed over. The document's answer names no number of its change, so
/// the number each ask carries is the hold there is.
fn files_whole<A: Ask>(
    host: &mut A,
    number: u64,
    bound: usize,
) -> Result<wit_site::WholeChangedFile, Outcome> {
    let mut files: wit_site::WholeChangedFile = Vec::new();
    let mut paths: BTreeSet<String> = BTreeSet::new();
    let mut marks: BTreeSet<String> = BTreeSet::new();
    let mut total: Option<u64> = None;
    let mut mark: Option<String> = None;
    for _ in 1..=FILE_PAGES_MAX {
        let answer = host.ask(BOARD_FILES, files_question(number, mark.as_deref()))?;
        if mark.is_none() && reads_graphql::holds_none(&answer.body, ASKED_PULL) {
            return Err(Outcome::NotFound);
        }
        let page = match reads_graphql::board_more_files(&answer.body).map_err(unread)? {
            Some(page) => page,
            None if mark.is_none() => return Err(unread(Unread::Malformed)),
            None => return Err(unread(Unread::Inconsistent)),
        };
        if *total.get_or_insert(page.total) != page.total {
            return Err(unread(Unread::Inconsistent));
        }
        if page.total > bound as u64 || page.total >= FILES_MAX as u64 {
            return Err(unread(Unread::Cut));
        }
        for file in page.files {
            if !paths.insert(file.path.clone()) {
                return Err(unread(Unread::Inconsistent));
            }
            files.push(file);
        }
        if !page.more {
            if files.len() as u64 != page.total {
                return Err(unread(Unread::Inconsistent));
            }
            return Ok(files);
        }
        let next = page.cursor.ok_or(unread(Unread::Cut))?;
        routes::check_value("cursor", &next).map_err(|_| Outcome::Refused(Refusal::Invalid))?;
        if !marks.insert(next.clone()) {
            return Err(unread(Unread::Inconsistent));
        }
        mark = Some(next);
    }
    Err(unread(Unread::Cut))
}

/// The review bodies of pull request `no`, as the factory reads them
/// (`port/code_host/reviews.rs`, `reviews_of`): pages of at most a
/// hundred, to the first short page, no more than ten pages, their ids
/// rising, each on this pull request; a pending review is left out,
/// and more than `bound` given is `Unread(Cut)`. The text is kept as
/// it was read: no reader of these judges an edit.
pub fn reviews<A: Ask>(
    host: &mut A,
    no: &str,
    bound: u32,
) -> Result<wit_site::WholeChangeReview, Outcome> {
    let number = asked_number(no)?;
    let bound = bound as usize;
    let mut all: Vec<wit_out::ChangeReview> = Vec::new();
    let mut last: Option<u64> = None;
    for page in 1..=LIST_PAGES_MAX {
        let answer = host.ask(PULL_REVIEWS, issue_call(number, page_query(page)))?;
        let (rows, full) =
            reads_rest::reviews_page(number, false, PER_PAGE, &answer.body).map_err(unread)?;
        for row in rows {
            if last.is_some_and(|i| row.id <= i) {
                return Err(unread(Unread::Inconsistent));
            }
            last = Some(row.id);
            all.push(wit_out::ChangeReview {
                id: row.id.to_string(),
                by: row.by,
                at: row.at,
                body: row.body,
                link: row.link,
            });
            if all.len() > bound {
                return Err(unread(Unread::Cut));
            }
        }
        if !full {
            return Ok(all);
        }
    }
    // The tenth page was full: more follows, and a long list is never
    // answered as the whole from the pages one read can take.
    Err(unread(Unread::Cut))
}

/// The notes reviewers left on the files of pull request `no`, as the
/// factory reads them (`port/code_host/reviews.rs`, `review_notes_of`):
/// their ids rising, each on this pull request, its line the one it
/// names or the one it stood on when it was written, its edit kept
/// where its `updated_at` moved; a note of a review still pending
/// stays, for it was written.
pub fn review_comments<A: Ask>(
    host: &mut A,
    no: &str,
    bound: u32,
) -> Result<wit_site::WholeReviewComment, Outcome> {
    let number = asked_number(no)?;
    let bound = bound as usize;
    let mut all: Vec<wit_out::ReviewComment> = Vec::new();
    let mut last: Option<u64> = None;
    for page in 1..=LIST_PAGES_MAX {
        let answer = host.ask(PULL_NOTES, issue_call(number, page_query(page)))?;
        let (rows, full) =
            reads_rest::notes_page(number, false, PER_PAGE, &answer.body).map_err(unread)?;
        for row in rows {
            if last.is_some_and(|i| row.id <= i) {
                return Err(unread(Unread::Inconsistent));
            }
            last = Some(row.id);
            all.push(wit_out::ReviewComment {
                id: row.id.to_string(),
                by: row.by,
                at: row.at,
                edited: row.edited,
                body: row.body,
                path: row.path,
                line: row.line,
                link: row.link,
            });
            if all.len() > bound {
                return Err(unread(Unread::Cut));
            }
        }
        if !full {
            return Ok(all);
        }
    }
    Err(unread(Unread::Cut))
}

/// The conversation of pull request `no`, as the factory reads it
/// (`port/code_host/reviews.rs`, `conversation_of`): GitHub's
/// issue-comment list of the same number, oldest first, its ids
/// rising, each comment kept with its edit and its markers read out of
/// its text, no editor named: the rest answer tells no one who edited.
pub fn conversation<A: Ask>(
    host: &mut A,
    no: &str,
    bound: u32,
) -> Result<wit_site::WholeComment, Outcome> {
    let number = asked_number(no)?;
    let bound = bound as usize;
    let host = &mut Counted {
        inner: host,
        spent: 0,
    };
    let mut all = conversation_all(host, number, bound)?;
    let owed: Vec<(u64, i64)> = all
        .iter()
        .filter_map(|c| c.id.parse::<u64>().ok().zip(c.edited))
        .collect();
    answer_touched(host, number, &mut all, &owed, |host| {
        let again = conversation_all(host, number, bound)?;
        let again_owed: Vec<(u64, i64)> = again
            .iter()
            .filter_map(|c| c.id.parse::<u64>().ok().zip(c.edited))
            .collect();
        Ok((again, again_owed))
    })?;
    Ok(all)
}

/// The pages of the conversation read, oldest first, until a page comes
/// short: each comment once, its id rising, more than `bound` the cut.
/// A comment whose `updated_at` moved stands with its `edited` stamp for
/// the walk of tehas-app/tehas-plugin-github#133; the read itself answers
/// nothing of the editor.
fn conversation_all<A: Ask>(
    host: &mut A,
    number: u64,
    bound: usize,
) -> Result<Vec<wit_site::Comment>, Outcome> {
    let mut all: Vec<wit_site::Comment> = Vec::new();
    let mut last: Option<u64> = None;
    for page in 1..=LIST_PAGES_MAX {
        let answer = host.ask(NOTES, issue_call(number, page_query(page)))?;
        let (rows, full) =
            reads_rest::conversation_page(number, PER_PAGE, &answer.body).map_err(unread)?;
        for comment in rows {
            let id = comment
                .id
                .parse::<u64>()
                .map_err(|_| unread(Unread::Malformed))?;
            if last.is_some_and(|i| id <= i) {
                return Err(unread(Unread::Inconsistent));
            }
            last = Some(id);
            all.push(comment);
            if all.len() > bound {
                return Err(unread(Unread::Cut));
            }
        }
        if !full {
            return Ok(all);
        }
    }
    Err(unread(Unread::Cut))
}

/// The change read's conversation: its comments in page order, beside
/// each touched comment's database id and the stamp the page gave it,
/// the pair the edits walk is asked about.
type ChangeConversation = (Vec<wit_site::Comment>, Vec<(u64, i64)>);

/// The conversation pages of the change read, each holding exactly the
/// number the count says it must, each comment once, its id rising and
/// its time never falling (`port/code_host/change.rs`,
/// `change_comments`): beside the comments, each touched comment with
/// the stamp the page gave it, for the walk
/// ([`comment_edits_fill`], tehas-app/tehas-plugin-github#133).
fn change_conversation<A: Ask>(
    host: &mut A,
    number: u64,
    stamp: &reads_rest::Stamp,
) -> Result<ChangeConversation, Outcome> {
    let mut comments: Vec<wit_site::Comment> = Vec::new();
    let mut owed: Vec<(u64, i64)> = Vec::new();
    let mut before: Option<(u64, i64)> = None;
    let comment_pages = stamp.comments.div_ceil(PER_PAGE);
    for page in 1..=comment_pages {
        let held = (stamp.comments - (page - 1) * PER_PAGE).min(PER_PAGE);
        let answer = host.ask(NOTES, issue_call(number, page_query(page)))?;
        let read = reads_rest::change_comments_page(number, &answer.body).map_err(unread)?;
        if read.comments.len() != held {
            return Err(unread(Unread::Inconsistent));
        }
        for comment in read.comments {
            let id = comment
                .id
                .parse::<u64>()
                .map_err(|_| unread(Unread::Malformed))?;
            if before.is_some_and(|(i, at)| id <= i || comment.created < at) {
                return Err(unread(Unread::Inconsistent));
            }
            before = Some((id, comment.created));
            comments.push(comment);
        }
        owed.extend(read.touched_items);
    }
    Ok((comments, owed))
}

// The site's latest release.

/// The site's latest release, as the rest read of the latest release
/// answers it, or none where the site has no release to mark: GitHub
/// answers 404 both to a project with no published release and to a
/// project the credential cannot see or that is gone, and one read of
/// the repository (`repos.get`) tells them apart, as [`visible_or`]
/// judges the issue's 404: where the repository answers, the release is
/// simply absent, `Ok(None)`; where it is absent too, the site holds no
/// such project, `NotFound`. Every other failure passes on as it came,
/// with the repository not asked. The release, where answered, reads as
/// [`reads_rest::release_one`] reads it.
pub fn latest_release<A: Ask>(host: &mut A) -> Result<Option<wit_site::Release>, Outcome> {
    match host.ask(LATEST_RELEASE, question()) {
        Ok(answer) => reads_rest::release_one(&answer.headers, &answer.body)
            .map(Some)
            .map_err(unread),
        Err(Outcome::NotFound) => match host.ask(REPOS_GET, question()) {
            Ok(_) => Ok(None),
            Err(Outcome::NotFound) => Err(Outcome::NotFound),
            Err(other) => Err(other),
        },
        Err(other) => Err(other),
    }
}

// The board's work item.

/// The board's work item of one ticket, as the queue page reads each of
/// its items (`reads_graphql::open_work`) and the ticket read reads the
/// ticket: the issue's rest read, its 404 judged for absence by the one
/// repository read ([`visible_or`]); the one question (`IssueFirstCounted`) for
/// what stands beside the ticket, its answer held to the number asked;
/// and where the issue changed since it was opened, its text and its last
/// edit in one question (`IssueText`), unedited otherwise. The ask's shape is the export's
/// to keep ([`crate::adapter_export`]'s guard of the board reads): this
/// read answers the queue page's own shape, the ticket cut, its notes
/// empty, one blueprint of the ticket's own number with the issue's
/// comments count for its `more` (the issue's notes are that
/// blueprint's comments, [`crate::reads_graphql::ticket_comments`]),
/// and no closing change, the same words the queue page answers. A key that is no number cannot be
/// asked by number, `Refused(Unsupported)`; an issue that is a pull
/// request, `NotFound`; an answer of another number, or a body that does
/// not read, the ports' own words, as [`ticket`] reads them.
pub fn work_item<A: Ask>(
    host: &mut A,
    key: &wit_site::TicketKey,
) -> Result<wit_site::WorkItem, Outcome> {
    let number = ticket_number(key)?;
    let answer = host
        .ask(ISSUES_GET, issue_call(number, Vec::new()))
        .map_err(|why| visible_or(host, why))?;
    let issue = read_issue(number, &answer.body)?;
    let (answered, beside) = ask_question(host, ISSUE_FIRST, reads_graphql::issue_first)?;
    if answered != number {
        return Err(unread(Unread::Inconsistent));
    }
    let beside = beside.map_err(unread)?;
    let (issue, edited, editor) = with_last_edit(host, issue)?;
    let depth = wit_site::Depth::Cut(wit_out::DepthCut { notes: 0 });
    let blueprint = blueprint_of(
        &issue,
        edited,
        editor,
        wit_site::TookComment {
            items: Vec::new(),
            more: issue.comments > 0,
        },
        &depth,
    );
    let ticket = ticket_of(&issue, beside, &depth);
    Ok(wit_site::WorkItem {
        ticket,
        notes: wit_site::TookComment {
            items: Vec::new(),
            more: false,
        },
        blueprints: vec![blueprint],
        changes: wit_out::TookChangeDigest {
            items: Vec::new(),
            more: true,
        },
    })
}
