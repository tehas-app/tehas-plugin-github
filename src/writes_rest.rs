//! The one place a write is sent (tehas-app/tehas-plugin-github#56): every
//! write of the four realm modules (`writes_marks`, `writes_tickets`,
//! `writes_blueprints`, `writes_change`) leaves through a [`Writer`], and
//! nothing else in the crate sends one.
//!
//! The rules are the in-tree adapter's (console/github/src/port/writes.rs,
//! the `edit` and `note` of the tickets writes; console/github/src/port/
//! code_host_writes.rs, `settle`):
//!
//! - A write is sent once. A time limit, a server's error or a refusal
//!   after the send is `Unavailable { sent: Maybe }`: it may have landed,
//!   and it is never sent again. A caller that can tell it apart settles
//!   it by exactly one read ([`Writer::send_settled`]); a caller that
//!   cannot leaves it `sent: Maybe` ([`Writer::send`]). Past a write that
//!   stays unsettled, the writer sends nothing more on its call.
//! - A body is built here, and only from the call's own words: each value
//!   of a [`Field::Given`] or [`Field::Givens`] is one of the words the
//!   call gave ([`Write::given`]), whole and byte for byte, and the rest
//!   are the code's own words ([`Field::Word`], [`Field::Flag`]). A value
//!   that is no word of the call is `Refused(Invalid)` before the send:
//!   no byte read from the site, or made up, reaches a body.
//! - Every outcome that stops a call is written to the handle's tally
//!   once, through the handle's own recorder; a value records no row.
//!
//! The writer is generic over the [`Transport`], so the realm modules
//! drive it over the shell in the component and over a counting fake in
//! their laws.

use tehas_ports::{Outcome, Refusal, Sent};

use crate::bindings::exports::tehas::adapter::site as wit_site;
use crate::routes::{self, Call, Kind, Mapping};
use crate::status;
use crate::transport::{self, Transport};

/// One method's answer, in the world's shape.
pub type Answer<T> = Result<T, wit_site::Outcome>;

/// The handle's recorder: writes one outcome to its tally and gives it
/// back in the world's words.
pub type Tally<'a> = &'a dyn Fn(Outcome) -> wit_site::Outcome;

/// One value of a write's body.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Field {
    /// One word the call gave, whole: a JSON string.
    Given(String),
    /// Words the call gave, each whole: a JSON array of strings.
    Givens(Vec<String>),
    /// A word of the code's own (a state, a reason): a JSON string.
    Word(&'static str),
    /// A flag of the code's own: a JSON boolean.
    Flag(bool),
}

/// One write: the mapping's operation, the caller's value of each of its
/// template variables, the words the call gave that its body may carry,
/// the body's fields (None for a write with no body, a `DELETE`), and
/// the answer a conditional write follows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Write {
    /// The operation of the mapping, a route on the `writes` pool.
    pub operation: &'static str,
    /// The caller's value of each template variable the host does not fill.
    pub arguments: Vec<(String, String)>,
    /// The words of the call: what a [`Field::Given`] may hold.
    pub given: Vec<String>,
    /// The body's fields, by key, or no body.
    pub body: Option<Vec<(&'static str, Field)>>,
    /// The operation and status a conditional write follows.
    pub trigger: Option<(String, u16)>,
}

/// What one settle read found of a write that may have landed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Settled<V> {
    /// The write landed: its value.
    Done(V),
    /// The write did not land: the thing is still as it was read before.
    NotSent,
    /// The read cannot tell, or failed: the write stays `sent: Maybe`.
    Unknown,
}

/// The one read a settle may make: a `GET` route of the mapping, asked
/// once. A second ask, or an ask of a route that is no read, reaches no
/// host and answers `Refused(Unsupported)`.
pub struct Settler<'s, T: Transport> {
    host: &'s mut T,
    mapping: &'s Mapping,
    asked: bool,
}

impl<T: Transport> Settler<'_, T> {
    /// The settle's one read of `operation` with the call's words, its
    /// 2xx read by `read`; a failure is its outcome.
    pub fn read<V>(
        &mut self,
        operation: &str,
        call: &Call,
        read: impl FnOnce(&[(String, String)], &[u8]) -> Result<V, Outcome>,
    ) -> Result<V, Outcome> {
        if self.asked {
            return Err(Outcome::Refused(Refusal::Unsupported));
        }
        self.asked = true;
        read_once(self.host, self.mapping, operation, call, read)
    }
}

/// The writer of one port call: the host, the mapping, the actor the
/// handle was opened by, the handle's recorder, and what was sent.
pub struct Writer<'a, T: Transport> {
    host: &'a mut T,
    mapping: Option<&'a Mapping>,
    by: Option<&'a wit_site::Actor>,
    tally: Tally<'a>,
    sent: u32,
    unsettled: Option<Outcome>,
}

impl<'a, T: Transport> Writer<'a, T> {
    /// A writer over `host`. With no mapping every send and read is
    /// `Refused(Unsupported)`, fail closed.
    pub fn new(
        host: &'a mut T,
        mapping: Option<&'a Mapping>,
        by: Option<&'a wit_site::Actor>,
        tally: Tally<'a>,
    ) -> Self {
        Self {
            host,
            mapping,
            by,
            tally,
            sent: 0,
            unsettled: None,
        }
    }

    /// The actor the handle was opened by, when the host named one.
    pub fn by(&self) -> Option<&wit_site::Actor> {
        self.by
    }

    /// How many writes this call sent.
    pub fn sent(&self) -> u32 {
        self.sent
    }

    /// `outcome`, written to the tally.
    pub fn failed(&self, outcome: Outcome) -> wit_site::Outcome {
        (self.tally)(outcome)
    }

    /// The refusal `refusal`, written to the tally, with nothing sent.
    pub fn refused(&self, refusal: Refusal) -> wit_site::Outcome {
        self.failed(Outcome::Refused(refusal))
    }

    /// A read before a write: one `GET` route of the mapping with the
    /// call's words, its 2xx read by `read`; every failure is written to
    /// the tally.
    pub fn read<V>(
        &mut self,
        operation: &str,
        call: &Call,
        read: impl FnOnce(&[(String, String)], &[u8]) -> Result<V, Outcome>,
    ) -> Answer<V> {
        let Some(mapping) = self.mapping else {
            return Err(self.refused(Refusal::Unsupported));
        };
        read_once(self.host, mapping, operation, call, read).map_err(|o| self.failed(o))
    }

    /// `write`, sent once, its 2xx read by `read`. A write that may have
    /// landed stays `sent: Maybe`: nothing settles it here.
    pub fn send<V>(
        &mut self,
        write: &Write,
        read: impl FnOnce(&[(String, String)], &[u8]) -> Result<V, Outcome>,
    ) -> Answer<V> {
        self.send_settled(write, read, |_| Settled::Unknown)
    }

    /// `write`, sent once, its 2xx read by `read`. A write that may have
    /// landed (`Unavailable { sent: Maybe }`) is never sent again: it is
    /// settled by `settle`, which may make exactly one read. Done is the
    /// value; not sent is `Unavailable { sent: No }` with the passing
    /// failure the write met; anything else stays `sent: Maybe`.
    pub fn send_settled<V>(
        &mut self,
        write: &Write,
        read: impl FnOnce(&[(String, String)], &[u8]) -> Result<V, Outcome>,
        settle: impl FnOnce(&mut Settler<'_, T>) -> Settled<V>,
    ) -> Answer<V> {
        if let Some(maybe) = &self.unsettled {
            return Err(self.failed(maybe.clone()));
        }
        let Some(mapping) = self.mapping else {
            return Err(self.refused(Refusal::Unsupported));
        };
        let request = match outbound(mapping, write) {
            Ok(request) => request,
            Err(refusal) => return Err(self.refused(refusal)),
        };
        self.sent = self.sent.saturating_add(1);
        let met = match self.host.request(&request) {
            Ok(answer) => match status::decode(
                answer.status,
                &answer.headers,
                &answer.body,
                tehas_ports::Pool::Writes,
            ) {
                None => return read(&answer.headers, &answer.body).map_err(|o| self.failed(o)),
                Some(outcome) => outcome,
            },
            Err(error) => transport::failure(error).outcome,
        };
        let Outcome::Unavailable {
            why,
            sent: Sent::Maybe,
        } = met
        else {
            return Err(self.failed(met));
        };
        let settled = settle(&mut Settler {
            host: &mut *self.host,
            mapping,
            asked: false,
        });
        match settled {
            Settled::Done(value) => Ok(value),
            Settled::NotSent => Err(self.failed(Outcome::Unavailable {
                why,
                sent: Sent::No,
            })),
            Settled::Unknown => {
                self.unsettled = Some(met.clone());
                Err(self.failed(met))
            }
        }
    }
}

/// The request of `write`, or the refusal that keeps it from the host:
/// an operation that is no rest write of the mapping is
/// `Refused(Unsupported)`; a body value that is no word of the call, or
/// words the builder cannot build from, is `Refused(Invalid)`.
fn outbound(mapping: &Mapping, write: &Write) -> Result<transport::Outbound, Refusal> {
    let is_rest_write = mapping.route(write.operation).is_some_and(|route| {
        route.kind == Kind::Rest && route.method.as_deref().is_some_and(|m| m != "GET")
    }) && mapping.is_write(write.operation);
    if !is_rest_write {
        return Err(Refusal::Unsupported);
    }
    let body = match &write.body {
        None => None,
        Some(fields) => Some(body_of(fields, &write.given).ok_or(Refusal::Invalid)?),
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
/// no word of `given`.
fn body_of(fields: &[(&'static str, Field)], given: &[String]) -> Option<Vec<u8>> {
    let of_the_call = |word: &String| given.iter().any(|g| g == word);
    let mut object = serde_json::Map::new();
    for (key, field) in fields {
        let value = match field {
            Field::Given(word) if of_the_call(word) => serde_json::Value::from(word.as_str()),
            Field::Givens(words) if words.iter().all(of_the_call) => {
                serde_json::Value::from(words.clone())
            }
            Field::Word(word) => serde_json::Value::from(*word),
            Field::Flag(flag) => serde_json::Value::from(*flag),
            Field::Given(_) | Field::Givens(_) => return None,
        };
        if object.insert((*key).to_string(), value).is_some() {
            return None;
        }
    }
    Some(serde_json::Value::Object(object).to_string().into_bytes())
}

/// One read of a `GET` route of the mapping, asked of `host` once; an
/// operation that is no such route reaches no host.
fn read_once<T: Transport, V>(
    host: &mut T,
    mapping: &Mapping,
    operation: &str,
    call: &Call,
    read: impl FnOnce(&[(String, String)], &[u8]) -> Result<V, Outcome>,
) -> Result<V, Outcome> {
    let Some(route) = mapping.route(operation) else {
        return Err(Outcome::Refused(Refusal::Unsupported));
    };
    if route.kind != Kind::Rest || route.method.as_deref().unwrap_or("GET") != "GET" {
        return Err(Outcome::Refused(Refusal::Unsupported));
    }
    let pool = status::pool(route.pools.first().map(String::as_str));
    let request =
        routes::request(mapping, operation, call).map_err(|_| Outcome::Refused(Refusal::Invalid))?;
    match host.request(&request) {
        Ok(answer) => match status::decode(answer.status, &answer.headers, &answer.body, pool) {
            None => read(&answer.headers, &answer.body),
            Some(outcome) => Err(outcome),
        },
        Err(error) => Err(transport::failure(error).outcome),
    }
}
