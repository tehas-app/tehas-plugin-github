//! The marks realm's writes (tehas-app/tehas-plugin-github#56): a mark
//! put on a ticket or taken off it, a mark made or brought to its spec,
//! and the marks of a change. Each method is one function here, called
//! by the export with a [`Writer`] that holds the call's words; every
//! write leaves through it.
//!
//! The rules are the in-tree adapter's (the factory's
//! console/github/src/forge.rs, `add_label` and `remove_label`;
//! console/github/src/port/writes.rs, the marks; and
//! console/github/src/port/code_host_writes.rs, the marks of a change).
//!
//! A mark is its label: a word of the closed set as src/table.rs spells
//! it, a word of the code's own, or a project's own name, which is the
//! call's word. A mark no label is, and a ticket or a change that is no
//! number, is `Refused(Invalid)` with nothing sent.
//!
//! A mark goes on as one `POST` of `issue_labels.add`, its body
//! `{"labels": [label]}`, and comes off as one `DELETE` of
//! `issue_labels.remove`, whose 404 is the state wanted. A ticket's mark
//! reads nothing first; a change's reads its pull request first, and
//! goes to the pull request's issue number.
//!
//! A mark that may have landed is settled by one read of what carries
//! it, the issue or the pull request, and never sent again.
//!
//! A mark made is one `labels.create`; its 422, the name held already,
//! is followed by one `labels.update` and nothing more.
//!
//! No string a site answered reaches a request: a read before a write
//! and a settle read are compared with the call's words and the table's,
//! never copied into a body or a path.

use serde_json::Value;
use tehas_ports::{Outcome, Refusal, Unread};

use crate::bindings::exports::tehas::adapter::site as wit_site;
use crate::routes::{self, Call};
use crate::table;
use crate::transport::Transport;
use crate::writes_rest::{unsent, Did, Field, Settled, Settler, Write, Writer};

/// The operation a mark goes on by.
const ADD: &str = "issue_labels.add";
/// The operation a mark comes off by.
const REMOVE: &str = "issue_labels.remove";
/// The operation a label is made by.
const CREATE: &str = "labels.create";
/// The operation a label held is put back by, after the create's 422.
const UPDATE: &str = "labels.update";
/// The read of one label the repository holds.
const LABEL: &str = "labels.get";
/// The read of one issue, the settle of a ticket's mark.
const ISSUE: &str = "issues.get";
/// The read of one pull request, before a change's mark and its settle.
const PULL: &str = "pulls.get";
/// The status of a label made whose name the repository holds already.
const HELD: u16 = 422;
/// The status of a mark taken off that the ticket did not carry.
const ABSENT: u16 = 404;

/// A mark's label: a word of the table, or a project's own name, which
/// the call gave.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Label {
    /// A word of the closed set, as the table spells it.
    Word(&'static str),
    /// A project's own mark, by the name the call gave.
    Given(String),
}

impl Label {
    fn text(&self) -> &str {
        match self {
            Label::Word(word) => word,
            Label::Given(name) => name,
        }
    }

    /// The body's list of this one label.
    fn field(&self) -> Field {
        match self {
            Label::Word(word) => Field::Words(vec![word]),
            Label::Given(name) => Field::Givens(vec![name.clone()]),
        }
    }
}

/// The label of a mark this realm writes, or `Refused(Invalid)` for one
/// no label is: an unknown case, or a project's name outside the table's
/// rule (the factory's port/mod.rs:75, `label_of`).
fn label_of(mark: &wit_site::Mark) -> Did<Label> {
    match mark {
        wit_site::Mark::Project(name) if table::is_mark_name(name) => {
            Ok(Label::Given(name.clone()))
        }
        wit_site::Mark::Project(_) => Err(invalid()),
        other => table::label(other).map(Label::Word).ok_or_else(invalid),
    }
}

/// The words a mark gives the call that names it: a project's own mark
/// names itself, and every mark the label GitHub spells it by, a pure
/// function of the typed mark by the code's one table
/// (`table::mark_name`), so a write may name the label in its path or its
/// body. A mark that is no word gives none. The export gives these words
/// to each write of a mark; the laws give the same.
pub fn mark_words(mark: &wit_site::Mark) -> Vec<String> {
    let mut words = Vec::new();
    if let wit_site::Mark::Project(name) = mark {
        words.push(name.clone());
    }
    let label = table::mark_name(mark);
    if !label.is_empty() && !words.contains(&label) {
        words.push(label);
    }
    words
}

/// The words of `prepare`, which the call names none of: the label of
/// every factory mark of the table's specs, a pure function of the code's
/// table, so a put back may name the label in its path.
pub fn prepare_words() -> Vec<String> {
    table::LABEL_SPECS
        .iter()
        .flat_map(|spec| mark_words(&spec.mark))
        .collect()
}

/// The number of a ticket or a change, the word the call gave, when it
/// keeps the mapping's rule of a number; else `Refused(Invalid)`. A
/// ticket's key is no number: a GitHub ticket is its number (the
/// factory's port/mod.rs:66).
fn number_of(word: &str) -> Did<String> {
    routes::check_value("number", word)
        .map(|()| word.to_string())
        .map_err(|_| invalid())
}

fn ticket_number(key: &wit_site::TicketKey) -> Did<String> {
    match key {
        wit_site::TicketKey::Number(word) => number_of(word),
        wit_site::TicketKey::Key(_) => Err(invalid()),
    }
}

/// A path value of the mapping's type `ty`, or `Refused(Invalid)`
/// before any request: the label a removal or a put back names.
fn path_value(ty: &str, value: &str) -> Did<()> {
    routes::check_value(ty, value).map_err(|_| invalid())
}

fn invalid() -> Outcome {
    Outcome::Refused(Refusal::Invalid)
}

/// A call of one number, `number`, and maybe one name.
fn call(arguments: Vec<(&str, &str)>) -> Call {
    Call {
        arguments: arguments
            .into_iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect(),
        query: Vec::new(),
        variables: Vec::new(),
        body: None,
        trigger: None,
    }
}

/// What carries a mark: a ticket, read as its issue, or a change, read
/// as its pull request.
#[derive(Clone, Copy)]
enum On {
    Issue,
    Pull,
}

/// The names of the labels an issue or a pull request answers carrying,
/// or None for an answer that does not read.
fn labels_carried(body: &[u8]) -> Option<Vec<String>> {
    let v: Value = serde_json::from_slice(body).ok()?;
    v.get("labels")?
        .as_array()?
        .iter()
        .map(|l| l.get("name").and_then(Value::as_str).map(str::to_string))
        .collect()
}

/// Whether `labels` carries `label`. GitHub compares label names without
/// case (the factory's code_host_writes.rs:230).
fn carries(labels: &[String], label: &str) -> bool {
    labels.iter().any(|l| l.eq_ignore_ascii_case(label))
}

/// The one settle read of a mark put on (`on_now` true) or taken off: done
/// when the issue or pull request `number` reads as the write wanted it;
/// else, or when the read fails, the write stays `sent: Maybe` (the
/// factory's code_host_writes.rs:204 to 218).
fn settle_mark<T: Transport>(
    s: &mut Settler<'_, T>,
    on: On,
    number: &str,
    label: &str,
    on_now: bool,
) -> Settled<()> {
    let operation = match on {
        On::Issue => ISSUE,
        On::Pull => PULL,
    };
    let read = s.read(operation, &call(vec![("number", number)]), |_, _, body| {
        labels_carried(body).ok_or(Outcome::Unread(Unread::Malformed))
    });
    match read {
        Ok(labels) if carries(&labels, label) == on_now => Settled::Done(()),
        _ => Settled::Unknown,
    }
}

/// `label` put on the issue `number`: one `POST`, its issue the route's
/// `no`, which the host binds to the call's own, settled by one read of
/// what carries it.
fn add<T: Transport>(w: &mut Writer<'_, T>, on: On, number: &str, label: &Label) -> Did<()> {
    let write = Write {
        operation: ADD,
        arguments: vec![("no".to_string(), number.to_string())],
        body: Some(vec![("labels", label.field())]),
        trigger: None,
        taken: None,
    };
    w.send_settled(
        &write,
        |_, _, _| Ok(()),
        |s| settle_mark(s, on, number, label.text(), true),
    )
}

/// `label` taken off the issue `number`: one `DELETE`, whose 404 is done
/// (the factory's forge.rs:685 to 691), settled by one read of what
/// carries it.
fn remove<T: Transport>(w: &mut Writer<'_, T>, on: On, number: &str, label: &Label) -> Did<()> {
    path_value("label", label.text())?;
    let write = Write {
        operation: REMOVE,
        arguments: vec![
            ("no".to_string(), number.to_string()),
            ("name".to_string(), label.text().to_string()),
        ],
        body: None,
        trigger: None,
        taken: Some(ABSENT),
    };
    w.send_settled(
        &write,
        |_, _, _| Ok(()),
        |s| settle_mark(s, on, number, label.text(), false),
    )
}

/// A pull request as its read answers it: open or not, and the labels
/// it carries.
struct Pull {
    open: bool,
    labels: Vec<String>,
}

/// The pull request `number` read before a write. A failure of the read
/// is its outcome with nothing sent; an issue's number answers 404,
/// `NotFound`; an answer that does not read is `Unread(Malformed)`, and
/// one of another number `Unread(Inconsistent)` (the factory's
/// code_host_writes.rs:193 to 199 and 238 to 262).
fn pull_before<T: Transport>(w: &mut Writer<'_, T>, number: &str) -> Did<Pull> {
    w.read(PULL, &call(vec![("number", number)]), |_, _, body| {
        let malformed = Outcome::Unread(Unread::Malformed);
        let v: Value = serde_json::from_slice(body).map_err(|_| malformed.clone())?;
        let read = v
            .get("number")
            .and_then(Value::as_u64)
            .ok_or(malformed.clone())?;
        if read.to_string() != number {
            return Err(Outcome::Unread(Unread::Inconsistent));
        }
        let open = match v.get("state").and_then(Value::as_str) {
            Some("open") => true,
            Some("closed") => false,
            _ => return Err(malformed),
        };
        let labels = labels_carried(body).ok_or(malformed)?;
        Ok(Pull { open, labels })
    })
    .map_err(unsent)
}

/// `ticket_writes.mark`: `mark` put on the ticket `key`.
pub fn mark<T: Transport>(
    w: &mut Writer<'_, T>,
    key: &wit_site::TicketKey,
    mark: &wit_site::Mark,
) -> Did<()> {
    let (number, label) = (ticket_number(key)?, label_of(mark)?);
    add(w, On::Issue, &number, &label)
}

/// `ticket_writes.unmark`: `mark` taken off the ticket `key`.
pub fn unmark<T: Transport>(
    w: &mut Writer<'_, T>,
    key: &wit_site::TicketKey,
    mark: &wit_site::Mark,
) -> Did<()> {
    let (number, label) = (ticket_number(key)?, label_of(mark)?);
    remove(w, On::Issue, &number, &label)
}

/// A label's colour and text: each a word of the call, or of the code's
/// own table.
#[derive(Clone, Copy)]
enum Words<'s> {
    Given(&'s str),
    Word(&'static str),
}

impl Words<'_> {
    fn field(self) -> Field {
        match self {
            Words::Given(word) => Field::Given(word.to_string()),
            Words::Word(word) => Field::Word(word),
        }
    }
}

/// One label made, or brought back to its name, colour and text: its
/// name as a word, and the colour and text it takes when it has them.
struct Make<'s> {
    name: Words<'s>,
    colour: Option<Words<'s>>,
    about: Option<Words<'s>>,
    name_text: &'s str,
}

impl Make<'_> {
    /// The create's body: the name, and the colour and text given.
    fn created(&self) -> Vec<(&'static str, Field)> {
        let mut body = vec![("name", self.name.field())];
        body.extend(self.colour.map(|c| ("color", c.field())));
        body.extend(self.about.map(|a| ("description", a.field())));
        body
    }

    /// The put back's body: the colour and text given, and the table's
    /// name where the label is the table's, so a label held in another
    /// case takes the table's (the factory's writes.rs:457 to 467).
    fn put_back(&self, rename: bool) -> Vec<(&'static str, Field)> {
        let mut body = Vec::new();
        if rename {
            body.push(("new_name", self.name.field()));
        }
        body.extend(self.colour.map(|c| ("color", c.field())));
        body.extend(self.about.map(|a| ("description", a.field())));
        // The put back makes the label ready as well as right: an
        // archived label the site still holds comes back with it, by
        // the `archived` flag GitHub's published description names for
        // the label's update.
        body.push(("archived", Field::Flag(false)));
        body
    }
}

/// A label as the repository holds it.
struct Held {
    name: String,
    color: String,
    description: Option<String>,
    /// Whether the site holds the label archived: an archived label
    /// stands, but counts for nothing until it is brought back.
    archived: bool,
}

impl Held {
    /// Whether the label is what `make` makes: its name exactly, and the
    /// colour and the text it gives, a colour in any case (the factory's
    /// vocabulary.rs:59 to 69), and not archived — an archived label is
    /// not ready, whatever it is named by.
    fn is(&self, make: &Make<'_>, colour: Option<&str>, about: Option<&str>) -> bool {
        !self.archived
            && self.name == make.name_text
            && colour.is_none_or(|c| c.eq_ignore_ascii_case(&self.color))
            && about.is_none_or(|a| self.description.as_deref().unwrap_or_default() == a)
    }
}

/// The label `name` as the repository holds it, read once: None where it
/// holds none (404).
fn read_label(body: &[u8]) -> Did<Held> {
    let malformed = Outcome::Unread(Unread::Malformed);
    let v: Value = serde_json::from_slice(body).map_err(|_| malformed.clone())?;
    let text = |k: &str| v.get(k).and_then(Value::as_str).map(str::to_string);
    // GitHub's label carries `archived_at`, the time it was archived,
    // or null where it stands unarchived (its published description).
    let archived = match v.get("archived_at") {
        None | Some(Value::Null) => false,
        Some(at) => at.as_str().map(|_| true).ok_or(malformed.clone())?,
    };
    Ok(Held {
        name: text("name").ok_or(malformed.clone())?,
        color: text("color").ok_or(malformed)?,
        description: text("description"),
        archived,
    })
}

/// The settle of a label made or put back, where the method may read the
/// label: done when the read finds it as it was made.
fn settle_label<T: Transport>(
    s: &mut Settler<'_, T>,
    make: &Make<'_>,
    colour: Option<&str>,
    about: Option<&str>,
) -> Settled<bool> {
    match s.read(
        LABEL,
        &call(vec![("name", make.name_text)]),
        |_, _, body| read_label(body),
    ) {
        Ok(held) if held.is(make, colour, about) => Settled::Done(false),
        _ => Settled::Unknown,
    }
}

/// `make` made by one `labels.create`, and on its 422 put back by one
/// `labels.update` of the same name, and nothing more. `settles` says the
/// method may read the label to settle a write that may have landed;
/// `rename` that the put back takes the name too.
fn make_label<T: Transport>(
    w: &mut Writer<'_, T>,
    make: &Make<'_>,
    settles: bool,
    rename: bool,
) -> Did<()> {
    let colour = make.colour.map(|c| match c {
        Words::Given(g) => g,
        Words::Word(word) => word,
    });
    let about = make.about.map(|a| match a {
        Words::Given(g) => g,
        Words::Word(word) => word,
    });
    let create = Write {
        operation: CREATE,
        arguments: Vec::new(),
        body: Some(make.created()),
        trigger: None,
        taken: Some(HELD),
    };
    let held = |status: u16, _: &[(String, String)], _: &[u8]| Ok(status == HELD);
    let there = if settles {
        w.send_settled(&create, held, |s| settle_label(s, make, colour, about))?
    } else {
        w.send(&create, held)?
    };
    if !there {
        return Ok(());
    }
    path_value("label", make.name_text)?;
    let update = Write {
        operation: UPDATE,
        arguments: vec![("name".to_string(), make.name_text.to_string())],
        body: Some(make.put_back(rename)),
        trigger: Some((CREATE.to_string(), HELD)),
        taken: None,
    };
    let done = |_: u16, _: &[(String, String)], _: &[u8]| Ok(false);
    if settles {
        w.send_settled(&update, done, |s| settle_label(s, make, colour, about))?;
    } else {
        w.send(&update, done)?;
    }
    Ok(())
}

/// `ticket_writes.ensure-mark`: the mark `spec` names made, or brought to
/// its colour and text (the factory's writes.rs:101 to 120, `gh label
/// create --force`). Every word is the call's. A name the `label` path
/// type refuses (one outside its fifty bytes of the table's characters)
/// is `Refused(Invalid)` before any request, since the put back of its
/// 422 could never name it; the dot, the space and the slash of a
/// project's own name are the table's and go, encoded by the host into
/// the one segment. The
/// method reads nothing, so a write that may have landed stays
/// `sent: Maybe`.
pub fn ensure_mark<T: Transport>(w: &mut Writer<'_, T>, spec: &wit_site::MarkSpec) -> Did<()> {
    if !table::is_mark_name(&spec.name) {
        return Err(invalid());
    }
    path_value("label", &spec.name)?;
    let make = Make {
        name: Words::Given(&spec.name),
        colour: spec.colour.as_deref().map(Words::Given),
        about: spec.about.as_deref().map(Words::Given),
        name_text: &spec.name,
    };
    make_label(w, &make, false, false)
}

/// The label of a factory mark, read once, then left where it is right,
/// else made or put back to the table's name, colour and text (the
/// factory's writes.rs:445 to 451, `bring_label`).
fn bring<T: Transport>(
    w: &mut Writer<'_, T>,
    label: &'static str,
    colour: &'static str,
    about: &'static str,
) -> Did<()> {
    let make = Make {
        name: Words::Word(label),
        colour: Some(Words::Word(colour)),
        about: Some(Words::Word(about)),
        name_text: label,
    };
    let held = match w.read(LABEL, &call(vec![("name", label)]), |_, _, body| {
        read_label(body)
    }) {
        Ok(held) => Some(held),
        Err(Outcome::NotFound) => None,
        Err(other) => return Err(unsent(other)),
    };
    if held.is_some_and(|h| h.is(&make, Some(colour), Some(about))) {
        return Ok(());
    }
    make_label(w, &make, true, true)
}

/// The label, colour and text of a factory mark, as src/table.rs's
/// label specs give them, or `Refused(Invalid)` for a mark that is none:
/// a project's own, or one the factory's file does not hold (the
/// factory's writes.rs:85 to 93).
fn factory_spec(mark: &wit_site::Mark) -> Did<(&'static str, &'static str, &'static str)> {
    let spec = table::spec(mark).ok_or_else(invalid)?;
    let label = table::label(&spec.mark).ok_or_else(invalid)?;
    Ok((label, spec.colour, spec.text))
}

/// `ticket_writes.prepare`: every mark of the factory made, or brought
/// to its colour and text. The error names the mark it stopped at, by
/// its name, when it stopped at one, with the outcome it met.
pub fn prepare<T: Transport>(
    w: &mut Writer<'_, T>,
) -> Result<(), (Option<String>, tehas_ports::Outcome)> {
    let mut first = Ok(());
    for spec in &table::LABEL_SPECS {
        let Ok((label, colour, about)) = factory_spec(&spec.mark) else {
            continue;
        };
        let made = bring(w, label, colour, about);
        if let (Ok(()), Err(why)) = (&first, made) {
            first = Err((Some(label.to_string()), why));
        }
    }
    first
}

/// `ticket_writes.prepare-one`: the one mark `mark` made, or brought
/// to its colour and text.
pub fn prepare_one<T: Transport>(w: &mut Writer<'_, T>, mark: &wit_site::Mark) -> Did<()> {
    let (label, colour, about) = factory_spec(mark)?;
    bring(w, label, colour, about)
}

/// `code_host_writes.mark-change`: `mark` put on the change `no`.
pub fn mark_change<T: Transport>(
    w: &mut Writer<'_, T>,
    no: &wit_site::ChangeNo,
    mark: &wit_site::Mark,
) -> Did<()> {
    let (label, number) = (label_of(mark)?, number_of(no)?);
    let pull = pull_before(w, &number)?;
    if !pull.open {
        return Err(invalid());
    }
    if carries(&pull.labels, label.text()) {
        return Ok(());
    }
    add(w, On::Pull, &number, &label)
}

/// `code_host_writes.unmark-change`: `mark` taken off the change `no`.
pub fn unmark_change<T: Transport>(
    w: &mut Writer<'_, T>,
    no: &wit_site::ChangeNo,
    mark: &wit_site::Mark,
) -> Did<()> {
    let (label, number) = (label_of(mark)?, number_of(no)?);
    let pull = pull_before(w, &number)?;
    if !carries(&pull.labels, label.text()) {
        return Ok(());
    }
    remove(w, On::Pull, &number, &label)
}
