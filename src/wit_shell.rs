//! The component's one shell module (R13, spec 10.3): the one module
//! that calls the world's `tehas:adapter/http`, `tehas:adapter/blobs`
//! and `tehas:adapter/log` imports, and the one answerer of
//! [`Transport`] and of the propose
//! realm's [`Files`]. `http.request`, `blobs.read` and `log.log` are
//! asked here and nowhere else. The request and the answer are the
//! world's own types,
//! so they cross unchanged and nothing is translated on the way out.
//! The host owns every rule of the request (10.3): the origin, the
//! route, the credential, the caps; a file the call was given is the
//! host's too, and it checks the sum before it answers
//! (wit/blobs.wit). A request made outside a port call in flight, or
//! outside that call's routes, comes back as the host's error, and
//! `transport::failure` reads it as the ports' outcome with the rule
//! apart (5.4).
//!
//! The world's types and the outcome in the world's words are in
//! `bindings`, which this module, the core and the export share.

use crate::bindings::outcome_from_world;
use crate::bindings::tehas::adapter::outcome as wit_out;
use crate::bindings::tehas::adapter::{blobs, http};
use crate::transport::{Answer, Error, Outbound, Transport};
use crate::writes_propose::Files;
use crate::writes_rest::Did;

/// The pass's log, the world's `log.log` (spec 1.4, always granted):
/// the one call of the world's log import, kept here beside the other
/// world calls. The shell tells one line when it refuses an answer
/// before the parse, and the line names the bytes and the estimate and
/// nothing of the body; the open work tells one when the read of a single
/// issue is denied, and the line names the issue. On a native test build
/// the import is absent, as the http import is: there the line stands in
/// the thread's record the laws read instead.
pub(crate) fn tell(line: &str) {
    #[cfg(not(test))]
    crate::bindings::tehas::adapter::log::log(line);
    #[cfg(test)]
    TOLD.with(|told| told.borrow_mut().push(line.to_string()));
}

/// The lines the shell told on this thread, drained at the read: for
/// the law that holds a refusal to its one record.
#[cfg(test)]
pub(crate) fn told_lines() -> Vec<String> {
    TOLD.with(|told| std::mem::take(&mut *told.borrow_mut()))
}

#[cfg(test)]
thread_local! {
    static TOLD: std::cell::RefCell<Vec<String>> =
        const { std::cell::RefCell::new(Vec::new()) };
}

/// The one answerer of [`Transport`]: it hands the request to the
/// world's `http.request` as it is and brings back what the host
/// answered, deciding nothing.
pub struct Gate;

impl Transport for Gate {
    fn request(&mut self, request: &Outbound) -> Result<Answer, Error> {
        http::request(request)
    }
}

/// The one answerer of [`Files`]: it hands the sum to the world's
/// `blobs.read` and brings back the bytes the host gave, deciding
/// nothing. The host holds the files the write call in flight was
/// given and checks the sum before it answers (wit/blobs.wit); a read
/// outside such a call is the host's `Refused(Invalid)`.
pub struct BlobGate;

impl Files for BlobGate {
    fn read(&mut self, file: &wit_out::Sum, at: u32, len: u32) -> Did<Vec<u8>> {
        blobs::read(file, at, len).map_err(outcome_from_world)
    }
}
