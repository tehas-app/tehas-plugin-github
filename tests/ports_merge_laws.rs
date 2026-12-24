//! The ports' own laws of `merge-as` (`tehas_ports::laws::code_host`),
//! held to the component's merge (`src/writes_change.rs`) over GitHub as
//! [`GitHub`] keeps it: its branches and its pull requests, answered by
//! the routes of the mapping the merge asks. The laws read the site's
//! truth from [`GitHub`] itself, not through the component, so an answer
//! of the component cannot vouch for itself.
//!
//! [`GitHub`] is built here and recorded from nowhere: GitHub's 405 and
//! 409 to a merge are its published answers, a merged pull request keeps
//! the commit it was merged at, and a push moves the branch and every open
//! pull request from it. It has no route that deletes a branch, so a
//! delete the component would send is a request this file refuses.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io;
use std::num::NonZeroU32;
use std::rc::Rc;

use github_adapter::bindings::exports::tehas::adapter::site as wit;
use github_adapter::routes::{self, Mapping};
use github_adapter::transport::{Answer, Error, Outbound, Rule, Transport};
use github_adapter::writes_change;
use github_adapter::writes_rest::Writer;
use serde_json::{json, Value};
use tehas_ports::laws::{code_host, Law};
use tehas_ports::*;

/// The project every pull request is of.
const PROJECT: &str = "acme/widget";

/// What GitHub holds of one pull request.
#[derive(Clone)]
struct Pull {
    head: String,
    /// The project its head is in.
    from: &'static str,
    /// The branch it merges into.
    into: String,
    at: String,
    open: bool,
    merged: bool,
}

/// GitHub: the branches of the project, its pull requests, and what it was
/// asked.
struct GitHub {
    mapping: Mapping,
    branches: BTreeMap<String, String>,
    pulls: BTreeMap<u64, Pull>,
    pushes: u64,
    /// The subject of each merge made.
    titles: Vec<Option<String>>,
    /// The operations asked, in order.
    asked: Vec<String>,
}

impl GitHub {
    /// The commit of the next push.
    fn commit(&mut self) -> String {
        self.pushes += 1;
        format!("{:040x}", self.pushes)
    }

    /// A push to `branch`: it stands at a new commit, and so does every
    /// open pull request from it.
    fn push(&mut self, branch: &str) {
        let at = self.commit();
        for pull in self.pulls.values_mut() {
            if pull.open && pull.head == branch {
                pull.at.clone_from(&at);
            }
        }
        self.branches.insert(branch.to_string(), at);
    }

    /// GitHub's answer of pull request `no`: the recorded one of pull
    /// request 8 with what is held here.
    fn answer_of(&self, no: u64) -> Option<Value> {
        let pull = self.pulls.get(&no)?;
        let mut v: Value =
            serde_json::from_str(include_str!("recorded/writes_change/pull-8-open.json"))
                .expect("JSON");
        v["number"] = no.into();
        v["html_url"] = format!("https://github.com/{PROJECT}/pull/{no}").into();
        v["state"] = if pull.open { "open" } else { "closed" }.into();
        v["merged"] = pull.merged.into();
        v["mergeable"] = if pull.open { true.into() } else { Value::Null };
        v["head"]["sha"] = pull.at.clone().into();
        v["head"]["ref"] = pull.head.clone().into();
        v["head"]["repo"]["full_name"] = pull.from.into();
        v["base"]["ref"] = pull.into.clone().into();
        v["base"]["repo"]["full_name"] = PROJECT.into();
        v["base"]["repo"]["default_branch"] = "main".into();
        Some(v)
    }

    /// The status and the body GitHub answers `operation` with.
    fn answer(&mut self, operation: &str, request: &Outbound) -> Option<(u16, Value)> {
        // Each route asked has one value in its path beside the project.
        let [(_, word)] = request.args.as_slice() else {
            panic!("{operation}: {:?}", request.args);
        };
        let body: Value = request
            .body
            .as_ref()
            .map(|b| serde_json::from_slice(b).expect("a JSON body"))
            .unwrap_or_default();
        let gone = (404, json!({ "message": "Not Found" }));
        if operation == "git.ref.get" {
            let branch = word.strip_prefix("heads/").expect("a branch's ref");
            return Some(self.branches.get(branch).map_or(gone, |at| {
                let object = json!({ "type": "commit", "sha": at });
                (
                    200,
                    json!({ "ref": format!("refs/{word}"), "object": object }),
                )
            }));
        }
        let no: u64 = word.parse().expect("a number");
        let Some(pull) = self.pulls.get_mut(&no) else {
            return Some(gone);
        };
        match operation {
            "pulls.get" => {}
            "pulls.update" => {
                assert_eq!(body, json!({ "state": "closed" }));
                pull.open = false;
            }
            "pulls.merge" if !pull.open => {
                return Some((405, json!({ "message": "Pull Request is not mergeable" })));
            }
            "pulls.merge" if body["sha"] != pull.at.as_str() => {
                return Some((409, json!({ "message": "Head branch was modified." })));
            }
            "pulls.merge" => {
                pull.open = false;
                pull.merged = true;
                let title = body.get("commit_title").and_then(Value::as_str);
                self.titles.push(title.map(str::to_string));
                return Some((200, json!({ "merged": true, "sha": "f".repeat(40) })));
            }
            _ => return None,
        }
        self.answer_of(no).map(|v| (200, v))
    }
}

/// The component's one way out, to [`GitHub`].
struct Wire(Rc<RefCell<GitHub>>);

impl Transport for Wire {
    fn request(&mut self, request: &Outbound) -> Result<Answer, Error> {
        let mut site = self.0.borrow_mut();
        let route = site.mapping.routes.iter().find(|r| {
            r.path.as_deref() == Some(request.path.as_str())
                && r.method.as_deref().unwrap_or("GET") == request.method
        });
        let operation = route.expect("a route").operation.clone();
        site.asked.push(operation.clone());
        match site.answer(&operation, request) {
            Some((status, body)) => Ok(Answer {
                status,
                headers: Vec::new(),
                body: body.to_string().into_bytes(),
            }),
            None => Err(Error::Refused(Rule::Route)),
        }
    }
}

/// The port as a law asks it: the merges and the close by the component,
/// the reads from [`GitHub`] itself, and nothing else served.
struct Site {
    github: Rc<RefCell<GitHub>>,
    mapping: Mapping,
}

impl Site {
    /// One call of the component, held to one write, with the words the
    /// export gives.
    fn write<V>(
        &self,
        given: Vec<String>,
        call: impl FnOnce(&mut Writer<'_, Wire>) -> Result<V, Outcome>,
    ) -> Result<V, Outcome> {
        let mut wire = Wire(self.github.clone());
        call(&mut Writer::new(&mut wire, Some(&self.mapping), None, given).capped(1))
    }
}

fn way(how: MergeHow) -> wit::MergeHow {
    match how {
        MergeHow::Merge => wit::MergeHow::Merge,
        MergeHow::Squash => wit::MergeHow::Squash,
        MergeHow::Rebase => wit::MergeHow::Rebase,
        MergeHow::Site => wit::MergeHow::Site,
        _ => wit::MergeHow::Unknown,
    }
}

fn unserved<T>() -> Got<T> {
    Err(Outcome::Refused(Refusal::Unsupported))
}

impl Reports for Site {
    fn take_reports(&mut self) -> Got<Vec<Report>> {
        unserved()
    }
}

impl Cites for Site {
    fn cite(&self, _: &Cite) -> String {
        String::new()
    }
    fn link(&self, _: &Cite) -> Option<WebLink> {
        None
    }
}

impl CodeHost for Site {
    fn facts(&mut self) -> Got<Facts> {
        let main = Branch::new("main").expect("a branch");
        Ok(Facts::new(ProjectName::new(PROJECT), main))
    }
    fn branch(&mut self, name: &Branch) -> Got<Option<CommitId>> {
        let site = self.github.borrow();
        let at = site.branches.get(name.as_str());
        Ok(at.map(|at| CommitId::new(at.clone()).expect("a commit")))
    }
    fn change(&mut self, no: ChangeNo, _: Bound) -> Got<Change> {
        let site = self.github.borrow();
        let pull = site.pulls.get(&no.get()).ok_or(Outcome::NotFound)?;
        let at = At::new(1_766_400_000);
        let commit = CommitId::new(pull.at.clone()).expect("a commit");
        let state = match (pull.open, pull.merged) {
            (true, _) => ChangeState::Open,
            (false, true) => ChangeState::Merged {
                at,
                by: None,
                commit: None,
            },
            (false, false) => ChangeState::Closed { at },
        };
        let mut digest = ChangeDigest::new(
            no,
            state,
            Branch::new(pull.head.clone()).expect("a branch"),
            commit.clone(),
            Branch::new(pull.into.clone()).expect("a branch"),
            commit,
            at,
            at,
            WebLink::new(format!("https://github.com/{PROJECT}/pull/{}", no.get()))
                .expect("a link"),
        );
        digest.from_fork = pull.from != PROJECT;
        Ok(Change::new(digest))
    }
    fn file(&mut self, _: &RepoPath, _: &Rev, _: u64) -> Got<Vec<u8>> {
        unserved()
    }
    fn changes(&mut self, _: &ChangeFilter, _: Bound) -> Got<Whole<ChangeDigest>> {
        unserved()
    }
    fn changed_files(&mut self, _: ChangeNo, _: Bound) -> Got<Whole<ChangedFile>> {
        unserved()
    }
    fn activity(&mut self, _: ChangeNo, _: Window) -> Got<Took<ChangeEvent>> {
        unserved()
    }
    fn checks(&mut self, _: &CommitId, _: Option<&str>) -> Got<Checks> {
        unserved()
    }
    fn tags(&mut self, _: Bound) -> Got<Whole<Tag>> {
        unserved()
    }
    fn recent_tags(&mut self, _: NonZeroU32) -> Got<Took<Tag>> {
        unserved()
    }
    fn resolve_tag(&mut self, _: &TagName) -> Got<CommitId> {
        unserved()
    }
    fn releases(&mut self, _: Bound) -> Got<Whole<Release>> {
        unserved()
    }
    fn recent_releases(&mut self, _: NonZeroU32) -> Got<Took<Release>> {
        unserved()
    }
    fn latest_release(&mut self) -> Got<Option<Release>> {
        unserved()
    }
    fn release(&mut self, _: &TagName) -> Got<Release> {
        unserved()
    }
    fn download(&mut self, _: &TagName, _: &FileName, _: u64, _: &mut dyn io::Write) -> Did {
        unserved()
    }
    fn archive(&mut self, _: &CommitId, _: u64, _: &mut dyn io::Write) -> Did {
        unserved()
    }
    fn delta(&mut self, _: Option<&Cursor>, _: Bound) -> Got<ChangeDelta> {
        unserved()
    }
    fn remote(&mut self, _: Access) -> Got<Remote> {
        unserved()
    }
}

impl CodeHostWrites for Site {
    fn close_change(&mut self, no: ChangeNo) -> Did {
        let no = no.get().to_string();
        self.write(vec![no.clone()], |w| writes_change::close_change(w, &no))
    }
    fn merge(&mut self, no: ChangeNo, head: &CommitId, how: MergeHow) -> Did {
        let (no, head) = (no.get().to_string(), head.as_str().to_string());
        self.write(vec![no.clone(), head.clone()], |w| {
            writes_change::merge(w, &no, &head, way(how))
        })
    }
    fn merge_as(
        &mut self,
        no: ChangeNo,
        head: &CommitId,
        base: &Branch,
        how: MergeHow,
        subject: Option<&str>,
        drop_head: bool,
    ) -> Got<Option<Branch>> {
        let base = base.as_str().to_string();
        let (no, head) = (no.get().to_string(), head.as_str().to_string());
        let mut given = vec![no.clone(), head.clone()];
        given.extend(subject.map(str::to_string));
        let left = self.write(given, |w| {
            writes_change::merge_as(w, &no, &head, &base, way(how), subject, drop_head)
        })?;
        Ok(left.map(|name| Branch::new(name).expect("a branch")))
    }
    fn open_change(&mut self, _: &NewChange) -> Got<Posted<ChangeNo>> {
        unserved()
    }
    fn edit_change(
        &mut self,
        _: ChangeNo,
        _: Option<&str>,
        _: Option<&str>,
        _: &MarkerEdit,
    ) -> Got<WebLink> {
        unserved()
    }
    fn mark_change(&mut self, _: ChangeNo, _: &Mark) -> Did {
        unserved()
    }
    fn unmark_change(&mut self, _: ChangeNo, _: &Mark) -> Did {
        unserved()
    }
    fn comment_change(&mut self, _: ChangeNo, _: &str, _: &[Marker]) -> Got<Posted<CommentId>> {
        unserved()
    }
    fn propose(&mut self, _: &Proposal, _: &dyn Blobs) -> Result<Proposed, Applied<ProposalPart>> {
        unimplemented!("no law of the merge proposes")
    }
    fn tag(&mut self, _: &TagName, _: &CommitId) -> Did {
        unserved()
    }
}

/// The port over a GitHub that holds the branch `main` and one open pull
/// request for each of `pulls`, a branch and the project it is in, from 1.
fn site(pulls: &[(&str, &'static str)]) -> Site {
    let mapping =
        || routes::load(include_str!("../src/routes.json")).expect("the committed mapping");
    let mut github = GitHub {
        mapping: mapping(),
        branches: BTreeMap::new(),
        pulls: BTreeMap::new(),
        pushes: 0,
        titles: Vec::new(),
        asked: Vec::new(),
    };
    github.push("main");
    for (no, (head, from)) in (1..).zip(pulls) {
        if *from == PROJECT && *head != "main" {
            github.push(head);
        }
        let own = github.branches.get(*head).filter(|_| *from == PROJECT);
        let at = own.cloned().unwrap_or_else(|| "e".repeat(40));
        github.pulls.insert(
            no,
            Pull {
                head: head.to_string(),
                from,
                into: "main".to_string(),
                at,
                open: true,
                merged: false,
            },
        );
    }
    Site {
        github: Rc::new(RefCell::new(github)),
        mapping: mapping(),
    }
}

fn no(n: u64) -> ChangeNo {
    ChangeNo::new(n).expect("a number")
}

fn holds(law: Law) {
    if let Err(broken) = law {
        panic!("{}: {}", broken.law, broken.what);
    }
}

/// A law of the ports that moves the change's branch itself.
type Pushing = fn(&mut dyn CodeHostWrites, ChangeNo, &mut dyn FnMut(&Branch)) -> Law;

/// `law` over a pull request from the branch `work`, with the push git
/// makes.
fn pushed(law: Pushing) {
    let mut site = site(&[("work", PROJECT)]);
    let github = site.github.clone();
    holds(law(&mut site, no(1), &mut |branch: &Branch| {
        github.borrow_mut().push(branch.as_str());
    }));
}

#[test]
fn a_merge_at_a_moved_head_is_a_conflict() {
    pushed(code_host::merge_as_at_a_moved_head_is_a_conflict);
}

/// A site of one pull request from `work` into `main`, beside a branch it
/// does not merge into.
fn into_main() -> (Site, Branch) {
    let site = site(&[("work", PROJECT)]);
    site.github.borrow_mut().push("develop");
    (site, Branch::new("develop").expect("a branch"))
}

/// The merges GitHub was asked for.
fn merges(site: &Site) -> usize {
    let github = site.github.borrow();
    github
        .asked
        .iter()
        .filter(|op| *op == "pulls.merge")
        .count()
}

#[test]
fn a_merge_into_another_base_is_a_conflict() {
    let (mut site, other) = into_main();
    holds(code_host::merge_as_into_another_base_is_a_conflict(
        &mut site,
        no(1),
        &other,
    ));
    assert_eq!(merges(&site), 1, "the merge into its own base alone");
}

#[test]
fn a_merge_after_the_base_changed_is_a_conflict() {
    let (mut site, other) = into_main();
    let github = site.github.clone();
    holds(code_host::merge_as_after_the_base_changed_is_a_conflict(
        &mut site,
        no(1),
        &mut |no| {
            let mut github = github.borrow_mut();
            let pull = github.pulls.get_mut(&no.get()).expect("the change");
            pull.into = other.as_str().to_string();
        },
    ));
    assert_eq!(merges(&site), 1, "the merge into the new base alone");
}

#[test]
fn one_merged_into_another_base_is_a_conflict() {
    let (mut site, other) = into_main();
    holds(
        code_host::merge_as_of_one_merged_into_another_base_is_a_conflict(&mut site, no(1), &other),
    );
    assert_eq!(merges(&site), 1);
}

#[test]
fn the_head_is_compared_before_the_base() {
    let (mut site, other) = into_main();
    let github = site.github.clone();
    holds(code_host::merge_as_compares_the_head_before_the_base(
        &mut site,
        no(1),
        &other,
        &mut |branch: &Branch| github.borrow_mut().push(branch.as_str()),
    ));
    assert_eq!(merges(&site), 1);
}

#[test]
fn the_head_is_dropped_or_named_only_after_the_merge() {
    let mut site = site(&[("drop", PROJECT), ("keep", PROJECT)]);
    holds(code_host::merge_as_drops_the_head_only_after_the_merge(
        &mut site,
        no(1),
        no(2),
    ));
    // Nothing holds a delete to the commit, so none is made.
    assert!(site.github.borrow().branches.contains_key("drop"));
}

#[test]
fn a_branch_that_moved_is_named() {
    pushed(code_host::merge_as_names_a_branch_that_moved);
}

#[test]
fn a_merge_asked_again_is_done_again() {
    let mut site = site(&[("drop", PROJECT), ("keep", PROJECT)]);
    holds(code_host::merge_as_again_is_done_again(
        &mut site,
        no(1),
        no(2),
    ));
    let github = site.github.borrow();
    let sent = github.asked.iter().filter(|op| *op == "pulls.merge");
    assert_eq!(sent.count(), 2, "one merge of each");
}

/// The branch gone since the merge, as GitHub's own setting deletes it, is
/// not named again.
#[test]
fn a_merge_asked_again_names_no_branch_that_is_gone() {
    let mut site = site(&[("drop", PROJECT)]);
    let head = site.change(no(1), ALL_MAX).expect("it").digest.head_commit;
    let main = Branch::new("main").expect("a branch");
    let mut merge = || site.merge_as(no(1), &head, &main, MergeHow::Squash, None, true);
    let named = Ok(Some(Branch::new("drop").expect("a branch")));
    assert_eq!(merge(), named);
    assert_eq!(merge(), named);
    site.github.borrow_mut().branches.remove("drop");
    assert_eq!(
        site.merge_as(no(1), &head, &main, MergeHow::Squash, None, true),
        Ok(None)
    );
}

#[test]
fn no_branch_of_another_project_is_dropped() {
    let mut site = site(&[("work", "someone/widget")]);
    holds(code_host::merge_as_drops_no_branch_of_another_project(
        &mut site,
        no(1),
    ));
    assert_eq!(site.github.borrow().asked, ["pulls.get"]);
}

#[test]
fn no_default_branch_is_dropped() {
    let mut site = site(&[("main", PROJECT)]);
    holds(code_host::merge_as_drops_no_default_branch(
        &mut site,
        no(1),
    ));
    assert_eq!(site.github.borrow().asked, ["pulls.get"]);
}

#[test]
fn one_merged_at_another_head_is_not_mergeable() {
    pushed(code_host::merge_as_of_one_merged_at_another_head_is_not_mergeable);
}

#[test]
fn a_closed_change_is_not_mergeable() {
    let mut site = site(&[("work", PROJECT)]);
    holds(code_host::merge_as_of_a_closed_change_is_not_mergeable(
        &mut site,
        no(1),
    ));
}

#[test]
fn a_subject_is_set_or_refused() {
    let mut site = site(&[("work", PROJECT)]);
    holds(code_host::merge_as_sets_a_subject_or_refuses_it(
        &mut site,
        no(1),
        "Land the work",
    ));
    let made = [Some("Land the work".to_string())];
    assert_eq!(site.github.borrow().titles, made);
}
