//! The tickets realm's writes (tehas-app/tehas-plugin-github#56): a
//! ticket closed, a note on it, and its title or text edited. Each
//! method is one function here, called by the export with a [`Writer`]
//! that holds the call's words; every write leaves through it.
//!
//! The rules are the in-tree adapter's (the factory's
//! console/github/src/port/writes.rs, `close_at`, `note` and `edit`,
//! 135 to 273) and its markers' (console/github/src/markers.rs, `write`,
//! `edit`, `render` and `foreign_text`), every marker byte rendered from
//! the call's typed markers:
//!
//! - A close reads the issue first: a closed one is done with nothing
//!   sent and answers its `closed_at`; an open one is one `PATCH` of
//!   `issues.update`, its state and the reason GitHub keeps.
//! - A note reads the issue first, then one `POST` of `issues.comment`,
//!   its body the call's text and the bytes [`render`] makes of the
//!   call's typed markers, laid out as [`written`] says. It answers the
//!   comment's REST id and its `#issuecomment` link.
//! - An edit reads the issue first and holds it to `since`, then one
//!   `PATCH` of what changes. Its body is re-rendered, never copied:
//!   the stored body is parsed into its typed layout, its text, each
//!   marker typed on its own lines and each line end as the reader reads
//!   it, LF, CRLF or a lone CR; the text and markers are changed as the
//!   call says, and the body is rendered again from the layout, byte
//!   equal to in-tree's ([`edited`]). A stored
//!   body that does not render back to its own bytes does not parse,
//!   and is `Refused(Invalid)` with nothing sent. The item's own text and
//!   markers go back only as kept pieces of the issue they were read
//!   from, so a marker edit without text keeps them.
//! - A text of the call that holds marker syntax, a title, a note's
//!   body, a block's note, is `Refused(Invalid)` before any request
//!   ([`foreign_text`]).
//! - A step applies its parts in the order the world gives: the note
//!   when it has text or markers, each mark taken off, each put on, the
//!   close; the first part that fails stops it, and the step says how
//!   far it got and why. The most writes the method entry names is held
//!   before the first send: a step that would ask past it answers its
//!   refusal with nothing sent, and a cap that trips only after a write
//!   has gone stops the step at a write that may have landed, never at
//!   the refusal of one that sent nothing.
//! - A ticket filed is one `POST` of `issues.create`: its text and
//!   markers as `markers_edit::written_field` lays them, its marks as
//!   the labels GitHub spells them, its type and its milestone as the
//!   call gives them; its answer's number and link make its key.
//! - A ticket's kind is GitHub's issue type, set by its name through the
//!   module's own naming ([`kind_field`]) or taken off with null: one
//!   `PATCH` of the issue whose answer must name the type asked
//!   ([`set_kind`]).
//! - A ticket's target is its milestone, set by its number or taken off
//!   with null. The issue's milestone is read first, so the target it
//!   has already is done with nothing sent; one `PATCH` follows whose
//!   answer must name the milestone asked, and a set that may have
//!   landed is settled by that read again, never sent twice
//!   ([`set_target`]).
//! - A ticket's assignee is one account named by its id, read first:
//!   only a person is assignable, a bot and an organisation answer
//!   `Refused(Invalid)` with nothing sent; one `POST` of the issue's
//!   assignees carries the login that read answered, and the answer must
//!   list the account asked, never done on status alone ([`assign`]).
//! - A ticket made to wait reads both issues first, their `id` figures
//!   and each one's list of what it waits on: a change is
//!   `Refused(Unsupported)` (GitHub's issues wait on issues alone), a
//!   ticket waiting on itself is `Refused(Cycle)`; a wait already there
//!   is done with nothing sent and a wait that would close a loop at
//!   any remove is `Refused(Cycle)`; one `POST` of the issue's
//!   blocked-by list then carries the figure the other issue's read
//!   answered its `id` by, and its answer must be one of the two
//!   ([`wait_on`]).
//! - A part added to a ticket reads the child's parent first: a ticket
//!   that is the parent asked is done with nothing sent, and any other
//!   parent, or a pull request standing as one, is `Refused(Invalid)`,
//!   never moved; a child with no parent is one `POST` of the parent's
//!   sub-issues carrying the figure the child's own read answered its
//!   `id` by ([`add_part`]). A ticket asked to be its own part is
//!   `Refused(Cycle)`.
//! - A target made is one `POST` of the milestones of the repository,
//!   its title and its due date, the date sent as noon UTC of the day
//!   asked; once the answer names a number, the target stands and its
//!   id is the answer ([`new_target`]). A target changed is one `PATCH`
//!   of that milestone alone, only what is asked, whose answer must
//!   show it ([`edit_target`]).
//! - A write that may have landed is settled by one read and never sent
//!   again: the issue for a close and an edit, the issue's notes at the
//!   place the read before counted for a note.
//!
//! The marker reading is the crate's one reader, `reads_rest`'s; the
//! rendering is the factory's `table::marker_text` over the rows of
//! host/markers.tsv.

use serde_json::Value;
use tehas_ports::{Lost, Outcome, Passing, Refusal, Sent, Unread};

use crate::bindings::exports::tehas::adapter::site as wit_site;
use crate::bindings::tehas::adapter::outcome as wit_out;
use crate::markers_edit;
use crate::reads_graphql::revision_of;
use crate::reads_identity::{id_of, read_user, Holder};
use crate::reads_rest::epoch;
use crate::routes::{self, Call};
use crate::transport::Transport;
use crate::writes_marks::{mark, unmark};
use crate::writes_rest::{self, unsent, Did, Field, Settled, Settler, Write, Writer};

/// The read of one issue: before every write, and the settle of a close
/// and an edit.
const ISSUE: &str = "issues.get";
/// The write of an issue's state, title and body.
const UPDATE: &str = "issues.update";
/// The write of a comment on an issue.
const COMMENT: &str = "issues.comment";
/// The write of a new issue: the filing of a ticket.
const CREATE: &str = "issues.create";
/// The write of a milestone made: a target's home.
const MADE: &str = "milestones.create";
/// The write of one milestone by its number.
const CHANGED: &str = "milestones.update";
/// The read of one account by its id, before an assign.
const ACCOUNT: &str = "identity.user_by_id";
/// The write of an issue's assignees.
const ASSIGNEES: &str = "issues.assignees";
/// The read of an issue's parent, before a part is added.
const PARENT: &str = "issues.parent";
/// The write of a new part under an issue.
const SUB_ISSUES: &str = "issues.sub_issues";
/// The read of what an issue waits on, before a wait is begun.
const BLOCKED_BY: &str = "issues.blocked_by";
/// The write that begins a wait: a blocked-by link of the issue.
const WAIT: &str = "issues.wait";
/// The write that takes a wait off: the remove of the waiting list,
/// its path carrying the figure the seam's fold binds to the other
/// issue's reading.
const UNWAIT: &str = "issues.unwait";
/// The read of an issue's notes, the settle of a note.
const NOTES: &str = "tickets.notes";
/// The notes the settle of a note reads on one page.
const PAGE: u64 = 100;
/// What an issue waits on, asked a page at a time: GitHub's most.
const WAIT_PAGE: u64 = 100;
/// The most pages of one issue's waits one read walks.
const WAIT_PAGES_MAX: usize = 10;
/// How many issues the walk past a wait's removes goes: the waits of
/// more issues than this are `Unread(Cut)` (the industry walks one
/// page at a time and cuts past it, link_writes.rs:438).
const WALKED: usize = 100;

// ------------------------------------------------------------- the writes

/// `ticket_writes.close`: the ticket `key` closed for `reason`.
pub fn close<T: Transport>(
    w: &mut Writer<'_, T>,
    key: &wit_site::TicketKey,
    reason: &wit_site::CloseReason,
) -> Did<()> {
    close_at(w, key, reason).map(|_| ())
}

/// `ticket_writes.close-at`: the ticket `key` closed for `reason`, with
/// the time the site gives the close, when it gives one. The issue read,
/// then one `PATCH` of its state and the reason GitHub keeps; a closed
/// issue is done with nothing sent and keeps the reason it has
/// (writes.rs:145-166).
pub fn close_at<T: Transport>(
    w: &mut Writer<'_, T>,
    key: &wit_site::TicketKey,
    reason: &wit_site::CloseReason,
) -> Did<Option<wit_site::At>> {
    let number = ticket_number(key)?;
    let now = read_first(w, &number)?;
    if now.state()? == "closed" {
        return Ok(now.closed_at);
    }
    let why = match reason {
        wit_site::CloseReason::Done => "completed",
        wit_site::CloseReason::NotPlanned => "not_planned",
        wit_site::CloseReason::Duplicate(_) => "duplicate",
    };
    let write = Write {
        operation: UPDATE,
        arguments: bound(&number),
        body: Some(vec![
            ("state", Field::Word("closed")),
            ("state_reason", Field::Word(why)),
        ]),
        trigger: None,
        taken: None,
    };
    let read = |_: u16, _: &[(String, String)], body: &[u8]| {
        let issue = issue_of(body, &number)?;
        match issue.state()? {
            "closed" => Ok(issue.closed_at),
            _ => Err(Outcome::Unread(Unread::Inconsistent)),
        }
    };
    let settle = |s: &mut Settler<'_, T>| match s
        .read(ISSUE, &issue_call(&number), |_, _, b| issue_of(b, &number))
    {
        Ok(again) if again.state == Some("closed") => Settled::Done(again.closed_at),
        Ok(again) if again.state == Some("open") => Settled::NotSent,
        _ => Settled::Unknown,
    };
    w.send_settled(&write, read, settle)
}

/// `ticket_writes.note`: a note of `body` with `markers` on the ticket
/// `key`. Its body is [`written`], refused before any request; then the
/// issue read, then one `POST` (writes.rs:175-184). A note that may have
/// landed is settled by one read of the issue's notes at the place the
/// read before counted: the note there with the bytes sent, written by an
/// App account ([`writes_rest::by_an_app`]), is done; anything else, a
/// person's comment of the same bytes among it, stays `sent: Maybe`.
pub fn note<T: Transport>(
    w: &mut Writer<'_, T>,
    key: &wit_site::TicketKey,
    body: &str,
    markers: &[wit_site::Marker],
) -> Did<wit_site::PostedCommentId> {
    let number = ticket_number(key)?;
    let item = item_of(&number)?;
    let (sent, field) = markers_edit::written_field(body, markers, item)?;
    let now = read_first(w, &number)?;
    let write = Write {
        operation: COMMENT,
        arguments: bound(&number),
        body: Some(vec![("body", field)]),
        trigger: None,
        taken: None,
    };
    let read = |_: u16, _: &[(String, String)], b: &[u8]| {
        let v: Value = serde_json::from_slice(b).map_err(|_| malformed())?;
        comment_of(&v, &number)
    };
    let settle = |s: &mut Settler<'_, T>| {
        let Some(count) = now.comments else {
            return Settled::Unknown;
        };
        let call = Call {
            arguments: arguments(&number),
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
                    if c.get("body").and_then(Value::as_str) == Some(sent.as_str())
                        && writes_rest::by_an_app(c) =>
                {
                    comment_of(c, &number).map(Some)
                }
                _ => Ok(None),
            }
        });
        match found {
            Ok(Some(posted)) => Settled::Done(posted),
            _ => Settled::Unknown,
        }
    };
    w.send_settled(&write, read, settle)
}

/// `ticket_writes.edit`: the ticket `key`'s title and text edited, its
/// markers set and dropped by `markers`, where it still stands at
/// `since` (writes.rs:208-273). The guards refuse before any request.
/// The issue read and held to `since`; then one `PATCH` of what
/// changes, its body [`edited`]; nothing that would not change is sent,
/// nor what would leave the revision at `since` (a body that differs
/// only by its carriage returns).
/// A marker edit without text keeps the item's own text through the
/// same render (the cycle's last attempt).
/// A `PATCH` that may have landed is settled by one read: at the
/// revision of what was sent, where that revision differs from the one
/// before the edit, it is done — a title-alone edit never changes the
/// body, so the moved revision decides it alone; and as done, where the
/// two revisions are equal (the lone carriage return), a read-back body
/// of the sent bytes the site kept its own line ends with (turned into
/// a line feed, or shed); still at `since` it was not sent, else it
/// stays `sent: Maybe`.
pub fn edit<T: Transport>(
    w: &mut Writer<'_, T>,
    key: &wit_site::TicketKey,
    title: Option<&str>,
    text: Option<&str>,
    markers: &wit_site::MarkerEdit,
    since: &wit_site::Revision,
) -> Did<wit_site::WebLink> {
    let number = ticket_number(key)?;
    let item = item_of(&number)?;
    markers_edit::guard_edit(text, markers)?;
    if title.is_some_and(markers_edit::foreign_text) {
        return Err(invalid());
    }
    let changes_markers = !markers.set.is_empty() || !markers.drop.is_empty();
    let now = read_first(w, &number)?;
    match &now.revision {
        Some(r) if r == since => {}
        Some(_) => return Err(Outcome::Conflict(Lost::Changed)),
        None => return Err(malformed()),
    }
    let body = match text.is_some() || changes_markers {
        true => markers_edit::edit_body(&now.body, text, markers, item)?,
        false => None,
    };
    let title = title.filter(|t| Some(*t) != now.title.as_deref());
    let mut fields = Vec::new();
    if let Some(t) = title {
        fields.push(("title", Field::Given(t.to_string())));
    }
    let final_body = body
        .as_ref()
        .map_or_else(|| now.body.clone(), |(b, _)| b.clone());
    let sent = revision_of(
        title.or(now.title.as_deref()).unwrap_or_default(),
        body.as_ref().map_or(now.body.as_str(), |(b, _)| b.as_str()),
    );
    if let Some((_, field)) = body {
        fields.push(("body", field));
    }
    // What the bytes say is the change: a title and a body that equal
    // the issue's once every CRLF is made an LF are no change, nothing
    // is sent, and no settle can take an unchanged issue for the edit
    // landed. A carriage return standing alone in the body is a byte of
    // the text, not a line end the site keeps: such an edit leaves the
    // revision as it was and must still go, so the revision decides
    // nothing here.
    let title_kept = title
        .is_none_or(|t| markers_edit::kept_after_crlf(t, now.title.as_deref().unwrap_or_default()));
    if fields.is_empty() || (title_kept && markers_edit::kept_after_crlf(&final_body, &now.body)) {
        return Ok(now.link);
    }
    let write = Write {
        operation: UPDATE,
        arguments: bound(&number),
        body: Some(fields),
        trigger: None,
        taken: None,
    };
    let read = |_: u16, _: &[(String, String)], b: &[u8]| issue_of(b, &number).map(|i| i.link);
    // Done is the revision the edit was to leave, where that revision
    // differs from the one before the edit: a title-alone edit never
    // changes the body, so the moved revision decides it done on its
    // own. Where the two revisions are equal, which is the lone
    // carriage return, the site's keeping decides: read-back bytes
    // standing for the sent ones, the line end turned into a line feed
    // or shed, have landed the edit too.
    let settle = |s: &mut Settler<'_, T>| match s
        .read(ISSUE, &issue_call(&number), |_, _, b| issue_of(b, &number))
    {
        Ok(again) if again.revision.as_ref() == Some(&sent) && sent != *since => {
            Settled::Done(again.link)
        }
        Ok(again) if markers_edit::kept_as_sent(&again.body, &final_body, &now.body) => {
            Settled::Done(again.link)
        }
        Ok(again) if again.revision.as_ref() == Some(since) => Settled::NotSent,
        _ => Settled::Unknown,
    };
    w.send_settled(&write, read, settle)
}

/// How far a step got: the parts applied, in order, the part that
/// stopped it with the outcome it met, and the note's answer when its
/// part was done.
pub type Applied = (
    Vec<wit_site::StepPart>,
    Option<(wit_site::StepPart, Outcome)>,
    Option<wit_site::PostedCommentId>,
);

/// `ticket_writes.apply`: the step `step` applied to the ticket `key`,
/// its parts in the order the world gives: the note when it has text or
/// markers, each mark taken off, each put on, the close; the first part
/// that fails stops the step, and the answer names the parts done, the
/// part that stopped it and why, and the note's answer when its part was
/// done (the industry's `apply`, crates/github-client/src/ports/
/// ticket_writes.rs:695-770). The most writes `most`, what the method's
/// entry of the methods map names, is held before the first request: a
/// step that would ask past it answers its refusal with nothing sent and
/// nothing done. A part refused on the cap after a write has already
/// gone on this call stops the step at [`stop`], as a write that may
/// have landed.
pub fn apply<T: Transport>(
    w: &mut Writer<'_, T>,
    key: &wit_site::TicketKey,
    step: &wit_site::Step,
    most: u32,
) -> Did<Applied> {
    let has_note = step.note.is_some() || !step.markers.is_empty();
    let planned = u32::try_from(
        usize::from(has_note)
            + step.unmark.len()
            + step.mark.len()
            + usize::from(step.close.is_some()),
    )
    .unwrap_or(u32::MAX);
    if planned > most {
        // The count the entry carries, held before the first send: the
        // whole step is refused, nothing of it goes.
        return Err(Outcome::Refused(Refusal::Unsupported));
    }
    let mut done: Vec<wit_site::StepPart> = Vec::new();
    let mut posted = None;
    if has_note {
        let text = step.note.clone().unwrap_or_default();
        match note(w, key, &text, &step.markers) {
            Ok(p) => {
                posted = Some(p);
                done.push(wit_site::StepPart::Note);
            }
            Err(o) => return Ok((done, Some((wit_site::StepPart::Note, stop(w, o))), None)),
        }
    }
    let parts = step
        .unmark
        .iter()
        .map(|m| wit_site::StepPart::Unmark(m.clone()))
        .chain(
            step.mark
                .iter()
                .map(|m| wit_site::StepPart::Mark(m.clone())),
        )
        .chain(step.close.iter().map(|_| wit_site::StepPart::Close));
    for part in parts {
        let met = match &part {
            wit_site::StepPart::Unmark(m) => unmark(w, key, m),
            wit_site::StepPart::Mark(m) => mark(w, key, m),
            wit_site::StepPart::Close => close(
                w,
                key,
                step.close.as_ref().unwrap_or(&wit_site::CloseReason::Done),
            ),
            // The note was written above.
            wit_site::StepPart::Note => Ok(()),
        };
        if let Err(o) = met {
            return Ok((done, Some((part, stop(w, o))), posted));
        }
        done.push(part);
    }
    Ok((done, None, posted))
}

/// The outcome that stops a step at a part: a refusal of the cap met
/// after this call has already sent a write names a write that may have
/// landed, never the refusal of a write that sent nothing; any other
/// failure is the part's answer as it is.
fn stop<T: Transport>(w: &Writer<'_, T>, o: Outcome) -> Outcome {
    match o {
        Outcome::Refused(Refusal::Unsupported) if w.asked() > 0 => Outcome::Unavailable {
            why: Passing::Unreachable,
            sent: Sent::Maybe,
        },
        other => other,
    }
}

/// `ticket_writes.file`: the ticket `new` filed, its text and markers as
/// [`markers_edit::written_field`] writes them, its marks as labels, its
/// type and its target, in one `POST` (the industry's `file_ticket`,
/// crates/github-client/src/ports/edit_writes.rs:249-301). Before any
/// request: a summed text, an empty title, a mark no label is and a kind
/// this copy does not know are `Refused(Invalid)`; a target that is no
/// milestone's number `NotFound`; an urgent priority and a parent
/// `Refused(Unsupported)`, since GitHub files an issue with neither and
/// this adapter writes no priority, and a part linked by a second write
/// would leave a filed ticket without its parent when that write fails.
/// The one `POST` sent once; one that may have landed stays
/// `sent: Maybe`: no read of this method can find it. Once GitHub
/// answers the new issue's number and its link is that issue's, the
/// ticket stands and its key is the answer, whatever else the answer
/// holds: a caller told otherwise might file it again. The marks, the
/// target and the type are asked, not promised; what the answer does not
/// show as asked is told no report, this port has no surface for one: a
/// caller that needs them reads the ticket back or ensures them.
pub fn file<T: Transport>(
    w: &mut Writer<'_, T>,
    new: &wit_site::NewTicket,
) -> Did<wit_site::PostedTicketKey> {
    let wit_out::Body::Text(text) = &new.text else {
        return Err(invalid());
    };
    if new.title.trim().is_empty() {
        return Err(invalid());
    }
    if new.priority != wit_out::Priority::Normal || new.parent.is_some() {
        return writes_rest::unsupported();
    }
    let labels = new
        .marks
        .iter()
        .map(label_word)
        .collect::<Did<Vec<String>>>()?;
    let kind = new.kind.as_ref().map(kind_field).transpose()?;
    let target = new.target.as_deref().map(target_word).transpose()?;
    // The markers of a ticket not yet filed have no item to name: they
    // are held to the unnumbered item 0, where the in-tree adapter
    // writes them beside no item at all (a marker naming another
    // blueprint is refused here; the deviation is pinned by a law).
    let (_bytes, body) = markers_edit::written_field(text, &new.markers, 0)?;
    let mut fields = vec![("title", Field::Given(new.title.clone())), ("body", body)];
    if !labels.is_empty() {
        fields.push(("labels", Field::Givens(labels)));
    }
    if let Some(word) = target {
        fields.push(("milestone", Field::Given(word.to_string())));
    }
    if let Some(field) = kind {
        fields.push(("type", field));
    }
    let write = Write {
        operation: CREATE,
        arguments: Vec::new(),
        body: Some(fields),
        trigger: None,
        taken: None,
    };
    w.send(&write, |_, _, b| filed_of(b))
}

// --------------------------------------------------- kind and target

/// `ticket_writes.set-kind`: the kind of the ticket `key` set to `kind`,
/// or taken off with None (the industry's `kind_set`,
/// crates/github-client/src/ports/link_writes.rs:370-389). GitHub's
/// issue type, by its name through [`kind_field`] alone, or null: one
/// `PATCH` of the issue whose answer must name the type asked, a type
/// that is not the one asked being the ports' `Forbidden` (the
/// industry's `NOT_APPLIED`); an answer of another number is
/// `Unread(Inconsistent)`. A kind this copy does not know is
/// `Refused(Invalid)` before any request ([`kind_field`]).
pub fn set_kind<T: Transport>(
    w: &mut Writer<'_, T>,
    key: &wit_site::TicketKey,
    kind: Option<&wit_site::Kind>,
) -> Did<()> {
    let field = kind.map(kind_field).transpose()?.unwrap_or(Field::Null);
    let asked = match &field {
        Field::Word(word) => Some((*word).to_string()),
        Field::Given(word) => Some(word.clone()),
        _ => None,
    };
    let number = ticket_number(key)?;
    let write = Write {
        operation: UPDATE,
        arguments: bound(&number),
        body: Some(vec![("type", field)]),
        trigger: None,
        taken: None,
    };
    let read = |_: u16, _: &[(String, String)], b: &[u8]| {
        let v: Value = serde_json::from_slice(b).map_err(|_| malformed())?;
        held_answer(&v, &number)?;
        match (type_of(&v)?, asked.as_deref()) {
            (None, None) => Ok(()),
            (Some(t), Some(n)) if t.trim().eq_ignore_ascii_case(n.trim()) => Ok(()),
            _ => Err(Outcome::Forbidden),
        }
    };
    w.send(&write, read)
}

/// `ticket_writes.set-target`: the target of the ticket `key` set to
/// the milestone `target` names, or taken off with None (the industry's
/// `target_set`, crates/github-client/src/ports/link_writes.rs:593-623).
/// The issue's milestone is read first, so the target it has already is
/// done with nothing sent; then one `PATCH` of the issue with the
/// number, or null to take the target off, whose answer must name the
/// milestone asked, a milestone that is not the one asked being the
/// ports' `Forbidden`. An id that is no milestone's number is
/// `NotFound` with no request ([`target_word`]). A set that may have
/// landed is settled by one read of the issue again: done when its
/// milestone is the one asked, else it stays `sent: Maybe`, never sent
/// again.
pub fn set_target<T: Transport>(
    w: &mut Writer<'_, T>,
    key: &wit_site::TicketKey,
    target: Option<&wit_site::TargetId>,
) -> Did<()> {
    let asked = target
        .map(String::as_str)
        .map(target_word)
        .transpose()?
        .map(str::to_string);
    // The word the call gave is a milestone's number, held so by
    // [`target_word`]; the figures of the answer are held to it whole.
    let asked_no = asked.as_ref().and_then(|w| w.parse::<u64>().ok());
    let number = ticket_number(key)?;
    let now = read_first(w, &number)?;
    if now.milestone == asked_no {
        return Ok(());
    }
    let field = match &asked {
        Some(word) => Field::Given(word.clone()),
        None => Field::Null,
    };
    let write = Write {
        operation: UPDATE,
        arguments: bound(&number),
        body: Some(vec![("milestone", field)]),
        trigger: None,
        taken: None,
    };
    let read = |_: u16, _: &[(String, String)], b: &[u8]| {
        let v: Value = serde_json::from_slice(b).map_err(|_| malformed())?;
        held_answer(&v, &number)?;
        if milestone_of(&v)? == asked_no {
            Ok(())
        } else {
            Err(Outcome::Forbidden)
        }
    };
    let settle = |s: &mut Settler<'_, T>| match s
        .read(ISSUE, &issue_call(&number), |_, _, b| issue_of(b, &number))
    {
        Ok(again) if again.milestone == asked_no => Settled::Done(()),
        _ => Settled::Unknown,
    };
    w.send_settled(&write, read, settle)
}

/// `ticket_writes.new-target`: a milestone made, open, with its title
/// and due date, in one `POST` (the industry's `target_made`,
/// crates/github-client/src/ports/link_writes.rs:641-663). Its number
/// is the target's id. Once GitHub answers a number that reads, the
/// milestone stands and its id is the answer, whatever else the answer
/// holds: a caller told otherwise might make it again. What the answer
/// does not show as asked is told no report, this port has no surface
/// for one: the title and the due date are asked, not promised. A 2xx
/// with no number that reads is `Unread(Malformed)`; an empty title is
/// `Refused(Invalid)` with no request.
pub fn new_target<T: Transport>(
    w: &mut Writer<'_, T>,
    title: &str,
    due: Option<wit_site::At>,
) -> Did<wit_site::TargetId> {
    if title.trim().is_empty() {
        return Err(invalid());
    }
    let mut fields = vec![("title", Field::Given(title.to_string()))];
    if let Some(text) = due.map(due_text).transpose()? {
        fields.push(("due_on", Field::Given(text)));
    }
    let write = Write {
        operation: MADE,
        arguments: Vec::new(),
        body: Some(fields),
        trigger: None,
        taken: None,
    };
    w.send(&write, |_, _, b| made_of(b))
}

/// `ticket_writes.edit-target`: the milestone `id` changed as `edit`
/// says, one `PATCH` of that alone, whose answer must show it (the
/// industry's `target_changed`,
/// crates/github-client/src/ports/link_writes.rs:668-695). No read
/// first: the change is the same whatever the milestone was. A retitled
/// empty is `Refused(Invalid)`, an id that is no milestone's number
/// `NotFound`, both with no request; an answer of another number is
/// `Unread(Inconsistent)` and figures that are not the ones sent the
/// ports' `Forbidden`, the due date compared by its day alone
/// ([`same_day`]) and a title by its bytes but for the white space
/// around it ([`same_text`]).
pub fn edit_target<T: Transport>(
    w: &mut Writer<'_, T>,
    id: &wit_site::TargetId,
    edit: &wit_site::TargetEdit,
) -> Did<()> {
    let word = target_word(id)?;
    let (fields, ask_title, ask_state, ask_due) = match edit {
        wit_site::TargetEdit::Retitle(title) if title.trim().is_empty() => return Err(invalid()),
        wit_site::TargetEdit::Retitle(title) => (
            vec![("title", Field::Given(title.clone()))],
            Some(title.clone()),
            None,
            None,
        ),
        wit_site::TargetEdit::Due(due) => {
            let text = due.map(due_text).transpose()?;
            let field = match &text {
                Some(t) => Field::Given(t.clone()),
                None => Field::Null,
            };
            (vec![("due_on", field)], None, None, Some(text))
        }
        wit_site::TargetEdit::Close => (
            vec![("state", Field::Word("closed"))],
            None,
            Some("closed"),
            None,
        ),
        wit_site::TargetEdit::Reopen => (
            vec![("state", Field::Word("open"))],
            None,
            Some("open"),
            None,
        ),
    };
    let write = Write {
        operation: CHANGED,
        arguments: vec![("id".to_string(), word.to_string())],
        body: Some(fields),
        trigger: None,
        taken: None,
    };
    let read = |_: u16, _: &[(String, String)], b: &[u8]| {
        let v: Value = serde_json::from_slice(b).map_err(|_| malformed())?;
        let now = milestone_answer(&v)?;
        if now.number.to_string() != word {
            return Err(Outcome::Unread(Unread::Inconsistent));
        }
        let held = ask_title.is_none_or(|t| same_text(&now.title, &t))
            && ask_state.is_none_or(|s| now.state == s)
            && ask_due.is_none_or(|d| same_day(now.due_on.as_deref(), d.as_deref()));
        if held {
            Ok(())
        } else {
            Err(Outcome::Forbidden)
        }
    };
    w.send(&write, read)
}

/// `ticket_writes.assign`: the ticket `key` assigned to the one account
/// `who` names by its id (the factory's `assign`,
/// console/github/src/port/writes.rs:296-325). The account is read
/// first, and only a person is assignable: a bot and an organisation are
/// `Refused(Invalid)` with nothing sent, and an id that is no account id
/// is refused before any request ([`id_of`]). One `POST` of the issue's
/// assignees carries the login that read answered, as the seam's
/// [`Field::Login`], and the answer must list the account by the id
/// asked: a write never rests on its status alone.
pub fn assign<T: Transport>(
    w: &mut Writer<'_, T>,
    key: &wit_site::TicketKey,
    who: &str,
) -> Did<()> {
    let number = ticket_number(key)?;
    let id = id_of(who)?;
    let holder = w
        .read(ACCOUNT, &account_call(id), |_, _, b| {
            read_user(b, id).map_err(Outcome::Unread)
        })
        .map_err(unsent)?;
    let login = match holder {
        Holder::User(login) => login,
        Holder::Organisation | Holder::Bot => return Err(invalid()),
    };
    let write = Write {
        operation: ASSIGNEES,
        arguments: bound(&number),
        body: Some(vec![("assignees", Field::Login(login))]),
        trigger: None,
        taken: None,
    };
    let read = |_: u16, _: &[(String, String)], b: &[u8]| {
        let v: Value = serde_json::from_slice(b).map_err(|_| malformed())?;
        held_answer(&v, &number)?;
        let listed = v
            .get("assignees")
            .and_then(Value::as_array)
            .ok_or_else(malformed)?
            .iter()
            .any(|a| a.get("id").and_then(Value::as_u64) == Some(id));
        if listed {
            Ok(())
        } else {
            Err(invalid())
        }
    };
    w.send(&write, read)
}

/// `ticket_writes.add_part`: the ticket `child` made a part of the
/// ticket `parent` (the factory's `add_part`,
/// console/github/src/port/writes.rs:327-362, on its rest forms). A
/// ticket asked to be its own part is `Refused(Cycle)` with no request.
/// The child's parent is read first: the parent asked is done with
/// nothing sent, any other parent and a pull request standing as one are
/// `Refused(Invalid)`, never moved, and no parent at all continues; every
/// other failure of that read is its outcome, nothing sent. Then the
/// child's own issue is read, held whole ([`issue_of`]), and one `POST`
/// of the parent's sub-issues carries the figure that read answered its
/// `id` by, as the seam's [`Field::Figure`]. The answer must be one of the
/// two issues ([`one_issue`]), never a write resting on its status alone.
pub fn add_part<T: Transport>(
    w: &mut Writer<'_, T>,
    parent: &wit_site::TicketKey,
    child: &wit_site::TicketKey,
) -> Did<()> {
    let up = ticket_number(parent)?;
    let down = ticket_number(child)?;
    if up == down {
        return Err(Outcome::Refused(Refusal::Cycle));
    }
    // The child's parent is read first. A parent of another number is
    // another parent at once; the asked number must still be held to
    // its repository, so the site's word for it (the `repository` the
    // answer gives an issue of another repository) is judged once the
    // child's own read has named the home.
    let held = match w.read(PARENT, &issue_call(&down), |_, _, b| parent_of(b)) {
        Ok(held) => Some(held),
        Err(Outcome::NotFound) => None,
        Err(other) => return Err(unsent(other)),
    };
    if let Some((said, _)) = &held {
        if said != &up {
            return Err(invalid());
        }
    }
    let (figure, home) = w
        .read(ISSUE, &issue_call(&down), |_, _, b| {
            item_id_and_home_of(b, &down)
        })
        .map_err(unsent)?;
    if let Some((_, repo)) = &held {
        match repo {
            // The site puts the parent of this repository: no word of
            // another, and the number already stands.
            None => return Ok(()),
            Some(repo) if same_home(repo, &home) => return Ok(()),
            // A parent of another repository is another parent, its
            // number shared or not: numbers only say within one
            // repository.
            Some(_) => return Err(invalid()),
        }
    }
    let write = Write {
        operation: SUB_ISSUES,
        arguments: bound(&up),
        body: Some(vec![("sub_issue_id", Field::Figure(figure))]),
        trigger: None,
        taken: None,
    };
    w.send(&write, |_, _, b| one_issue(b, [&up, &down]))
}

/// The answer of a write on how two issues stand to each other: one
/// issue, its `id` and its `number` each a figure above 0, else
/// `Unread(Malformed)`. GitHub's published description does not say which
/// of the two issues it is, the one on the path or the one in the body, so
/// either is right; a third is neither and is `Unread(Inconsistent)`.
fn one_issue(body: &[u8], asked: [&str; 2]) -> Did<()> {
    let v: Value = serde_json::from_slice(body).map_err(|_| malformed())?;
    let figure = |k: &str| v.get(k).and_then(Value::as_u64).filter(|n| *n > 0);
    match (figure("id"), figure("number")) {
        (Some(_), Some(number)) if asked.contains(&number.to_string().as_str()) => Ok(()),
        (Some(_), Some(_)) => Err(Outcome::Unread(Unread::Inconsistent)),
        _ => Err(malformed()),
    }
}

/// The number of the parent an answer names, held to be an issue, and
/// the repository the site names for it ([`named_home`], None where the
/// answer names none): an answer that does not read is `Unread(Malformed)`,
/// and a pull request standing as a parent is another parent,
/// `Refused(Invalid)` with nothing sent.
fn parent_of(body: &[u8]) -> Did<(String, Option<String>)> {
    let v: Value = serde_json::from_slice(body).map_err(|_| malformed())?;
    if v.get("pull_request").is_some_and(|p| !p.is_null()) {
        return Err(invalid());
    }
    let number = v
        .get("number")
        .and_then(Value::as_u64)
        .filter(|n| *n > 0)
        .map(|n| n.to_string())
        .ok_or_else(malformed)?;
    Ok((number, named_home(&v)?))
}

/// The repository an issue of GitHub's answer is named in, `owner/name`,
/// read from what the answer holds (GitHub's issue schema in its
/// published REST description): the `repository` object, by its owner's
/// `login` and its `name`, else its `full_name`; where no object stands,
/// the `repository_url` beside it, `.../repos/{owner}/{name}`. None where
/// the answer names neither, so nothing holds it apart from the home;
/// `Unread(Malformed)` where what stands is of no shape GitHub gives.
fn named_home(v: &Value) -> Did<Option<String>> {
    let text = |v: &Value, k: &str| {
        v.get(k)
            .and_then(Value::as_str)
            .filter(|s| !s.is_empty())
            .map(str::to_string)
    };
    match v.get("repository") {
        Some(repo @ Value::Object(_)) => {
            let owner = repo.get("owner").and_then(|o| text(o, "login"));
            match (owner, text(repo, "name")) {
                (Some(owner), Some(name)) => Ok(Some(format!("{owner}/{name}"))),
                _ => text(repo, "full_name")
                    .filter(|f| f.split('/').count() == 2 && !f.split('/').any(str::is_empty))
                    .map(Some)
                    .ok_or_else(malformed),
            }
        }
        None | Some(Value::Null) => match v.get("repository_url") {
            None | Some(Value::Null) => Ok(None),
            Some(url) => {
                let url = url.as_str().ok_or_else(malformed)?;
                home_of_repository_url(url).map(Some)
            }
        },
        Some(_) => Err(malformed()),
    }
}

/// Whether two repositories, `owner/name` each, are one: GitHub holds
/// owners and names without regard to case.
fn same_home(a: &str, b: &str) -> bool {
    a.eq_ignore_ascii_case(b)
}

/// The figure of an issue its own issue read answers: the read is held
/// to be the issue whole ([`issue_of`]), and its `id` must read. The
/// figure of a child before its part is posted, and of an issue before
/// a wait is begun with it.
fn item_id_of(body: &[u8], number: &str) -> Did<u64> {
    item_id_and_home_of(body, number).map(|(figure, _)| figure)
}

/// The figure beside the repository the issue's own read names it in:
/// the figure of a wait begun, and the home every waiting list and
/// every parent is compared by: the repository the answer names
/// ([`named_home`], its `repository` object or its `repository_url`),
/// and only where it names neither, the issue's own link.
fn item_id_and_home_of(body: &[u8], number: &str) -> Did<(u64, String)> {
    issue_of(body, number)?;
    let v: Value = serde_json::from_slice(body).map_err(|_| malformed())?;
    let figure = v
        .get("id")
        .and_then(Value::as_u64)
        .filter(|i| *i > 0)
        .ok_or_else(malformed)?;
    if let Some(home) = named_home(&v)? {
        return Ok((figure, home));
    }
    let link = v
        .get("html_url")
        .and_then(Value::as_str)
        .ok_or_else(malformed)?;
    Ok((figure, home_of_link(link)?))
}

/// `ticket_writes.wait-on`: the ticket `key` begins to wait on the item
/// `on` (the industry's `waits_on`,
/// crates/github-client/src/ports/link_writes.rs:395-420, its walk at
/// 425-457). A change is `Refused(Unsupported)`: GitHub's issues wait
/// on issues alone; a ticket waiting on itself is `Refused(Cycle)` with
/// no request. Both issues are read before any decision, each held
/// whole ([`issue_of`]) with the figure its `id` reads by, and each
/// one's list of what it waits on ([`blocked_by_of`]): a wait already
/// there is done with nothing sent, a wait that would close a loop at
/// any remove is `Refused(Cycle)` (past the bound [`WALKED`],
/// `Unread(Cut)`), and every other failure of those reads is its
/// outcome, nothing sent. Then exactly one `POST` of the issue's
/// blocked-by list carries the figure the other issue's read answered
/// its `id` by, as the seam's [`Field::Figure`], whose answer must be one
/// of the two issues ([`one_issue`]). A post GitHub will not make, answered 422,
/// is the ports' `Refused(Invalid)` (tehas-plugin-github#290), taken
/// by the write itself.
pub fn wait_on<T: Transport>(
    w: &mut Writer<'_, T>,
    key: &wit_site::TicketKey,
    on: &wit_site::Item,
) -> Did<()> {
    let no = ticket_number(key)?;
    let on_no = match on {
        wit_site::Item::Ticket(k) => ticket_number(k)?,
        wit_site::Item::Change(_) => return writes_rest::unsupported(),
    };
    if no == on_no {
        return Err(Outcome::Refused(Refusal::Cycle));
    }
    // Both issues read before any decision, as the industry reads them
    // in one question: each figure of `id`, held whole, and each one's
    // waiting list. The first figure is read to hold the answer whole;
    // the path binds the waiting issue, so only the other rides the
    // body. The waiting issue's own link names the repository every
    // wait is held in: owner, name and number together.
    let (_, home) = w
        .read(ISSUE, &issue_call(&no), |_, _, b| {
            item_id_and_home_of(b, &no)
        })
        .map_err(unsent)?;
    let theirs = w
        .read(ISSUE, &issue_call(&on_no), |_, _, b| item_id_of(b, &on_no))
        .map_err(unsent)?;
    let mine_waits = waits_of(w, &no, &home).map_err(unsent)?;
    let theirs_waits = waits_of(w, &on_no, &home).map_err(unsent)?;
    // The decimals `ticket_number` holds, never 0: the figures of the
    // two issues, held against the lists whole. The walk looks for the
    // waiting issue among what the other waits on: reaching it would
    // close a loop.
    let waiter = no.parse::<u64>().map_err(|_| invalid())?;
    let blocking = on_no.parse::<u64>().map_err(|_| invalid())?;
    if mine_waits.contains(&blocking) {
        return Ok(());
    }
    no_loop_of_waits(w, waiter, theirs_waits, &home)?;
    let write = Write {
        operation: WAIT,
        arguments: bound(&no),
        body: Some(vec![("issue_id", Field::Figure(theirs))]),
        trigger: None,
        // GitHub's description of the post names 422 for a wait it
        // will not make (tehas-plugin-github#290): the write takes it
        // and reads it itself, as the label writes take theirs, the
        // shared table never seeing it.
        taken: Some(422),
    };
    w.send(&write, |status, _, b| {
        if status == 422 {
            return Err(invalid());
        }
        one_issue(b, [&no, &on_no])
    })
}

/// `ticket_writes.stop-waiting`: the ticket `key` stops waiting on the
/// item `on` (the industry's `stops_waiting`,
/// crates/github-client/src/ports/link_writes.rs:440-504). A change is
/// `Refused(Unsupported)` before any read; a ticket named as its own
/// wait is `Refused(Cycle)` with no request. Both issues are read
/// before any decision, each held whole ([`issue_of`]) with the figure
/// its `id` reads by, and each one's list of what it waits on
/// ([`blocked_by_of`]): a wait that is not there is done with the reads
/// alone and nothing sent. Then exactly one `DELETE` of the waiting
/// list carries the figure the other issue's read answered its `id`
/// by, on the path the seam's carried word holds to that very reading
/// ([`crate::routes::CARRIED`]); its answer must be one of the
/// two issues ([`one_issue`]). A
/// remove GitHub will not make, answered 400, is the ports'
/// `Refused(Invalid)` (tehas-plugin-github#290), taken by the write
/// itself.
pub fn stop_waiting<T: Transport>(
    w: &mut Writer<'_, T>,
    key: &wit_site::TicketKey,
    on: &wit_site::Item,
) -> Did<()> {
    let no = ticket_number(key)?;
    let on_no = match on {
        wit_site::Item::Ticket(k) => ticket_number(k)?,
        wit_site::Item::Change(_) => return writes_rest::unsupported(),
    };
    if no == on_no {
        return Err(Outcome::Refused(Refusal::Cycle));
    }
    // Both issues and both waiting lists read before any decision, as
    // the industry reads them in one question. The figure of the other
    // issue rides the path; the first figure is read to hold that
    // answer whole, and its link names the repository every wait is
    // held in.
    let (_, home) = w
        .read(ISSUE, &issue_call(&no), |_, _, b| {
            item_id_and_home_of(b, &no)
        })
        .map_err(unsent)?;
    let theirs = w
        .read(ISSUE, &issue_call(&on_no), |_, _, b| item_id_of(b, &on_no))
        .map_err(unsent)?;
    let mine_waits = waits_of(w, &no, &home).map_err(unsent)?;
    let _ = waits_of(w, &on_no, &home).map_err(unsent)?;
    // The decimals `ticket_number` holds, never 0: the wait is there
    // only when the other issue stands in the ticket's own list.
    let blocking = on_no.parse::<u64>().map_err(|_| invalid())?;
    if !mine_waits.contains(&blocking) {
        return Ok(());
    }
    let mut arguments = bound(&no);
    arguments.push(("issue_id".to_string(), theirs.to_string()));
    let write = Write {
        operation: UNWAIT,
        arguments,
        body: None,
        trigger: None,
        // GitHub's description of the remove names 400, and no 422,
        // for a wait it will not take off
        // (tehas-plugin-github#290): the write takes it and reads it
        // itself, as the label writes take theirs.
        taken: Some(400),
    };
    w.send(&write, |status, _, b| {
        if status == 400 {
            return Err(invalid());
        }
        one_issue(b, [&no, &on_no])
    })
}

/// Whether the issues `frontier` wait on, at any remove, reach the
/// issue `key`: `Refused(Cycle)` if so. Each step asks the next
/// issues' waiting lists, one issue at a time; an issue gone is a dead
/// end, every other failure of a read is its outcome with nothing
/// sent, and the walk of more than [`WALKED`] issues is
/// `Unread(Cut)` (the industry's `no_loop_of_waits`,
/// crates/github-client/src/ports/link_writes.rs:425-457).
fn no_loop_of_waits<T: Transport>(
    w: &mut Writer<'_, T>,
    key: u64,
    mut frontier: Vec<u64>,
    home: &str,
) -> Did<()> {
    let mut seen: Vec<u64> = Vec::new();
    loop {
        frontier.sort_unstable();
        frontier.dedup();
        frontier.retain(|n| !seen.contains(n));
        if frontier.contains(&key) {
            return Err(Outcome::Refused(Refusal::Cycle));
        }
        if frontier.is_empty() {
            return Ok(());
        }
        seen.extend(&frontier);
        if seen.len() > WALKED {
            return Err(Outcome::Unread(Unread::Cut));
        }
        let mut next = Vec::new();
        for number in frontier {
            match waits_of(w, &number.to_string(), home) {
                Ok(list) => next.extend(list),
                Err(Outcome::NotFound) => {}
                Err(o) => return Err(unsent(o)),
            }
        }
        frontier = next;
    }
}

/// What the issue `number` waits on, by number, read whole: a page of
/// [`WAIT_PAGE`] at a time by `per_page` and `page`, walking on while
/// the Link promises a next page, up to [`WAIT_PAGES_MAX`] pages; a
/// list still promising more past them is the ports' `Unread(Cut)`,
/// never the pages read told as all its waits. Each page is read by
/// [`blocked_by_of`], and every failure of a page is its outcome.
fn waits_of<T: Transport>(w: &mut Writer<'_, T>, number: &str, home: &str) -> Did<Vec<u64>> {
    let mut numbers = Vec::new();
    for page in 1..=WAIT_PAGES_MAX {
        let mut call = issue_call(number);
        call.query = vec![
            ("per_page".to_string(), WAIT_PAGE.to_string()),
            ("page".to_string(), page.to_string()),
        ];
        let (listed, more) = w.read(BLOCKED_BY, &call, |_, h, b| {
            Ok((blocked_by_of(b, home)?, promises_more(h)))
        })?;
        numbers.extend(listed);
        if !more {
            return Ok(numbers);
        }
    }
    Err(Outcome::Unread(Unread::Cut))
}

/// The issues one page lists as what an issue waits on, by their
/// numbers: a member of another repository (its `repository` object or
/// its `repository_url` says so, [`named_home`]) is no wait of this
/// project's ticket and is left out — numbers are only unique within
/// one repository, and a wait is held by owner, name and number
/// together; a member whose repository is of no shape GitHub gives is
/// left out alone, never the list. An answer that is no list, or holds
/// a member whose number does not read, is `Unread(Malformed)`.
fn blocked_by_of(body: &[u8], home: &str) -> Did<Vec<u64>> {
    let v: Value = serde_json::from_slice(body).map_err(|_| malformed())?;
    let list = v.as_array().ok_or_else(malformed)?;
    let mut numbers = Vec::with_capacity(list.len());
    for member in list {
        let number = member
            .get("number")
            .and_then(Value::as_u64)
            .filter(|n| *n > 0)
            .ok_or_else(malformed)?;
        // A member whose repository is of no shape GitHub gives is that
        // member's `Unread(Malformed)` alone: it is left out, as no wait
        // known of this repository, and the list beside it stands.
        match named_home(member) {
            Ok(None) => numbers.push(number),
            Ok(Some(repo)) if same_home(&repo, home) => numbers.push(number),
            Ok(Some(_)) | Err(_) => {}
        }
    }
    Ok(numbers)
}

/// Whether the page marks of an answer promise a next page: the Link
/// header holds `rel="next"` among its parts.
fn promises_more(headers: &[(String, String)]) -> bool {
    headers.iter().any(|(name, value)| {
        name.eq_ignore_ascii_case("link")
            && value.split(',').any(|part| {
                part.split(';').any(|mark| {
                    let mark = mark.trim();
                    mark.eq_ignore_ascii_case("rel=\"next\"")
                        || mark.eq_ignore_ascii_case("rel=next")
                })
            })
    })
}

/// The repository a `repository_url` names, `owner/name`, cut by the
/// url's fixed shape from its end, `.../repos/{owner}/{name}`: the last
/// two segments are the name and the owner, and the one before them is
/// `repos`. Never cut at the first `/repos/`: an owner whose login is
/// `repos`, or a repository of that name, is a repository like any.
pub(crate) fn home_of_repository_url(url: &str) -> Did<String> {
    let mut parts = url.rsplitn(4, '/');
    match (parts.next(), parts.next(), parts.next(), parts.next()) {
        (Some(name), Some(owner), Some("repos"), Some(_))
            if !owner.is_empty() && !name.is_empty() =>
        {
            Ok(format!("{owner}/{name}"))
        }
        _ => Err(malformed()),
    }
}

/// The repository the issue's own link names, `owner/name`, cut by the
/// link's fixed shape from its end, `.../{owner}/{name}/issues/{number}`:
/// the home every wait and part is compared by, GitHub's words for the
/// instance's repository as the site itself answers them. Never cut at
/// the first `/issues/`: a repository named `issues` is a repository
/// like any, and its own waits are its own.
fn home_of_link(link: &str) -> Did<String> {
    let mut parts = link.rsplitn(5, '/');
    match (
        parts.next(),
        parts.next(),
        parts.next(),
        parts.next(),
        parts.next(),
    ) {
        (Some(number), Some("issues"), Some(name), Some(owner), Some(_))
            if !number.is_empty() && !name.is_empty() && !owner.is_empty() =>
        {
            Ok(format!("{owner}/{name}"))
        }
        _ => Err(malformed()),
    }
}

/// The answer of a write to the issue `number`: a number that does not
/// read is `Unread(Malformed)`, an answer of another number
/// `Unread(Inconsistent)`.
fn held_answer(v: &Value, number: &str) -> Did<()> {
    let got = v
        .get("number")
        .and_then(Value::as_u64)
        .filter(|n| *n > 0)
        .ok_or_else(malformed)?;
    if got.to_string() != number {
        return Err(Outcome::Unread(Unread::Inconsistent));
    }
    Ok(())
}

/// The type of an answer, GitHub's issue type object by its name: None
/// where GitHub holds none, and no type that does not read.
fn type_of(v: &Value) -> Did<Option<String>> {
    match v.get("type") {
        None | Some(Value::Null) => Ok(None),
        Some(t) => Ok(Some(
            t.get("name")
                .and_then(Value::as_str)
                .ok_or_else(malformed)?
                .to_string(),
        )),
    }
}

/// The milestone of an answer, by its number: None where GitHub holds
/// none, and no milestone that does not read.
fn milestone_of(v: &Value) -> Did<Option<u64>> {
    match v.get("milestone") {
        None | Some(Value::Null) => Ok(None),
        Some(m) => Ok(Some(
            m.get("number")
                .and_then(Value::as_u64)
                .filter(|n| *n > 0)
                .ok_or_else(malformed)?,
        )),
    }
}

/// A milestone as GitHub answers its make or change, the figures held
/// against the asked (the industry's `Milestone`,
/// crates/github-client/src/ports/link_writes.rs:186-194).
struct Milestone {
    number: u64,
    title: String,
    state: String,
    due_on: Option<String>,
}

fn milestone_answer(v: &Value) -> Did<Milestone> {
    let number = v
        .get("number")
        .and_then(Value::as_u64)
        .filter(|n| *n > 0)
        .ok_or_else(malformed)?;
    let text = |k: &str| v.get(k).and_then(Value::as_str).map(str::to_string);
    let due_on = match v.get("due_on") {
        None | Some(Value::Null) => None,
        Some(Value::String(s)) => Some(s.clone()),
        Some(_) => return Err(malformed()),
    };
    Ok(Milestone {
        number,
        title: text("title").ok_or_else(malformed)?,
        state: text("state").ok_or_else(malformed)?,
        due_on,
    })
}

/// The answer to a milestone made: its number, the target's id. An
/// answer that holds no number that reads is `Unread(Malformed)`.
fn made_of(body: &[u8]) -> Did<wit_site::TargetId> {
    let v: Value = serde_json::from_slice(body).map_err(|_| malformed())?;
    let number = v
        .get("number")
        .and_then(Value::as_u64)
        .filter(|n| *n > 0)
        .ok_or_else(malformed)?;
    Ok(number.to_string())
}

/// A milestone's due date as it is sent: noon UTC of the day asked.
/// GitHub keeps a due date as a day, read in a time zone of its own,
/// and noon keeps that day the same in every zone of a day's width (the
/// industry's `due_text`, crates/github-client/src/ports/
/// link_writes.rs:588-591). A day no date of the calendar reaches is
/// `Refused(Invalid)`.
pub fn due_text(at: wit_site::At) -> Did<String> {
    let day = at.div_euclid(86_400);
    github_time(day * 86_400 + 43_200)
}

/// A time as GitHub writes one, `YYYY-MM-DDTHH:MM:SSZ`, by Howard
/// Hinnant's algorithm for the civil date (the industry's `github_time`,
/// crates/github-client/src/ports/link_writes.rs:562-585).
fn github_time(secs: i64) -> Did<String> {
    let (days, rem) = (secs.div_euclid(86_400), secs.rem_euclid(86_400));
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    if !(1..=9999).contains(&y) {
        return Err(invalid());
    }
    Ok(format!(
        "{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z",
        rem / 3600,
        rem % 3600 / 60,
        rem % 60
    ))
}

/// The day since the epoch of a GitHub time; None for one that does not
/// read (the industry's `day_of`, link_writes.rs:594-598).
fn day_of(text: &str) -> Option<i64> {
    epoch(text).map(|s| s.div_euclid(86_400))
}

/// Whether a milestone's due date GitHub answers is the one asked.
/// GitHub answers the day it keeps at a time of its own, which may fall
/// on the day before or after in UTC, so a day within one of the one
/// asked holds; none asked is none answered (the industry's `same_day`,
/// link_writes.rs:604-614).
fn same_day(answered: Option<&str>, asked: Option<&str>) -> bool {
    match (answered, asked) {
        (None, None) => true,
        (Some(a), Some(b)) => match (day_of(a), day_of(b)) {
            (Some(a), Some(b)) => (a - b).abs() <= 1,
            _ => false,
        },
        _ => false,
    }
}

/// Whether a text GitHub answers is the one sent, but for the white
/// space around it, which GitHub may tidy (the industry's `same_text`,
/// link_writes.rs:617-619).
fn same_text(answered: &str, sent: &str) -> bool {
    answered.trim() == sent.trim()
}

// ------------------------------------------------------------ the issue

/// An issue as a read or a write answers it (writes.rs:393-438).
struct Issue {
    title: Option<String>,
    body: String,
    link: wit_site::WebLink,
    state: Option<&'static str>,
    closed_at: Option<wit_site::At>,
    comments: Option<u64>,
    revision: Option<wit_site::Revision>,
    /// The issue's milestone by its number: the target read before a
    /// target's set, None where GitHub holds none.
    milestone: Option<u64>,
}

impl Issue {
    /// Its state, `open` or `closed`; any other answer does not read
    /// (writes.rs:474-481).
    fn state(&self) -> Did<&'static str> {
        self.state.ok_or_else(malformed)
    }
}

/// The issue of GitHub's answer `body`, held to be the issue `number`:
/// an answer that does not parse or lacks a field every issue has is
/// `Unread(Malformed)`; a pull request is `NotFound`; an answer of
/// another number, or a link that is not that issue's, is
/// `Unread(Inconsistent)` (writes.rs:384-438).
fn issue_of(body: &[u8], number: &str) -> Did<Issue> {
    let v: Value = serde_json::from_slice(body).map_err(|_| malformed())?;
    let got = v
        .get("number")
        .and_then(Value::as_u64)
        .filter(|n| *n > 0)
        .ok_or_else(malformed)?;
    let link = v
        .get("html_url")
        .and_then(Value::as_str)
        .ok_or_else(malformed)?;
    let text = match v.get("body") {
        None | Some(Value::Null) => String::new(),
        Some(Value::String(s)) => s.clone(),
        Some(_) => return Err(malformed()),
    };
    if v.get("pull_request").is_some_and(|p| !p.is_null()) {
        return Err(Outcome::NotFound);
    }
    if got.to_string() != number
        || !crate::reads_rest::web_link(link)
        || !link.ends_with(&format!("/issues/{number}"))
    {
        return Err(Outcome::Unread(Unread::Inconsistent));
    }
    let title = v.get("title").and_then(Value::as_str).map(str::to_string);
    let state = match v.get("state").and_then(Value::as_str) {
        Some("open") => Some("open"),
        Some("closed") => Some("closed"),
        _ => None,
    };
    let closed_at = match v.get("closed_at") {
        None | Some(Value::Null) => None,
        Some(Value::String(s)) => Some(epoch(s).ok_or_else(malformed)?),
        Some(_) => return Err(malformed()),
    };
    let revision = title.as_deref().map(|t| revision_of(t, &text));
    Ok(Issue {
        title,
        body: text,
        link: link.to_string(),
        state,
        closed_at,
        comments: v.get("comments").and_then(Value::as_u64),
        revision,
        milestone: milestone_of(&v)?,
    })
}

/// The comment of GitHub's answer `v`: its REST id and its link, which
/// must be the comment's on the issue `number`
/// (blueprint_writes.rs:378-396).
fn comment_of(v: &Value, number: &str) -> Did<wit_site::PostedCommentId> {
    let id = v.get("id").and_then(Value::as_u64).ok_or_else(malformed)?;
    let link = v
        .get("html_url")
        .and_then(Value::as_str)
        .ok_or_else(malformed)?;
    if !crate::reads_rest::web_link(link)
        || !link.ends_with(&format!("/issues/{number}#issuecomment-{id}"))
    {
        return Err(Outcome::Unread(Unread::Inconsistent));
    }
    Ok(wit_site::PostedCommentId {
        id: id.to_string(),
        link: link.to_string(),
    })
}

/// The issue's read before a write, held to be the issue `number`. A
/// failure of the read is its outcome, with nothing sent
/// (writes.rs:381-391).
fn read_first<T: Transport>(w: &mut Writer<'_, T>, number: &str) -> Did<Issue> {
    w.read(ISSUE, &issue_call(number), |_, _, b| issue_of(b, number))
        .map_err(unsent)
}

// ------------------------------------------------------------ the words

/// The number of a ticket the issue routes take: a decimal of the
/// mapping's `number` type, no leading zero, never 0; a key is no
/// number. `Refused(Invalid)` with nothing sent (the factory's
/// `port::number`, console/github/src/port/mod.rs:66-71).
fn ticket_number(key: &wit_site::TicketKey) -> Did<String> {
    match key {
        wit_site::TicketKey::Number(word)
            if routes::check_value("number", word).is_ok() && !word.starts_with('0') =>
        {
            Ok(word.clone())
        }
        _ => Err(invalid()),
    }
}

/// The item a ticket's markers are read on: its number.
fn item_of(number: &str) -> Did<u64> {
    number.parse().map_err(|_| invalid())
}

/// The arguments of a read of the issue `number`.
fn arguments(number: &str) -> Vec<(String, String)> {
    vec![("number".to_string(), number.to_string())]
}

/// The arguments of a write to the issue `number`: the shared issue
/// writes bind their issue as the intent's `no` (src/routes.json,
/// tehas-app/tehas-factory#4684), which the host fills and holds to the call's own.
fn bound(number: &str) -> Vec<(String, String)> {
    vec![("no".to_string(), number.to_string())]
}

fn issue_call(number: &str) -> Call {
    Call {
        arguments: arguments(number),
        query: Vec::new(),
        variables: Vec::new(),
        body: None,
        trigger: None,
    }
}

/// The call of a read of the account `id`.
fn account_call(id: u64) -> Call {
    Call {
        arguments: vec![("id".to_string(), id.to_string())],
        query: Vec::new(),
        variables: Vec::new(),
        body: None,
        trigger: None,
    }
}

fn invalid() -> Outcome {
    Outcome::Refused(Refusal::Invalid)
}

fn malformed() -> Outcome {
    Outcome::Unread(Unread::Malformed)
}

// ------------------------------------------------------------- the filing

/// The label a filed ticket carries for `mark`: a word of the table, or
/// a project's own name, which the call gave (the factory's
/// port/mod.rs:75, `label_of`, over its one table). A mark no label is,
/// an unknown case or a project's name outside the table's rule, is
/// `Refused(Invalid)`; the words the export gives a write of a mark are
/// the same table's (writes_marks::mark_words).
fn label_word(mark: &wit_site::Mark) -> Did<String> {
    match mark {
        wit_site::Mark::Project(name) if crate::table::is_mark_name(name) => Ok(name.clone()),
        wit_site::Mark::Project(_) => Err(invalid()),
        other => crate::table::label(other)
            .map(str::to_string)
            .ok_or_else(invalid),
    }
}

/// The body's field of a filed ticket's type, as the reads take it back
/// (the industry's `kind_name`, crates/github-client/src/ports/
/// link_writes.rs:237-246): the four words of the code's own, a
/// project's own type by the name the call gave, and a kind this copy
/// does not know `Refused(Invalid)`.
fn kind_field(kind: &wit_site::Kind) -> Did<Field> {
    match kind {
        wit_site::Kind::Feature => Ok(Field::Word("Feature")),
        wit_site::Kind::Bug => Ok(Field::Word("Bug")),
        wit_site::Kind::Task => Ok(Field::Word("Task")),
        wit_site::Kind::Epic => Ok(Field::Word("Epic")),
        wit_site::Kind::Other(name) => Ok(Field::Given(name.clone())),
        wit_site::Kind::Unknown => Err(invalid()),
    }
}

/// The milestone's number a target's id is, as the reads make it, kept
/// as the word the call gave it for the body to carry. Another id names
/// no target of this project: `NotFound` (the industry's
/// `target_number`, crates/github-client/src/ports/link_writes.rs:250-259).
fn target_word(id: &str) -> Did<&str> {
    if id.is_empty() || !id.bytes().all(|b| b.is_ascii_digit()) {
        return Err(Outcome::NotFound);
    }
    id.parse::<u64>()
        .ok()
        .filter(|n| *n > 0)
        .map(|_| id)
        .ok_or(Outcome::NotFound)
}

/// The answer to a filed issue: its number and its link, which must be
/// that issue's own (the industry's `FiledKey` and `issue_link`,
/// crates/github-client/src/ports/edit_writes.rs:189-202). An answer
/// that does not parse or holds no number that reads is
/// `Unread(Malformed)`; a link that is no web link, or not the issue's
/// own page, `Unread(Inconsistent)`.
fn filed_of(body: &[u8]) -> Did<wit_site::PostedTicketKey> {
    let v: Value = serde_json::from_slice(body).map_err(|_| malformed())?;
    let number = v
        .get("number")
        .and_then(Value::as_u64)
        .filter(|n| *n > 0)
        .ok_or_else(malformed)?;
    let link = v
        .get("html_url")
        .and_then(Value::as_str)
        .ok_or_else(malformed)?;
    if !crate::reads_rest::web_link(link) || !link.ends_with(&format!("/issues/{number}")) {
        return Err(Outcome::Unread(Unread::Inconsistent));
    }
    Ok(wit_site::PostedTicketKey {
        id: wit_site::TicketKey::Number(number.to_string()),
        link: link.to_string(),
    })
}
