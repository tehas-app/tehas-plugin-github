//! The code host realm's propose writes (tehas-app/tehas-plugin-github#56,
//! unit G-CW2r, and #304 for the batched tree): one proposal, the one
//! tree carrying the call's files as their own text over the base
//! commit, at most one blob for the single file that cannot go as text,
//! one commit whose one parent is that base, the branch placed
//! at it, and the change opened. The export's propose method calls it:
//! the shell's blobs gate answers its file
//! reads, and the method's entry of the methods map names its count
//! of writes. The committed mapping holds the seven git rows
//! this call's whole entry names, the move of a standing branch under
//! a `same-shape` rule among them: `git.ref.update`, whose one path
//! word the host holds to the call's own branch under the entry's
//! intent.
//!
//! The shape of the two bodies follows the API description GitHub
//! itself publishes (github/rest-api-description,
//! descriptions/api.github.com/api.github.com.json): a tree entry of
//! `POST /repos/{owner}/{repo}/git/trees` has `path`, `mode`, `type`,
//! `sha` and `content`, and no `encoding`; `content` is "The content
//! you want this file to have. GitHub will write this blob out and use
//! that SHA for this entry." Only `POST /repos/{owner}/{repo}/git/blobs`
//! knows one: "The encoding used for `content`. Currently, `utf-8` and
//! `base64` are supported." So a file of valid UTF-8 with no NUL rides
//! the tree as its own text, and what is not text rides the one blob,
//! base64 there.
//!
//! The rules are the ones [`writes_rest`] and [`writes_change`] hold:
//!
//! - Reads first, nothing sent: the repository (`repos.get`) for the
//!   owner and name every answer is held to, the open changes of the
//!   branch (`pulls.by_head`), the branch's ref (`git.ref.get`), and,
//!   for a `same-shape` takeover, the commits past `base`
//!   (`git.compare`). A change's branch is never the default branch: the
//!   repository's answer names that one, a proposal on it is
//!   `Refused(Invalid)` ([`names_branch`]), and an answer that does not
//!   name it is `Unread(Malformed)`, both with nothing more asked. A
//!   branch with one open change answers the same
//!   change and the head the site holds it at, with nothing sent: the
//!   press of a proposal already made — into the base the proposal
//!   asks. A standing open change of another base is the port's
//!   `Conflict(Changed)` with nothing sent: what stands is not this
//!   proposal's change. A difference of title or draft alone answers
//!   the same change too, and [`Stood::differs`] tells the handle so
//!   its tally reports what stands differs from what was asked. Two
//!   open changes is `Unread(Inconsistent)`.
//! - Then the writes, in order, each sent once: the one blob, when one
//!   file rides it (`git.blob`), the tree (`git.tree`, its one call
//!   carrying the files that are text as their own content and the
//!   blob's entry as a sha), the commit (`git.commit`), and the branch
//!   (`git.ref`, or its force move `git.ref.update`, settled by exactly
//!   one read of the ref). The tree's body is counted as it is truly
//!   written (an escaped quote or line end taking two bytes, every
//!   path weighing its file, so one file of forty paths weighs forty
//!   times) before the first write, against the component's own
//!   bound for one body: a proposal whose files ask for more than one
//!   blob is refused whole, with no tree and no branch left behind, and
//!   a proposal whose branch is its own base is refused before anything
//!   is sent. A write that may have landed stays
//!   `sent: Maybe` and is never sent again; the answer names the parts
//!   already brought about, in order
//!   ([`wit_site::AppliedProposalPart`]).
//! - A body is built from the call's words and the code's own words,
//!   with the two kinds no REST body of the other realms carries and
//!   this realm must: the bytes the host's `blobs` gave for a sum the
//!   call names, asked only through [`Files`] — which only `wit_shell`
//!   answers, over the world's `blobs.read` (wit/blobs.wit, 10.2) — and
//!   the ids of the objects this call's own earlier writes made. A
//!   value the call did not give, or an id before its object was made,
//!   is `Refused(Invalid)` before the send; a path value is one of the
//!   call's words, or one of the two the code composes from them whole
//!   (the branch's `heads/` ref, the compare's `base...head` range).
//! - A takeover is held to its rule (wit/adapter.wit, `takeover`):
//!   `never` and `own-without-change` never move a standing branch (the
//!   component is given no word of its own account, as it is given no
//!   bot id in [`writes_change`]), and `same-shape` moves it only when
//!   exactly one commit sits past `base`, has one parent, and holds the
//!   proposal's message once white space at the end of each is taken
//!   off. A takeover rule this copy does not know is `Refused(Invalid)`
//!   before any request. The checks every input holds to — the branch
//!   and head of git's rules, the head the branch, the base a commit,
//!   the paths product files, the sums sums — run before any request
//!   too.
//! - A 422 the site gives a git write is the port's `Refused(Invalid)`;
//!   the 422 of the branch's creation, where GitHub reports a ref that
//!   raced in, is told apart by one read of the ref, as an open tells
//!   its 422 apart. The change part is [`writes_change::open_change`]
//!   whole, with its own reads, its closes lines and its settle.

use serde_json::{json, Value};
use tehas_ports::{Lost, Outcome, Refusal, Unread};

use crate::bindings::exports::tehas::adapter::site as wit_site;
use crate::bindings::outcome_to_world;
use crate::bindings::tehas::adapter::outcome as wit_out;
use crate::markers_edit::foreign_text;
use crate::routes::{self, Call, Kind, Mapping};
use crate::status;
use crate::transport::{self, Transport};
use crate::writes_change::{self, head_call, here_of, read_pull, Here};
use crate::writes_rest::{may_have_landed, unsent, Did, Reader, Settled, Writer};

/// The read of the repository, before any write.
const REPOSITORY: &str = "repos.get";
/// The read of the branch's open pull requests, and the change's own
/// reads, which [`writes_change::open_change`] makes again.
const PULLS_OF_HEAD: &str = "pulls.by_head";
/// The write of one blob.
const BLOB: &str = "git.blob";
/// The write of the tree.
const TREE: &str = "git.tree";
/// The write of the one commit.
const COMMIT: &str = "git.commit";
/// The write of a new branch.
const REF_CREATE: &str = "git.ref";
/// The read of one ref: the branch before the writes, and the settle of
/// a move.
const REF_READ: &str = "git.ref.get";
/// The write of a force move of a standing branch.
const REF_MOVE: &str = "git.ref.update";
/// The read of the commits past `base`, for a `same-shape` takeover.
const COMPARE: &str = "git.compare";
/// The bytes one ask of [`Files`] takes: a file is read in pieces, and
/// `at` and `len` are `u32` (wit/blobs.wit).
const PIECE: u32 = 1 << 20;
/// The mode of a file's tree entry: a plain file.
const MODE: &str = "100644";
/// The type of a file's tree entry.
const TYPE: &str = "blob";
/// The encoding only the blob body names for the bytes it carries: the
/// tree has none, its `content` is written as it stands.
const ENCODING: &str = "base64";
/// The measurement stand-in for the blob entry's sha: forty hex, the
/// length every sha holds, so the measured body weighs what the sent
/// body will.
const PLACEHOLDER_SHA: &str = "0000000000000000000000000000000000000000";
/// The component's own bound for one body, in bytes: the host lets a
/// call of given files up to 4 MiB and no more, so a count kept under
/// this own bound never meets the host's bound as a surprise.
const BODY_BOUND: u64 = 4 * 1024 * 1024;

const BRANCH: wit_site::ProposalPart = wit_site::ProposalPart::Branch;
const PART_COMMIT: wit_site::ProposalPart = wit_site::ProposalPart::Commit;
const CHANGE: wit_site::ProposalPart = wit_site::ProposalPart::Change;

/// The alphabet the blob body's bytes are written in: the standard
/// base64 of RFC 4648, padding included. Written here because the
/// crate carries no dependency for it.
const B64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

/// The files the call was given, by sum: the one seam this realm asks
/// bytes through, which only `wit_shell` answers, over the world's
/// `blobs.read` (10.2). The host holds the files the write call in
/// flight was given and checks the sum before it answers
/// (wit/blobs.wit); outside such a call every read is the host's own
/// `Refused(Invalid)`.
pub trait Files {
    /// At most `len` bytes of the file `file`, from byte `at`.
    fn read(&mut self, file: &wit_out::Sum, at: u32, len: u32) -> Did<Vec<u8>>;
}

/// `code_host_writes.propose`: the proposal `p` made — the files as
/// blobs, the tree, the one commit on `p.base`, the branch at it, the
/// change opened — over `host` and `mapping`, with `given` the words of
/// the port call, `files` the sums' bytes, and `most` the writes its
/// method's entry of the methods map names. The value says how the
/// call stood at the site ([`Stood`]): the change and the head it
/// opened at, and whether a standing open change of the asked base
/// differs from what was asked; the error names the part that stopped,
/// and the parts already brought about, in order.
pub fn propose<T: Transport, F: Files>(
    host: &mut T,
    mapping: &Mapping,
    given: &[String],
    p: &wit_site::Proposal,
    files: &mut F,
    most: u32,
) -> Result<Stood, wit_site::AppliedProposalPart> {
    // What every input holds to, before any request.
    if let Err(outcome) = held(p) {
        return Err(stopped(&[], BRANCH, outcome));
    }
    let (commit, git_made) = {
        let mut bump = Bump::new(host, mapping, given, most);
        // The reads first: the repository, the branch's open changes,
        // the branch, and the commits past `base` when a `same-shape`
        // takeover may need them.
        let (here, default) = match bump.read(REPOSITORY, &plain_call(), |_, _, b| {
            Ok((here_of(b)?, default_of(b)?))
        }) {
            Ok(read) => read,
            Err(outcome) => return Err(stopped(&[], BRANCH, unsent(outcome))),
        };
        if names_branch(&p.branch, &default) {
            return Err(stopped(&[], BRANCH, invalid()));
        }
        let open = match bump.read(PULLS_OF_HEAD, &head_call(&here, &p.branch), |_, _, b| {
            pulls_open(b, &here, &p.branch)
        }) {
            Ok(open) => open,
            Err(outcome) => return Err(stopped(&[], BRANCH, unsent(outcome))),
        };
        if open.len() > 1 {
            return Err(stopped(&[], BRANCH, inconsistent()));
        }
        if let Some((posted, head, stood)) = open.first() {
            // A change of this branch stands open. It answers the
            // press only for the base the proposal asks: the same
            // change, at the head the site holds it at, with nothing
            // sent. Another base is the port's conflict: what stands
            // is no proposal of this ask, and nothing is sent. A
            // difference of title or draft alone still answers the
            // same change, told to the host by the handle's report.
            if stood.base != p.change.base {
                return Err(stopped(&[], BRANCH, conflict()));
            }
            return Ok(stood_of(&p.change, posted, head, stood));
        }
        let there = match bump.read(REF_READ, &ref_call(&p.branch), |_, _, b| {
            branch_of(b, &p.branch)
        }) {
            Ok(sha) => Some(sha),
            Err(Outcome::NotFound) => None,
            Err(outcome) => return Err(stopped(&[], BRANCH, unsent(outcome))),
        };
        let may_move = match (&there, &p.takeover) {
            (Some(_), wit_out::Takeover::SameShape(shape)) => {
                match bump.read(COMPARE, &compare_call(&p.base, &p.branch), |_, _, b| {
                    one_commit_of(b, &shape.message)
                }) {
                    Ok(one) => one,
                    Err(outcome) => return Err(stopped(&[], BRANCH, unsent(outcome))),
                }
            }
            _ => false,
        };
        // The commit part: the one tree over `base` carrying the files
        // as content, the one blob when one file rides it, the one
        // commit whose one parent is `base`. Every path is one of the
        // call's words before any of this is sent.
        for (path, _) in &p.files {
            if !bump.word(path) {
                return Err(stopped(&[], PART_COMMIT, invalid()));
            }
        }
        // The count before the first write is the body as it is truly
        // written: an escaped quote or line end takes two bytes, the
        // paths stand in it, and every path carries its file, so one
        // file named by forty paths weighs forty times. What the one
        // body cannot carry rides the call's one blob: a file that is
        // no text (no valid UTF-8, or a NUL, the byte the site may
        // change on its way), and a file whose base64 oversteps the
        // bound. Two such files is no proposal: told by length before a
        // byte is read, and by nature after, always before the first
        // write.
        let b64 = |sum: &wit_out::Sum| -> u64 {
            sum.len.parse::<u64>().unwrap_or_default().div_ceil(3) * 4
        };
        let mut sums: Vec<&wit_out::Sum> = Vec::new();
        for (_, sum) in &p.files {
            if !sums.iter().any(|s| s.sha256 == sum.sha256) {
                sums.push(sum);
            }
        }
        let mut blob: Option<&wit_out::Sum> = None;
        for sum in &sums {
            if b64(sum) > BODY_BOUND && blob.replace(*sum).is_some() {
                return Err(stopped(&[], PART_COMMIT, invalid()));
            }
        }
        // Each file is read once for this call, its nature told there:
        // no valid UTF-8, or a NUL among its bytes, and it can only
        // ride the blob. A second such file is no proposal.
        let mut read: Vec<(String, Vec<u8>)> = Vec::new();
        for sum in &sums {
            if blob.is_some_and(|b| b.sha256 == sum.sha256) {
                continue;
            }
            let file = match read_once(files, sum, &mut read) {
                Ok(file) => file,
                Err(outcome) => return Err(stopped(&[], PART_COMMIT, unsent(outcome))),
            };
            if !is_text(&file) {
                if blob.is_some() {
                    return Err(stopped(&[], PART_COMMIT, invalid()));
                }
                blob = Some(*sum);
            }
        }
        // The whole tree body, built in memory and measured against
        // the bound before the first write, its blob entry standing
        // with the placeholder sha. Over the bound the largest text
        // file rides the blob when the blob is still free; the slot
        // taken, or the body still over, is refused whole.
        let mut tree_body = build_tree_body(&p.files, &p.base, blob, PLACEHOLDER_SHA, &read);
        if tree_body.len() as u64 > BODY_BOUND {
            match sums.iter().max_by_key(|s| b64(s)) {
                Some(largest) if blob.is_none() => {
                    blob = Some(*largest);
                    tree_body = build_tree_body(&p.files, &p.base, blob, PLACEHOLDER_SHA, &read);
                    if tree_body.len() as u64 > BODY_BOUND {
                        return Err(stopped(&[], PART_COMMIT, invalid()));
                    }
                }
                _ => return Err(stopped(&[], PART_COMMIT, invalid())),
            }
        }
        if !bump.word(&p.base) {
            return Err(stopped(&[], PART_COMMIT, invalid()));
        }
        if let Some(sum) = blob {
            let file = match read_once(files, sum, &mut read) {
                Ok(file) => file,
                Err(outcome) => return Err(stopped(&[], PART_COMMIT, unsent(outcome))),
            };
            let body = json!({"content": base64(&file), "encoding": ENCODING})
                .to_string()
                .into_bytes();
            match bump.send(BLOB, &[], Some(body), sha_of) {
                Ok(sha) => {
                    tree_body = build_tree_body(&p.files, &p.base, blob, &sha, &read);
                    // The finished body, measured once more before it
                    // is sent: the count lets no body overstep.
                    if tree_body.len() as u64 > BODY_BOUND {
                        return Err(stopped(&[], PART_COMMIT, invalid()));
                    }
                }
                Err(outcome) => return Err(stopped(&[], PART_COMMIT, outcome)),
            }
        }
        let tree = match bump.send(TREE, &[], Some(tree_body.into_bytes()), sha_of) {
            Ok(tree) => tree,
            Err(outcome) => return Err(stopped(&[], PART_COMMIT, outcome)),
        };
        if !bump.word(&p.message) {
            return Err(stopped(&[], PART_COMMIT, invalid()));
        }
        let commit_body = json!({
            "message": format!("{}\n", p.message),
            "tree": tree,
            "parents": [p.base],
        })
        .to_string()
        .into_bytes();
        let commit = match bump.send(COMMIT, &[], Some(commit_body), sha_of) {
            Ok(commit) => commit,
            Err(outcome) => return Err(stopped(&[], PART_COMMIT, outcome)),
        };
        // The branch part: created at the commit, standing, or moved
        // under the takeover's rule.
        match &there {
            None => {
                if !bump.word(&p.branch) {
                    return Err(stopped(&[PART_COMMIT], BRANCH, invalid()));
                }
                let body = json!({
                    "ref": format!("refs/heads/{}", p.branch),
                    "sha": commit,
                })
                .to_string()
                .into_bytes();
                match bump.send(REF_CREATE, &[], Some(body), |status, _, b| {
                    if status == 422 {
                        // GitHub's 422 here is a ref that raced in: one
                        // read of the ref tells it from a refusal.
                        return Ok(Raced::Unprocessable);
                    }
                    ref_of(b, &p.branch, &commit)?;
                    Ok(Raced::Done)
                }) {
                    Err(outcome) => return Err(stopped(&[PART_COMMIT], BRANCH, outcome)),
                    Ok(Raced::Unprocessable) => {
                        let raced = bump.settle_read(REF_READ, &ref_call(&p.branch), |_, _, b| {
                            branch_of(b, &p.branch)
                        });
                        let outcome = match raced {
                            Ok(_) => exists(),
                            Err(Outcome::NotFound) => invalid(),
                            Err(outcome) => outcome,
                        };
                        return Err(stopped(&[PART_COMMIT], BRANCH, outcome));
                    }
                    Ok(Raced::Done) => {}
                }
            }
            Some(standing) if standing == &commit => {}
            Some(_) => {
                if !may_move {
                    return Err(stopped(&[PART_COMMIT], BRANCH, exists()));
                }
                let arguments = vec![("ref".to_string(), format!("heads/{}", p.branch))];
                let body = json!({"sha": commit, "force": true})
                    .to_string()
                    .into_bytes();
                let (branch, want) = (p.branch.clone(), commit.clone());
                let (settle_branch, settle_want) = (branch.clone(), want.clone());
                let moved = bump.send_settled(
                    REF_MOVE,
                    &arguments,
                    Some(body),
                    move |status, _, b| {
                        if status == 422 {
                            // The site will not take this request: the
                            // race exception is the creation's alone,
                            // so the move's 422 is a refusal, read as
                            // the module rule names it.
                            return Err(invalid());
                        }
                        ref_of(b, &branch, &want)
                    },
                    move |bump| match bump.settle_read(
                        REF_READ,
                        &ref_call(&settle_branch),
                        |_, _, b| ref_of(b, &settle_branch, &settle_want),
                    ) {
                        Ok(()) => Settled::Done(()),
                        Err(_) => Settled::Unknown,
                    },
                );
                if let Err(outcome) = moved {
                    return Err(stopped(&[PART_COMMIT], BRANCH, outcome));
                }
            }
        }
        (commit, bump.made.len() as u32)
    };
    // The change part: one open, its own reads, its closes lines, its
    // settle (open_change, whole). The method's entry names the writes
    // of the whole call, so the open holds to what the git part left.
    let mut w = Writer::new(host, Some(mapping), None, given.to_vec())
        .capped(most.saturating_sub(git_made));
    match writes_change::open_change(&mut w, &p.change) {
        Ok(change) => Ok(Stood {
            proposed: wit_site::Proposed {
                change,
                head: commit,
            },
            differs: false,
        }),
        Err(outcome) => Err(stopped(&[PART_COMMIT, BRANCH], CHANGE, outcome)),
    }
}

/// What a press of a proposal answered at the site: the change and the
/// head it opened at, and whether a standing open change of the asked
/// base differs from what was asked — of its title or its draft alone,
/// which is no conflict. The handle reports a differing answer on its
/// tally, so the host sees that what stands differs from what was
/// asked; every other answer of the site says no word of it.
#[derive(Debug)]
pub struct Stood {
    /// The change and the head it opened at.
    pub proposed: wit_site::Proposed,
    /// Whether the change the site holds differs, of its title or its
    /// draft alone, from the one the call asked.
    pub differs: bool,
}

/// The standing open change `stood`, held to the change `asked`: the
/// same change, at the head the site holds it at, with the one word
/// `Stood::differs` for a title or a draft the standing change does not
/// carry as asked. A standing change names its draft only when GitHub
/// gave one; one that names none differs.
fn stood_of(
    asked: &wit_site::NewChange,
    posted: &wit_site::PostedChangeNo,
    head: &str,
    stood: &StoodShape,
) -> Stood {
    Stood {
        proposed: wit_site::Proposed {
            change: posted.clone(),
            head: head.to_string(),
        },
        differs: stood.title != asked.title || stood.draft != Some(asked.draft),
    }
}

/// What a standing open change is held to, beside its number, its link
/// and its head commit: its base, held to the proposal's, and its title
/// and draft, reported when they differ. Read by [`pulls_open`] beside
/// [`read_pull`], which holds the pull request itself.
struct StoodShape {
    base: String,
    title: String,
    draft: Option<bool>,
}

/// The writer of one call's git part: the host, the mapping, the words
/// of the call, the most writes its method's entry names, the writes it
/// made, and the write that stayed unsettled. The reads it makes before
/// any write go through [`Writer::read`], the one read of a rest route
/// the crate has; its settle makes exactly one more.
struct Bump<'a, T: Transport> {
    host: &'a mut T,
    mapping: &'a Mapping,
    given: &'a [String],
    most: u32,
    made: Vec<routes::Write>,
    unsettled: Option<Outcome>,
    settle_asked: bool,
}

impl<'a, T: Transport> Bump<'a, T> {
    fn new(host: &'a mut T, mapping: &'a Mapping, given: &'a [String], most: u32) -> Self {
        Self {
            host,
            mapping,
            given,
            most,
            made: Vec::new(),
            unsettled: None,
            settle_asked: false,
        }
    }

    /// Whether `value` is one of the call's words, whole.
    fn word(&self, value: &str) -> bool {
        self.given.iter().any(|g| g == value)
    }

    /// Whether a path value is one of the call's words, or one of the
    /// two this realm composes from them whole: the branch's ref, the
    /// code's own `heads/` before a call word, and the compare's range,
    /// two call words joined by the site's three dots.
    fn composed(&self, value: &str) -> bool {
        self.word(value)
            || self.given.iter().any(|b| value == format!("heads/{b}"))
            || self.given.iter().any(|base| {
                self.given
                    .iter()
                    .any(|head| value == format!("{base}...{head}"))
            })
    }

    /// A read before any write: one rest `GET` route of the mapping, by
    /// the one read of the crate ([`Writer::read`]). Once the call has
    /// written, reads answer `Refused(Unsupported)`: only a settle may
    /// read then, and only once.
    fn read<V>(&mut self, operation: &str, call: &Call, read: impl Reader<V>) -> Did<V> {
        if !self.made.is_empty() {
            return Err(Outcome::Refused(Refusal::Unsupported));
        }
        Writer::new(self.host, Some(self.mapping), None, Vec::new()).read(operation, call, read)
    }

    /// The one read of one settle: a rest `GET` route, asked once. A
    /// second ask reaches no host and answers `Refused(Unsupported)`.
    fn settle_read<V>(&mut self, operation: &str, call: &Call, read: impl Reader<V>) -> Did<V> {
        if self.settle_asked {
            return Err(Outcome::Refused(Refusal::Unsupported));
        }
        self.settle_asked = true;
        Writer::new(self.host, Some(self.mapping), None, Vec::new()).read(operation, call, read)
    }

    /// `operation`, sent once, its 2xx (or its 422, which the reader
    /// reads as the port's word for it) read by `read`. Nothing settles
    /// it: a write that may have landed stays `sent: Maybe`.
    fn send<V>(
        &mut self,
        operation: &str,
        arguments: &[(String, String)],
        body: Option<Vec<u8>>,
        read: impl Reader<V>,
    ) -> Did<V> {
        self.send_settled(operation, arguments, body, read, |_| Settled::Unknown)
    }

    /// `operation`, sent once, a write that may have landed settled by
    /// `settle` (which may make exactly one read, [`Bump::settle_read`])
    /// and never sent again; past a write that stays unsettled the
    /// call sends nothing more and answers the same `Maybe`. A write
    /// over the cap `most` is `Refused(Unsupported)` before the send,
    /// by the one rule of the cap, `routes::writes_over`; a write that
    /// is no rest write of the mapping reaches no host; a path value
    /// that is no word of the call, composed whole from its words or
    /// not, is `Refused(Invalid)` before the send.
    fn send_settled<V>(
        &mut self,
        operation: &str,
        arguments: &[(String, String)],
        body: Option<Vec<u8>>,
        read: impl Reader<V>,
        settle: impl FnOnce(&mut Self) -> Settled<V>,
    ) -> Did<V> {
        if let Some(maybe) = &self.unsettled {
            return Err(maybe.clone());
        }
        let would = routes::Write {
            operation: operation.to_string(),
            conditional: false,
        };
        let mut planned = self.made.clone();
        planned.push(would.clone());
        if routes::writes_over(|op| self.mapping.is_write(op), self.most, &planned).is_some() {
            return Err(Outcome::Refused(Refusal::Unsupported));
        }
        let Some(route) = self.mapping.route(operation) else {
            return Err(Outcome::Refused(Refusal::Unsupported));
        };
        if route.kind != Kind::Rest
            || !route.method.as_deref().is_some_and(|m| m != "GET")
            || !self.mapping.is_write(operation)
        {
            return Err(Outcome::Refused(Refusal::Unsupported));
        }
        if !arguments.iter().all(|(_, value)| self.composed(value)) {
            return Err(invalid());
        }
        let call = Call {
            arguments: arguments.to_vec(),
            query: Vec::new(),
            variables: Vec::new(),
            body,
            trigger: None,
        };
        let request = routes::request(self.mapping, operation, &call).map_err(|_| invalid())?;
        self.made.push(would);
        let pool = status::pool(route.pools.first().map(String::as_str));
        let met = match self.host.request(&request) {
            Ok(answer) if answer.status == 422 => {
                return read(answer.status, &answer.headers, &answer.body)
            }
            Ok(answer) => {
                match status::decode(answer.status, &answer.headers, &answer.body, pool) {
                    None => return read(answer.status, &answer.headers, &answer.body),
                    Some(outcome) => outcome,
                }
            }
            Err(error) => transport::failure(error).outcome,
        };
        if !may_have_landed(&met) {
            return Err(met);
        }
        match settle(self) {
            Settled::Done(value) => Ok(value),
            Settled::Unknown => {
                self.unsettled = Some(met.clone());
                Err(met)
            }
        }
    }
}

/// What the `POST` of a branch answered: made, or GitHub's 422, which
/// one read of the ref tells apart (a ref that raced in, or a refusal).
enum Raced {
    Done,
    Unprocessable,
}

/// The bytes of the file `sum` names, read in pieces through [`Files`]
/// from byte 0 (wit/blobs.wit): the length the sum gave, exactly. A
/// read that gives no more bytes while the sum still promises some
/// leaves fewer than it promised, and that answer is not the port's:
/// `Unread(Malformed)` — the host checks the sum, so bytes that are not
/// the file's never arrive, and a file that ends short of its sum is an
/// answer that cannot be read whole.
fn read_pieces<F: Files>(files: &mut F, sum: &wit_out::Sum) -> Did<Vec<u8>> {
    let want = sum.len.parse::<u64>().map_err(|_| invalid())?;
    if want == 0 {
        return Ok(Vec::new());
    }
    let mut bytes = Vec::new();
    loop {
        let left = want - bytes.len() as u64;
        let len = if left > u64::from(PIECE) {
            PIECE
        } else {
            left as u32
        };
        let at = u32::try_from(bytes.len()).map_err(|_| malformed())?;
        let piece = files.read(sum, at, len)?;
        if piece.is_empty() {
            break;
        }
        bytes.extend_from_slice(&piece);
        if (bytes.len() as u64) >= want {
            break;
        }
    }
    if bytes.len() as u64 != want {
        return Err(malformed());
    }
    Ok(bytes)
}

/// The file `sum` names, read in pieces through [`Files`] and kept for
/// this call: from `read` when this call read the sum already, so one
/// sum is read once however many paths name it.
fn read_once<F: Files>(
    files: &mut F,
    sum: &wit_out::Sum,
    read: &mut Vec<(String, Vec<u8>)>,
) -> Did<Vec<u8>> {
    if let Some((_, bytes)) = read.iter().find(|(s, _)| s == &sum.sha256) {
        return Ok(bytes.clone());
    }
    let bytes = read_pieces(files, sum)?;
    read.push((sum.sha256.clone(), bytes.clone()));
    Ok(bytes)
}

/// Whether a file's bytes may ride the tree as their own text: valid
/// UTF-8 with no NUL, the byte the site may change on its way. What is
/// not goes as the blob, base64 there.
fn is_text(bytes: &[u8]) -> bool {
    !bytes.contains(&0) && std::str::from_utf8(bytes).is_ok()
}

/// The tree's one body as it will be written: every path carrying its
/// file's own text, serde_json escaping what it escapes, and the blob's
/// entry the sha it names (the placeholder's while the body is
/// measured before the blob is sent, forty hex either way). Every file
/// of the tree stands in `read`, checked as text before this build.
fn build_tree_body(
    files: &[(String, wit_out::Sum)],
    base: &str,
    blob: Option<&wit_out::Sum>,
    sha: &str,
    read: &[(String, Vec<u8>)],
) -> String {
    let entries: Vec<Value> = files
        .iter()
        .map(|(path, sum)| {
            if blob.is_some_and(|b| b.sha256 == sum.sha256) {
                json!({"path": path, "mode": MODE, "type": TYPE, "sha": sha})
            } else {
                let (_, bytes) = read
                    .iter()
                    .find(|(s, _)| s == &sum.sha256)
                    .expect("every file of the tree was read before this build");
                json!({"path": path, "mode": MODE, "type": TYPE,
                       "content": String::from_utf8(bytes.clone())
                           .expect("checked as text before this build")})
            }
        })
        .collect();
    json!({"base_tree": base, "tree": entries}).to_string()
}

/// `bytes` in base64 (RFC 4648, padding included), the encoding the
/// one blob body names for the bytes it carries.
fn base64(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let b = [
            chunk[0],
            *chunk.get(1).unwrap_or(&0),
            *chunk.get(2).unwrap_or(&0),
        ];
        let n = u32::from(b[0]) << 16 | u32::from(b[1]) << 8 | u32::from(b[2]);
        out.push(B64[(n >> 18) as usize & 63] as char);
        out.push(B64[(n >> 12) as usize & 63] as char);
        out.push(if chunk.len() > 1 {
            B64[(n >> 6) as usize & 63] as char
        } else {
            '='
        });
        out.push(if chunk.len() > 2 {
            B64[n as usize & 63] as char
        } else {
            '='
        });
    }
    out
}

/// What the port's rules hold every input to, before any request: the
/// takeover rule known, the body text of no marker syntax, the branch
/// and the heads of git's rules with the change's head the branch, the
/// base forty hex, a branch that is neither its own base commit nor the
/// branch the change asks against, and each file a product path of a sum
/// that is sixty-four hex with a byte count under 4 GiB: no path named
/// twice, no sum named with two lengths.
fn held(p: &wit_site::Proposal) -> Did<()> {
    if matches!(p.takeover, wit_out::Takeover::Unknown) {
        return Err(invalid());
    }
    let new = &p.change;
    let wit_out::Body::Text(body) = &new.body else {
        return Err(invalid());
    };
    if foreign_text(&new.title) || foreign_text(body) {
        return Err(invalid());
    }
    if routes::check_value("ref", &p.branch).is_err()
        || routes::check_value("ref", &new.head).is_err()
        || routes::check_value("ref", &new.base).is_err()
        || new.head != p.branch
        || routes::check_value("sha", &p.base).is_err()
        || p.branch == p.base
        || p.branch == new.base
    {
        return Err(invalid());
    }
    let mut paths: Vec<&str> = Vec::new();
    let mut sums: Vec<(&str, &str)> = Vec::new();
    for (path, sum) in &p.files {
        if !path_ok(path) || paths.contains(&path.as_str()) {
            return Err(invalid());
        }
        paths.push(path);
        if !hex(&sum.sha256, 64) {
            return Err(invalid());
        }
        let len_ok = !sum.len.is_empty()
            && sum.len.bytes().all(|b| b.is_ascii_digit())
            && sum
                .len
                .parse::<u64>()
                .is_ok_and(|n| n <= u64::from(u32::MAX));
        if !len_ok {
            return Err(invalid());
        }
        match sums.iter().find(|(s, _)| *s == sum.sha256.as_str()) {
            Some((_, len)) if *len != sum.len.as_str() => return Err(invalid()),
            Some(_) => {}
            None => sums.push((sum.sha256.as_str(), sum.len.as_str())),
        }
    }
    Ok(())
}

/// The default branch the repository's answer names; without one the
/// answer is `Unread(Malformed)`.
fn default_of(body: &[u8]) -> Did<String> {
    let v: Value = serde_json::from_slice(body).map_err(|_| malformed())?;
    v.get("default_branch")
        .and_then(Value::as_str)
        .filter(|name| !name.is_empty())
        .map(str::to_string)
        .ok_or_else(malformed)
}

/// Whether `word` names the branch `branch`: by its name, or by the name
/// after `refs/heads/` or `heads/`, in letters of either case.
fn names_branch(word: &str, branch: &str) -> bool {
    let (word, branch) = (word.to_lowercase(), branch.to_lowercase());
    let mut rest = word.as_str();
    loop {
        if rest == branch {
            return true;
        }
        let starts = ["refs/heads/", "heads/"];
        match starts.iter().find_map(|start| rest.strip_prefix(start)) {
            Some(after) => rest = after,
            None => return false,
        }
    }
}

/// Whether `path` is a file of the product: relative, of named segments
/// none of them `.` or `..`, no backslash, no control byte (wit/
/// adapter.wit, `repo-path`).
fn path_ok(path: &str) -> bool {
    !path.is_empty()
        && path.len() <= 1024
        && !path.starts_with('/')
        && !path.contains('\\')
        && !path.bytes().any(|b| b.is_ascii_control() || b == 0x7f)
        && path
            .split('/')
            .all(|s| !s.is_empty() && s != "." && s != "..")
}

/// Whether `value` is `digits` lower-case hex bytes.
fn hex(value: &str, digits: usize) -> bool {
    value.len() == digits
        && value
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// The open pull requests of `branch` in this repository, each with the
/// commit its head names and what the standing change is held to
/// ([`StoodShape`]): every one of them held by [`read_pull`], so one of
/// another head, another repository or another state is
/// `Unread(Inconsistent)`, never left out, and a head with no commit is
/// `Unread(Malformed)`.
fn pulls_open(
    body: &[u8],
    here: &Here,
    branch: &str,
) -> Did<Vec<(wit_site::PostedChangeNo, String, StoodShape)>> {
    let v: Value = serde_json::from_slice(body).map_err(|_| malformed())?;
    let list = v.as_array().ok_or_else(malformed)?;
    list.iter()
        .map(|pull| {
            let (posted, _) = read_pull(pull, here, branch)?;
            let head = pull
                .get("head")
                .and_then(|h| h.get("sha"))
                .and_then(Value::as_str)
                .ok_or_else(malformed)?;
            if !hex(head, 40) {
                return Err(malformed());
            }
            let base = pull
                .get("base")
                .and_then(|b| b.get("ref"))
                .and_then(Value::as_str)
                .ok_or_else(malformed)?;
            let title = pull
                .get("title")
                .and_then(Value::as_str)
                .ok_or_else(malformed)?;
            let draft = match pull.get("draft") {
                None | Some(Value::Null) => None,
                Some(Value::Bool(b)) => Some(*b),
                Some(_) => return Err(malformed()),
            };
            Ok((
                posted,
                head.to_string(),
                StoodShape {
                    base: base.to_string(),
                    title: title.to_string(),
                    draft,
                },
            ))
        })
        .collect()
}

/// The branch as GitHub's read of its ref answers it: its name the
/// branch's, its object a commit of forty hex. An answer that does not
/// parse or lacks what every ref has is `Unread(Malformed)`; a ref of
/// another name is `Unread(Inconsistent)`, never read as this branch.
fn branch_of(body: &[u8], branch: &str) -> Did<String> {
    let v: Value = serde_json::from_slice(body).map_err(|_| malformed())?;
    if !v.is_object() {
        return Err(malformed());
    }
    let want = format!("refs/heads/{branch}");
    if v.get("ref").and_then(Value::as_str) != Some(want.as_str()) {
        return Err(inconsistent());
    }
    let sha = v
        .get("object")
        .and_then(|o| o.get("sha"))
        .and_then(Value::as_str)
        .ok_or_else(malformed)?;
    if !hex(sha, 40) {
        return Err(malformed());
    }
    Ok(sha.to_string())
}

/// The answer of a write of the ref: this branch's ref, its object the
/// commit the write named. A 422 reaches its reader, which answers it
/// as the port's word for the case.
fn ref_of(body: &[u8], branch: &str, sha: &str) -> Did<()> {
    let got = branch_of(body, branch)?;
    if got != sha {
        return Err(inconsistent());
    }
    Ok(())
}

/// The sha of a created blob, tree or commit: the field every one of
/// them answers with, forty hex. A 422 is the site's word for a request
/// it will not take: `Refused(Invalid)`, as the change's open holds its
/// 422 apart from its body.
fn sha_of(status: u16, _: &[(String, String)], body: &[u8]) -> Did<String> {
    if status == 422 {
        return Err(invalid());
    }
    let v: Value = serde_json::from_slice(body).map_err(|_| malformed())?;
    if !v.is_object() {
        return Err(malformed());
    }
    let sha = v.get("sha").and_then(Value::as_str).ok_or_else(malformed)?;
    if !hex(sha, 40) {
        return Err(malformed());
    }
    Ok(sha.to_string())
}

/// Whether the branch stands as a `same-shape` takeover may move it:
/// exactly one commit past `base`, its one parent a commit, and its
/// message the proposal's once white space at the end of each (spaces,
/// tabs, line ends) is taken off — nothing else folded (wit/adapter.wit,
/// `takeover`). An answer without the list, or with a commit whose sha,
/// parents or message do not read, is `Unread(Malformed)`; another
/// count is simply no move, the way the rule reads it.
fn one_commit_of(body: &[u8], message: &str) -> Did<bool> {
    let v: Value = serde_json::from_slice(body).map_err(|_| malformed())?;
    let commits = v
        .get("commits")
        .and_then(Value::as_array)
        .ok_or_else(malformed)?;
    let [one] = commits.as_slice() else {
        return Ok(false);
    };
    let sha = one
        .get("sha")
        .and_then(Value::as_str)
        .ok_or_else(malformed)?;
    if !hex(sha, 40) {
        return Err(malformed());
    }
    let parents = one
        .get("parents")
        .and_then(Value::as_array)
        .ok_or_else(malformed)?;
    if parents.len() != 1 {
        return Ok(false);
    }
    let parent = parents[0]
        .get("sha")
        .and_then(Value::as_str)
        .ok_or_else(malformed)?;
    if !hex(parent, 40) {
        return Err(malformed());
    }
    let held = one
        .get("commit")
        .and_then(|c| c.get("message"))
        .and_then(Value::as_str)
        .ok_or_else(malformed)?;
    Ok(trim_end_white(held) == trim_end_white(message))
}

/// `text` without the white space at its end: spaces, tabs, line ends
/// (the `same-shape` rule's one fold).
fn trim_end_white(text: &str) -> &str {
    text.trim_end_matches([' ', '\t', '\r', '\n'])
}

/// The read of the ref `branch`.
fn ref_call(branch: &str) -> Call {
    Call {
        arguments: vec![("ref".to_string(), format!("heads/{branch}"))],
        query: Vec::new(),
        variables: Vec::new(),
        body: None,
        trigger: None,
    }
}

/// The read of the commits past `base` up to `head`.
fn compare_call(base: &str, head: &str) -> Call {
    Call {
        arguments: vec![("range".to_string(), format!("{base}...{head}"))],
        query: Vec::new(),
        variables: Vec::new(),
        body: None,
        trigger: None,
    }
}

/// A read with no word of the caller's.
fn plain_call() -> Call {
    Call {
        arguments: Vec::new(),
        query: Vec::new(),
        variables: Vec::new(),
        body: None,
        trigger: None,
    }
}

/// The answer of a call that stopped: the parts brought about, in
/// order, and the part that stopped with the ports' outcome in the
/// world's words (the export hands it on as it is).
fn stopped(
    done: &[wit_site::ProposalPart],
    part: wit_site::ProposalPart,
    outcome: Outcome,
) -> wit_site::AppliedProposalPart {
    wit_site::AppliedProposalPart {
        done: done.to_vec(),
        stopped: Some((part, outcome_to_world(outcome))),
    }
}

fn invalid() -> Outcome {
    Outcome::Refused(Refusal::Invalid)
}

fn exists() -> Outcome {
    Outcome::Refused(Refusal::Exists)
}

fn malformed() -> Outcome {
    Outcome::Unread(Unread::Malformed)
}

fn inconsistent() -> Outcome {
    Outcome::Unread(Unread::Inconsistent)
}

/// The ports' word for a standing open change of another base: the
/// branch holds a proposal of another ask, so this one cannot be made
/// on it (tehas-factory open.rs, the open that is no proposal of the
/// ask). `Lost::Changed`: what stands changed since the call read the
/// branch as the one to answer.
fn conflict() -> Outcome {
    Outcome::Conflict(Lost::Changed)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The hand-written base64 is the standard encoding: the RFC 4648
    /// table's vectors, the padding of the two remainders, and every
    /// byte of the alphabet's input once, byte order and the `=` run
    /// held to.
    #[test]
    fn base64_is_the_standard_encoding() {
        assert_eq!(base64(b""), "");
        assert_eq!(base64(b"f"), "Zg==");
        assert_eq!(base64(b"fo"), "Zm8=");
        assert_eq!(base64(b"foo"), "Zm9v");
        assert_eq!(base64(b"foob"), "Zm9vYg==");
        assert_eq!(base64(b"fooba"), "Zm9vYmE=");
        assert_eq!(base64(b"foobar"), "Zm9vYmFy");
        assert_eq!(base64(&[0xff, 0x00, 0x10]), "/wAQ");
        let all: Vec<u8> = (0..=255_u8).collect();
        assert_eq!(
            base64(&all),
            "AAECAwQFBgcICQoLDA0ODxAREhMUFRYXGBkaGxwdHh8gISIjJCUmJygpKissLS4v\
             MDEyMzQ1Njc4OTo7PD0+P0BBQkNERUZHSElKS0xNTk9QUVJTVFVWV1hZWltcXV5f\
             YGFiY2RlZmdoaWprbG1ub3BxcnN0dXZ3eHl6e3x9fn+AgYKDhIWGh4iJiouMjY6P\
             kJGSk5SVlpeYmZqbnJ2en6ChoqOkpaanqKmqq6ytrq+wsbKztLW2t7i5uru8vb6/\
             wMHCw8TFxsfIycrLzM3Oz9DR0tPU1dbX2Nna29zd3t/g4eLj5OXm5+jp6uvs7e7v\
             8PHy8/T19vf4+fr7/P3+/w=="
        );
    }

    /// The `same-shape` fold takes white space off the end of each
    /// message and nothing else: not an inner space, not the case.
    #[test]
    fn the_message_fold_takes_only_the_end() {
        assert_eq!(trim_end_white("Propose finish 7\n"), "Propose finish 7");
        assert_eq!(
            trim_end_white("Propose  finish 7 \t\r\n"),
            "Propose  finish 7"
        );
        assert_ne!(trim_end_white("a b"), trim_end_white("a  b"));
        assert_ne!(trim_end_white("Message"), trim_end_white("message"));
    }

    /// A product path: relative, named segments only, no `.` or `..`, no
    /// backslash, no control byte, of a length.
    #[test]
    fn a_product_path_holds() {
        for good in ["a", "src/widget.rs", "a/b/c/d.txt", "x .md", "uñi"] {
            assert!(path_ok(good), "{good}");
        }
        let long = "a".repeat(1025);
        for bad in [
            "",
            "/abs",
            "a/../b",
            "a/./b",
            "a//b",
            "a/",
            "a\\b",
            "a\u{1}b",
            long.as_str(),
        ] {
            assert!(!path_ok(bad), "{bad:?}");
        }
    }
}
