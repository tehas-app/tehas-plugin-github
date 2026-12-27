//! The one place a write is sent (tehas-app/tehas-plugin-github#56): every
//! write of the four realm modules (`writes_marks`, `writes_tickets`,
//! `writes_blueprints`, `writes_change`) leaves through a [`Writer`], and
//! nothing else in the crate sends one.
//!
//! The rules are the in-tree adapter's (the factory's
//! console/github/src/port/writes.rs, the settle of `edit`, and
//! console/github/src/port/code_host_writes.rs, `settle`):
//!
//! - A write is sent once. A time limit, a server's error or a refusal
//!   after the send is `Unavailable { sent: Maybe }`: it may have landed,
//!   and it is never sent again. A caller that can tell it apart settles
//!   it by exactly one read through the settle function it gives
//!   ([`Writer::send_settled`]); a caller that cannot leaves it
//!   `sent: Maybe` ([`Writer::send`]). A read that finds the write made
//!   settles it; one that does not find it leaves it `sent: Maybe`, since
//!   it comes inside the site's settle time. The host
//!   asks again once that time is over. Past a write that stays
//!   unsettled, the writer sends nothing more on its call and answers
//!   that same `Maybe`.
//! - A body is built here, and only from the call's own words: the
//!   export collects the words of the port call's arguments when it
//!   makes the writer, and the realm module cannot add to them. Each
//!   [`Field::Given`], [`Field::Givens`] and [`Piece::Given`] is one of
//!   those words, whole and byte for byte; the rest are the code's own
//!   words ([`Field::Word`], [`Field::Words`], [`Piece::Word`],
//!   [`Field::Flag`], [`Field::Null`]). A value that is no word of the call, or a key
//!   named twice, is `Refused(Invalid)` before the send: no byte read
//!   from the site, or made up, reaches a body.
//! - One word of the call may go in slices, each a [`Piece::Cut`], so
//!   that an item's own kept bytes stand in place between them
//!   (tehas-app/tehas-plugin-github#353). The cut rule: a field's cuts,
//!   joined in order, are exactly one word of the call, whole, each byte
//!   once; every cut but the last ends in a line end, and none ends
//!   inside a CRLF; no cut is empty; and only kept pieces or the code's
//!   own words stand between the first cut and the last. A field that
//!   breaks it is `Refused(Invalid)` before the send. So every byte sent
//!   is still the call's, the code's, or the item's own read body.
//! - A path value ([`Write::arguments`]) is held the same way: each is
//!   one of the call's words, whole, or the write is `Refused(Invalid)`
//!   before the send. The one admitted exception is the figure of the
//!   single path row of the carrier table: that one variable of that
//!   one route takes the decimal word of a whole number above zero that
//!   the row-named reading answered on this call, and nothing else
//!   ever travels a path on the strength of a read word.
//! - Two kinds carry the word one of this call's reads answered, each
//!   bound to that read the way [`Piece::Kept`] binds to its read
//!   ([`crate::routes::CARRIED`]): [`Field::Login`] the login an
//!   account read answered, as the one item of an assignees list, and
//!   [`Field::Figure`] a figure an issue read answered its `id` by, a
//!   JSON number of the code's own. Each passes only into the write its
//!   row pairs with its read, and only where the fold holds the word to
//!   the reading its row names: the row's read, asked by its own
//!   argument and not by the item the write itself binds, its answer
//!   this very word, and no reading of those arguments answering
//!   another. A carrier whose read answered no word, or whose reading
//!   the row does not name, is `Refused(Invalid)` before the send.
//! - A call's typed markers give words through a pure [`Render`] the
//!   export applies ([`marker_words`]): the marker bytes a note or a
//!   comment carries count as the call's because they are a function of
//!   its markers alone.
//! - A call makes at most the writes its method's entry of the methods
//!   map names, a conditional one counted: the export gives the writer
//!   that count ([`Writer::capped`]), and before each write the writer
//!   asks the one rule of the cap, `routes::writes_over`, which the Kani
//!   proof of the cap holds, with the writes the call has made and the one
//!   it would make. A write that would go over is `Refused(Unsupported)`,
//!   with nothing sent.
//! - The writer keeps its tally of the writes it asked of the host
//!   ([`Writer::asked`]); the outcome that stops a call is the realm
//!   function's `Err`, which the export writes to the handle's tally
//!   once.
//!
//! The writer is generic over the [`Transport`], so the realm modules
//! drive it over the shell in the component and over a counting fake in
//! their laws.

use tehas_ports::{Outcome, Passing, Pool, Refusal, Sent};

use crate::bindings::exports::tehas::adapter::site as wit_site;
use crate::routes::{self, Call, Kind, Mapping};
use crate::status;
use crate::transport::{self, Transport};

/// What a realm function answers: its value, or the ports' outcome
/// that stopped it, which the export records once on the handle.
pub type Did<V> = Result<V, Outcome>;

/// One piece of a text a body carries.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Piece {
    /// One word the call gave, whole.
    Given(String),
    /// A word of the code's own.
    Word(&'static str),
    /// Bytes the item's own stored body holds: the text a marker edit
    /// keeps, a marker it keeps. It passes only where this call read that
    /// item by the read [`KEPT`] pairs with the write's operation, the
    /// same item by the pair's argument of each, and that read's `body`
    /// holds it whole.
    Kept(String),
    /// A slice of one word the call gave, cut at a line end so that kept
    /// bytes or the code's words can stand between the slices. It passes
    /// only by the cut rule ([`cuts_hold`]): the field's cuts join, in
    /// order, to exactly one word of the call, whole, each byte once;
    /// every cut but the last ends in a line end and none inside a CRLF;
    /// none is empty; and nothing but [`Piece::Kept`] and [`Piece::Word`]
    /// stands between them.
    Cut(String),
}

/// The reads whose stored body a write may keep a piece of, each with
/// the one write it may go to, and the argument that names the item in
/// each: the same item, read then written in one call. A read names an
/// issue by its `number` and the shared issue writes bind it as `no`
/// (src/routes.json, tehas-app/tehas-factory#4684); a
/// comment is its `id` in both.
const KEPT: [(&str, &str, &str, &str); 2] = [
    ("issues.get", "number", "issues.update", "no"),
    ("comments.get", "id", "comments.update", "id"),
];

/// Whether a read of `read` with `read_args` and the write `write` are
/// of the same item by a pair of [`KEPT`]: each names the item by its one
/// argument, and the two values are the same bytes.
fn same_item(read: &str, read_args: &[(String, String)], write: &Write) -> bool {
    KEPT.iter().any(|(r, r_arg, w, w_arg)| {
        *r == read
            && *w == write.operation
            && matches!(
                (read_args, write.arguments.as_slice()),
                ([(a, x)], [(b, y)]) if a == r_arg && b == w_arg && x == y
            )
    })
}

/// One stored body this call read: the read's operation, its
/// arguments, and its answer's `body`.
type Stored = (String, Vec<(String, String)>, String);

/// One word this call's read answered for a carrier: the read's
/// operation, the arguments the read was asked by, the word (a text
/// whole or a figure's decimal word), and whether the answer held it as
/// a JSON number. The arguments ride with the word so the fold can bind
/// a send to the reading its row names, the way [`Stored`] keeps them
/// for [`Piece::Kept`]. A path figure is only ever the decimal word of
/// a JSON number, so the fold reads this flag on the one path row.
struct Carried {
    operation: String,
    arguments: Vec<(String, String)>,
    word: String,
    number: bool,
}

/// The word the answer `v` carries for the read `operation`, by the
/// [`crate::routes::CARRIED`] table: the row's field of the answer,
/// held whole as text or as the decimal word of a whole number, and
/// whether the answer held it as a JSON number. None where the read
/// names no row or the answer holds no word there.
fn carried_word(operation: &str, v: &serde_json::Value) -> Option<(String, bool)> {
    let field = routes::read_field(operation)?;
    match v.get(field)? {
        serde_json::Value::String(word) if !word.is_empty() => Some((word.clone(), false)),
        serde_json::Value::Number(n) if n.is_u64() => Some((n.to_string(), true)),
        _ => None,
    }
}

/// Whether `word` may travel the write `write` by the carrier `row`:
/// the write's argument set is the row's whole on both sides (the body
/// rows' write binds its item by the row's own argument, alone, and
/// the path row's write carries exactly that argument and the position
/// variable holding this word), one of this call's readings the row
/// names, asked by the row's own argument, answered this very word, a
/// path figure only ever the decimal word of a whole number above zero
/// that an answer held as a JSON number; that reading is not of the
/// item the write binds (its argument value is no equal of the bound
/// one, so the word of one item never travels the other's send); and no
/// reading the row names, asked by the same arguments as a reading that
/// gave the word, answered another. This is the fold of tehas-app/
/// tehas-plugin-github#198 item 3: the row names the reading, not just
/// the reader.
fn carried_holds(carried: &[Carried], row: &routes::Carrier, write: &Write, word: &str) -> bool {
    let on_path = matches!(row.position, routes::Position::Path(_));
    // The write's own side of the pair, whole.
    let bound = match row.position {
        routes::Position::Body(_) => {
            let [(name, bound)] = write.arguments.as_slice() else {
                return false;
            };
            if *name != row.write_arg {
                return false;
            }
            bound
        }
        routes::Position::Path(var) => {
            // One figure, one position, one send: the figure's write
            // names nothing but its bound item and the figure itself.
            if write.arguments.len() != 2 || !decimal_figure(word) {
                return false;
            }
            match (
                write.arguments.iter().find(|(n, _)| n == row.write_arg),
                write.arguments.iter().find(|(n, v)| n == var && v == word),
            ) {
                (Some((_, bound)), Some(_)) => bound,
                _ => return false,
            }
        }
    };
    // The readings the row names: the row's read, asked by its one
    // argument.
    let named: Vec<&Carried> = carried
        .iter()
        .filter(|c| {
            c.operation == row.read && c.arguments.len() == 1 && c.arguments[0].0 == row.read_arg
        })
        .collect();
    // The readings that gave the word, none of them of the bound item,
    // a path figure answered as a JSON number alone.
    let gave: Vec<&Carried> = named
        .iter()
        .filter(|c| c.word == word && (!on_path || c.number) && c.arguments[0].1 != *bound)
        .copied()
        .collect();
    if gave.is_empty() {
        return false;
    }
    // Two readings the row names, asked by identical arguments,
    // answering different words: refused.
    gave.iter().all(|c| {
        named
            .iter()
            .all(|n| n.arguments != c.arguments || n.word == word)
    })
}

/// Whether `word` is the decimal word of a whole number above zero as
/// [`crate::writes_tickets::item_id_of`] reads one: digits alone, no
/// leading zero, no sign, and the word of the number itself. A string
/// of digits is not such a word on its own, the answer having to hold
/// the figure as a JSON number besides (the fold's reading side).
fn decimal_figure(word: &str) -> bool {
    word.parse::<u64>()
        .is_ok_and(|n| n > 0 && n.to_string() == word)
}

/// One value of a write's body.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Field {
    /// One word the call gave, whole: a JSON string.
    Given(String),
    /// Words the call gave, each whole: a JSON array of strings.
    Givens(Vec<String>),
    /// A text joined from the call's words and the code's own, in order:
    /// a JSON string.
    Text(Vec<Piece>),
    /// A word of the code's own (a state, a reason, a label of the
    /// code's table): a JSON string.
    Word(&'static str),
    /// Words of the code's own: a JSON array of strings.
    Words(Vec<&'static str>),
    /// A flag of the code's own: a JSON boolean.
    Flag(bool),
    /// A null of the code's own: a JSON null. GitHub takes a thing off
    /// by null alone, so this is the one way a write names a field it
    /// clears: a ticket's target taken off and its type taken off.
    Null,
    /// The login an account read answered on this call, whole, as the
    /// one item of the assignees list of the write
    /// [`crate::routes::CARRIED`] pairs with that read: a JSON array of
    /// the one string. Refused before the send when the read answered
    /// no login, or another one, or when the fold does not bind it to
    /// the reading its row names.
    Login(String),
    /// A figure an issue read answered its `id` by, of the code's own:
    /// a JSON number, into the write [`crate::routes::CARRIED`] pairs
    /// with that read. Refused before the send when the read answered
    /// no figure, or another one, or when the fold does not bind it to
    /// the reading its row names.
    Figure(u64),
}

/// A pure render of one typed marker to the bytes a body carries, or
/// None for a marker it cannot write: a function of the marker alone,
/// which a realm module gives and the export applies to the call's own
/// markers.
pub type Render = fn(&wit_site::Marker) -> Option<String>;

/// The words a call's typed markers give: each marker's bytes as
/// `render` writes them, one word each, in order. The bytes are of the
/// call because they are a pure function of its typed markers, so they
/// count as its words; a marker the render cannot write gives none, and
/// so does a render that gives other bytes when asked again, which is no
/// function of the marker alone. The export adds these to the words it
/// gives the writer; a realm module cannot.
pub fn marker_words(markers: &[wit_site::Marker], render: Render) -> Vec<String> {
    markers
        .iter()
        .filter_map(|marker| match (render(marker), render(marker)) {
            (Some(once), Some(again)) if once == again => Some(once),
            _ => None,
        })
        .collect()
}

/// One write: the mapping's operation, the caller's value of each of its
/// template variables, the body's fields (None for a write with no body,
/// a `DELETE`), the answer a conditional write follows, and the one
/// status besides a 2xx that the call reads itself (the status a
/// conditional write follows, the 422 of a label that is there).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Write {
    /// The operation of the mapping, a rest route on the `writes` pool.
    pub operation: &'static str,
    /// The caller's value of each template variable the host does not fill.
    pub arguments: Vec<(String, String)>,
    /// The body's fields, by key, or no body.
    pub body: Option<Vec<(&'static str, Field)>>,
    /// The operation and status a conditional write follows.
    pub trigger: Option<(String, u16)>,
    /// A status besides a 2xx that reaches the reader rather than the
    /// status table, save an answer the table reads as a write that may
    /// have landed, which is settled.
    pub taken: Option<u16>,
}

/// What one settle read found of a write that may have landed. There is no
/// word for a write that was not made: the read comes right after the lost
/// answer, and for a time after that the site may still make the write, or
/// have made it and not show it. So a thing not found says nothing yet. How
/// long that is stands in the manifest, `adapter.settle_seconds`, and the
/// host reads again once it is over.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Settled<V> {
    /// The write landed: its value.
    Done(V),
    /// The read does not show it, cannot tell, or failed: the write stays
    /// `sent: Maybe`.
    Unknown,
}

/// A reader of an answer the call takes: its status, its headers and
/// its body.
pub trait Reader<V>: FnOnce(u16, &[(String, String)], &[u8]) -> Did<V> {}

impl<V, F: FnOnce(u16, &[(String, String)], &[u8]) -> Did<V>> Reader<V> for F {}

/// The one read a settle may make: a rest `GET` route of the mapping,
/// asked once. A second ask, or an ask of a route that is no read,
/// reaches no host and answers `Refused(Unsupported)`.
pub struct Settler<'s, T: Transport> {
    host: &'s mut T,
    mapping: &'s Mapping,
    asked: bool,
}

impl<T: Transport> Settler<'_, T> {
    /// The settle's one read of `operation` with `call`'s words, its 2xx
    /// read by `read`; a failure is its outcome.
    pub fn read<V>(&mut self, operation: &str, call: &Call, read: impl Reader<V>) -> Did<V> {
        if self.asked {
            return Err(Outcome::Refused(Refusal::Unsupported));
        }
        self.asked = true;
        read_once(self.host, self.mapping, operation, call, read)
    }
}

/// The writer of one port call: the host, the mapping, the actor the
/// handle was opened by, the words of the call, the most writes it may
/// make and the writes it asked of the host, and the write that stays
/// unsettled.
pub struct Writer<'a, T: Transport> {
    host: &'a mut T,
    mapping: Option<&'a Mapping>,
    by: Option<&'a wit_site::Actor>,
    given: Vec<String>,
    most: u32,
    made: Vec<routes::Write>,
    asked: u32,
    unsettled: Option<Outcome>,
    /// The stored body of each item this call read before a write: the
    /// read's operation, its arguments, and its answer's `body`.
    read: Vec<Stored>,
    /// The word each of this call's reads answered for a carrier, by
    /// the [`crate::routes::CARRIED`] table: the read's operation, the
    /// arguments it was asked by, and its answer's word.
    carried: Vec<Carried>,
}

impl<'a, T: Transport> Writer<'a, T> {
    /// A writer over `host` for one port call whose arguments gave the
    /// words `given`, with no cap of its own until [`Writer::capped`]
    /// gives one: the laws of a realm module drive it so, and the export
    /// caps every writer it makes. With no mapping every send and read is
    /// `Refused(Unsupported)`, fail closed.
    pub fn new(
        host: &'a mut T,
        mapping: Option<&'a Mapping>,
        by: Option<&'a wit_site::Actor>,
        given: Vec<String>,
    ) -> Self {
        Self {
            host,
            mapping,
            by,
            given,
            most: u32::MAX,
            made: Vec::new(),
            asked: 0,
            unsettled: None,
            read: Vec::new(),
            carried: Vec::new(),
        }
    }

    /// The writer, held to at most `most` writes on its call: the count
    /// its method's entry of the methods map names.
    pub fn capped(mut self, most: u32) -> Self {
        self.most = most;
        self
    }

    /// The actor the handle was opened by, when the host named one.
    pub fn by(&self) -> Option<&wit_site::Actor> {
        self.by
    }

    /// The words of the call: what a body may carry.
    pub fn given(&self) -> &[String] {
        &self.given
    }

    /// How many writes this call asked of the host.
    pub fn asked(&self) -> u32 {
        self.asked
    }

    /// A read before a write: one rest `GET` route of the mapping with
    /// `call`'s words, its 2xx read by `read`.
    pub fn read<V>(&mut self, operation: &str, call: &Call, read: impl Reader<V>) -> Did<V> {
        let Some(mapping) = self.mapping else {
            return Err(Outcome::Refused(Refusal::Unsupported));
        };
        let mut stored = None;
        let mut carried = None;
        let got = read_once(
            self.host,
            mapping,
            operation,
            call,
            |status, headers, body| {
                let v = serde_json::from_slice::<serde_json::Value>(body).ok();
                stored = v
                    .as_ref()
                    .and_then(|v| v.get("body").and_then(|b| b.as_str()).map(str::to_string));
                carried = v.as_ref().and_then(|v| carried_word(operation, v));
                read(status, headers, body)
            },
        );
        if got.is_ok() {
            if let Some(stored) = stored {
                self.read
                    .push((operation.to_string(), call.arguments.clone(), stored));
            }
            if let Some((word, number)) = carried {
                self.carried.push(Carried {
                    operation: operation.to_string(),
                    arguments: call.arguments.clone(),
                    word,
                    number,
                });
            }
        }
        got
    }

    /// `write`, sent once, its 2xx (or the status it takes) read by
    /// `read`. A write that may have landed stays `sent: Maybe`: nothing
    /// settles it here.
    pub fn send<V>(&mut self, write: &Write, read: impl Reader<V>) -> Did<V> {
        self.send_settled(write, read, |_| Settled::Unknown)
    }

    /// `write`, sent once, its 2xx (or the status it takes) read by
    /// `read`. A write that may have landed (`Unavailable { sent: Maybe }`)
    /// is never sent again: `settle` settles it, and may make exactly one
    /// read. Done is the value; anything else stays `sent: Maybe`, a thing
    /// still as it was before too ([`Settled`]). Every other failure is the write's answer as it is.
    /// A write past the writer's cap reaches no sender, by the one rule
    /// of the cap, `routes::writes_over`: `Refused(Unsupported)` where
    /// this call has sent no write yet, and a write that may have landed
    /// where one has gone already, the call holding a write the site
    /// has.
    pub fn send_settled<V>(
        &mut self,
        write: &Write,
        read: impl Reader<V>,
        settle: impl FnOnce(&mut Settler<'_, T>) -> Settled<V>,
    ) -> Did<V> {
        if let Some(maybe) = &self.unsettled {
            return Err(maybe.clone());
        }
        let Some(mapping) = self.mapping else {
            return Err(Outcome::Refused(Refusal::Unsupported));
        };
        let would = routes::Write {
            operation: write.operation.to_string(),
            conditional: write.trigger.is_some(),
        };
        let mut planned = self.made.clone();
        planned.push(would.clone());
        if routes::writes_over(|op| mapping.is_write(op), self.most, &planned).is_some() {
            // The cap stops the write; what it says depends on whether
            // this call has already sent one. With none gone, the call
            // is refused outright. With a write already made, the call
            // holds a write the site has: the answer is a write that may
            // have landed, never the refusal of a write that sent
            // nothing, so the caller goes back and reads instead of
            // taking the call for nothing done.
            return Err(if self.made.is_empty() {
                Outcome::Refused(Refusal::Unsupported)
            } else {
                Outcome::Unavailable {
                    why: Passing::Unreachable,
                    sent: Sent::Maybe,
                }
            });
        }
        let request = outbound(mapping, write, &self.given, &self.read, &self.carried)
            .map_err(Outcome::Refused)?;
        self.made.push(would);
        self.asked = self.asked.saturating_add(1);
        let met = match self.host.request(&request) {
            Ok(answer) => {
                match status::decode(answer.status, &answer.headers, &answer.body, Pool::Writes) {
                    None => return read(answer.status, &answer.headers, &answer.body),
                    // A status the write takes reaches its reader, save
                    // where the table reads it as a write that may have
                    // landed (a 403 of a limit with no time): that one is
                    // settled below, as any other such answer is.
                    Some(outcome)
                        if write.taken == Some(answer.status) && !may_have_landed(&outcome) =>
                    {
                        return read(answer.status, &answer.headers, &answer.body)
                    }
                    Some(outcome) => outcome,
                }
            }
            Err(error) => transport::failure(error).outcome,
        };
        if !may_have_landed(&met) {
            return Err(met);
        }
        let settled = settle(&mut Settler {
            host: &mut *self.host,
            mapping,
            asked: false,
        });
        match settled {
            Settled::Done(value) => Ok(value),
            Settled::Unknown => {
                self.unsettled = Some(met.clone());
                Err(met)
            }
        }
    }
}

/// Whether `outcome` is a write that may have landed, which only a
/// settle can tell.
pub fn may_have_landed(outcome: &Outcome) -> bool {
    matches!(
        outcome,
        Outcome::Unavailable {
            sent: Sent::Maybe,
            ..
        }
    )
}

/// The request of `write`, or the refusal that keeps it from the host:
/// an operation that is no rest write of the mapping is `Unsupported`;
/// a path value or a body value that is no word of `given`, or words the
/// builder cannot build from, is `Invalid`.
fn outbound(
    mapping: &Mapping,
    write: &Write,
    given: &[String],
    read: &[Stored],
    carried: &[Carried],
) -> Result<transport::Outbound, Refusal> {
    let is_rest_write = mapping.route(write.operation).is_some_and(|route| {
        route.kind == Kind::Rest && route.method.as_deref().is_some_and(|m| m != "GET")
    }) && mapping.is_write(write.operation);
    if !is_rest_write {
        return Err(Refusal::Unsupported);
    }
    // A path value is one of the call's words, whole, as a body's is: no
    // byte read from the site, or made up, picks what a write reaches.
    // The one exception is the figure of the single path row the carrier
    // table names for this write, if it has one: that argument is exempt
    // from the call's words alone, and the fold below holds it to its
    // row-named reading, refusing the send before any byte goes out.
    let path = routes::path_row(write.operation);
    let carried_var = path.map(|row| match row.position {
        routes::Position::Path(var) => var,
        routes::Position::Body(_) => "",
    });
    if write.arguments.iter().any(|(name, value)| {
        Some(name.as_str()) != carried_var && !given.iter().any(|g| g == value)
    }) {
        return Err(Refusal::Invalid);
    }
    if let Some(row) = path {
        // One figure, one position, one send: the remove route carries
        // no body, and its figure is only the word its row-named
        // reading answered.
        let word = write
            .arguments
            .iter()
            .find(|(name, _)| Some(name.as_str()) == carried_var)
            .map(|(_, value)| value.as_str());
        match (word, &write.body) {
            (Some(word), None) if carried_holds(carried, row, write, word) => {}
            _ => return Err(Refusal::Invalid),
        }
    }
    let body = match &write.body {
        None => None,
        Some(fields) => {
            let stored: Vec<&str> = read
                .iter()
                .filter(|(op, arguments, _)| same_item(op, arguments, write))
                .map(|(_, _, body)| body.as_str())
                .collect();
            Some(body_of(fields, given, &stored, write, carried).ok_or(Refusal::Invalid)?)
        }
    };
    let call = Call {
        arguments: write.arguments.clone(),
        query: Vec::new(),
        variables: Vec::new(),
        body,
        trigger: write.trigger.clone(),
    };
    routes::request(mapping, write.operation, &call).map_err(|_| Refusal::Invalid)
}

/// The body's bytes, a JSON object of `fields`, or None when a value is
/// no word of `given`, a kept piece no body of `stored` holds, a carrier
/// no reading the write's row names answered for this write, or a key is
/// named twice.
fn body_of(
    fields: &[(&'static str, Field)],
    given: &[String],
    stored: &[&str],
    write: &Write,
    carried: &[Carried],
) -> Option<Vec<u8>> {
    let of_the_call = |word: &String| given.iter().any(|g| g == word);
    let mut object = serde_json::Map::new();
    for (key, field) in fields {
        let value = match field {
            Field::Given(word) if of_the_call(word) => serde_json::Value::from(word.as_str()),
            Field::Givens(words) if words.iter().all(of_the_call) => {
                serde_json::Value::from(words.clone())
            }
            Field::Text(pieces) => {
                if !cuts_hold(pieces, given) {
                    return None;
                }
                let mut text = String::new();
                for piece in pieces {
                    match piece {
                        Piece::Given(word) if of_the_call(word) => text.push_str(word),
                        Piece::Word(word) => text.push_str(word),
                        Piece::Kept(bytes) if stored.iter().any(|b| b.contains(bytes.as_str())) => {
                            text.push_str(bytes)
                        }
                        Piece::Cut(slice) => text.push_str(slice),
                        Piece::Given(_) | Piece::Kept(_) => return None,
                    }
                }
                serde_json::Value::from(text)
            }
            Field::Word(word) => serde_json::Value::from(*word),
            Field::Words(words) => serde_json::Value::from(words.clone()),
            Field::Flag(flag) => serde_json::Value::from(*flag),
            Field::Null => serde_json::Value::Null,
            Field::Login(word)
                if routes::body_row(write.operation, key).is_some_and(|row| {
                    row.field == "login" && carried_holds(carried, row, write, word)
                }) =>
            {
                serde_json::Value::from(vec![word.as_str()])
            }
            Field::Figure(figure)
                if routes::body_row(write.operation, key).is_some_and(|row| {
                    row.field == "id" && carried_holds(carried, row, write, &figure.to_string())
                }) =>
            {
                serde_json::Value::from(*figure)
            }
            Field::Given(_) | Field::Givens(_) | Field::Login(_) | Field::Figure(_) => return None,
        };
        if object.insert((*key).to_string(), value).is_some() {
            return None;
        }
    }
    Some(serde_json::Value::Object(object).to_string().into_bytes())
}

/// Whether the cuts of a text field keep the cut rule ([`Piece::Cut`]):
/// none, or their join in order is exactly one word of `given`, every
/// cut but the last ends in a line end and none between the CR and the LF
/// of a CRLF, none is empty, and only kept pieces and the code's words
/// stand between the first cut and the last. A kept piece is held to its
/// read by [`body_of`] as everywhere.
fn cuts_hold(pieces: &[Piece], given: &[String]) -> bool {
    let cuts: Vec<usize> = pieces
        .iter()
        .enumerate()
        .filter(|(_, p)| matches!(p, Piece::Cut(_)))
        .map(|(i, _)| i)
        .collect();
    let (Some(&first), Some(&last)) = (cuts.first(), cuts.last()) else {
        return true;
    };
    let mut word = String::new();
    for (i, piece) in pieces.iter().enumerate().take(last + 1).skip(first) {
        match piece {
            Piece::Cut(slice) => {
                let at_line_end = slice.ends_with('\n') || slice.ends_with('\r');
                if slice.is_empty() || (i != last && !at_line_end) {
                    return false;
                }
                if word.ends_with('\r') && slice.starts_with('\n') {
                    return false;
                }
                word.push_str(slice);
            }
            Piece::Kept(_) | Piece::Word(_) => {}
            Piece::Given(_) => return false,
        }
    }
    given.contains(&word)
}

/// One read of a rest `GET` route of the mapping, asked of `host` once;
/// an operation that is no such route reaches no host. A 2xx reaches
/// `read`; every other answer is read by the status table, and a host's
/// error by its table.
fn read_once<T: Transport, V>(
    host: &mut T,
    mapping: &Mapping,
    operation: &str,
    call: &Call,
    read: impl Reader<V>,
) -> Did<V> {
    let Some(route) = mapping.route(operation) else {
        return Err(Outcome::Refused(Refusal::Unsupported));
    };
    if route.kind != Kind::Rest
        || route.method.as_deref().unwrap_or("GET") != "GET"
        || mapping.is_write(operation)
    {
        return Err(Outcome::Refused(Refusal::Unsupported));
    }
    let pool = status::pool(route.pools.first().map(String::as_str));
    let request = routes::request(mapping, operation, call)
        .map_err(|_| Outcome::Refused(Refusal::Invalid))?;
    match host.request(&request) {
        Ok(answer) => match status::decode(answer.status, &answer.headers, &answer.body, pool) {
            None => read(answer.status, &answer.headers, &answer.body),
            Some(outcome) => Err(outcome),
        },
        Err(error) => Err(transport::failure(error).outcome),
    }
}

/// The arguments of a read of the issue or the change `number`.
pub(crate) fn arguments(number: &str) -> Vec<(String, String)> {
    vec![("number".to_string(), number.to_string())]
}

/// The arguments of a write to the issue `number`, a comment on a change
/// among them: the shared issue writes bind their issue as the intent's `no`
/// (src/routes.json, tehas-app/tehas-factory#4684), which the host fills and
/// holds to the call's own.
pub(crate) fn bound(number: &str) -> Vec<(String, String)> {
    vec![("no".to_string(), number.to_string())]
}

/// A failure of a read before any write, with nothing sent: whatever
/// it met, a passing failure of the read says no write left (the
/// factory's port/mod.rs:55-63, `unsent`). The one copy the realms
/// share.
pub fn unsent(o: Outcome) -> Outcome {
    match o {
        Outcome::Unavailable { why, .. } => Outcome::Unavailable {
            why,
            sent: Sent::No,
        },
        other => other,
    }
}

/// Whether a comment as GitHub answers it was written by an App
/// account: its `user` has an account id and the type `Bot`, as the
/// comment edit holds its author. A settle takes a comment it finds as
/// the one it sent only then; the component knows no account id of the
/// factory's own, so this is the most it can hold the author to.
pub fn by_an_app(comment: &serde_json::Value) -> bool {
    let user = comment.get("user");
    user.and_then(|u| u.get("id"))
        .and_then(serde_json::Value::as_u64)
        .is_some()
        && user
            .and_then(|u| u.get("type"))
            .and_then(serde_json::Value::as_str)
            == Some("Bot")
}

/// The refusal of a write the plugin does not serve: the ports'
/// `Refused(Unsupported)`, with nothing sent.
pub fn unsupported<V>() -> Did<V> {
    Err(Outcome::Refused(Refusal::Unsupported))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bindings::tehas::adapter::outcome::Sent as WorldSent;
    use crate::transport::{Answer as HostAnswer, Error, Outbound};
    use tehas_ports::Passing;

    /// A counting fake host: every request it is asked, and its replies
    /// in turn, the last one again past them.
    struct Counting {
        asked: Vec<Outbound>,
        replies: Vec<Result<HostAnswer, Error>>,
    }

    impl Transport for Counting {
        fn request(&mut self, request: &Outbound) -> Result<HostAnswer, Error> {
            self.asked.push(request.clone());
            match self.replies.len() {
                0 => Err(Error::Refused(crate::transport::Rule::Route)),
                1 => self.replies[0].clone(),
                _ => self.replies.remove(0),
            }
        }
    }

    fn host(replies: Vec<Result<HostAnswer, Error>>) -> Counting {
        Counting {
            asked: Vec::new(),
            replies,
        }
    }

    fn status(code: u16, body: &str) -> Result<HostAnswer, Error> {
        Ok(HostAnswer {
            status: code,
            headers: Vec::new(),
            body: body.as_bytes().to_vec(),
        })
    }

    fn mapping() -> Mapping {
        routes::load(include_str!("routes.json")).expect("the committed mapping")
    }

    /// The words of the call the laws make: a mark's name and colour.
    fn given() -> Vec<String> {
        vec!["needs-work".to_string(), "ff0000".to_string()]
    }

    /// A label made from the call's words: the committed write route
    /// with no template word of the caller's.
    fn create(name: &str) -> Write {
        Write {
            operation: "labels.create",
            arguments: Vec::new(),
            body: Some(vec![
                ("name", Field::Given(name.to_string())),
                ("color", Field::Given("ff0000".to_string())),
            ]),
            trigger: None,
            taken: None,
        }
    }

    /// The settle read the laws make: the notes of ticket 7.
    fn notes() -> Call {
        Call {
            arguments: vec![("number".to_string(), "7".to_string())],
            query: Vec::new(),
            variables: Vec::new(),
            body: None,
            trigger: None,
        }
    }

    fn maybe(why: Passing) -> Outcome {
        Outcome::Unavailable {
            why,
            sent: Sent::Maybe,
        }
    }

    fn landed(status: u16, _: &[(String, String)], body: &[u8]) -> Did<(u16, Vec<u8>)> {
        Ok((status, body.to_vec()))
    }

    /// A write is sent once, its body the call's words, and its 2xx is
    /// the value its reader gives.
    #[test]
    fn a_write_is_sent_once_with_the_calls_words() {
        let m = mapping();
        let mut fake = host(vec![status(201, "{}")]);
        let mut w = Writer::new(&mut fake, Some(&m), None, given());
        let got = w.send(&create("needs-work"), landed);
        assert_eq!(got, Ok((201, b"{}".to_vec())));
        assert_eq!(w.asked(), 1);
        assert_eq!(fake.asked.len(), 1);
        let sent = &fake.asked[0];
        assert_eq!(sent.method, "POST");
        let body: serde_json::Value =
            serde_json::from_slice(sent.body.as_deref().unwrap_or_default()).expect("json");
        assert_eq!(
            body,
            serde_json::json!({ "name": "needs-work", "color": "ff0000" })
        );
    }

    /// A time limit after the send is `sent: Maybe`, and the write is
    /// never sent again: not by this send, and not by a later one on the
    /// same call, which answers the same `Maybe` and asks nothing.
    #[test]
    fn a_timeout_after_the_send_is_sent_maybe_and_never_resent() {
        let m = mapping();
        let mut fake = host(vec![Err(Error::Timeout(WorldSent::Maybe))]);
        let mut w = Writer::new(&mut fake, Some(&m), None, given());
        assert_eq!(
            w.send(&create("needs-work"), landed),
            Err(maybe(Passing::Timeout))
        );
        assert_eq!(
            w.send(&create("needs-work"), landed),
            Err(maybe(Passing::Timeout))
        );
        assert_eq!(w.asked(), 1);
        assert_eq!(
            fake.asked.len(),
            1,
            "a write that may have landed was sent again"
        );
    }

    /// A server's error after the send (any 5xx) is `sent: Maybe`, and
    /// the write is never sent again.
    #[test]
    fn a_5xx_after_the_send_is_sent_maybe_and_never_resent() {
        for code in [500, 502, 503, 599] {
            let m = mapping();
            let mut fake = host(vec![status(code, "")]);
            let mut w = Writer::new(&mut fake, Some(&m), None, given());
            assert_eq!(
                w.send(&create("needs-work"), landed),
                Err(maybe(Passing::Server)),
                "{code}"
            );
            assert_eq!(
                w.send(&create("needs-work"), landed),
                Err(maybe(Passing::Server)),
                "{code}"
            );
            assert_eq!(fake.asked.len(), 1, "{code}: sent again");
        }
    }

    /// A write that may have landed is settled by exactly one read: the
    /// read that finds it done answers done, with the one write and the
    /// one read asked and nothing more.
    #[test]
    fn a_settle_read_that_finds_the_write_done_answers_done() {
        for met in [
            Err(Error::Timeout(WorldSent::Maybe)),
            Err(Error::Unavailable(WorldSent::Maybe)),
            Err(Error::RefusedAfterSend(crate::transport::Rule::Redirect)),
            status(500, ""),
        ] {
            let m = mapping();
            let mut fake = host(vec![met.clone(), status(200, "[]")]);
            let mut w = Writer::new(&mut fake, Some(&m), None, given());
            let got = w.send_settled(&create("needs-work"), landed, |s| {
                match s.read("tickets.notes", &notes(), landed) {
                    Ok(_) => Settled::Done((201, b"settled".to_vec())),
                    Err(_) => Settled::Unknown,
                }
            });
            assert_eq!(got, Ok((201, b"settled".to_vec())), "{met:?}");
            assert_eq!(fake.asked.len(), 2, "{met:?}");
            assert_eq!(fake.asked[0].method, "POST");
            assert_eq!(fake.asked[1].method, "GET");
            assert_eq!(fake.asked[1].body, None);
        }
    }

    /// A writer that has sent no write yet refuses its first write past
    /// the cap, `Refused(Unsupported)` with nothing sent, through the cap
    /// the harness proves (`routes::writes_over`); capped at two, a write
    /// and a conditional follow both leave.
    #[test]
    fn a_write_past_the_cap_is_refused_before_the_send() {
        let m = mapping();
        let mut fake = host(vec![status(201, "{}")]);
        let mut w = Writer::new(&mut fake, Some(&m), None, given()).capped(0);
        assert_eq!(
            w.send(&create("needs-work"), landed),
            Err(Outcome::Refused(Refusal::Unsupported))
        );
        assert_eq!(w.asked(), 0);
        assert!(fake.asked.is_empty(), "a write past the cap was sent");

        let mut fake = host(vec![status(422, "{}"), status(200, "{}")]);
        let mut w = Writer::new(&mut fake, Some(&m), None, given()).capped(2);
        let mut first = create("needs-work");
        first.taken = Some(422);
        assert!(w.send(&first, landed).is_ok());
        let follow = Write {
            operation: "labels.update",
            arguments: vec![("name".to_string(), "needs-work".to_string())],
            body: Some(vec![("color", Field::Given("ff0000".to_string()))]),
            trigger: Some(("labels.create".to_string(), 422)),
            taken: None,
        };
        assert!(w.send(&follow, landed).is_ok());
        assert_eq!(fake.asked.len(), 2);
    }

    /// A cap that trips after a write has already gone on this call
    /// answers a write that may have landed, never the refusal of a
    /// write that sent nothing: the call holds a write the site has, and
    /// a caller told that nothing happened would make it again. The
    /// refused write asks nothing, plain and conditional alike, as the
    /// step's `stop` in `writes_tickets` holds the same rule for a whole
    /// step.
    #[test]
    fn a_cap_that_trips_after_a_write_answers_a_write_that_may_have_landed() {
        let m = mapping();
        let mut fake = host(vec![status(201, "{}")]);
        let mut w = Writer::new(&mut fake, Some(&m), None, given()).capped(1);
        assert!(w.send(&create("needs-work"), landed).is_ok());
        assert_eq!(
            w.send(&create("needs-work"), landed),
            Err(maybe(Passing::Unreachable))
        );
        assert_eq!(w.asked(), 1);
        assert_eq!(fake.asked.len(), 1, "a write past the cap was sent");

        let mut fake = host(vec![status(422, "{}"), status(200, "{}")]);
        let mut w = Writer::new(&mut fake, Some(&m), None, given()).capped(1);
        let mut first = create("needs-work");
        first.taken = Some(422);
        assert!(w.send(&first, landed).is_ok());
        let follow = Write {
            operation: "labels.update",
            arguments: vec![("name".to_string(), "needs-work".to_string())],
            body: Some(vec![("color", Field::Given("ff0000".to_string()))]),
            trigger: Some(("labels.create".to_string(), 422)),
            taken: None,
        };
        assert_eq!(w.send(&follow, landed), Err(maybe(Passing::Unreachable)));
        assert_eq!(
            fake.asked.len(),
            1,
            "a conditional follow past the cap was sent"
        );
    }

    /// A settle reads once: a second read in the same settle asks no
    /// host and is refused; a settle that cannot tell leaves the write
    /// `sent: Maybe`, never sent again.
    #[test]
    fn a_settle_reads_once_and_an_unsettled_write_stays_maybe() {
        let m = mapping();
        let mut fake = host(vec![status(503, ""), status(200, "[]")]);
        let mut w = Writer::new(&mut fake, Some(&m), None, given());
        let got = w.send_settled(&create("needs-work"), landed, |s| {
            let first = s.read("tickets.notes", &notes(), landed);
            let second = s.read("tickets.notes", &notes(), landed);
            assert!(first.is_ok());
            assert_eq!(second, Err(Outcome::Refused(Refusal::Unsupported)));
            Settled::Unknown
        });
        assert_eq!(got, Err(maybe(Passing::Server)));
        assert_eq!(
            w.send(&create("needs-work"), landed),
            Err(maybe(Passing::Server))
        );
        assert_eq!(fake.asked.len(), 2, "one write and one settle read");
    }

    /// A settle may read only: a write route asked through it reaches no
    /// host.
    #[test]
    fn a_settle_cannot_send() {
        let m = mapping();
        let mut fake = host(vec![status(500, "")]);
        let mut w = Writer::new(&mut fake, Some(&m), None, given());
        let got = w.send_settled(&create("needs-work"), landed, |s| {
            assert_eq!(
                s.read("labels.create", &notes(), landed),
                Err(Outcome::Refused(Refusal::Unsupported))
            );
            Settled::Unknown
        });
        assert_eq!(got, Err(maybe(Passing::Server)));
        assert_eq!(fake.asked.len(), 1);
    }

    /// A failure that says nothing left, or a refusal of the site, is
    /// the write's answer as it is: no settle runs.
    #[test]
    fn a_write_that_did_not_leave_is_not_settled() {
        for (met, want) in [
            (
                Err(Error::Timeout(WorldSent::No)),
                Outcome::Unavailable {
                    why: Passing::Timeout,
                    sent: Sent::No,
                },
            ),
            (
                Err(Error::Refused(crate::transport::Rule::Body)),
                Outcome::Refused(Refusal::Invalid),
            ),
            (status(404, ""), Outcome::NotFound),
            (status(401, ""), Outcome::SignedOut),
            (status(403, "{}"), Outcome::Forbidden),
            (status(422, "{}"), Outcome::Refused(Refusal::Invalid)),
        ] {
            let m = mapping();
            let mut fake = host(vec![met.clone()]);
            let mut w = Writer::new(&mut fake, Some(&m), None, given());
            let got = w.send_settled(&create("needs-work"), landed, |_| {
                Settled::Done((0, b"a settle ran".to_vec()))
            });
            assert_eq!(got, Err(want), "{met:?}");
            assert_eq!(fake.asked.len(), 1, "{met:?}");
        }
    }

    /// A body value that is no word of the call is refused,
    /// `Refused(Invalid)`, before the send: whole or as a piece of a
    /// text, alone or in a list; so is a body that names a key twice.
    ///
    /// A word may go as cuts ([`Piece::Cut`]) only by the cut rule: the
    /// cuts of a field, joined in order, are exactly one word of the
    /// call, whole, each byte once; every cut but the last ends in a line
    /// end, and none splits a CRLF; no cut is empty; and only kept bytes
    /// or the code's own words stand between the cuts. A skipped byte, a
    /// repeated byte, cuts out of order, a cut mid-line, cuts from two
    /// words, and a word of the call between the cuts are each refused;
    /// a word cut at its line ends around kept bytes is sent.
    #[test]
    fn a_body_byte_not_from_the_call_is_refused_before_the_send() {
        let foreign = |body: Vec<(&'static str, Field)>| Write {
            operation: "labels.create",
            arguments: Vec::new(),
            body: Some(body),
            trigger: None,
            taken: None,
        };
        let cases = [
            create("needs-work!"),
            create("needs"),
            create("needs-work needs-work"),
            foreign(vec![(
                "name",
                Field::Givens(vec![
                    "needs-work".to_string(),
                    "read-from-the-site".to_string(),
                ]),
            )]),
            foreign(vec![(
                "name",
                Field::Text(vec![
                    Piece::Given("needs-work".to_string()),
                    Piece::Given("work".to_string()),
                ]),
            )]),
            foreign(vec![
                ("name", Field::Given("needs-work".to_string())),
                ("name", Field::Word("other")),
            ]),
        ];
        for write in cases {
            let m = mapping();
            let mut fake = host(vec![status(201, "{}")]);
            let mut w = Writer::new(&mut fake, Some(&m), None, given());
            assert_eq!(
                w.send(&write, landed),
                Err(Outcome::Refused(Refusal::Invalid)),
                "{write:?}"
            );
            assert_eq!(w.asked(), 0, "{write:?}");
            assert!(fake.asked.is_empty(), "{write:?}: sent");
        }

        // The cuts, over issue 7 as read in this call: its stored body
        // holds the marker kept between the cuts.
        let word = "One.\nTwo.\nThree.";
        let crlf = "Six.\r\nSeven.";
        let words = || {
            let mut words = given();
            words.extend([word.to_string(), "Four.\nFive.".to_string()]);
            words.extend([crlf.to_string(), "7".to_string()]);
            words
        };
        let marker = "<!-- tehas:hold-cleared -->";
        let stored = serde_json::json!({
            "number": 7,
            "body": format!("One.\n{marker}\nTwo.\nThree."),
        })
        .to_string();
        let cut = |s: &str| Piece::Cut(s.to_string());
        let kept = || Piece::Kept(marker.to_string());
        let end = || Piece::Word("\n");
        let update = |pieces: Vec<Piece>| Write {
            operation: "issues.update",
            arguments: vec![("no".to_string(), "7".to_string())],
            body: Some(vec![("body", Field::Text(pieces))]),
            trigger: None,
            taken: None,
        };
        let refused = [
            (
                "a skipped byte",
                vec![cut("One.\n"), kept(), end(), cut("wo.\nThree.")],
            ),
            (
                "a repeated byte",
                vec![cut("One.\n"), kept(), end(), cut("\nTwo.\nThree.")],
            ),
            (
                "cuts out of order",
                vec![cut("Two.\n"), kept(), end(), cut("One.\n"), cut("Three.")],
            ),
            (
                "a cut mid-line",
                vec![cut("One.\nTw"), kept(), end(), cut("o.\nThree.")],
            ),
            (
                "cuts from two words",
                vec![cut("One.\nTwo.\n"), kept(), end(), cut("Five.")],
            ),
            (
                "a word of the call between the cuts",
                vec![
                    cut("One.\n"),
                    Piece::Given("needs-work".to_string()),
                    cut("Two.\nThree."),
                ],
            ),
            ("an empty cut", vec![cut(""), kept(), end(), cut(word)]),
            (
                "a cut inside a CRLF",
                vec![cut("Six.\r"), kept(), cut("\nSeven.")],
            ),
            (
                "bytes no read holds between the cuts",
                vec![
                    cut("One.\n"),
                    Piece::Kept("Not stored.".to_string()),
                    cut("Two.\nThree."),
                ],
            ),
        ];
        // Every case is tried before the law fails, so a failure names
        // each one.
        let mut wrong = Vec::new();
        for (case, pieces) in refused {
            let mut fake = host(vec![status(200, &stored), status(200, "{}")]);
            let m = mapping();
            let mut w = Writer::new(&mut fake, Some(&m), None, words());
            assert!(w.read("issues.get", &notes(), landed).is_ok(), "{case}");
            let got = w.send(&update(pieces), landed);
            if got != Err(Outcome::Refused(Refusal::Invalid)) || fake.asked.len() != 1 {
                wrong.push((case, got));
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
        let mut fake = host(vec![status(200, &stored), status(200, "{}")]);
        let m = mapping();
        let mut w = Writer::new(&mut fake, Some(&m), None, words());
        assert!(w.read("issues.get", &notes(), landed).is_ok());
        let pieces = vec![cut("One.\n"), kept(), end(), cut("Two.\nThree.")];
        assert!(
            w.send(&update(pieces), landed).is_ok(),
            "a word cut at its line ends"
        );
        assert_eq!(fake.asked.len(), 2);
        let body: serde_json::Value =
            serde_json::from_slice(fake.asked[1].body.as_deref().unwrap_or_default())
                .expect("a JSON body");
        assert_eq!(
            body,
            serde_json::json!({ "body": format!("One.\n{marker}\nTwo.\nThree.") })
        );
    }

    /// The code's own words and the call's join into a text, and the
    /// list and the flag kinds build as JSON.
    #[test]
    fn a_body_joins_the_calls_words_with_the_codes_own() {
        let m = mapping();
        let mut fake = host(vec![status(201, "{}")]);
        let mut w = Writer::new(&mut fake, Some(&m), None, given());
        let write = Write {
            operation: "labels.create",
            arguments: Vec::new(),
            body: Some(vec![
                (
                    "name",
                    Field::Text(vec![
                        Piece::Word("x:"),
                        Piece::Given("needs-work".to_string()),
                    ]),
                ),
                ("labels", Field::Givens(given())),
                ("words", Field::Words(vec!["a", "b"])),
                ("state", Field::Word("closed")),
                ("draft", Field::Flag(true)),
            ]),
            trigger: None,
            taken: None,
        };
        assert!(w.send(&write, landed).is_ok());
        let body: serde_json::Value =
            serde_json::from_slice(fake.asked[0].body.as_deref().unwrap_or_default())
                .expect("json");
        assert_eq!(
            body,
            serde_json::json!({
                "name": "x:needs-work",
                "labels": ["needs-work", "ff0000"],
                "words": ["a", "b"],
                "state": "closed",
                "draft": true,
            })
        );
    }

    /// Only a write route of the mapping is sent: a read, a name the
    /// mapping does not hold, or a writer with no mapping at all is
    /// `Refused(Unsupported)` before any request.
    #[test]
    fn only_a_write_route_is_sent() {
        let m = mapping();
        for operation in ["tickets.notes", "no.such"] {
            let mut fake = host(vec![status(201, "{}")]);
            let mut w = Writer::new(&mut fake, Some(&m), None, given());
            let write = Write {
                operation,
                arguments: vec![("number".to_string(), "7".to_string())],
                body: None,
                trigger: None,
                taken: None,
            };
            assert_eq!(
                w.send(&write, landed),
                Err(Outcome::Refused(Refusal::Unsupported)),
                "{operation}"
            );
            assert!(fake.asked.is_empty(), "{operation}");
        }
        let mut fake = host(vec![status(201, "{}")]);
        let mut w = Writer::new(&mut fake, None, None, given());
        assert_eq!(
            w.send(&create("needs-work"), landed),
            Err(Outcome::Refused(Refusal::Unsupported))
        );
        assert_eq!(
            w.read("tickets.notes", &notes(), landed),
            Err(Outcome::Refused(Refusal::Unsupported))
        );
        assert!(fake.asked.is_empty());
    }

    /// A conditional write follows the status it names: the status the
    /// first write takes reaches its reader, and the follow carries its
    /// trigger; a status no write takes is read by the table.
    #[test]
    fn a_conditional_write_follows_the_status_it_takes() {
        let m = mapping();
        let mut fake = host(vec![status(422, "{}"), status(200, "{}")]);
        let mut w = Writer::new(&mut fake, Some(&m), None, given());
        let mut first = create("needs-work");
        first.taken = Some(422);
        assert_eq!(w.send(&first, landed), Ok((422, b"{}".to_vec())));
        let follow = Write {
            operation: "labels.update",
            arguments: vec![("name".to_string(), "needs-work".to_string())],
            body: Some(vec![("color", Field::Given("ff0000".to_string()))]),
            trigger: Some(("labels.create".to_string(), 422)),
            taken: None,
        };
        assert_eq!(w.send(&follow, landed), Ok((200, b"{}".to_vec())));
        assert_eq!(fake.asked.len(), 2);
        assert_eq!(fake.asked[1].method, "PATCH");

        let mut fake = host(vec![status(422, "{}")]);
        let mut w = Writer::new(&mut fake, Some(&m), None, given());
        assert_eq!(
            w.send(&create("needs-work"), landed),
            Err(Outcome::Refused(tehas_ports::Refusal::Invalid)),
            "a 422 no write takes is read by the table, which names it the refusal for content"
        );
    }

    /// A kept piece passes only into the write its read pairs with, on
    /// the same item, and only where that read's stored body holds it:
    /// read from issue 7, it reaches issue 7's update and no other route
    /// or item.
    #[test]
    fn a_kept_piece_reaches_only_the_same_items_paired_write() {
        let issue = |n: &str| Call {
            arguments: vec![("number".to_string(), n.to_string())],
            ..notes()
        };
        // The committed table: issues.get names the issue `number`, and
        // issues.update binds it as the intent's `no`.
        let m = mapping();
        let words = || {
            let mut words = given();
            words.extend(["7".to_string(), "8".to_string()]);
            words
        };
        let write = |n: &str, kept: &str| Write {
            operation: "issues.update",
            arguments: vec![("no".to_string(), n.to_string())],
            body: Some(vec![(
                "body",
                Field::Text(vec![Piece::Kept(kept.to_string())]),
            )]),
            trigger: None,
            taken: None,
        };
        let stored = r#"{"number": 7, "body": "Old text.\n\n<!-- tehas:hold-cleared -->"}"#;
        for (n, kept, sent) in [
            ("7", "Old text.", true),
            ("7", "<!-- tehas:hold-cleared -->", true),
            ("7", "Text not stored.", false),
            ("8", "Old text.", false),
        ] {
            let mut fake = host(vec![status(200, stored), status(200, "{}")]);
            let mut w = Writer::new(&mut fake, Some(&m), None, words());
            assert!(w.read("issues.get", &issue("7"), landed).is_ok());
            let got = w.send(&write(n, kept), landed);
            assert_eq!(got.is_ok(), sent, "{n} {kept}");
            assert_eq!(fake.asked.len(), if sent { 2 } else { 1 }, "{n} {kept}");
            if sent {
                let body: serde_json::Value =
                    serde_json::from_slice(fake.asked[1].body.as_deref().unwrap_or_default())
                        .expect("a JSON body");
                assert_eq!(body, serde_json::json!({ "body": kept }));
            }
        }
        // Read by another route, the same item: not kept.
        let mut fake = host(vec![status(200, stored), status(200, "{}")]);
        let mut w = Writer::new(&mut fake, Some(&m), None, words());
        assert!(w.read("tickets.notes", &issue("7"), landed).is_ok());
        assert_eq!(
            w.send(&write("7", "Old text."), landed),
            Err(Outcome::Refused(Refusal::Invalid))
        );
        // A write that names its issue by another argument than the
        // pair's: not the same item, not kept.
        let mut fake = host(vec![status(200, stored), status(200, "{}")]);
        let mut w = Writer::new(&mut fake, Some(&m), None, words());
        assert!(w.read("issues.get", &issue("7"), landed).is_ok());
        let mut other = write("7", "Old text.");
        other.arguments = vec![("number".to_string(), "7".to_string())];
        assert_eq!(
            w.send(&other, landed),
            Err(Outcome::Refused(Refusal::Invalid))
        );
        // A kept piece with no read before it: refused.
        let mut fake = host(vec![status(200, "{}")]);
        let mut w = Writer::new(&mut fake, Some(&m), None, words());
        assert_eq!(
            w.send(&write("7", "Old text."), landed),
            Err(Outcome::Refused(Refusal::Invalid))
        );
        assert!(fake.asked.is_empty());
    }

    /// A read before a write asks one `GET` route, and a write route
    /// asked as a read reaches no host.
    #[test]
    fn a_read_before_a_write_asks_only_a_read() {
        let m = mapping();
        let mut fake = host(vec![status(200, "[]")]);
        let mut w = Writer::new(&mut fake, Some(&m), None, given());
        assert_eq!(
            w.read("tickets.notes", &notes(), landed),
            Ok((200, b"[]".to_vec()))
        );
        assert_eq!(
            w.read("labels.create", &notes(), landed),
            Err(Outcome::Refused(Refusal::Unsupported))
        );
        assert_eq!(w.asked(), 0, "a read is no write");
        assert_eq!(fake.asked.len(), 1);
        assert_eq!(fake.asked[0].method, "GET");
    }

    // The carriers: two kinds carry the word one of this call's reads
    // answered, each bound to the reading and to the write its row in
    // the carrier table (src/routes.rs) names.

    /// The account read and the assignees post, the issue read and the
    /// sub-issues post and the blocked-by post, of the laws below.
    fn account() -> Call {
        Call {
            arguments: vec![("id".to_string(), "102".to_string())],
            ..notes()
        }
    }

    /// The issue read of the laws below, asked by the number 12: the
    /// other item, never the one its paired write binds. A reading of
    /// the bound item answers no carrier word the fold admits.
    fn issue() -> Call {
        Call {
            arguments: vec![("number".to_string(), "12".to_string())],
            ..notes()
        }
    }

    fn assignees(login: &str) -> Write {
        Write {
            operation: "issues.assignees",
            arguments: vec![("no".to_string(), "7".to_string())],
            body: Some(vec![("assignees", Field::Login(login.to_string()))]),
            trigger: None,
            taken: None,
        }
    }

    fn sub_issues(figure: u64) -> Write {
        Write {
            operation: "issues.sub_issues",
            arguments: vec![("no".to_string(), "7".to_string())],
            body: Some(vec![("sub_issue_id", Field::Figure(figure))]),
            trigger: None,
            taken: None,
        }
    }

    /// The blocked-by post of issue 7 carrying a figure: the write the
    /// new carrier row pairs with the issue read.
    fn blocked_by(figure: u64) -> Write {
        Write {
            operation: "issues.wait",
            arguments: vec![("no".to_string(), "7".to_string())],
            body: Some(vec![("issue_id", Field::Figure(figure))]),
            trigger: None,
            taken: None,
        }
    }

    /// The carrier sends the exact word its read answered, and nothing
    /// else reaches it: another word, no read before it, and a read of
    /// the other carrier's route are all refused before the send.
    #[test]
    fn a_carrier_sends_the_word_its_read_answered() {
        let m = mapping();
        let answer = r#"{"id": 102, "login": "Bob", "type": "User"}"#;
        let mut fake = host(vec![status(200, answer), status(201, "{}")]);
        let mut w = Writer::new(&mut fake, Some(&m), None, vec!["7".to_string()]);
        assert!(w.read("identity.user_by_id", &account(), landed).is_ok());
        assert_eq!(w.send(&assignees("Bob"), landed), Ok((201, b"{}".to_vec())));
        assert_eq!(w.asked(), 1, "the read is no write");
        assert_eq!(fake.asked.len(), 2);
        let body: serde_json::Value =
            serde_json::from_slice(fake.asked[1].body.as_deref().unwrap_or_default())
                .expect("a JSON body");
        assert_eq!(body, serde_json::json!({ "assignees": ["Bob"] }));
        // A word the read did not answer: refused, nothing sent.
        let mut fake = host(vec![status(200, answer), status(201, "{}")]);
        let mut w = Writer::new(&mut fake, Some(&m), None, vec!["7".to_string()]);
        assert!(w.read("identity.user_by_id", &account(), landed).is_ok());
        assert_eq!(
            w.send(&assignees("Alice"), landed),
            Err(Outcome::Refused(Refusal::Invalid))
        );
        assert_eq!(fake.asked.len(), 1);
        // No read before it: refused, no request at all.
        let mut fake = host(vec![status(201, "{}")]);
        let mut w = Writer::new(&mut fake, Some(&m), None, vec!["7".to_string()]);
        assert_eq!(
            w.send(&assignees("Bob"), landed),
            Err(Outcome::Refused(Refusal::Invalid))
        );
        assert!(fake.asked.is_empty());
        // The word of the other carrier's read: no pairing, refused.
        let mut fake = host(vec![status(200, answer), status(201, "{}")]);
        let mut w = Writer::new(&mut fake, Some(&m), None, vec!["7".to_string()]);
        assert!(w.read("issues.get", &issue(), landed).is_ok());
        assert_eq!(
            w.send(&assignees("Bob"), landed),
            Err(Outcome::Refused(Refusal::Invalid))
        );
        assert_eq!(fake.asked.len(), 1);
    }

    /// A carrier whose read answered no word is refused before the
    /// send: an account answer with no login and an issue answer with
    /// no figure carry nothing, and the write never leaves.
    #[test]
    fn a_carrier_whose_read_answered_no_word_is_refused_before_the_send() {
        let m = mapping();
        let mut fake = host(vec![status(200, r#"{"id": 102, "type": "User"}"#)]);
        let mut w = Writer::new(&mut fake, Some(&m), None, vec!["7".to_string()]);
        assert!(w.read("identity.user_by_id", &account(), landed).is_ok());
        assert_eq!(
            w.send(&assignees("Bob"), landed),
            Err(Outcome::Refused(Refusal::Invalid))
        );
        assert_eq!(fake.asked.len(), 1, "the post was sent after all");
        let mut fake = host(vec![status(200, r#"{"number": 7}"#)]);
        let mut w = Writer::new(&mut fake, Some(&m), None, vec!["7".to_string()]);
        assert!(w.read("issues.get", &issue(), landed).is_ok());
        assert_eq!(
            w.send(&sub_issues(3001230007), landed),
            Err(Outcome::Refused(Refusal::Invalid))
        );
        assert_eq!(fake.asked.len(), 1, "the post was sent after all");
        let mut fake = host(vec![status(200, r#"{"number": 7}"#)]);
        let mut w = Writer::new(&mut fake, Some(&m), None, vec!["7".to_string()]);
        assert!(w.read("issues.get", &issue(), landed).is_ok());
        assert_eq!(
            w.send(&blocked_by(3001230007), landed),
            Err(Outcome::Refused(Refusal::Invalid))
        );
        assert_eq!(
            fake.asked.len(),
            1,
            "the blocked-by post was sent after all"
        );
    }

    /// The figure arm sends a JSON number of the code's own: the body
    /// holds the figure whole, not its decimal spelling in quotes.
    #[test]
    fn the_figure_arm_sends_a_json_number() {
        let m = mapping();
        let mut fake = host(vec![
            status(200, r#"{"id": 3001230007, "number": 7}"#),
            status(201, "{}"),
        ]);
        let mut w = Writer::new(&mut fake, Some(&m), None, vec!["7".to_string()]);
        assert!(w.read("issues.get", &issue(), landed).is_ok());
        assert_eq!(
            w.send(&sub_issues(3001230007), landed),
            Ok((201, b"{}".to_vec()))
        );
        let sent = String::from_utf8(fake.asked[1].body.clone().unwrap()).expect("text");
        assert_eq!(sent, r#"{"sub_issue_id":3001230007}"#);
        // The figure the read did not answer is refused before the send.
        let mut fake = host(vec![
            status(200, r#"{"id": 3001230007, "number": 7}"#),
            status(201, "{}"),
        ]);
        let mut w = Writer::new(&mut fake, Some(&m), None, vec!["7".to_string()]);
        assert!(w.read("issues.get", &issue(), landed).is_ok());
        assert_eq!(
            w.send(&sub_issues(1), landed),
            Err(Outcome::Refused(Refusal::Invalid))
        );
        assert_eq!(fake.asked.len(), 1);
        // The blocked-by post is the read's other paired write: it sends
        // the figure its read answered, as a JSON number of the code's
        // own, and the figure it did not answer is refused before the
        // send.
        let mut fake = host(vec![
            status(200, r#"{"id": 3001230007, "number": 7}"#),
            status(201, "{}"),
        ]);
        let mut w = Writer::new(&mut fake, Some(&m), None, vec!["7".to_string()]);
        assert!(w.read("issues.get", &issue(), landed).is_ok());
        assert_eq!(
            w.send(&blocked_by(3001230007), landed),
            Ok((201, b"{}".to_vec()))
        );
        let sent = String::from_utf8(fake.asked[1].body.clone().unwrap()).expect("text");
        assert_eq!(sent, r#"{"issue_id":3001230007}"#);
        let mut fake = host(vec![
            status(200, r#"{"id": 3001230007, "number": 7}"#),
            status(201, "{}"),
        ]);
        let mut w = Writer::new(&mut fake, Some(&m), None, vec!["7".to_string()]);
        assert!(w.read("issues.get", &issue(), landed).is_ok());
        assert_eq!(
            w.send(&blocked_by(1), landed),
            Err(Outcome::Refused(Refusal::Invalid))
        );
        assert_eq!(fake.asked.len(), 1);
    }

    /// The fold binds each body word to the reading its row names: a
    /// reading of the item the write itself binds gives no word, and
    /// two readings the row names, asked by identical arguments, that
    /// answer different words refuse the send whole. The three body
    /// rows keep their behaviour because each of their calls runs the
    /// named reading once, as the laws of the realms hold.
    #[test]
    fn the_body_rows_are_bound_to_their_named_readings() {
        let m = mapping();
        // The login, answered by a reading of the issue the post binds.
        let by = |name: &str, value: &str| Call {
            arguments: vec![(name.to_string(), value.to_string())],
            ..notes()
        };
        let mut fake = host(vec![
            status(200, r#"{"id": 7, "login": "Bob", "type": "User"}"#),
            status(201, "{}"),
        ]);
        let mut w = Writer::new(&mut fake, Some(&m), None, vec!["7".to_string()]);
        assert!(w
            .read("identity.user_by_id", &by("id", "7"), landed)
            .is_ok());
        assert_eq!(
            w.send(&assignees("Bob"), landed),
            Err(Outcome::Refused(Refusal::Invalid)),
            "a login answered by a reading of the bound item travelled"
        );
        assert_eq!(fake.asked.len(), 1, "the post went after all");
        // The figure, answered by a reading of the item the post binds:
        // the sub-issues post and the blocked-by post alike.
        for (write, want) in [
            (sub_issues(3001230007), "the sub-issues post went after all"),
            (blocked_by(3001230007), "the blocked-by post went after all"),
        ] {
            let mut fake = host(vec![
                status(200, r#"{"id": 3001230007, "number": 7}"#),
                status(201, "{}"),
            ]);
            let mut w = Writer::new(&mut fake, Some(&m), None, vec!["7".to_string()]);
            assert!(w.read("issues.get", &by("number", "7"), landed).is_ok());
            assert_eq!(
                w.send(&write, landed),
                Err(Outcome::Refused(Refusal::Invalid)),
                "a figure answered by a reading of the bound item travelled"
            );
            assert_eq!(fake.asked.len(), 1, "{want}");
        }
        // Two readings the row names, asked by the same arguments and
        // answering different figures: no send, whichever was asked.
        for figure in [3001230007, 3001230008] {
            let mut fake = host(vec![
                status(200, r#"{"id": 3001230007, "number": 12}"#),
                status(200, r#"{"id": 3001230008, "number": 12}"#),
                status(201, "{}"),
            ]);
            let mut w = Writer::new(&mut fake, Some(&m), None, vec!["7".to_string()]);
            assert!(w.read("issues.get", &issue(), landed).is_ok());
            assert!(w.read("issues.get", &issue(), landed).is_ok());
            assert_eq!(
                w.send(&blocked_by(figure), landed),
                Err(Outcome::Refused(Refusal::Invalid)),
                "a disputed figure travelled"
            );
            assert_eq!(fake.asked.len(), 2, "the post went on a disputed figure");
        }
    }

    /// The read and the remove of the waiting list that the one path
    /// row of the carrier table pairs, read of the registry files.
    fn unwait_mapping() -> Mapping {
        routes::load(&format!(
            r#"{{"mapping":1,"origins":[{{"id":"api","host":"h","credential":"factory"}}],"routes":[{},{}]}}"#,
            registry_route(include_str!("registry/routes/issues.get.json")),
            registry_route(include_str!("registry/routes/issues.unwait.json")),
        ))
        .expect("the read and the remove the path row pairs")
    }

    /// A registry source file shown to the mapping reader sheds the
    /// generator's placement word `order`: the committed table holds
    /// routes of the shared keys alone, and the reader takes them at
    /// their word (tehas-app/tehas-plugin-github#185).
    fn registry_route(file: &str) -> String {
        let mut value: serde_json::Value =
            serde_json::from_str(file).expect("a registry route file reads");
        value
            .as_object_mut()
            .expect("a route object")
            .remove("order");
        value.to_string()
    }

    /// The remove of issue 7 dropping a figure: the write the path row
    /// pairs with the issue read, plus any arguments the laws add.
    fn unwait(figure: &str, extra: &[(&str, &str)]) -> Write {
        let mut arguments = vec![
            ("no".to_string(), "7".to_string()),
            ("issue_id".to_string(), figure.to_string()),
        ];
        arguments.extend(
            extra
                .iter()
                .map(|(name, value)| (name.to_string(), value.to_string())),
        );
        Write {
            operation: "issues.unwait",
            arguments,
            body: None,
            trigger: None,
            taken: None,
        }
    }

    /// The path figure travels the remove's path alone and only as its
    /// row-named reading answered it: no figure at all, the reading of
    /// the very item the remove binds, a spelling that is no number
    /// word above zero, an argument beside the pair, a body, and a
    /// reading asked by the very arguments of a reading that answered
    /// another figure, each refuse the send before any byte goes out.
    #[test]
    fn the_path_carrier_sends_only_the_figure_its_reading_answered() {
        let m = unwait_mapping();
        let other = r#"{"id": 3001230012, "number": 12}"#;
        let by = |name: &str, value: &str| Call {
            arguments: vec![(name.to_string(), value.to_string())],
            ..notes()
        };
        // The figure its reading answered: one DELETE of the path row's
        // route, with no body, and the read is no write.
        let mut fake = host(vec![status(200, other), status(204, "")]);
        let mut w = Writer::new(&mut fake, Some(&m), None, vec!["7".to_string()]);
        assert!(w.read("issues.get", &issue(), landed).is_ok());
        assert_eq!(
            w.send(&unwait("3001230012", &[]), landed),
            Ok((204, b"".to_vec()))
        );
        assert_eq!(w.asked(), 1, "the read is no write");
        assert_eq!(fake.asked[1].method, "DELETE");
        assert_eq!(
            fake.asked[1].path,
            "/repos/{owner}/{repo}/issues/{no}/dependencies/blocked_by/{issue_id}"
        );
        assert!(fake.asked[1].body.is_none(), "the remove carries a body");
        // No reading before it, and figures its reading did not answer:
        // refused, the read is all that ever goes out.
        let mut fake = host(vec![status(204, "")]);
        let mut w = Writer::new(&mut fake, Some(&m), None, vec!["7".to_string()]);
        assert_eq!(
            w.send(&unwait("3001230012", &[]), landed),
            Err(Outcome::Refused(Refusal::Invalid)),
            "a figure with no reading travelled"
        );
        assert!(fake.asked.is_empty());
        let mut fake = host(vec![status(200, other), status(204, "")]);
        let mut w = Writer::new(&mut fake, Some(&m), None, vec!["7".to_string()]);
        assert!(w.read("issues.get", &issue(), landed).is_ok());
        for figure in ["", "999", "3001230012x"] {
            assert_eq!(
                w.send(&unwait(figure, &[]), landed),
                Err(Outcome::Refused(Refusal::Invalid)),
                "{figure}"
            );
        }
        assert_eq!(fake.asked.len(), 1, "an unanswered figure went out");
        // The reading of the very item the remove binds answers no
        // figure the fold admits: the word of one item never travels
        // the other item's send.
        let mut fake = host(vec![
            status(200, r#"{"id": 3001230012, "number": 7}"#),
            status(204, ""),
        ]);
        let mut w = Writer::new(&mut fake, Some(&m), None, vec!["7".to_string()]);
        assert!(w.read("issues.get", &by("number", "7"), landed).is_ok());
        assert_eq!(
            w.send(&unwait("3001230012", &[]), landed),
            Err(Outcome::Refused(Refusal::Invalid)),
            "the bound item's own figure travelled"
        );
        assert_eq!(fake.asked.len(), 1, "the remove went after all");
        // A figure that is no decimal number word above zero, though a
        // reading answered it whole: the path admits the canonical word
        // of a JSON number alone, so zero and a leading zero refuse.
        for (answer, figure) in [(r#"{"id": 0, "number": 12}"#, "0"), (other, "03001230012")] {
            let mut fake = host(vec![status(200, answer), status(204, "")]);
            let mut w = Writer::new(&mut fake, Some(&m), None, vec!["7".to_string()]);
            assert!(w.read("issues.get", &issue(), landed).is_ok());
            assert_eq!(
                w.send(&unwait(figure, &[]), landed),
                Err(Outcome::Refused(Refusal::Invalid)),
                "{figure}"
            );
            assert_eq!(fake.asked.len(), 1, "{figure} went out after all");
        }
        // An argument beside the pair, though a word of the call, and a
        // body, refuse the remove whole: the row's argument set is the
        // whole write.
        let mut fake = host(vec![status(200, other), status(204, "")]);
        let mut w = Writer::new(
            &mut fake,
            Some(&m),
            None,
            vec!["7".to_string(), "12".to_string()],
        );
        assert!(w.read("issues.get", &by("number", "12"), landed).is_ok());
        assert_eq!(
            w.send(&unwait("3001230012", &[("number", "12")]), landed),
            Err(Outcome::Refused(Refusal::Invalid)),
            "a third argument travelled"
        );
        let with_body = Write {
            body: Some(vec![("issue_id", Field::Given("3001230012".to_string()))]),
            ..unwait("3001230012", &[])
        };
        assert_eq!(
            w.send(&with_body, landed),
            Err(Outcome::Refused(Refusal::Invalid)),
            "a body travelled on the remove"
        );
        assert_eq!(fake.asked.len(), 1, "the remove went after all");
        // Two readings the row names, asked by the same arguments and
        // answering different figures: no send, whichever is asked.
        let mut fake = host(vec![
            status(200, other),
            status(200, r#"{"id": 3001230013, "number": 12}"#),
            status(204, ""),
        ]);
        let mut w = Writer::new(&mut fake, Some(&m), None, vec!["7".to_string()]);
        assert!(w.read("issues.get", &issue(), landed).is_ok());
        assert!(w.read("issues.get", &issue(), landed).is_ok());
        for figure in ["3001230012", "3001230013"] {
            assert_eq!(
                w.send(&unwait(figure, &[]), landed),
                Err(Outcome::Refused(Refusal::Invalid)),
                "{figure} travelled on a disputed reading"
            );
        }
        assert_eq!(fake.asked.len(), 2, "the remove went after all");
    }

    /// The three posts stay inside the writes pool: each is a rest
    /// `POST` of it, no read may ask one, and a send reaches the host
    /// through the pool's one rule.
    #[test]
    fn the_three_posts_stay_inside_the_writes_pool() {
        let m = mapping();
        for operation in ["issues.assignees", "issues.sub_issues", "issues.wait"] {
            let route = m.route(operation).expect("the committed route");
            assert_eq!(route.kind, Kind::Rest, "{operation}");
            assert_eq!(route.method.as_deref(), Some("POST"), "{operation}");
            assert!(m.is_write(operation), "{operation} is no write");
            let mut fake = host(vec![status(200, "{}")]);
            let mut w = Writer::new(&mut fake, Some(&m), None, vec!["7".to_string()]);
            assert_eq!(
                w.read(operation, &issue(), landed),
                Err(Outcome::Refused(Refusal::Unsupported)),
                "{operation} was asked as a read"
            );
            assert!(fake.asked.is_empty(), "{operation} was asked of the host");
        }
        let mut fake = host(vec![status(201, "{}")]);
        let mut w = Writer::new(&mut fake, Some(&m), None, vec!["7".to_string()]);
        let write = Write {
            operation: "issues.sub_issues",
            arguments: vec![("no".to_string(), "7".to_string())],
            body: None,
            trigger: None,
            taken: None,
        };
        assert_eq!(w.send(&write, landed), Ok((201, b"{}".to_vec())));
        assert_eq!(fake.asked[0].method, "POST");
    }

    // The call's words reach a path too, and a call's typed markers give
    // words through a pure render.

    /// A label removal of issue 7, its two path values given.
    fn remove(number: &str, name: &str) -> Write {
        Write {
            operation: "issue_labels.remove",
            arguments: vec![
                ("no".to_string(), number.to_string()),
                ("name".to_string(), name.to_string()),
            ],
            body: None,
            trigger: None,
            taken: None,
        }
    }

    /// Each path value is one of the call's words, whole: a value the
    /// call did not give, a part of one or one extended, is
    /// `Refused(Invalid)` before any request; the call's own are sent.
    #[test]
    fn a_path_value_not_from_the_call_is_refused_before_the_send() {
        let m = mapping();
        let words = vec!["7".to_string(), "needs-work".to_string()];
        for (number, name) in [
            ("8", "needs-work"),
            ("7", "tehas:running"),
            ("77", "needs-work"),
            ("7", "needs"),
            ("", "needs-work"),
        ] {
            let mut fake = host(vec![status(200, "[]")]);
            let mut w = Writer::new(&mut fake, Some(&m), None, words.clone());
            assert_eq!(
                w.send(&remove(number, name), landed),
                Err(Outcome::Refused(Refusal::Invalid)),
                "{number} {name}"
            );
            assert_eq!(w.asked(), 0);
            assert!(fake.asked.is_empty(), "{number} {name}");
        }
        let mut fake = host(vec![status(200, "[]")]);
        let mut w = Writer::new(&mut fake, Some(&m), None, words);
        assert_eq!(
            w.send(&remove("7", "needs-work"), landed),
            Ok((200, b"[]".to_vec()))
        );
        assert_eq!(fake.asked.len(), 1);
        assert_eq!(fake.asked[0].method, "DELETE");
    }

    /// The laws' render: a hold cleared, and a blocked marker of no
    /// ticket; any other marker it cannot write.
    fn render(marker: &wit_site::Marker) -> Option<String> {
        match marker {
            wit_site::Marker::HoldCleared => Some("<!-- tehas:hold-cleared -->".to_string()),
            wit_site::Marker::Blocked(_) => Some("<!-- tehas:blocked by= -->".to_string()),
            _ => None,
        }
    }

    /// A render that gives other bytes each time it is asked: no pure
    /// render of the marker.
    fn drifting(_: &wit_site::Marker) -> Option<String> {
        static ASKED: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
        let n = ASKED.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        Some(format!("<!-- tehas:hold-cleared n={n} -->"))
    }

    /// A note's text, the call's body and then each marker the call's
    /// markers render, joined by the code's own line breaks.
    fn note(pieces: Vec<Piece>) -> Write {
        Write {
            operation: "issues.comment",
            arguments: vec![("no".to_string(), "7".to_string())],
            body: Some(vec![("body", Field::Text(pieces))]),
            trigger: None,
            taken: None,
        }
    }

    /// The bytes a pure render gives of the call's own markers count as
    /// the call's words, each marker its own word, in order: a body that
    /// carries them is sent, byte for byte.
    #[test]
    fn a_render_of_the_calls_markers_counts_as_the_calls_words() {
        let markers = [wit_site::Marker::HoldCleared];
        let rendered = marker_words(&markers, render);
        assert_eq!(rendered, ["<!-- tehas:hold-cleared -->"]);
        let mut words = vec!["7".to_string(), "Done here.".to_string()];
        words.extend(rendered);
        let m = mapping();
        let mut fake = host(vec![status(201, "{}")]);
        let mut w = Writer::new(&mut fake, Some(&m), None, words);
        let write = note(vec![
            Piece::Given("Done here.".to_string()),
            Piece::Word("\n\n"),
            Piece::Given("<!-- tehas:hold-cleared -->".to_string()),
        ]);
        assert_eq!(w.send(&write, landed), Ok((201, b"{}".to_vec())));
        drop(w);
        assert_eq!(fake.asked.len(), 1);
        let sent: serde_json::Value =
            serde_json::from_slice(fake.asked[0].body.as_deref().unwrap_or_default())
                .unwrap_or_default();
        assert_eq!(sent["body"], "Done here.\n\n<!-- tehas:hold-cleared -->");
    }

    /// A render of bytes the call's markers do not give is refused: a
    /// marker the call did not carry, a marker the render cannot write,
    /// and a render that is no pure function of the marker give no word,
    /// so a body that carries such bytes is `Refused(Invalid)` before any
    /// request.
    #[test]
    fn a_render_of_foreign_bytes_is_refused() {
        let blocked =
            wit_site::Marker::Blocked(crate::bindings::tehas::adapter::outcome::MarkerBlocked {
                by: Vec::new(),
            });
        assert_eq!(
            marker_words(std::slice::from_ref(&blocked), render),
            ["<!-- tehas:blocked by= -->"]
        );
        assert!(
            marker_words(&[wit_site::Marker::Unknown], render).is_empty(),
            "a marker the render cannot write gives no word"
        );
        assert!(
            marker_words(&[wit_site::Marker::HoldCleared], drifting).is_empty(),
            "a render that drifts gives no word"
        );
        let m = mapping();
        let foreign = [
            // Another marker's bytes than the call's.
            "<!-- tehas:blocked by= -->".to_string(),
            // The drifting render's first bytes.
            "<!-- tehas:hold-cleared n=0 -->".to_string(),
            // The call's marker, extended.
            "<!-- tehas:hold-cleared --> ".to_string(),
        ];
        for bytes in foreign {
            let mut words = vec!["7".to_string(), "Done here.".to_string()];
            words.extend(marker_words(&[wit_site::Marker::HoldCleared], render));
            words.extend(marker_words(&[wit_site::Marker::HoldCleared], drifting));
            let mut fake = host(vec![status(201, "{}")]);
            let mut w = Writer::new(&mut fake, Some(&m), None, words);
            let write = note(vec![
                Piece::Given("Done here.".to_string()),
                Piece::Word("\n\n"),
                Piece::Given(bytes.clone()),
            ]);
            assert_eq!(
                w.send(&write, landed),
                Err(Outcome::Refused(Refusal::Invalid)),
                "{bytes}"
            );
            assert!(fake.asked.is_empty(), "{bytes}");
        }
    }
}
