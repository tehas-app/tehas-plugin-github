//! The component's one shell module (R13, spec 10.3): the one module
//! that calls the world's `tehas:adapter/http` import, and the one
//! answerer of [`Transport`]. `http.request` is asked here and nowhere
//! else. The request and the answer are the world's own types, so they
//! cross unchanged and nothing is translated on the way out. The host
//! owns every rule of the request (10.3): the origin, the route, the
//! credential, the caps. A request made outside a port call in flight,
//! or outside that call's routes, comes back as the host's error, and
//! `transport::failure` reads it as the ports' outcome with the rule
//! apart (5.4).
//!
//! The world's types and the outcome in the world's words are in
//! `bindings`, which this module, the core and the export share.

use crate::bindings::tehas::adapter::http;
use crate::transport::{Answer, Error, Outbound, Transport};

/// The one answerer of [`Transport`]: it hands the request to the
/// world's `http.request` as it is and brings back what the host
/// answered, deciding nothing.
pub struct Gate;

impl Transport for Gate {
    fn request(&mut self, request: &Outbound) -> Result<Answer, Error> {
        http::request(request)
    }
}
