//! The code host realm's change writes (tehas-app/tehas-plugin-github#56):
//! a change opened, and a comment on it. Each method is one function
//! here, called by the export with a [`Writer`] that holds the call's
//! words; every write leaves through it.
//!
//! The rules are the in-tree adapter's (the factory's
//! console/github/src/port/code_host_writes/open.rs, the whole file, and
//! console/github/src/port/code_host_writes.rs, `comment_change` and
//! `pull_before`), and for the edit, the close, the merge and the tag
//! the built-in adapter's (crates/github-client/src/ports/
//! code_host_writes.rs, `edit_of`, `close_of`, `merge_of` and `tag_of`):
//!
//! - An open reads the repository (`repos.get`), for the owner its head
//!   is named under and the name every pull request is held to; then the
//!   open pull requests of the head, once (`pulls.by_head`, the in-tree
//!   query `state=open&head=<owner>:<head>&per_page=100`). One there is
//!   `Refused(Exists)` with nothing sent. Then one `POST` of the title,
//!   head, base, body and draft (`pulls.create`), never sent again.
//! - The body is the call's body, then one line `Fixes #<n>.` per
//!   blueprint the change closes, each once, after a blank line; a line
//!   GitHub reads that is exactly that line, with or without its dot, is
//!   not doubled ([`with_closes`]).
//! - A 422 is told apart by one read of the head: an open pull request
//!   of the head there now is `Refused(Exists)`, any other answer
//!   `Refused(Invalid)`. A `POST` that may have landed is settled by one
//!   read of the head: one open pull request of the head, `ours` by the
//!   in-tree rule, is the one opened; anything else stays `sent: Maybe`.
//!   The component knows no user id of the factory's bot, so none is
//!   ours yet, as the in-tree adapter answers with no bot id.
//! - Every pull request an answer holds is held: its head the call's, in
//!   this repository, its number and its link apart and agreeing. One
//!   that is not is `Unread(Inconsistent)`, never ignored.
//! - A comment with markers is `Refused(Unsupported)`, and a body that
//!   holds marker syntax `Refused(Invalid)`, before any request. The pull
//!   request is read (`pulls.get`), then one `POST` of the body
//!   (`issues.comment`); the answer is the REST id and the pull
//!   request's link with `#issuecomment-<id>`. A comment that may have
//!   landed is settled by one read of the change's comments at the place
//!   the read before counted (`tickets.notes`), as the tickets realm
//!   settles a note; anything else stays `sent: Maybe`.
//! - An edit reads the change first (`pulls.get`, the in-tree
//!   `pull_held`). Before any request a marker the call sets that the
//!   one render cannot write is `Refused(Invalid)`: not writable, as
//!   `markers_edit::render` names it, is a marker the ports do not
//!   write, one whose words do not read back as themselves, a block
//!   whose note holds marker syntax, and a project's own marker whose
//!   words the table does not hold; so a blank title and a body that
//!   holds marker syntax. An edit setting and dropping nothing leaves
//!   the held body's markers alone; else the held body's markers are
//!   rewritten through the module's one render (`markers_edit`,
//!   `edit_body`), what the call sets set and what it drops dropped by
//!   kind and key, and the body text beside them follows the module's
//!   marker-syntax rule. When the call gives a body, the closing lines
//!   the old body held come back on the sent text as [`with_closes`]
//!   writes them, and a line GitHub reads that the new text holds
//!   already is not doubled (the built-in adapter's `edit_of`,
//!   `closes_tail` and `with_closes`). What does not differ from what
//!   was read is not sent, markers and words alike, and nothing to
//!   send is done with the read link. Else one `PATCH` of
//!   `pulls.update` carries the new title and body, every word of them
//!   the call's own or the code's own: bytes the read held pass no
//!   write of a pull request, and a composition that would send them,
//!   or a closing line whose number no word of the call holds, is
//!   `Refused(Unsupported)` with nothing sent (src/writes_rest.rs).
//! - A close reads the change: closed is done with nothing sent, merged
//!   is `Refused(Invalid)` (tehas-ports' fake); else one `PATCH` of
//!   `pulls.update` sets the state `closed`.
//! - The edit and the close with issues write alone
//!   (tehas-app/tehas-factory#5661): GitHub refuses `pulls.update` to a
//!   token without pull requests write by its 403 of `Resource not
//!   accessible by integration` (or `by personal access token`), and
//!   takes the same fields by `issues.update`, whose path takes a pull
//!   request's number too. On that 403, and on no other answer, the same
//!   fields go once by `issues.update`, its answer an issue that names
//!   the pull request, held as the pull request's answer is; a write by
//!   it that may have landed is settled by one read of the change
//!   (`pulls.get`), never sent again. A close whose answer says the
//!   pull request was merged meanwhile is `Refused(Invalid)`, as a
//!   merged change read before is; an edit of one holds, as the pull
//!   request's own route edits a merged change. Every other refusal of
//!   `pulls.update` is its own outcome; the open, the merge, the
//!   proposal and a change of the base stay on the pull requests'
//!   routes.
//! - A merge reads the change: merged at that head is a merge that
//!   landed, `MergeHow::Unknown` is `Refused(Invalid)` before any
//!   request, any other merged or a closed one `Refused(NotMergeable)`,
//!   a moved head `Conflict(HeadMoved)`, a draft `Refused(NotMergeable)`;
//!   `MergeHow::Site` is `Refused(Unsupported)` before any request:
//!   GitHub names the default way in GraphQL alone, and no document of
//!   the plugin asks it. Else one
//!   `PUT` of `pulls.merge` gives the head and the way, its 409 the
//!   same race the read before held, and its 405 the site's own
//!   `Refused(NotMergeable)`, what it says it will not merge. One that
//!   may have landed, or whose answer does not read, is settled as
//!   merged only by a read that says it merged at that head; so is one
//!   GitHub refused by its 405 or 409, since another call may have
//!   merged the change after the read before.
//! - A merge with a subject (`merge-as`) is that merge, the one body of
//!   both, with the subject as `commit_title`. GitHub's description of
//!   the route calls `commit_title` the title for the automatic commit
//!   message and `commit_message` extra detail to append to it, and does
//!   not say what the body is when a title comes alone. The component
//!   sends no `commit_message`, so the body stays GitHub's own. A subject
//!   on a rebase is `Refused(Unsupported)`: a rebase makes no commit of
//!   its own. An empty subject, or one with a line end, another control
//!   character or a mark that turns the direction of the text, is
//!   `Refused(Invalid)`. Both are answered before any request.
//! - `merge-as` is held to the branch the caller names as its base: the
//!   read before the merge compares the head first and then the base, and
//!   a change that merges, or was merged, into another branch is
//!   `Conflict(Changed)`, nothing merged. GitHub's merge takes the head
//!   to hold it to and no base, so a base changed between that read and
//!   the merge is not excluded. A merge that was sent, its answer lost or
//!   not readable, and the change then found merged at the head into
//!   another base, is `sent: Maybe`: this merge may be the one that did
//!   it, and a conflict would say that nothing was merged. After GitHub's
//!   405 or 409, which say that this merge was not made, a change that
//!   merges into another branch by now is `Conflict(Changed)`, though its
//!   head moved as well.
//! - `merge-as` asked to drop the head merges and deletes nothing:
//!   GitHub's REST delete of a ref takes no commit to hold it to, so the
//!   delete could take work pushed past the head. The answer names the
//!   branch instead. A head in another project, and the project's default
//!   branch, are `Refused(Invalid)` after the read, nothing merged.
//! - A tag reads the tag (`git.get_ref`): the commit it names is done
//!   with nothing sent, another is `Conflict(Elsewhere)`; else one
//!   `POST` of `git.create_ref` makes `refs/tags/<name>` at the commit,
//!   whose 422 of GitHub's `Object does not exist` words is `NotFound`.
//!   One that may have landed is settled by one read of the tag.
//! - Each of these writes that may have landed is settled by exactly one
//!   read of the item it wrote and never sent again.

use serde_json::Value;
use tehas_ports::{Lost, Outcome, Passing, Pool, Refusal, Sent, Unread};

use crate::bindings::exports::tehas::adapter::site as wit_site;
use crate::bindings::tehas::adapter::outcome as wit_out;
use crate::markers_edit::{self, foreign_text};
use crate::routes::{self, Call};
use crate::status;
use crate::transport::Transport;
use crate::writes_rest::{self, unsent, Did, Field, Piece, Settled, Settler, Write, Writer};

/// The read of the repository, before an open.
const REPOSITORY: &str = "repos.get";
/// The read of a head's open pull requests: before an open, after its
/// 422, and its settle.
const PULLS_OF_HEAD: &str = "pulls.by_head";
/// The read of one pull request, before a comment.
const PULL: &str = "pulls.get";
/// The write of a pull request.
const OPEN: &str = "pulls.create";
/// The write of a comment on a pull request's conversation.
const COMMENT: &str = "issues.comment";
/// The write of a pull request's state, title and body.
const UPDATE: &str = "pulls.update";
/// The write of an issue's state, title and body, which takes a pull
/// request's number too: the edit's and the close's write when GitHub
/// refuses [`UPDATE`] to a token with issues write alone
/// (tehas-app/tehas-factory#5661).
const ISSUE_UPDATE: &str = "issues.update";
/// GitHub's 403 status, the answer [`UPDATE`] takes to tell a token
/// without pull requests write.
const FORBIDDEN: u16 = 403;
/// GitHub's words of its 403 to a token that holds no permission for
/// the write: an App's installation token, and a fine-grained personal
/// access token (GitHub's REST docs, troubleshooting). The integration
/// words are those of the composed
/// tests/recorded/rate/rest/forbidden-403.answer; the personal access
/// token words come from GitHub's docs alone.
const NOT_ACCESSIBLE: [&str; 2] = [
    "Resource not accessible by integration",
    "Resource not accessible by personal access token",
];
/// The write of a merge.
const MERGE: &str = "pulls.merge";
/// The read of a branch's ref: whether the branch of a change merged
/// before still stands.
const BRANCH_REF: &str = "git.ref.get";
/// The read of a tag's ref: before a tag, and its settle.
const REF: &str = "git.get_ref";
/// The write of a ref: the tag made.
const MAKE_REF: &str = "git.create_ref";
/// GitHub's 422 words to a ref made at a commit it does not hold.
const NO_OBJECT: &str = "Object does not exist";
/// The read of a pull request's comments, the settle of a comment.
const NOTES: &str = "tickets.notes";
/// The pull requests, and the comments, one read asks at once.
const PAGE: u64 = 100;
/// Where every page of this site is.
const SITE: &str = "https://github.com/";

// ------------------------------------------------------------- the writes

/// `code_host_writes.open-change`: the change `new` opened.
pub fn open_change<T: Transport>(
    w: &mut Writer<'_, T>,
    new: &wit_site::NewChange,
) -> Did<wit_site::PostedChangeNo> {
    // The component is given no user id of the factory's bot.
    open_with(w, new, None)
}

/// `code_host_writes.comment-change`: a comment of `body` with `markers`
/// on the change `no` (code_host_writes.rs:102-123). Markers are
/// `Refused(Unsupported)` and marker syntax in the body
/// `Refused(Invalid)`, before any request; then the pull request read,
/// then one `POST`.
pub fn comment_change<T: Transport>(
    w: &mut Writer<'_, T>,
    no: &wit_site::ChangeNo,
    body: &str,
    markers: &[wit_site::Marker],
) -> Did<wit_site::PostedCommentId> {
    if !markers.is_empty() {
        return writes_rest::unsupported();
    }
    if foreign_text(body) {
        return Err(invalid());
    }
    let number = number_of(no)?;
    let pull = pull_before(w, &number)?;
    let write = Write {
        operation: COMMENT,
        arguments: bound(&number),
        body: Some(vec![("body", Field::Given(body.to_string()))]),
        trigger: None,
        taken: None,
    };
    let read = |_: u16, _: &[(String, String)], b: &[u8]| {
        let v: Value = serde_json::from_slice(b).map_err(|_| malformed())?;
        comment_of(&v, &pull.link)
    };
    let settle = |s: &mut Settler<'_, T>| settle_comment(s, &number, &pull, body);
    w.send_settled(&write, read, settle)
}

/// `code_host_writes.edit-change`: the change `no`'s title, body and
/// markers edited (code_host_writes.rs:654-698, `edit_of`). Before any
/// request a marker the call sets that
/// [`markers_edit::render`] cannot write and a blank title and a body
/// with marker syntax are `Refused(Invalid)`; the pull request read,
/// then the held body's markers rewritten through that one render
/// ([`markers_edit::edit_body`]), set by kind and key and dropped by
/// kind and key, and when the call gives a body the closing lines the
/// old body held come back on the sent text as [`with_closes`] writes
/// them. A composition the send cannot carry, bytes the read held or a
/// closing line of a number no word of the call holds, is
/// `Refused(Unsupported)` with nothing sent; what does not differ from
/// what was read is not sent, and nothing to send is done with the
/// read link. Then one `PATCH` of what differs. A `PATCH` that leaves
/// the change as it was is `Forbidden` (the built-in adapter's
/// `NOT_APPLIED`); one that may have landed is settled by one read.
/// GitHub's 403 to a token without pull requests write sends the same
/// fields once by `issues.update`, held and settled the same way
/// (tehas-app/tehas-factory#5661).
pub fn edit_change<T: Transport>(
    w: &mut Writer<'_, T>,
    no: &wit_site::ChangeNo,
    title: Option<&str>,
    body: Option<&str>,
    markers: &wit_site::MarkerEdit,
) -> Did<wit_site::WebLink> {
    // The guards, before any request (the built-in adapter's `edit_of`
    // and tehas-ports' `MarkerEdit::check`). Not writable, as
    // `markers_edit::render` names it, is a marker the ports do not
    // write, one whose words do not read back as themselves, a block
    // whose note holds marker syntax, and a project's own marker whose
    // words the table does not hold.
    if markers
        .set
        .iter()
        .any(|m| markers_edit::render_words(m).is_none())
    {
        return Err(invalid());
    }
    if title.is_some_and(|t| t.trim().is_empty()) {
        return Err(invalid());
    }
    if body.is_some_and(foreign_text) {
        return Err(invalid());
    }
    let number = number_of(no)?;
    let now = pull_held(w, &number)?;
    // The closing lines the old body held come back on the sent text
    // as `with_closes` writes them (the built-in adapter's `edit_of`
    // keeps them through its `closes_tail`); a line GitHub reads that
    // the new text holds already is not doubled.
    let closes = closing_lines(&now.body);
    let closes: Vec<&str> = closes.iter().map(String::as_str).collect();
    let want_title = title.filter(|t| *t != now.title).map(str::to_string);
    let text: Option<String> = body.map(|b| joined(&with_closes(b, &closes)));
    let mut fields = Vec::new();
    if let Some(t) = &want_title {
        fields.push(("title", Field::Given(t.clone())));
    }
    let edited = if markers.set.is_empty() && markers.drop.is_empty() {
        // No marker edit: the body goes as one text of the call's own
        // words and the code's own.
        body.map(|b| {
            let pieces = with_closes(b, &closes);
            (joined(&pieces), Field::Text(pieces))
        })
    } else {
        // The held body's markers rewritten through the module's one
        // render: what the call sets set and what it drops dropped by
        // kind and key, the text beside them as the module's own rule
        // holds it. The markers of a change are read on the change's
        // own number.
        let item = number.parse::<u64>().map_err(|_| invalid())?;
        markers_edit::edit_body(&now.body, text.as_deref(), markers, item)?
    };
    let sent_body = match edited {
        Some((bytes, field)) if bytes != now.body => {
            // The send carries only the words of the call and the
            // words of the code's own (src/writes_rest.rs): bytes the
            // read held pass no write of a pull request, and a
            // composition that would send one, or carry a closing line
            // whose number no word of the call holds, is refused with
            // nothing sent.
            if !carried(&field, w.given()) {
                return writes_rest::unsupported();
            }
            fields.push(("body", field));
            Some(bytes)
        }
        _ => None,
    };
    if fields.is_empty() {
        return Ok(now.link);
    }
    let write = Write {
        operation: UPDATE,
        arguments: bound(&number),
        body: Some(fields),
        trigger: None,
        taken: Some(FORBIDDEN),
    };
    // What the answer and the settle read must hold: every field sent,
    // and no other changed (edit_of's `holds`).
    let holds = |t: &str, b: &str| {
        want_title.as_deref().is_none_or(|want| want == t)
            && sent_body.as_deref().is_none_or(|want| want == b)
    };
    let read = |status: u16, headers: &[(String, String)], bytes: &[u8]| {
        if status == FORBIDDEN {
            return no_pull_write(headers, bytes).map(|()| Patched::NoPullWrite);
        }
        let after = pull_held_of(bytes, &number)?;
        if !holds(&after.title, &after.body) {
            return Err(Outcome::Forbidden);
        }
        Ok(Patched::Done(after.link))
    };
    let settle = |s: &mut Settler<'_, T>| match s.read(PULL, &pull_call(&number), |_, _, b| {
        pull_held_of(b, &number)
    }) {
        Ok(again) if holds(&again.title, &again.body) => Settled::Done(again.link),
        _ => Settled::Unknown,
    };
    match w.send_settled(&write, read, |s| patched(settle(s)))? {
        Patched::Done(link) => Ok(link),
        Patched::NoPullWrite => {
            // Issues write alone: the same fields once by the issues
            // route, its answer an issue held to this pull request, a
            // maybe settled by the same one read of the change.
            let again = Write {
                operation: ISSUE_UPDATE,
                taken: None,
                ..write
            };
            let read = |_: u16, _: &[(String, String)], bytes: &[u8]| {
                let after = issue_held_of(bytes, &number, &now.link)?;
                if !holds(&after.title, &after.body) {
                    return Err(Outcome::Forbidden);
                }
                Ok(now.link.clone())
            };
            w.send_settled(&again, read, settle)
        }
    }
}

/// `code_host_writes.close-change`: the change `no` closed
/// (code_host_writes.rs:527-557, `close_of`). The pull request read:
/// closed is done with nothing sent, merged is `Refused(Invalid)`
/// (tehas-ports' fake: a merged change does not close); else one
/// `PATCH` of `pulls.update` sets the state `closed`, its answer and
/// one settle read held to it. GitHub's 403 to a token without pull
/// requests write sends the state once by `issues.update`, held and
/// settled the same way (tehas-app/tehas-factory#5661); an issue whose
/// pull request is merged by then (`merged_at` set) is
/// `Refused(Invalid)`, as the merged change the read finds is.
pub fn close_change<T: Transport>(w: &mut Writer<'_, T>, no: &wit_site::ChangeNo) -> Did<()> {
    let number = number_of(no)?;
    let now = pull_held(w, &number)?;
    match now.state {
        State::Closed => return Ok(()),
        State::Merged => return Err(invalid()),
        State::Open => {}
    }
    let write = Write {
        operation: UPDATE,
        arguments: bound(&number),
        body: Some(vec![("state", Field::Word("closed"))]),
        trigger: None,
        taken: Some(FORBIDDEN),
    };
    let read = |status: u16, headers: &[(String, String)], bytes: &[u8]| {
        if status == FORBIDDEN {
            return no_pull_write(headers, bytes).map(|()| Patched::NoPullWrite);
        }
        match pull_held_of(bytes, &number)?.state {
            State::Closed => Ok(Patched::Done(())),
            _ => Err(Outcome::Forbidden),
        }
    };
    let settle = |s: &mut Settler<'_, T>| match s.read(PULL, &pull_call(&number), |_, _, b| {
        pull_held_of(b, &number)
    }) {
        Ok(again) if again.state == State::Closed => Settled::Done(()),
        _ => Settled::Unknown,
    };
    match w.send_settled(&write, read, |s| patched(settle(s)))? {
        Patched::Done(()) => Ok(()),
        Patched::NoPullWrite => {
            // Issues write alone: the state once by the issues route,
            // its answer an issue held to this pull request, a maybe
            // settled by the same one read of the change.
            let again = Write {
                operation: ISSUE_UPDATE,
                taken: None,
                ..write
            };
            // A change merged since the read is refused as the read
            // refuses a merged one: the issue closed is no close of it.
            let read = |_: u16, _: &[(String, String)], bytes: &[u8]| {
                let after = issue_held_of(bytes, &number, &now.link)?;
                if after.merged {
                    Err(invalid())
                } else if after.closed {
                    Ok(())
                } else {
                    Err(Outcome::Forbidden)
                }
            };
            w.send_settled(&again, read, settle)
        }
    }
}

/// `code_host_writes.merge`: the change `no` merged at `head`
/// (code_host_writes.rs:739-806, `merge_of`). The pull request read
/// holds the race before the send: merged at that head is a merge that
/// landed, any other merged or a closed one is `Refused(NotMergeable)`,
/// a head moved since is `Conflict(HeadMoved)`, a draft
/// `Refused(NotMergeable)`, and an unknown way is `Refused(Invalid)`
/// before any request, as the site's default way is
/// `Refused(Unsupported)`: no REST answer names it. Else one `PUT` of
/// `pulls.merge` gives the head and the way, and the subject where
/// [`merge_as`] has one; its 409 is the race
/// GitHub answers the same way the read did; its 405 is the site's own
/// refusal to merge the change, `Refused(NotMergeable)`, the answer it
/// gave the read before the send for a change it said it could not
/// merge; a 2xx that says it did not merge is `Refused(NotMergeable)`;
/// one that may have landed, or whose answer does not read, is settled by
/// one read of the change, done only where that read says it merged at
/// `head`; an answer that does not read stays `Unread` otherwise. The 405
/// and the 409 are looked up by the same one read, since another call may
/// have merged the change at `head` after the read before; where it did
/// not, they stand.
pub fn merge<T: Transport>(
    w: &mut Writer<'_, T>,
    no: &wit_site::ChangeNo,
    head: &wit_site::CommitId,
    how: wit_site::MergeHow,
) -> Did<()> {
    merge_at(w, no, head, None, how, None, false).map(|_| ())
}

/// `code_host_writes.merge-as`: [`merge`], with `subject` as the subject
/// of the commit the merge makes. The answer is the change's branch where
/// `drop_head` asked it deleted and it still stands or may still stand,
/// and none otherwise; the merge is done either way.
///
/// What it refuses of its own words it refuses before any request, and
/// the first that holds is the answer: a way this copy does not know is
/// `Refused(Invalid)`, whatever else the call asks; a subject on a rebase
/// is `Refused(Unsupported)`, an empty one too (tehas-ports' fake); an
/// empty subject, or one with a character [`no_subject_holds`] names, is
/// `Refused(Invalid)`. A subject goes as given, an outer space with it. Then
/// [`merge`]'s own rules, with two more after its read: one where
/// `drop_head` is asked ([`own_branch_of`]), and, once the head is held,
/// that the change merges into `base` ([`Held::merges_into`]), else
/// `Conflict(Changed)` with nothing merged. A base changed between that
/// read and the merge is not excluded: GitHub's merge takes no base. What
/// the read after a lost or refused merge says of the base is the module's
/// own rule, above.
///
/// No branch is deleted ([`still_there`]).
pub fn merge_as<T: Transport>(
    w: &mut Writer<'_, T>,
    no: &wit_site::ChangeNo,
    head: &wit_site::CommitId,
    base: &wit_site::Branch,
    how: wit_site::MergeHow,
    subject: Option<&str>,
    drop_head: bool,
) -> Did<Option<wit_site::Branch>> {
    if matches!(how, wit_site::MergeHow::Unknown) {
        return Err(invalid());
    }
    if let Some(line) = subject {
        if matches!(how, wit_site::MergeHow::Rebase) {
            return writes_rest::unsupported();
        }
        if line.trim().is_empty() || line.contains(no_subject_holds) {
            return Err(invalid());
        }
    }
    let merged = merge_at(w, no, head, Some(base), how, subject, drop_head)?;
    Ok(still_there(w, merged))
}

/// A character no subject holds: a line end, by Unicode's own list, since
/// a subject is one line; any other control character; and a mark that
/// turns the direction of the text, which shows a log's reader other words
/// than it holds.
fn no_subject_holds(c: char) -> bool {
    c.is_control()
        || matches!(
            c,
            '\u{61c}'
                | '\u{2028}' | '\u{2029}'
                | '\u{200e}' | '\u{200f}'
                | '\u{202a}'..='\u{202e}'
                | '\u{2066}'..='\u{2069}'
        )
}

/// A change merged at the head asked: by this call or before it, and its
/// own branch where the call asked the branch dropped.
enum Merged {
    Now(Option<String>),
    Before(Option<String>),
}

/// The branch a merge that asked it dropped leaves, the one place that
/// says what `drop-head` answers. Nothing deletes it: GitHub's REST
/// delete of a ref takes no commit to hold it to
/// (tehas-app/tehas-plugin-github#372). After this call's own merge the
/// branch is named with no further request, so nothing that fails after
/// the merge can hide it. Of a change merged before, one read of the ref
/// tells: GitHub's word that it holds no such ref is none, and every
/// other answer, a failure too, leaves a branch that may still stand.
fn still_there<T: Transport>(w: &mut Writer<'_, T>, merged: Merged) -> Option<String> {
    match merged {
        Merged::Now(branch) => branch,
        Merged::Before(branch) => branch.filter(|name| {
            let call = plain_call(vec![("ref".to_string(), format!("heads/{name}"))]);
            w.read(BRANCH_REF, &call, |_, _, _| Ok(())) != Err(Outcome::NotFound)
        }),
    }
}

/// The branch a merge may be asked to drop, from GitHub's answer `bytes`
/// of the pull request, which [`pull_held_of`] has held to its own
/// project: the head's name. A head in another project, one whose
/// repository is gone (GitHub answers null) among them, and the project's
/// default branch are `Refused(Invalid)`; an answer that does not say
/// where the head is, or which branch is the default, is
/// `Unread(Malformed)`.
fn own_branch_of(bytes: &[u8]) -> Did<String> {
    let v: Value = serde_json::from_slice(bytes).map_err(|_| malformed())?;
    let at = |path: &str| v.pointer(path);
    let text = |path: &str| {
        at(path)
            .and_then(Value::as_str)
            .filter(|word| !word.is_empty())
            .ok_or_else(malformed)
    };
    if at("/head/repo").is_some_and(Value::is_null) {
        return Err(invalid());
    }
    let own = text("/base/repo/full_name")?;
    if !text("/head/repo/full_name")?.eq_ignore_ascii_case(own) {
        return Err(invalid());
    }
    let branch = text("/head/ref")?;
    if branch == text("/base/repo/default_branch")? {
        return Err(invalid());
    }
    Ok(branch.to_string())
}

/// The one body of [`merge`] and [`merge_as`]: the change `no` merged at
/// `head`, into `base` alone where one is given, its commit's subject
/// `subject` where one is given. With `drop_head` the read also answers
/// the change's own branch, or refuses one that may not be dropped, before
/// anything is merged.
fn merge_at<T: Transport>(
    w: &mut Writer<'_, T>,
    no: &wit_site::ChangeNo,
    head: &wit_site::CommitId,
    base: Option<&wit_site::Branch>,
    how: wit_site::MergeHow,
    subject: Option<&str>,
    drop_head: bool,
) -> Did<Merged> {
    // The way named by the call. The site's default is refused: GitHub
    // names it in GraphQL alone (`viewerDefaultMergeMethod`), its REST
    // answer of a pull request holds no such field, and a way guessed
    // could merge against the project's rule. A way this copy does not
    // know is refused too, both before any request.
    let method = match how {
        wit_site::MergeHow::Merge => "merge",
        wit_site::MergeHow::Squash => "squash",
        wit_site::MergeHow::Rebase => "rebase",
        wit_site::MergeHow::Site => return writes_rest::unsupported(),
        _ => return Err(invalid()),
    };
    let number = number_of(no)?;
    if !commit_word(head) {
        return Err(invalid());
    }
    let (now, branch) = w
        .read(PULL, &pull_call(&number), |_, _, b| {
            let held = pull_held_of(b, &number)?;
            let branch = drop_head.then(|| own_branch_of(b)).transpose()?;
            Ok((held, branch))
        })
        .map_err(unsent)?;
    let at_head = |at: &Held| head.eq_ignore_ascii_case(&at.head);
    // The head first, then the base.
    match now.state {
        State::Merged if at_head(&now) => {}
        State::Merged | State::Closed => {
            return Err(Outcome::Refused(Refusal::NotMergeable));
        }
        State::Open if at_head(&now) => {}
        State::Open => return Err(Outcome::Conflict(Lost::HeadMoved)),
    }
    if !now.merges_into(base)? {
        return Err(Outcome::Conflict(Lost::Changed));
    }
    if now.state == State::Merged {
        return Ok(Merged::Before(branch));
    }
    if now.draft {
        return Err(Outcome::Refused(Refusal::NotMergeable));
    }
    // What GitHub's 405 says of a change it will not merge, the read
    // says when it says it: named here, before the send, as the race
    // of the head is.
    if now.mergeable == Some(false) {
        return Err(Outcome::Refused(Refusal::NotMergeable));
    }
    let mut fields = vec![
        ("sha", Field::Given(head.to_string())),
        ("merge_method", Field::Word(method)),
    ];
    if let Some(line) = subject {
        fields.push(("commit_title", Field::Given(line.to_string())));
    }
    let write = Write {
        operation: MERGE,
        arguments: bound(&number),
        body: Some(fields),
        trigger: None,
        taken: Some(409),
    };
    let mut refused = false;
    let read = |status: u16, _: &[(String, String)], bytes: &[u8]| {
        refused = matches!(status, 405 | 409);
        if status == 409 {
            return Err(Outcome::Conflict(Lost::HeadMoved));
        }
        if status == 405 {
            // The site will not merge this change at all: the same
            // answer the read before the send gave for a change it
            // said it could not merge (the built-in adapter's
            // `merge_of`, the 405 arm).
            return Err(Outcome::Refused(Refusal::NotMergeable));
        }
        let v: Value = serde_json::from_slice(bytes).map_err(|_| malformed())?;
        match v.get("merged").and_then(Value::as_bool) {
            Some(true) => Ok(()),
            Some(false) => Err(Outcome::Refused(Refusal::NotMergeable)),
            None => Err(malformed()),
        }
    };
    // Merged at another head, or into another base than the one named, is
    // not the merge asked.
    let merged_here = |again: &Held| again.state == State::Merged && at_head(again);
    let landed = |again: &Did<Held>| {
        again
            .as_ref()
            .is_ok_and(|again| merged_here(again) && again.merges_into(base) == Ok(true))
    };
    let settle = |s: &mut Settler<'_, T>| {
        if landed(&s.read(PULL, &pull_call(&number), |_, _, b| {
            pull_held_of(b, &number)
        })) {
            Settled::Done(())
        } else {
            Settled::Unknown
        }
    };
    let met = match w.send_settled(&write, read, settle) {
        Ok(()) => return Ok(Merged::Now(branch)),
        Err(met) => met,
    };
    // Two kinds of answer may stand beside a merge at the head asked, and
    // no settle read was made for either, so the one is made here. Where
    // it does not say so, the answer stands as it was met.
    let merged: fn(Option<String>) -> Merged = if refused {
        // GitHub refuses a change that is merged already, and another
        // call may have merged this one after the read before.
        Merged::Before
    } else if matches!(met, Outcome::Unread(_)) {
        // An answer that does not read may hide a merge that was made.
        // Some hide none, a request the host cut before it left or a
        // status with no row of its own, and the read tells those too.
        Merged::Now
    } else {
        return Err(met);
    };
    let again = w.read(PULL, &pull_call(&number), |_, _, b| {
        pull_held_of(b, &number)
    });
    if landed(&again) {
        return Ok(merged(branch));
    }
    let Ok(again) = again else {
        return Err(met);
    };
    Err(if refused {
        // This merge was not made. Where the change merges into another
        // branch by now, that is what the caller has to know, though the
        // head moved as well.
        let stands = again.state == State::Open || merged_here(&again);
        if stands && again.merges_into(base) == Ok(false) {
            Outcome::Conflict(Lost::Changed)
        } else {
            met
        }
    } else if merged_here(&again) {
        // Merged at the head, and not into the base named: this merge may
        // be the one that did it, so it may be made.
        Outcome::Unavailable {
            why: Passing::Server,
            sent: Sent::Maybe,
        }
    } else {
        met
    })
}

/// `code_host_writes.tag`: the tag `name` made at `at`
/// (code_host_writes.rs:808-848, `tag_of`). The tag read first: at that
/// commit already is done with nothing sent, at another is
/// `Conflict(Elsewhere)`; GitHub's 404 to a ref it holds not is no tag,
/// and one `POST` of `git.create_ref` makes `refs/tags/<name>` at the
/// commit. A 422 of GitHub's `Object does not exist` words is a commit
/// the site does not hold, `NotFound`; an answer made at another commit
/// is `Unread(Inconsistent)`; one that may have landed is settled by
/// one read of the tag.
pub fn tag<T: Transport>(
    w: &mut Writer<'_, T>,
    name: &wit_site::TagName,
    at: &wit_site::CommitId,
) -> Did<()> {
    if routes::check_value("tag", name).is_err() || !commit_word(at) {
        return Err(invalid());
    }
    let same = |c: &str| c.eq_ignore_ascii_case(at);
    match read_tag(w, name) {
        Ok(c) if same(&c) => return Ok(()),
        Ok(_) => return Err(Outcome::Conflict(Lost::Elsewhere)),
        // GitHub answers 404 where it holds no such ref: no tag yet.
        Err(Outcome::NotFound) => {}
        Err(other) => return Err(other),
    }
    let write = Write {
        operation: MAKE_REF,
        arguments: Vec::new(),
        body: Some(vec![
            (
                "ref",
                Field::Text(vec![
                    Piece::Word("refs/tags/"),
                    Piece::Given(name.to_string()),
                ]),
            ),
            ("sha", Field::Given(at.to_string())),
        ]),
        trigger: None,
        taken: Some(422),
    };
    let read = |status: u16, _: &[(String, String)], bytes: &[u8]| {
        if status == 422 {
            // A commit GitHub does not hold is `NotFound`, as
            // tehas-ports' fake answers it; its 422 of other words is
            // no ref made.
            if says(bytes, NO_OBJECT.as_bytes()) {
                return Err(Outcome::NotFound);
            }
            return Err(malformed());
        }
        let v: Value = serde_json::from_slice(bytes).map_err(|_| malformed())?;
        let sha = v
            .get("object")
            .and_then(|o| o.get("sha"))
            .and_then(Value::as_str)
            .ok_or_else(malformed)?;
        if same(sha) {
            Ok(())
        } else {
            Err(Outcome::Unread(Unread::Inconsistent))
        }
    };
    let settle =
        |s: &mut Settler<'_, T>| match s.read(REF, &ref_call(name), |_, _, b| ref_sha(b, name)) {
            Ok(c) if same(&c) => Settled::Done(()),
            _ => Settled::Unknown,
        };
    w.send_settled(&write, read, settle)
}

// ------------------------------------------------- the pull as a write reads it

/// Where a pull request stands, from GitHub's state word.
#[derive(Clone, Copy, PartialEq, Eq)]
enum State {
    Open,
    Closed,
    Merged,
}

/// A pull request as the read before a write gives it (the built-in
/// adapter's `PullHeld`): its state, its title and body, its link,
/// whether it is a draft, the commit its head names, the branch it
/// merges into, and whether the site says it can merge, where it says.
struct Held {
    state: State,
    title: String,
    body: String,
    link: String,
    draft: bool,
    head: String,
    /// The branch it merges into, where the answer names one.
    base: Option<String>,
    mergeable: Option<bool>,
}

impl Held {
    /// Whether the change merges, or was merged, into `base`; true where
    /// the call names none. A branch's name in another case is another
    /// branch. An answer that names no base is `Unread(Malformed)`.
    fn merges_into(&self, base: Option<&wit_site::Branch>) -> Did<bool> {
        let Some(asked) = base else {
            return Ok(true);
        };
        Ok(self.base.as_ref().ok_or_else(malformed)? == asked)
    }
}

/// The pull request `number` read before a write on it; a failure of
/// the read is its outcome with nothing sent (`pull_held`).
fn pull_held<T: Transport>(w: &mut Writer<'_, T>, number: &str) -> Did<Held> {
    w.read(PULL, &pull_call(number), |_, _, b| pull_held_of(b, number))
        .map_err(unsent)
}

/// The read of the pull request `number`.
fn pull_call(number: &str) -> Call {
    plain_call(arguments(number))
}

/// The pull request of GitHub's answer `bytes`, held to be the pull
/// request `number` as [`pull_of`] holds its own read: an answer that
/// does not parse or lacks a field every pull request has is
/// `Unread(Malformed)`; one of another number, or whose link is not its
/// own repository's pull request of that number, is
/// `Unread(Inconsistent)`.
fn pull_held_of(bytes: &[u8], number: &str) -> Did<Held> {
    let v: Value = serde_json::from_slice(bytes).map_err(|_| malformed())?;
    let got = v
        .get("number")
        .and_then(Value::as_u64)
        .ok_or_else(malformed)?;
    let link = v
        .get("html_url")
        .and_then(Value::as_str)
        .ok_or_else(malformed)?;
    let title = v
        .get("title")
        .and_then(Value::as_str)
        .ok_or_else(malformed)?;
    let body = match v.get("body") {
        None | Some(Value::Null) => "",
        Some(Value::String(s)) => s.as_str(),
        Some(_) => return Err(malformed()),
    };
    // GitHub's REST answers the state lowercase and never says
    // `merged`; a merged pull request there is closed with `merged`
    // true (and tehas-ports' fake answers the word uppercase).
    let merged = match v.get("merged") {
        None | Some(Value::Null) => false,
        Some(Value::Bool(b)) => *b,
        Some(_) => return Err(malformed()),
    };
    let state = match v.get("state").and_then(Value::as_str) {
        Some(w) if w.eq_ignore_ascii_case("open") => State::Open,
        Some(w) if w.eq_ignore_ascii_case("merged") => State::Merged,
        Some(w) if w.eq_ignore_ascii_case("closed") => {
            if merged {
                State::Merged
            } else {
                State::Closed
            }
        }
        _ => return Err(malformed()),
    };
    let draft = v
        .get("draft")
        .and_then(Value::as_bool)
        .ok_or_else(malformed)?;
    let head = v
        .get("head")
        .and_then(|h| h.get("sha"))
        .and_then(Value::as_str)
        .ok_or_else(malformed)?;
    let mergeable = match v.get("mergeable") {
        None | Some(Value::Null) => None,
        Some(Value::Bool(b)) => Some(*b),
        Some(_) => return Err(malformed()),
    };
    let repo = v
        .get("base")
        .and_then(|b| b.get("repo"))
        .and_then(|r| r.get("full_name"))
        .and_then(Value::as_str)
        .ok_or_else(malformed)?;
    if got.to_string() != number
        || !link.eq_ignore_ascii_case(&format!("{SITE}{repo}/pull/{number}"))
        || !link.starts_with(SITE)
    {
        return Err(Outcome::Unread(Unread::Inconsistent));
    }
    if !crate::reads_rest::web_link(link) {
        return Err(malformed());
    }
    Ok(Held {
        state,
        title: title.to_string(),
        body: body.to_string(),
        link: link.to_string(),
        draft,
        head: head.to_string(),
        base: v
            .pointer("/base/ref")
            .and_then(Value::as_str)
            .filter(|name| !name.is_empty())
            .map(str::to_string),
        mergeable,
    })
}

/// What the `PATCH` of a pull request answered: the write's value, or
/// GitHub's 403 to a token without pull requests write, which the
/// issues route takes once more.
enum Patched<V> {
    Done(V),
    NoPullWrite,
}

/// A settle of the pull request's `PATCH`, as [`Patched`] carries it.
fn patched<V>(settled: Settled<V>) -> Settled<Patched<V>> {
    match settled {
        Settled::Done(value) => Settled::Done(Patched::Done(value)),
        Settled::Unknown => Settled::Unknown,
    }
}

/// GitHub's 403 to the `PATCH` of a pull request, with its `headers`
/// and `body`: the plain denial in GitHub's words of a token that
/// holds no permission for the write ([`NOT_ACCESSIBLE`]) is no pull
/// requests write, which the issues route takes; any other 403 is the
/// outcome the status table reads it as, a limit among them, as it was
/// before the write took the status.
fn no_pull_write(headers: &[(String, String)], body: &[u8]) -> Did<()> {
    match status::decode(FORBIDDEN, headers, body, Pool::Writes) {
        Some(Outcome::Forbidden) if not_accessible(body) => Ok(()),
        Some(outcome) => Err(outcome),
        None => Err(Outcome::Forbidden),
    }
}

/// Whether GitHub's answer `body` says, as its whole `message`, that
/// the token holds no permission for the write.
fn not_accessible(body: &[u8]) -> bool {
    serde_json::from_slice::<Value>(body)
        .ok()
        .and_then(|v| v.get("message").and_then(Value::as_str).map(str::to_string))
        .is_some_and(|message| NOT_ACCESSIBLE.contains(&message.as_str()))
}

/// An issue as the issues route's answer gives it: its title, its body,
/// whether it is closed, and whether its pull request is merged.
struct IssueHeld {
    title: String,
    body: String,
    closed: bool,
    merged: bool,
}

/// The issue of GitHub's answer `bytes` to `issues.update`, held to be
/// the pull request `number` whose link the read before gave, `link`:
/// an answer that does not parse or lacks a field every issue has is
/// `Unread(Malformed)`; one of another number, one that names no pull
/// request, or one whose own link or pull request's link is not `link`,
/// is `Unread(Inconsistent)`: an answer of another repository is never
/// held. GitHub gives a pull request's issue the pull request's link;
/// its issue link of the same number is taken too. Its pull request is merged when its
/// `merged_at` holds a time; one that holds no text is `Unread(Malformed)`.
fn issue_held_of(bytes: &[u8], number: &str, link: &str) -> Did<IssueHeld> {
    let v: Value = serde_json::from_slice(bytes).map_err(|_| malformed())?;
    let got = v
        .get("number")
        .and_then(Value::as_u64)
        .ok_or_else(malformed)?;
    let own = v
        .get("html_url")
        .and_then(Value::as_str)
        .ok_or_else(malformed)?;
    let title = v
        .get("title")
        .and_then(Value::as_str)
        .ok_or_else(malformed)?;
    let body = match v.get("body") {
        None | Some(Value::Null) => "",
        Some(Value::String(s)) => s.as_str(),
        Some(_) => return Err(malformed()),
    };
    let closed = match v.get("state").and_then(Value::as_str) {
        Some(w) if w.eq_ignore_ascii_case("open") => false,
        Some(w) if w.eq_ignore_ascii_case("closed") => true,
        _ => return Err(malformed()),
    };
    let (pull, merged) = match v.get("pull_request") {
        None | Some(Value::Null) => return Err(Outcome::Unread(Unread::Inconsistent)),
        Some(p) => (
            p.get("html_url")
                .and_then(Value::as_str)
                .ok_or_else(malformed)?,
            match p.get("merged_at") {
                None | Some(Value::Null) => false,
                Some(Value::String(_)) => true,
                Some(_) => return Err(malformed()),
            },
        ),
    };
    let issue_link = link
        .rsplit_once("/pull/")
        .map(|(repo, no)| format!("{repo}/issues/{no}"));
    let own_is_link =
        own.eq_ignore_ascii_case(link) || issue_link.is_some_and(|l| own.eq_ignore_ascii_case(&l));
    if got.to_string() != number || !pull.eq_ignore_ascii_case(link) || !own_is_link {
        return Err(Outcome::Unread(Unread::Inconsistent));
    }
    Ok(IssueHeld {
        title: title.to_string(),
        body: body.to_string(),
        closed,
        merged,
    })
}

/// The read of the tag `name`.
fn read_tag<T: Transport>(w: &mut Writer<'_, T>, name: &str) -> Did<String> {
    w.read(REF, &ref_call(name), |_, _, b| ref_sha(b, name))
        .map_err(unsent)
}

/// The read of the ref of the tag `name`.
fn ref_call(name: &str) -> Call {
    plain_call(vec![("name".to_string(), name.to_string())])
}

/// The commit the ref answer `bytes` names, held to the ref of the tag
/// `name`: an answer that does not parse or lacks the ref or its commit
/// is `Unread(Malformed)`; a ref of another name is `Unread(Inconsistent)`.
fn ref_sha(bytes: &[u8], name: &str) -> Did<String> {
    let v: Value = serde_json::from_slice(bytes).map_err(|_| malformed())?;
    let text = |at: &[&str]| {
        at.iter()
            .try_fold(&v, |v, k| v.get(*k))
            .and_then(Value::as_str)
            .ok_or_else(malformed)
    };
    let r = text(&["ref"])?;
    if r != format!("refs/tags/{name}") {
        return Err(Outcome::Unread(Unread::Inconsistent));
    }
    text(&["object", "sha"]).map(str::to_string)
}

/// Whether the answer's bytes say `word`, wherever they say it.
fn says(bytes: &[u8], word: &[u8]) -> bool {
    bytes.windows(word.len()).any(|window| window == word)
}

/// The whole word of a commit: forty or sixty four lowercase hex bytes,
/// the two object formats a site hands out. A short id is no word of
/// the call.
fn commit_word(word: &str) -> bool {
    (word.len() == 40 || word.len() == 64)
        && word
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

// ------------------------------------------------------------- the open

/// What the `POST` of an open answered: the pull request, or GitHub's
/// 422, which one read of the head tells apart.
enum Opened {
    Posted(wit_site::PostedChangeNo),
    Unprocessable,
}

/// The factory's bot as the site's `Ours` rule reads an author: its
/// GitHub user id; its type must be `Bot` (the factory's
/// console/github/src/tickets.rs:340-347).
#[derive(Clone, Copy, Debug)]
struct Bot {
    id: u64,
}

/// [`open_change`], with the bot the settle takes as ours, if any
/// (open.rs:56-102).
fn open_with<T: Transport>(
    w: &mut Writer<'_, T>,
    new: &wit_site::NewChange,
    bot: Option<Bot>,
) -> Did<wit_site::PostedChangeNo> {
    let wit_out::Body::Text(body) = &new.body else {
        return Err(invalid());
    };
    if foreign_text(&new.title) || foreign_text(body) {
        return Err(invalid());
    }
    if routes::check_value("ref", &new.head).is_err()
        || routes::check_value("ref", &new.base).is_err()
    {
        return Err(invalid());
    }
    let closes = new
        .closes
        .iter()
        .map(|b| canonical(b).ok_or_else(invalid))
        .collect::<Did<Vec<&str>>>()?;
    let text = with_closes(body, &closes);
    let here = repository(w)?;
    let head = new.head.as_str();
    let before = pulls_of(w, &here, head).map_err(unsent)?;
    if !before.is_empty() {
        return Err(Outcome::Refused(Refusal::Exists));
    }
    let write = Write {
        operation: OPEN,
        arguments: Vec::new(),
        body: Some(vec![
            ("title", Field::Given(new.title.clone())),
            ("head", Field::Given(new.head.clone())),
            ("base", Field::Given(new.base.clone())),
            ("body", Field::Text(text)),
            ("draft", Field::Flag(new.draft)),
        ]),
        trigger: None,
        taken: Some(422),
    };
    let read = |status: u16, _: &[(String, String)], b: &[u8]| {
        if status == 422 {
            return Ok(Opened::Unprocessable);
        }
        read_opened(b, &here, head, new.draft).map(Opened::Posted)
    };
    let settle =
        |s: &mut Settler<'_, T>| match s.read(PULLS_OF_HEAD, &head_call(&here, head), |_, _, b| {
            pulls_in(b, &here, head)
        }) {
            Ok(there) if there.len() == 1 && ours(&there[0].1, new, bot) => {
                Settled::Done(Opened::Posted(there[0].0.clone()))
            }
            _ => Settled::Unknown,
        };
    match w.send_settled(&write, read, settle)? {
        Opened::Posted(posted) => Ok(posted),
        Opened::Unprocessable => match pulls_of(w, &here, head) {
            Ok(there) if !there.is_empty() => Err(Outcome::Refused(Refusal::Exists)),
            _ => Err(invalid()),
        },
    }
}

/// The repository the host fills in: its owner, which names the head in
/// the head's read, and its whole name, which every pull request is held
/// to. `pub(crate)` for the propose realm, which reads the same answer
/// by the same holds.
pub(crate) struct Here {
    pub(crate) owner: String,
    pub(crate) name: String,
}

/// The one read of the repository before an open. The in-tree adapter
/// knows its configured name and confirms it by one read of the
/// repository before a write (console/github/src/forge.rs:384-444); the
/// component is never told the instance's name, so this read gives it.
/// A failure is its outcome with nothing sent.
fn repository<T: Transport>(w: &mut Writer<'_, T>) -> Did<Here> {
    w.read(REPOSITORY, &plain_call(Vec::new()), |_, _, b| here_of(b))
        .map_err(unsent)
}

/// The repository of GitHub's answer `body`: a field it always has that
/// does not read is `Unread(Malformed)`; a name that is not its owner's
/// and its name, an owner that is no login — the table's one login rule,
/// the site's published shape of an account name, held at
/// [`routes::check_value`] beside the other callers of a login — or a
/// page that is not that name's, is `Unread(Inconsistent)`.
pub(crate) fn here_of(body: &[u8]) -> Did<Here> {
    let v: Value = serde_json::from_slice(body).map_err(|_| malformed())?;
    let text = |k: &str| v.get(k).and_then(Value::as_str).ok_or_else(malformed);
    let full = text("full_name")?;
    let name = text("name")?;
    let link = text("html_url")?;
    let owner = v
        .get("owner")
        .and_then(|o| o.get("login"))
        .and_then(Value::as_str)
        .ok_or_else(malformed)?;
    if routes::check_value("login", owner).is_err()
        || full != format!("{owner}/{name}")
        || link != format!("{SITE}{full}")
        || !crate::reads_rest::web_link(link)
    {
        return Err(Outcome::Unread(Unread::Inconsistent));
    }
    Ok(Here {
        owner: owner.to_string(),
        name: full.to_string(),
    })
}

/// The read of the open pull requests of `head` in this repository
/// (open.rs:118-134).
pub(crate) fn head_call(here: &Here, head: &str) -> Call {
    Call {
        arguments: Vec::new(),
        query: vec![
            ("state".to_string(), "open".to_string()),
            ("head".to_string(), format!("{}:{head}", here.owner)),
            ("per_page".to_string(), PAGE.to_string()),
        ],
        variables: Vec::new(),
        body: None,
        trigger: None,
    }
}

/// The open pull requests of `head` in this repository, each held
/// (open.rs:115-134). A failure of the read is its outcome.
fn pulls_of<T: Transport>(
    w: &mut Writer<'_, T>,
    here: &Here,
    head: &str,
) -> Did<Vec<(wit_site::PostedChangeNo, Shape)>> {
    w.read(PULLS_OF_HEAD, &head_call(here, head), |_, _, b| {
        pulls_in(b, here, head)
    })
}

/// The pull requests of a head's read: an answer that is no list is
/// `Unread(Malformed)`; each pull request in it is held as
/// [`read_pull`] holds it, so one of another head, another repository or
/// another state is `Unread(Inconsistent)`, never left out.
fn pulls_in(body: &[u8], here: &Here, head: &str) -> Did<Vec<(wit_site::PostedChangeNo, Shape)>> {
    let v: Value = serde_json::from_slice(body).map_err(|_| malformed())?;
    let list = v.as_array().ok_or_else(malformed)?;
    list.iter().map(|p| read_pull(p, here, head)).collect()
}

/// What a settle compares with what was sent (open.rs:212-226).
/// `pub(crate)` beside [`read_pull`], whose answer it is; its fields are
/// the open's own.
pub(crate) struct Shape {
    base: String,
    title: String,
    draft: Option<bool>,
    author_id: Option<u64>,
    author_kind: Option<String>,
}

/// The pull request `shape` is the one `new` asked for, its base, title
/// and draft, opened by the factory's bot: GitHub's user id of its
/// author is the bot's, and its type `Bot`. With no bot, none is
/// (open.rs:104-113, 221-226).
fn ours(shape: &Shape, new: &wit_site::NewChange, bot: Option<Bot>) -> bool {
    shape.base == new.base
        && shape.title == new.title
        && shape.draft == Some(new.draft)
        && bot.is_some_and(|b| {
            shape.author_id == Some(b.id) && shape.author_kind.as_deref() == Some("Bot")
        })
}

/// The pull request a `POST` answered: this repository's, of `head`, a
/// draft when one was asked (open.rs:228-238).
fn read_opened(body: &[u8], here: &Here, head: &str, draft: bool) -> Did<wit_site::PostedChangeNo> {
    let v: Value = serde_json::from_slice(body).map_err(|_| malformed())?;
    if !v.is_object() {
        return Err(malformed());
    }
    let (posted, shape) = read_pull(&v, here, head)?;
    let is_draft = shape.draft.ok_or_else(malformed)?;
    if draft && !is_draft {
        return Err(Outcome::Unread(Unread::Inconsistent));
    }
    Ok(posted)
}

/// One pull request of a REST answer, its number and link
/// (open.rs:175-210, 240-264): a field every pull request has that does
/// not read is `Unread(Malformed)`. Its link must be this repository's
/// pull request of its number, its head `head` in this repository, and
/// its state, where it gives one, open: `Unread(Inconsistent)` otherwise.
/// The name is compared without case, as GitHub's are.
/// `pub(crate)` for the propose realm, which holds a head's pulls by
/// the same rules and reads the head's commit beside them.
pub(crate) fn read_pull(
    v: &Value,
    here: &Here,
    head: &str,
) -> Did<(wit_site::PostedChangeNo, Shape)> {
    let number = v
        .get("number")
        .and_then(Value::as_u64)
        .filter(|n| *n > 0)
        .ok_or_else(malformed)?;
    let text = |at: &[&str]| {
        at.iter()
            .try_fold(v, |v, k| v.get(*k))
            .and_then(Value::as_str)
            .ok_or_else(malformed)
    };
    let link = text(&["html_url"])?;
    let title = text(&["title"])?;
    let head_ref = text(&["head", "ref"])?;
    let base = text(&["base", "ref"])?;
    let head_repo = match v.get("head").and_then(|h| h.get("repo")) {
        None | Some(Value::Null) => None,
        Some(r) => Some(
            r.get("full_name")
                .and_then(Value::as_str)
                .ok_or_else(malformed)?,
        ),
    };
    let draft = match v.get("draft") {
        None | Some(Value::Null) => None,
        Some(Value::Bool(b)) => Some(*b),
        Some(_) => return Err(malformed()),
    };
    let open = match v.get("state") {
        None => true,
        Some(Value::String(s)) => s == "open",
        Some(_) => return Err(malformed()),
    };
    let (author_id, author_kind) = match v.get("user") {
        None | Some(Value::Null) => (None, None),
        Some(u) => (
            u.get("id").and_then(Value::as_u64),
            u.get("type").and_then(Value::as_str).map(str::to_string),
        ),
    };
    let here_link = format!("{SITE}{}/pull/{number}", here.name);
    let held = link.eq_ignore_ascii_case(&here_link)
        && link.starts_with(SITE)
        && head_ref == head
        && head_repo.is_some_and(|r| r.eq_ignore_ascii_case(&here.name))
        && open;
    if !held {
        return Err(Outcome::Unread(Unread::Inconsistent));
    }
    if !crate::reads_rest::web_link(link) {
        return Err(malformed());
    }
    let shape = Shape {
        base: base.to_string(),
        title: title.to_string(),
        draft,
        author_id,
        author_kind,
    };
    let posted = wit_site::PostedChangeNo {
        id: number.to_string(),
        link: link.to_string(),
    };
    Ok((posted, shape))
}

// ---------------------------------------------------- what a change closes

/// `body`, then one closing line per blueprint `closes` names, each once,
/// after a blank line, as the factory's `with_closes` writes it
/// (open.rs:139-163): the call's body whole, the code's own words, and
/// each blueprint's number as the call gave it. A line GitHub reads
/// ([`live_text`]), trimmed, that is exactly `Fixes #<n>.` or
/// `Fixes #<n>` is not doubled; every other form gets the line.
fn with_closes(body: &str, closes: &[&str]) -> Vec<Piece> {
    let live = crate::reads_rest::live_text(body);
    let mut text = Vec::new();
    if !body.is_empty() {
        text.push(Piece::Given(body.to_string()));
    }
    let mut said: Vec<&str> = Vec::new();
    for b in closes {
        if said.contains(b) || closing_line(&live, b) {
            continue;
        }
        if said.is_empty() && !body.is_empty() {
            if !body.ends_with('\n') {
                text.push(Piece::Word("\n"));
            }
            text.push(Piece::Word("\n"));
        }
        text.push(Piece::Word("Fixes #"));
        text.push(Piece::Given((*b).to_string()));
        text.push(Piece::Word(".\n"));
        said.push(b);
    }
    text
}

/// Whether a line of `live` (a body as [`live_text`] leaves it), trimmed,
/// is exactly `Fixes #<n>.` or `Fixes #<n>` (open.rs:165-173).
fn closing_line(live: &str, n: &str) -> bool {
    let line = format!("Fixes #{n}");
    live.lines().any(|l| {
        let l = l.trim();
        l == line || l.strip_suffix('.') == Some(line.as_str())
    })
}

/// A blueprint's number as the `Fixes #<n>` line writes it: a decimal of
/// the mapping's `number` type, no leading zero, never 0 (a
/// `BlueprintNo` of the factory, written by its `get`). Anything else is
/// no number the line can carry.
fn canonical(b: &str) -> Option<&str> {
    (routes::check_value("number", b).is_ok() && !b.starts_with('0')).then_some(b)
}

/// The blueprint numbers the body `body` carries as closing lines: the
/// number of each line GitHub reads (its [`live_text`]) that, trimmed,
/// is exactly `Fixes #<n>.` or `Fixes #<n>` as [`closing_line`] holds
/// it, and that [`canonical`] can write, in the order the body holds
/// them, each once. The edit keeps these lines when it sends a new text
/// (the built-in adapter's `closes_tail`).
fn closing_lines(body: &str) -> Vec<String> {
    let live = crate::reads_rest::live_text(body);
    let mut out: Vec<String> = Vec::new();
    for line in live.lines() {
        if let Some(rest) = line.trim().strip_prefix("Fixes #") {
            let n = rest.strip_suffix('.').unwrap_or(rest);
            if canonical(n).is_some() && !out.iter().any(|held| held == n) {
                out.push(n.to_string());
            }
        }
    }
    out
}

// ------------------------------------------------------------ the comment

/// A pull request of this repository as its read before a comment
/// answers it: its link, and how many comments its conversation holds.
struct Pull {
    link: String,
    comments: Option<u64>,
}

/// The pull request `number`, read before a comment
/// (code_host_writes.rs:190-199). A failure of the read is its outcome
/// with nothing sent; an issue's number answers 404, `NotFound`.
fn pull_before<T: Transport>(w: &mut Writer<'_, T>, number: &str) -> Did<Pull> {
    let call = plain_call(arguments(number));
    w.read(PULL, &call, |_, _, b| pull_of(b, number))
        .map_err(unsent)
}

/// The pull request of GitHub's answer `body`, held to be the pull
/// request `number` (code_host_writes.rs:235-267): an answer that does
/// not parse or lacks a field every pull request has is
/// `Unread(Malformed)`; one of another number, or whose link is not its
/// own repository's pull request of that number, is
/// `Unread(Inconsistent)`.
fn pull_of(body: &[u8], number: &str) -> Did<Pull> {
    let v: Value = serde_json::from_slice(body).map_err(|_| malformed())?;
    let got = v
        .get("number")
        .and_then(Value::as_u64)
        .ok_or_else(malformed)?;
    let link = v
        .get("html_url")
        .and_then(Value::as_str)
        .ok_or_else(malformed)?;
    match v.get("state").and_then(Value::as_str) {
        Some("open" | "closed") => {}
        _ => return Err(malformed()),
    }
    let labels = v
        .get("labels")
        .and_then(Value::as_array)
        .ok_or_else(malformed)?;
    if !labels
        .iter()
        .all(|l| l.get("name").and_then(Value::as_str).is_some())
    {
        return Err(malformed());
    }
    let repo = v
        .get("base")
        .and_then(|b| b.get("repo"))
        .and_then(|r| r.get("full_name"))
        .and_then(Value::as_str)
        .ok_or_else(malformed)?;
    if got.to_string() != number
        || !link.eq_ignore_ascii_case(&format!("{SITE}{repo}/pull/{number}"))
        || !link.starts_with(SITE)
    {
        return Err(Outcome::Unread(Unread::Inconsistent));
    }
    if !crate::reads_rest::web_link(link) {
        return Err(malformed());
    }
    Ok(Pull {
        link: link.to_string(),
        comments: v.get("comments").and_then(Value::as_u64),
    })
}

/// The comment of GitHub's answer `v`: its REST id, and its link, which
/// must be the comment's on the pull request whose link is `pull`. The
/// link answered is the pull request's read link with
/// `#issuecomment-<id>` (code_host_writes.rs:269-289).
fn comment_of(v: &Value, pull: &str) -> Did<wit_site::PostedCommentId> {
    let id = v.get("id").and_then(Value::as_u64).ok_or_else(malformed)?;
    let link = v
        .get("html_url")
        .and_then(Value::as_str)
        .ok_or_else(malformed)?;
    let want = format!("{pull}#issuecomment-{id}");
    if !link.eq_ignore_ascii_case(&want) {
        return Err(Outcome::Unread(Unread::Inconsistent));
    }
    Ok(wit_site::PostedCommentId {
        id: id.to_string(),
        link: want,
    })
}

/// The settle of a comment that may have landed: one read of the pull
/// request's comments at the place the read before counted. The comment
/// there with the bytes sent, written by an App account
/// (`writes_rest::by_an_app`) and held to the pull request, is done;
/// anything else, a person's comment of the same bytes among it, stays
/// `sent: Maybe`, never `sent: No`, as the tickets realm settles a note.
fn settle_comment<T: Transport>(
    s: &mut Settler<'_, T>,
    number: &str,
    pull: &Pull,
    body: &str,
) -> Settled<wit_site::PostedCommentId> {
    let Some(count) = pull.comments else {
        return Settled::Unknown;
    };
    let call = Call {
        arguments: arguments(number),
        query: vec![
            ("per_page".to_string(), PAGE.to_string()),
            ("page".to_string(), (count / PAGE + 1).to_string()),
        ],
        variables: Vec::new(),
        body: None,
        trigger: None,
    };
    let at = usize::try_from(count % PAGE).unwrap_or(usize::MAX);
    let found = s.read(NOTES, &call, |_, _, b| {
        let v: Value = serde_json::from_slice(b).map_err(|_| malformed())?;
        let list = v.as_array().ok_or_else(malformed)?;
        match list.get(at) {
            Some(c)
                if c.get("body").and_then(Value::as_str) == Some(body)
                    && crate::writes_rest::by_an_app(c) =>
            {
                comment_of(c, &pull.link).map(Some)
            }
            _ => Ok(None),
        }
    });
    match found {
        Ok(Some(posted)) => Settled::Done(posted),
        _ => Settled::Unknown,
    }
}

// ------------------------------------------------------------ the words

/// The number of a change the routes take: a decimal of the mapping's
/// `number` type, no leading zero, never 0. `Refused(Invalid)` with
/// nothing sent.
fn number_of(no: &str) -> Did<String> {
    canonical(no).map(str::to_string).ok_or_else(invalid)
}

/// The arguments of a read of the change `number`.
fn arguments(number: &str) -> Vec<(String, String)> {
    vec![("number".to_string(), number.to_string())]
}

/// The arguments of a comment on the change `number`: the shared issue
/// writes bind their issue as the intent's `no` (src/routes.json,
/// tehas-app/tehas-factory#4684), which the host fills and holds to the call's own.
fn bound(number: &str) -> Vec<(String, String)> {
    vec![("no".to_string(), number.to_string())]
}

fn plain_call(arguments: Vec<(String, String)>) -> Call {
    Call {
        arguments,
        query: Vec::new(),
        variables: Vec::new(),
        body: None,
        trigger: None,
    }
}

/// The bytes the pieces of one text field join to.
fn joined(pieces: &[Piece]) -> String {
    pieces
        .iter()
        .map(|p| match p {
            Piece::Given(w) | Piece::Kept(w) | Piece::Cut(w) => w.as_str(),
            Piece::Word(w) => w,
        })
        .collect()
}

/// Whether the send can carry the field `field` as it stands: every
/// word of it one the call gave or the code's own, the rule the send
/// itself holds to before it sends (src/writes_rest.rs). Bytes the read
/// held pass only where its table pairs the read with the write, and it
/// pairs no read of a pull request with its update: a piece kept from a
/// change's body never passes here.
fn carried(field: &Field, given: &[String]) -> bool {
    let its_own = |w: &str| given.iter().any(|g| g == w);
    match field {
        Field::Given(w) => its_own(w),
        Field::Givens(ws) => ws.iter().all(|w| its_own(w)),
        Field::Text(pieces) => pieces.iter().all(|p| match p {
            Piece::Word(_) => true,
            Piece::Given(w) => its_own(w),
            Piece::Kept(_) | Piece::Cut(_) => false,
        }),
        Field::Word(_) | Field::Words(_) | Field::Flag(_) | Field::Null => true,
        Field::Login(_) | Field::Figure(_) => false,
    }
}

fn invalid() -> Outcome {
    Outcome::Refused(Refusal::Invalid)
}

fn malformed() -> Outcome {
    Outcome::Unread(Unread::Malformed)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bindings::tehas::adapter::outcome::Sent as WorldSent;
    use crate::reads_rest::{lf_lines, live_text};
    use crate::transport::{Answer, Error, Outbound};
    use tehas_ports::Passing;
    use tehas_ports::Sent;

    // ------------------------------------------------------- live_text

    /// The factory's older `live_text`, whole, which its block parser
    /// blanks at least as much as (console/github/tests/live_text_union.rs
    /// 12-131): lines split at LF; a fence's lines, a line starting `>`
    /// past spaces and a code span paired on one line; every indented
    /// line at the text's start or after a blank line; every HTML comment.
    fn reference(body: &str) -> String {
        let lines = lf_lines(body);
        let mut gone = Vec::new();
        let mut fence: Option<(u8, usize)> = None;
        for &(s, e, n) in &lines {
            let raw = &body[s..e];
            let indent = raw.len() - raw.trim_start_matches(' ').len();
            let text = (indent <= 3).then(|| &raw[indent..]);
            match fence {
                Some((c, len)) => {
                    gone.push((s, n));
                    let closes = text.is_some_and(|t| {
                        let run = t.bytes().take_while(|b| *b == c).count();
                        run >= len && t[run..].bytes().all(|b| b == b' ' || b == b'\t')
                    });
                    if closes {
                        fence = None;
                    }
                }
                None => match text.and_then(opens) {
                    Some(open) => {
                        gone.push((s, n));
                        fence = Some(open);
                    }
                    None if raw.trim_start().starts_with('>') => gone.push((s, n)),
                    None => spans(raw, s, &mut gone),
                },
            }
        }
        let mut code_may_open = true;
        for &(s, e, n) in &lines {
            let raw = &body[s..e];
            if raw.trim().is_empty() {
                code_may_open = true;
                continue;
            }
            if (raw.starts_with("    ") || raw.starts_with('\t')) && code_may_open {
                gone.push((s, n));
            } else {
                code_may_open = false;
            }
        }
        let mut from = 0;
        while let Some(open) = body[from..].find("<!--") {
            let start = from + open;
            let end = body[start + 4..]
                .find("-->")
                .map_or(body.len(), |e| start + 4 + e + 3);
            gone.push((start, end));
            from = end;
        }
        body.char_indices()
            .map(|(i, c)| {
                let blank = gone.iter().any(|(s, e)| (*s..*e).contains(&i));
                if c != '\n' && blank {
                    ' '
                } else {
                    c
                }
            })
            .collect()
    }

    fn opens(text: &str) -> Option<(u8, usize)> {
        let c = *text
            .as_bytes()
            .first()
            .filter(|c| **c == b'`' || **c == b'~')?;
        let n = text.bytes().take_while(|b| *b == c).count();
        (n >= 3 && (c == b'~' || !text[n..].contains('`'))).then_some((c, n))
    }

    fn spans(line: &str, at: usize, out: &mut Vec<(usize, usize)>) {
        let bytes = line.as_bytes();
        let run = |from: usize| bytes[from..].iter().take_while(|b| **b == b'`').count();
        let mut i = 0;
        while i < bytes.len() {
            if bytes[i] != b'`' {
                i += 1;
                continue;
            }
            let slashes = bytes[..i].iter().rev().take_while(|b| **b == b'\\').count();
            if slashes % 2 == 1 {
                i += 1;
                continue;
            }
            let n = run(i);
            let mut j = i + n;
            let mut close = None;
            while j < bytes.len() {
                if bytes[j] == b'`' {
                    let m = run(j);
                    if m == n {
                        close = Some(j + m);
                        break;
                    }
                    j += m;
                } else {
                    j += 1;
                }
            }
            match close {
                Some(end) => {
                    out.push((at + i, at + end));
                    i = end;
                }
                None => i += n,
            }
        }
    }

    /// The fragments the factory's union law draws bodies from
    /// (live_text_union.rs:144-191).
    const FRAGMENTS: &[&str] = &[
        "Fixes #7.",
        "Fixes #7",
        "> ",
        ">",
        "- ",
        "* ",
        "1. ",
        "\t",
        "    ",
        "  ",
        "```",
        "~~~",
        "<pre>",
        "</pre>",
        "<div>",
        "</div>",
        "<!--",
        "-->",
        "`",
        "``",
        "\\`",
        "| a | b |",
        "|---|---|",
        "a|b",
        "-|-",
        "p",
        "x",
        "[x](",
        "<http://a>",
        "\n",
        "\n",
        "\n",
        "\n\n",
        "\r\n",
        "\r",
        "# ",
        "---",
        "<script>",
        "</script>",
        "[l]: ",
        "\"t\"",
        "\u{feff}",
        "\\",
        "](",
        ")",
    ];

    /// The port blanks at least every character the factory's older
    /// reading blanks, so it never takes a closing line for said where
    /// the factory's reading does not (live_text_union.rs:196-223).
    #[test]
    fn live_text_blanks_all_the_factorys_older_reading_blanked() {
        let mut losses = Vec::new();
        for seed in [0x9e37_79b9_7f4a_7c15_u64, 1, 2, 3] {
            let mut state = seed;
            let mut next = move || {
                state ^= state << 13;
                state ^= state >> 7;
                state ^= state << 17;
                usize::try_from(state % 1_000_003).unwrap_or(0)
            };
            for _ in 0..25_000 {
                let k = 2 + next() % 20;
                let body: String = (0..k)
                    .map(|_| FRAGMENTS[next() % FRAGMENTS.len()])
                    .collect();
                let (old, new) = (reference(&body), live_text(&body));
                let lost = body
                    .chars()
                    .zip(old.chars().zip(new.chars()))
                    .any(|(c, (o, n))| o != c && n == c);
                if lost {
                    losses.push(format!("{body:?}"));
                }
            }
        }
        assert!(
            losses.is_empty(),
            "{} bodies lose blanked text:\n{}",
            losses.len(),
            losses[..losses.len().min(20)].join("\n")
        );
    }

    /// A closing line a container may hold is blanked, where the
    /// factory's block parser blanks it (live_text_union.rs:225-239, and
    /// a list item's fence and quote).
    #[test]
    fn a_closing_line_a_container_may_hold_is_blanked() {
        for body in [
            "<div>\n> Fixes #7.",
            "<pre>\n\nFixes #7.\n\n</pre>",
            "- ```\n\n  Fixes #7\n\n  ```",
            "> a\nFixes #7",
            "- a\n\n      Fixes #7",
            "x `a\nFixes #7\nb` y",
        ] {
            let live = crate::reads_rest::live_text(body);
            assert!(!closing_line(&live, "7"), "{body:?}: {live:?}");
        }
        for body in ["Fixes #7", "Work.\n\n  Fixes #7.  \n", "a\nFixes #7\nb"] {
            assert!(closing_line(&live_text(body), "7"), "{body:?}");
        }
    }

    // ----------------------------------------------------- the settle

    /// A fake host: the answers of each operation's path, in turn, the
    /// last again; every request kept.
    /// The answers of one method and path template, in turn.
    type Queue = (&'static str, &'static str, Vec<Result<Answer, Error>>);

    struct Host {
        answers: Vec<Queue>,
        asked: Vec<Outbound>,
    }

    impl Transport for Host {
        fn request(&mut self, request: &Outbound) -> Result<Answer, Error> {
            self.asked.push(request.clone());
            let found = self
                .answers
                .iter_mut()
                .find(|(m, p, _)| *m == request.method && *p == request.path);
            match found {
                Some((_, _, list)) if list.len() > 1 => list.remove(0),
                Some((_, _, list)) if !list.is_empty() => list[0].clone(),
                _ => Err(Error::Refused(crate::transport::Rule::Route)),
            }
        }
    }

    /// The recorded answer `name` of `tests/recorded/writes_change`, as
    /// the build took it in; a name it does not hold is no answer.
    fn recorded(name: &str) -> String {
        let text = match name {
            "pulls-of-head-41-by-a-person.json" => {
                include_str!("../tests/recorded/writes_change/pulls-of-head-41-by-a-person.json")
            }
            "pulls-of-head-41.json" => {
                include_str!("../tests/recorded/writes_change/pulls-of-head-41.json")
            }
            "pulls-of-head-41-other-title.json" => {
                include_str!("../tests/recorded/writes_change/pulls-of-head-41-other-title.json")
            }
            "pulls-of-head-none.json" => {
                include_str!("../tests/recorded/writes_change/pulls-of-head-none.json")
            }
            "pulls-of-head-other-head.json" => {
                include_str!("../tests/recorded/writes_change/pulls-of-head-other-head.json")
            }
            "pulls-of-head-two.json" => {
                include_str!("../tests/recorded/writes_change/pulls-of-head-two.json")
            }
            "repos-get-widget.json" => {
                include_str!("../tests/recorded/writes_change/repos-get-widget.json")
            }
            _ => "",
        };
        assert!(!text.is_empty(), "no recording {name}");
        text.to_string()
    }

    fn ok(body: String) -> Result<Answer, Error> {
        Ok(Answer {
            status: 200,
            headers: Vec::new(),
            body: body.into_bytes(),
        })
    }

    /// The committed mapping: it holds every route an open sends.
    fn mapping() -> routes::Mapping {
        routes::load(include_str!("routes.json")).expect("the committed mapping")
    }

    fn change() -> wit_site::NewChange {
        wit_site::NewChange {
            head: "tehas/finish-7".to_string(),
            base: "main".to_string(),
            title: "Finish issue #7 from a stopped cycle".to_string(),
            body: wit_out::Body::Text("B".to_string()),
            draft: true,
            closes: Vec::new(),
        }
    }

    /// The open over a host that finds the repository and no pull request
    /// of the head, times out on the `POST`, then answers the settle with
    /// `found`, the settle taking `bot` as ours.
    fn settled(found: String, bot: Option<Bot>) -> (Did<wit_site::PostedChangeNo>, Vec<Outbound>) {
        let m = mapping();
        let mut host = Host {
            answers: vec![
                (
                    "GET",
                    "/repos/{owner}/{repo}",
                    vec![ok(recorded("repos-get-widget.json"))],
                ),
                (
                    "GET",
                    "/repos/{owner}/{repo}/pulls",
                    vec![ok(recorded("pulls-of-head-none.json")), ok(found)],
                ),
                (
                    "POST",
                    "/repos/{owner}/{repo}/pulls",
                    vec![Err(Error::Timeout(WorldSent::Maybe))],
                ),
            ],
            asked: Vec::new(),
        };
        let new = change();
        let given = vec![
            "B".to_string(),
            new.head.clone(),
            new.base.clone(),
            new.title.clone(),
        ];
        let got = {
            let mut w = Writer::new(&mut host, Some(&m), None, given);
            open_with(&mut w, &new, bot)
        };
        (got, host.asked)
    }

    const BOT: Bot = Bot { id: 100_001 };

    /// A `POST` that may have landed is done by one read of the head that
    /// finds one open pull request of it with the base, title and draft
    /// sent, opened by the factory's bot by its user id and type
    /// (open.rs:92-99, 104-113; open_change.rs:570-584, 625-672). A
    /// person's, a user's with the bot's id who is no bot, another
    /// title's, two, or none, stays `sent: Maybe`; with no bot, nothing
    /// is ours. Each sends one `POST` and makes one settle read.
    #[test]
    fn the_settle_takes_only_the_one_pull_request_the_bot_opened() {
        let (got, asked) = settled(recorded("pulls-of-head-41.json"), Some(BOT));
        let posted = got.expect("settled as done");
        assert_eq!(posted.id, "41");
        assert_eq!(posted.link, "https://github.com/acme/widget/pull/41");
        assert_eq!(asked.len(), 4);
        assert_eq!(asked.iter().filter(|r| r.method == "POST").count(), 1);
        let maybe = Outcome::Unavailable {
            why: Passing::Timeout,
            sent: Sent::Maybe,
        };
        for (name, found, bot) in [
            ("no bot", recorded("pulls-of-head-41.json"), None),
            (
                "a person's",
                recorded("pulls-of-head-41-by-a-person.json"),
                Some(BOT),
            ),
            (
                "a user with the bot's id",
                recorded("pulls-of-head-41.json").replace("\"type\":\"Bot\"", "\"type\":\"User\""),
                Some(BOT),
            ),
            (
                "another title",
                recorded("pulls-of-head-41-other-title.json"),
                Some(BOT),
            ),
            (
                "another base",
                recorded("pulls-of-head-41.json").replace("\"ref\":\"main\"", "\"ref\":\"next\""),
                Some(BOT),
            ),
            (
                "ready",
                recorded("pulls-of-head-41.json").replace("\"draft\":true", "\"draft\":false"),
                Some(BOT),
            ),
            ("two", recorded("pulls-of-head-two.json"), Some(BOT)),
            ("none", recorded("pulls-of-head-none.json"), Some(BOT)),
            (
                "another head",
                recorded("pulls-of-head-other-head.json"),
                Some(BOT),
            ),
        ] {
            let (got, asked) = settled(found, bot);
            assert_eq!(got.err(), Some(maybe.clone()), "{name}");
            assert_eq!(asked.len(), 4, "{name}");
            assert_eq!(
                asked.iter().filter(|r| r.method == "POST").count(),
                1,
                "{name}"
            );
        }
    }
}
