//! The blueprints realm's writes (tehas-app/tehas-plugin-github#56): a
//! blueprint opened, a comment on it, and the blueprint or a comment
//! edited. Each method is one function here, called by the export with
//! a [`Writer`] that holds the call's words and the actor the handle
//! was opened by; every write leaves through it.
//!
//! The behaviour is the in-tree adapter's, the factory's
//! console/github/src/port/blueprint_writes.rs (cited below as `bw.rs`)
//! and console/github/src/markers.rs (`markers.rs`):
//!
//! - `open`, `edit` and `comment` carry no marker. Markers given are
//!   `Refused(Unsupported)`, a text that holds our marker syntax is
//!   `Refused(Invalid)`, and `edit` refuses every marker edit; each with
//!   nothing sent (bw.rs:30-36, 60-64, 126-129). The one exception is
//!   `edit`'s text: it may give back, whole, a marker of another item
//!   that the stored body holds, as the read gave it in the body's text
//!   (tehas-app/tehas-plugin-github#325). Since the read gives that
//!   marker as text, the edit may also leave it out: with no marker of
//!   the blueprint's own in the stored body, an edit can drop another
//!   item's marker that the stored body holds.
//! - `edit` and `comment` read the issue first, `edit_comment` the
//!   comment. A read that fails is its outcome with nothing sent; a pull
//!   request is `NotFound`; an answer of another issue, comment or
//!   repository is `Unread(Inconsistent)`.
//! - A write is sent once. `edit` and `edit_comment` settle a write that
//!   may have landed by one read (bw.rs:98-113, 216-230); `comment` by
//!   one read of its issue, which can only tell that nothing landed;
//!   `open` has no read and stays `sent: Maybe` (bw.rs, the law at the
//!   in-tree tests' :1023).
//! - `edit_comment` edits only the factory's own comment, through a
//!   handle of `ours`, known by its account id (bw.rs:189-197). The
//!   built path holds the author to an App account, and the factory's
//!   own id is checked only once it is passed in, by
//!   [`edit_comment_as`]. It is
//!   built behind one switch, [`EDIT_COMMENT_SERVED`], which is on in
//!   this release: the read of a comment's editor is served
//!   (tehas-app/tehas-plugin-github#57), so an edited comment reads whole
//!   and a served edit leaves neither its own comment nor its
//!   blueprint's comment page unreadable; tests/replay/NOT_SERVED.md no
//!   longer names the method. [`edit_comment_switched`] holds the built
//!   path, and [`edit_comment_as`] the in-tree path for a handle given
//!   the id.
//!
//! The comment edit's body is the one marker render's
//! (`markers_edit::edit_body`): the
//! comment as read is parsed into its typed layout, its text replaced by
//! the call's and its markers changed as the call says, and the body is
//! rendered again, byte equal to in-tree's `markers::edit`. The item's
//! own markers go back only as kept pieces of the comment read, which
//! the writer lets through only into that comment's update.

use serde_json::Value;
use tehas_ports::{Lost, Outcome, Refusal, Unread};

use crate::bindings::exports::tehas::adapter::site as wit_site;
use crate::bindings::tehas::adapter::outcome as wit_out;
use crate::markers_edit::{self, foreign_text, number};
use crate::reads_graphql::revision_of;
use crate::reads_rest::segment;
use crate::routes::Call;
use crate::transport::Transport;
use crate::writes_rest::{self, unsent, Did, Field, Settled, Write, Writer};

// ------------------------------------------------------ the answers

fn malformed() -> Outcome {
    Outcome::Unread(Unread::Malformed)
}

fn inconsistent() -> Outcome {
    Outcome::Unread(Unread::Inconsistent)
}

/// The web page of the repository an answer's `repository_url` names,
/// `https://github.com/{owner}/{repo}`; None for anything else.
fn web_of(api: &str) -> Option<String> {
    let rest = api.strip_prefix("https://api.github.com/repos/")?;
    let (owner, repo) = rest.split_once('/')?;
    (segment(owner) && segment(repo)).then(|| format!("https://github.com/{owner}/{repo}"))
}

/// An issue as a read or a write answers it (bw.rs:322-374).
struct Issue {
    no: u64,
    title: Option<String>,
    body: String,
    link: String,
    updated: Option<String>,
    comments: Option<u64>,
}

impl Issue {
    /// The revision of its title and body, None for an answer with no
    /// title (bw.rs:295-303).
    fn revision(&self) -> Option<String> {
        self.title.as_deref().map(|t| revision_of(t, &self.body))
    }
}

/// The issue of an answer (bw.rs:337-374, `read_issue`). An answer
/// that does not parse or lacks a field every issue has is
/// `Unread(Malformed)`; a pull request is `NotFound`; a link that is
/// not its own repository's issue of that number is
/// `Unread(Inconsistent)`.
fn read_issue(body: &[u8]) -> Did<Issue> {
    let v: Value = serde_json::from_slice(body).map_err(|_| malformed())?;
    let no = v
        .get("number")
        .and_then(Value::as_u64)
        .filter(|n| *n > 0)
        .ok_or_else(malformed)?;
    let url = v
        .get("html_url")
        .and_then(Value::as_str)
        .ok_or_else(malformed)?;
    let text = match v.get("body") {
        None | Some(Value::Null) => String::new(),
        Some(Value::String(s)) => s.clone(),
        Some(_) => return Err(malformed()),
    };
    let title = v.get("title").and_then(Value::as_str).map(str::to_string);
    if v.get("pull_request").is_some_and(|p| !p.is_null()) {
        return Err(Outcome::NotFound);
    }
    let web = v
        .get("repository_url")
        .and_then(Value::as_str)
        .and_then(web_of)
        .ok_or_else(inconsistent)?;
    if url != format!("{web}/issues/{no}") {
        return Err(inconsistent());
    }
    if !crate::reads_rest::web_link(url) {
        return Err(malformed());
    }
    Ok(Issue {
        no,
        title,
        body: text,
        link: url.to_string(),
        updated: v
            .get("updated_at")
            .and_then(Value::as_str)
            .map(str::to_string),
        comments: v.get("comments").and_then(Value::as_u64),
    })
}

/// The comment of a write's answer on the issue at `issue_link`: its id,
/// and its link, which must be the comment's on that issue
/// (bw.rs:378-396, `read_comment`).
fn read_comment(body: &[u8], issue_link: &str) -> Did<(u64, String)> {
    let v: Value = serde_json::from_slice(body).map_err(|_| malformed())?;
    let id = v.get("id").and_then(Value::as_u64).ok_or_else(malformed)?;
    let url = v
        .get("html_url")
        .and_then(Value::as_str)
        .ok_or_else(malformed)?;
    if url != format!("{issue_link}#issuecomment-{id}") {
        return Err(inconsistent());
    }
    if !crate::reads_rest::web_link(url) {
        return Err(malformed());
    }
    Ok((id, url.to_string()))
}

/// A comment as its read answers it (bw.rs:412-421).
struct Held {
    /// The issue it is on.
    no: u64,
    /// That issue's link.
    issue_link: String,
    /// Its author's account id and type.
    author: (Option<u64>, Option<String>),
    body: String,
    link: String,
    /// Its revision: the sum of its body, as both comment reads give it
    /// (`reads_rest::text_sum`, in-tree bw.rs:305-309).
    revision: String,
}

/// The comment `n` of an answer (bw.rs:427-484, `held` and
/// `comment_issue`). An answer that does not parse is
/// `Unread(Malformed)`; another comment, or one whose links name another
/// repository, `Unread(Inconsistent)`; one on a pull request `NotFound`.
fn held(body: &[u8], n: u64) -> Did<Held> {
    let v: Value = serde_json::from_slice(body).map_err(|_| malformed())?;
    if v.get("id").and_then(Value::as_u64) != Some(n) {
        return Err(match v.get("id") {
            Some(Value::Number(_)) => inconsistent(),
            _ => malformed(),
        });
    }
    let url = v
        .get("html_url")
        .and_then(Value::as_str)
        .ok_or_else(malformed)?;
    let text = match v.get("body") {
        None | Some(Value::Null) => String::new(),
        Some(Value::String(s)) => s.clone(),
        Some(_) => return Err(malformed()),
    };
    let head = url
        .strip_suffix(&format!("#issuecomment-{n}"))
        .ok_or_else(inconsistent)?;
    let (at, no) = head.rsplit_once('/').ok_or_else(inconsistent)?;
    let no = no
        .parse::<u64>()
        .ok()
        .filter(|n| *n > 0 && number(&n.to_string(), 20))
        .ok_or_else(inconsistent)?;
    let repo = at
        .strip_suffix("/pull")
        .or_else(|| at.strip_suffix("/issues"))
        .ok_or_else(inconsistent)?;
    let (owner, name) = repo
        .strip_prefix("https://github.com/")
        .and_then(|r| r.split_once('/'))
        .filter(|(o, r)| segment(o) && segment(r))
        .ok_or_else(inconsistent)?;
    if let Some(api) = v.get("url") {
        let want = format!("https://api.github.com/repos/{owner}/{name}/issues/comments/{n}");
        if api.as_str() != Some(want.as_str()) {
            return Err(inconsistent());
        }
    }
    if at.ends_with("/pull") {
        return Err(Outcome::NotFound);
    }
    if !crate::reads_rest::web_link(url) {
        return Err(malformed());
    }
    let user = v.get("user");
    Ok(Held {
        no,
        issue_link: head.to_string(),
        author: (
            user.and_then(|u| u.get("id")).and_then(Value::as_u64),
            user.and_then(|u| u.get("type"))
                .and_then(Value::as_str)
                .map(str::to_string),
        ),
        revision: crate::reads_rest::text_sum(&text),
        body: text,
        link: url.to_string(),
    })
}

/// A call of one read with the caller's words `arguments`.
fn call(arguments: Vec<(String, String)>) -> Call {
    Call {
        arguments,
        query: Vec::new(),
        variables: Vec::new(),
        body: None,
        trigger: None,
    }
}

/// A blueprint's number as the route takes it, or `Refused(Invalid)`
/// with nothing sent.
fn number_of(no: &str) -> Did<u64> {
    if !number(no, 10) {
        return Err(Outcome::Refused(Refusal::Invalid));
    }
    no.parse().map_err(|_| Outcome::Refused(Refusal::Invalid))
}

/// `Refused(Invalid)` when a text holds our marker syntax (bw.rs:314-320,
/// `unmarked`).
fn unmarked(texts: &[&str]) -> Did<()> {
    if texts.iter().any(|t| foreign_text(t)) {
        Err(Outcome::Refused(Refusal::Invalid))
    } else {
        Ok(())
    }
}

/// The issue `no` read before a write, with its revision
/// (bw.rs:262-272, `read_before`): a failure of the read is its outcome
/// with nothing sent; an answer of another issue is
/// `Unread(Inconsistent)`; one with no title `Unread(Malformed)`.
fn read_before<T: Transport>(w: &mut Writer<'_, T>, no: u64) -> Did<(Issue, String)> {
    let issue = w
        .read(
            "issues.get",
            &call(vec![("number".into(), no.to_string())]),
            |_, _, b: &[u8]| read_issue(b),
        )
        .map_err(unsent)?;
    if issue.no != no {
        return Err(inconsistent());
    }
    let at = issue.revision().ok_or_else(malformed)?;
    Ok((issue, at))
}

// ------------------------------------------------------- the writes

/// `blueprint_writes.open-blueprint`: the blueprint `new` opened, one
/// POST of its title and body (bw.rs:28-42). A body given as its sum is
/// `Refused(Invalid)`, markers `Refused(Unsupported)`, and a marked title
/// or body `Refused(Invalid)`, each with nothing sent. The answer is
/// held to its own repository: a link of another is
/// `Unread(Inconsistent)`. One that may have landed stays `sent: Maybe`:
/// no read of this method can find it.
pub fn open_blueprint<T: Transport>(
    w: &mut Writer<'_, T>,
    new: &wit_site::NewBlueprint,
) -> Did<wit_site::PostedBlueprintNo> {
    let wit_out::Body::Text(body) = &new.body else {
        return Err(Outcome::Refused(Refusal::Invalid));
    };
    if !new.markers.is_empty() {
        return writes_rest::unsupported();
    }
    unmarked(&[&new.title, body])?;
    let write = Write {
        operation: "issues.create",
        arguments: Vec::new(),
        body: Some(vec![
            ("title", Field::Given(new.title.clone())),
            ("body", Field::Given(body.clone())),
        ]),
        trigger: None,
        taken: None,
    };
    let issue = w.send(&write, |_, _, b: &[u8]| read_issue(b))?;
    Ok(wit_site::PostedBlueprintNo {
        id: issue.no.to_string(),
        link: issue.link,
    })
}

/// `blueprint_writes.comment`: a comment of `body` on the blueprint
/// `no` (bw.rs:120-135): the issue read first, then one POST of the
/// body. Markers are `Refused(Unsupported)` and a marked body
/// `Refused(Invalid)`, with nothing sent. One that may have landed is
/// settled by one read of the issue: still as the first read found it,
/// its update time and its count of comments, it was not sent; else it
/// stays `sent: Maybe`.
pub fn comment<T: Transport>(
    w: &mut Writer<'_, T>,
    no: &wit_site::BlueprintNo,
    body: &str,
    markers: &[wit_site::Marker],
) -> Did<wit_site::PostedCommentId> {
    if !markers.is_empty() {
        return writes_rest::unsupported();
    }
    unmarked(&[body])?;
    let n = number_of(no)?;
    let (now, _) = read_before(w, n)?;
    let write = Write {
        operation: "issues.comment",
        arguments: vec![("no".into(), n.to_string())],
        body: Some(vec![("body", Field::Given(body.to_string()))]),
        trigger: None,
        taken: None,
    };
    let link = now.link.clone();
    let stood = (now.updated.clone(), now.comments);
    let (id, link) = w.send_settled(
        &write,
        |_, _, b: &[u8]| read_comment(b, &link),
        |s| {
            let again = s.read(
                "issues.get",
                &call(vec![("number".into(), n.to_string())]),
                |_, _, b: &[u8]| read_issue(b),
            );
            match again {
                Ok(i)
                    if i.no == n
                        && stood.0.is_some()
                        && i.updated == stood.0
                        && i.comments == stood.1 =>
                {
                    Settled::NotSent
                }
                _ => Settled::Unknown,
            }
        },
    )?;
    Ok(wit_site::PostedCommentId {
        id: id.to_string(),
        link,
    })
}

/// `blueprint_writes.edit`: the blueprint `no`'s title and body edited
/// where it still stands at `since` (bw.rs:52-114). Every marker edit is
/// `Refused(Unsupported)`, and a marked title, or a body that holds
/// marker syntax but other items' markers whole
/// (`markers_edit::guard_text_of`), `Refused(Invalid)`, with nothing
/// sent. The issue is read; at another revision it is
/// `Conflict(Changed)` with no PATCH. A new body keeps the markers the
/// stored body holds where they stood, as the port says ("Markers not
/// named in `markers` are kept"): the body `markers_edit::edit_text`
/// makes, which refuses another item's marker the stored body does not
/// hold as `Refused(Invalid)`, and a stored body with marker syntax the
/// edit could not give back as `Refused(Unsupported)`, each after the
/// read and with no PATCH; nothing
/// given, or what leaves the revision as it is (a body that differs only
/// by its carriage returns), sends nothing. One PATCH of what is given;
/// one that may have landed is settled by one read: at the revision
/// sent, where that revision differs from the one before the edit, it is
/// done — a title-alone edit never changes the body, so the moved
/// revision decides it alone; and as done, where the two revisions are
/// equal (the lone carriage return), a read-back body of the sent bytes
/// the site kept its own line ends with (turned into a line feed, or
/// shed); still at `since` it was not sent, else `sent: Maybe`.
pub fn edit<T: Transport>(
    w: &mut Writer<'_, T>,
    no: &wit_site::BlueprintNo,
    title: Option<&str>,
    body: Option<&str>,
    markers: &wit_site::MarkerEdit,
    since: &wit_site::Revision,
) -> Did<wit_site::WebLink> {
    if !markers.set.is_empty() || !markers.drop.is_empty() {
        return writes_rest::unsupported();
    }
    let given: Vec<&str> = title.into_iter().collect();
    unmarked(&given)?;
    let n = number_of(no)?;
    // The body the read gives keeps another item's marker as text, and
    // the edit takes it back: the port's `Blueprint.body` is "without
    // our markers: they are in `markers`", and another item's marker is
    // no marker of this blueprint, so it is not in `markers` and stays
    // the blueprint's text (`reads_rest::read_markers_of`, the factory's
    // `markers::read(body, Some(item))`). Every other marker syntax in
    // the new body is refused here, before the read.
    if let Some(b) = body {
        markers_edit::guard_text_of(b, n)?;
    }
    let (now, at) = read_before(w, n)?;
    if at != *since {
        return Err(Outcome::Conflict(Lost::Changed));
    }
    // The stored body's markers kept where they stood, and each other
    // item's marker the new body holds one the stored body holds.
    let edited = match body {
        Some(b) => markers_edit::edit_text(&now.body, b, n)?,
        None => None,
    };
    let mut fields = Vec::new();
    if let Some(t) = title {
        fields.push(("title", Field::Given(t.to_string())));
    }
    if let Some((_, field)) = &edited {
        fields.push(("body", field.clone()));
    }
    if fields.is_empty() {
        return Ok(now.link);
    }
    let write = Write {
        operation: "issues.update",
        arguments: vec![("no".into(), n.to_string())],
        body: Some(fields),
        trigger: None,
        taken: None,
    };
    let final_title = title.unwrap_or(now.title.as_deref().unwrap_or_default());
    let final_body = edited
        .as_ref()
        .map_or(now.body.as_str(), |(b, _)| b.as_str());
    let sent = revision_of(final_title, final_body);
    // What the bytes say is the change: a title and a body that equal
    // the blueprint's once every CRLF is made an LF are no change,
    // nothing is sent, and no settle can take an unchanged issue for the
    // edit landed. A carriage return standing alone in the body is a
    // byte of the text, not a line end the site keeps: such an edit
    // leaves the revision as it was and must still go, so the revision
    // decides nothing here.
    let title_kept =
        markers_edit::kept_after_crlf(final_title, now.title.as_deref().unwrap_or_default());
    if title_kept && markers_edit::kept_after_crlf(final_body, &now.body) {
        return Ok(now.link);
    }
    let final_body = final_body.to_string();
    w.send_settled(
        &write,
        |_, _, b: &[u8]| {
            let edited = read_issue(b)?;
            if edited.no != n || edited.link != now.link {
                return Err(inconsistent());
            }
            Ok(edited.link)
        },
        |s| {
            let again = s.read(
                "issues.get",
                &call(vec![("number".into(), n.to_string())]),
                |_, _, b: &[u8]| read_issue(b),
            );
            match again {
                // Done is the revision the edit was to leave, where
                // that revision differs from the one before the edit: a
                // title-alone edit never changes the body, so the moved
                // revision decides it done on its own. Where the two
                // revisions are equal, which is the lone carriage
                // return, the site's keeping decides: read-back bytes
                // standing for the sent ones, the line end turned into
                // a line feed or shed, have landed the edit too.
                Ok(i) if i.no == n && i.revision().as_ref() == Some(&sent) && sent != at => {
                    Settled::Done(i.link)
                }
                Ok(i)
                    if i.no == n && markers_edit::kept_as_sent(&i.body, &final_body, &now.body) =>
                {
                    Settled::Done(i.link)
                }
                Ok(i) if i.no == n && i.revision().as_ref() == Some(&at) => Settled::NotSent,
                _ => Settled::Unknown,
            }
        },
    )
}

/// The one switch of `blueprint_writes.edit-comment`: `true`, as in
/// this release, serves it as [`edit_comment_switched`] says; `false`
/// answers `Refused(Unsupported)` with no request, and
/// tests/replay/NOT_SERVED.md names it (a law holds the two together).
/// It is on since tehas-app/tehas-plugin-github#57 served the read of a
/// comment's editor: an edited comment reads whole, so a served edit
/// leaves neither its own comment nor its blueprint's comment page
/// unreadable.
pub const EDIT_COMMENT_SERVED: bool = true;

/// `blueprint_writes.edit-comment`, as the one switch
/// [`EDIT_COMMENT_SERVED`] sets it.
pub fn edit_comment<T: Transport>(
    w: &mut Writer<'_, T>,
    id: &wit_site::CommentId,
    body: &str,
    markers: &wit_site::MarkerEdit,
    since: &wit_site::Revision,
) -> Did<wit_site::WebLink> {
    edit_comment_switched(EDIT_COMMENT_SERVED, w, id, body, markers, since)
}

/// `blueprint_writes.edit-comment`: the comment `id`'s body edited, its
/// markers set and dropped by `markers`, where it still stands at
/// `since`. Served (`served`), it is [`edit_comment_as`]'s path with the
/// author held to an App account, an account id of the type `Bot`, since
/// no word of the call gives the factory's own id: through a handle of
/// any actor but `ours` it is `Forbidden` with nothing sent, and a
/// comment whose author is missing or is no App account is `Forbidden`
/// after the read, with no PATCH. Not served, it is
/// `Refused(Unsupported)` with no request.
pub fn edit_comment_switched<T: Transport>(
    served: bool,
    w: &mut Writer<'_, T>,
    id: &wit_site::CommentId,
    body: &str,
    markers: &wit_site::MarkerEdit,
    since: &wit_site::Revision,
) -> Did<wit_site::WebLink> {
    if !served {
        return writes_rest::unsupported();
    }
    let held_by_host = |author: &(Option<u64>, Option<String>)| {
        author.0.is_some() && author.1.as_deref() == Some("Bot")
    };
    edit_comment_by(w, held_by_host, id, body, markers, since)
}

/// [`edit_comment`] through a handle that knows the factory's account
/// id `ours` (bw.rs:178-231):
///
/// - a marker set that cannot be written, or a body that holds our
///   marker syntax, is `Refused(Invalid)`; a project's own marker set is
///   `Refused(Unsupported)`; a handle of any actor but
///   `ours` is `Forbidden`; an id that is no comment's number is
///   `NotFound`; each with no request;
/// - the comment is read: one another account wrote, or whose author is
///   missing, is `Forbidden`; one whose body's sum is no longer
///   `since`, the revision both comment reads give, is
///   `Conflict(Changed)`; one that would not change is its link; each
///   with no PATCH;
/// - one PATCH of the body [`edit_body`] makes; a comment gone by then is
///   `Conflict(Gone)`; one that may have landed is settled by one read:
///   the body sent read back is done, the comment still at `since` was
///   not sent, else `sent: Maybe`.
pub fn edit_comment_as<T: Transport>(
    w: &mut Writer<'_, T>,
    ours: Option<u64>,
    id: &wit_site::CommentId,
    body: &str,
    markers: &wit_site::MarkerEdit,
    since: &wit_site::Revision,
) -> Did<wit_site::WebLink> {
    let is_ours = |author: &(Option<u64>, Option<String>)| {
        ours.is_some_and(|o| author.0 == Some(o)) && author.1.as_deref() == Some("Bot")
    };
    edit_comment_by(w, is_ours, id, body, markers, since)
}

/// The comment edit's one path, its author held by `is_ours`: the
/// guards, the handle's actor, the one read, the one render, the one
/// PATCH and its one settle read.
fn edit_comment_by<T: Transport>(
    w: &mut Writer<'_, T>,
    is_ours: impl Fn(&(Option<u64>, Option<String>)) -> bool,
    id: &wit_site::CommentId,
    body: &str,
    markers: &wit_site::MarkerEdit,
    since: &wit_site::Revision,
) -> Did<wit_site::WebLink> {
    markers_edit::guard_edit(Some(body), markers)?;
    if !matches!(w.by(), Some(wit_site::Actor::Ours(_))) {
        return Err(Outcome::Forbidden);
    }
    let n: u64 = match number(id, 20) {
        true => id.parse().map_err(|_| Outcome::NotFound)?,
        false => return Err(Outcome::NotFound),
    };
    let ask = || call(vec![("id".into(), n.to_string())]);
    let now = w
        .read("comments.get", &ask(), |_, _, b: &[u8]| held(b, n))
        .map_err(unsent)?;
    if !is_ours(&now.author) {
        return Err(Outcome::Forbidden);
    }
    if now.revision != *since {
        return Err(Outcome::Conflict(Lost::Changed));
    }
    let Some((sent, field)) = markers_edit::edit_body(&now.body, Some(body), markers, now.no)?
    else {
        return Ok(now.link);
    };
    let write = Write {
        operation: "comments.update",
        arguments: vec![("id".into(), n.to_string())],
        body: Some(vec![("body", field)]),
        trigger: None,
        taken: None,
    };
    let issue_link = now.issue_link.clone();
    let got = w.send_settled(
        &write,
        |_, _, b: &[u8]| {
            let (edited, link) = read_comment(b, &issue_link)?;
            if edited != n {
                return Err(inconsistent());
            }
            Ok(link)
        },
        |s| match s.read("comments.get", &ask(), |_, _, b: &[u8]| held(b, n)) {
            Ok(again) if again.body == sent => Settled::Done(again.link),
            Ok(again) if again.revision == *since => Settled::NotSent,
            _ => Settled::Unknown,
        },
    );
    match got {
        Err(Outcome::NotFound) => Err(Outcome::Conflict(Lost::Gone)),
        other => other,
    }
}
