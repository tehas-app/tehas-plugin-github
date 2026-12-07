//! The shell's typed seam to the host (#3326, part P1): the one shape an
//! HTTP exchange of the adapter takes when it leaves the pure core. The
//! words are the request gate's own, from `console/adapter-host`'s
//! `http.request` of #3324 — an `HttpRequest` in, an `HttpAnswer` out —
//! so the component build wires [`Transport`] straight to the world's
//! import and the host answers it with the gate. This library names the
//! types; it never links the host, and no module of it calls
//! [`Transport::request`]: the decision core builds a request, the one
//! effect shell carries it, and the host (here, a test's driver) decides.
//!
//! The types are additive: the freeze of beta.1 adds with defaults and
//! changes nothing existing. A refusal carries the ports' outcome and its
//! diagnostic cause apart (5.4), and a cause never holds a query, a
//! header value or a secret.

use tehas_ports::{Outcome, Pool};

/// One request the core asks the host to make, in the gate's shape: the
/// origin id from the manifest, the host it names, the method, the path
/// without its query, the query as a field of its own, the headers the
/// core asked for, the body, the budget pool the call draws on, and the
/// request id of the port call.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HttpRequest {
    /// The origin id the mapping gives the route.
    pub origin: String,
    /// The host of that origin.
    pub host: String,
    /// The method, upper case.
    pub method: String,
    /// The path, starting with `/`, without its query.
    pub path: String,
    /// The query, without the `?`, as its own field.
    pub query: Option<String>,
    /// The headers the core asked for; the host's own it never sees.
    pub headers: Vec<(String, String)>,
    /// The request body, if any.
    pub body: Option<Vec<u8>>,
    /// The budget pool the call draws on.
    pub pool: Pool,
    /// The request id of the port call.
    pub request_id: String,
}

/// One answer the host served: a status, the headers of the allow-list,
/// and the body whole.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HttpResponse {
    /// The status the site answered with.
    pub status: u16,
    /// The headers, as the gate's allow-list kept them, names in lower
    /// case.
    pub headers: Vec<(String, String)>,
    /// The body, byte for byte as read.
    pub body: Vec<u8>,
}

/// What the host answers one request with: the gate's three, in the
/// ports' words.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HttpAnswer {
    /// The request went and the site answered.
    Sent(HttpResponse),
    /// Refused, the outcome and the diagnostic cause apart (5.4).
    Refused {
        /// The ports' outcome.
        outcome: Outcome,
        /// The named cause, apart, holding no query, no header and no
        /// secret.
        cause: Option<String>,
    },
    /// The adapter stops with 78: a setting the factory holds is
    /// missing, and the words name it.
    Stop {
        /// Always 78: the config exit.
        exit: i32,
        /// The setting the factory holds and names.
        setting: String,
    },
}

/// The one effect the split core asks for an HTTP exchange: the typed
/// request in, the typed answer out. The component build implements it
/// over the world's `http.request` import; the replay cases of
/// `tests/replay_http.rs` implement it over the real gate of the host,
/// so the same call is tested against the laws that will answer it in
/// production.
pub trait Transport {
    /// Ask for `request` and answer as the host did. The call sends
    /// nothing by itself: what leaves the process is the host's, under
    /// the gate's every check.
    fn request(&mut self, request: &HttpRequest) -> HttpAnswer;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::wit_shell::tehas::adapter::outcome::Sent as WorldSent;
    use tehas_ports::{Passing, Refusal, Sent, Unread};

    /// Every rule of the host, in the order the world numbers them.
    const RULES: [Rule; 14] = [
        Rule::NoCall,
        Rule::Origin,
        Rule::Method,
        Rule::Route,
        Rule::Path,
        Rule::Query,
        Rule::Header,
        Rule::Body,
        Rule::Writes,
        Rule::Redirect,
        Rule::Secret,
        Rule::Paging,
        Rule::Budget,
        Rule::Unknown,
    ];

    /// Each error of the host reads as its one named outcome of the
    /// ports. A refusal before the first byte is the request's own; a
    /// refusal after send, and every `maybe`, say a write may have
    /// happened.
    #[test]
    fn each_error_reads_as_its_named_outcome() {
        let cases = [
            (Error::Refused(Rule::Query), Outcome::Refused(Refusal::Invalid)),
            (
                Error::RefusedAfterSend(Rule::Redirect),
                Outcome::Unavailable {
                    why: Passing::Server,
                    sent: Sent::Maybe,
                },
            ),
            (
                Error::Timeout(WorldSent::No),
                Outcome::Unavailable {
                    why: Passing::Timeout,
                    sent: Sent::No,
                },
            ),
            (
                Error::Timeout(WorldSent::Maybe),
                Outcome::Unavailable {
                    why: Passing::Timeout,
                    sent: Sent::Maybe,
                },
            ),
            (
                Error::Unavailable(WorldSent::No),
                Outcome::Unavailable {
                    why: Passing::Unreachable,
                    sent: Sent::No,
                },
            ),
            (
                Error::Unavailable(WorldSent::Maybe),
                Outcome::Unavailable {
                    why: Passing::Unreachable,
                    sent: Sent::Maybe,
                },
            ),
            (Error::TooLarge, Outcome::Unread(Unread::TooLarge)),
            (Error::Cut, Outcome::Unread(Unread::Cut)),
            (
                Error::Spent,
                Outcome::Unavailable {
                    why: Passing::Unreachable,
                    sent: Sent::No,
                },
            ),
        ];
        for (error, want) in cases {
            assert_eq!(failure(error).outcome, want, "{error:?}");
        }
    }

    /// The rule a refusal names is kept beside the outcome, never folded
    /// into it, on both kinds of refusal; no other error names one.
    #[test]
    fn the_rule_is_kept_apart_from_the_outcome() {
        for rule in RULES {
            let before = failure(Error::Refused(rule));
            assert_eq!(before.rule, Some(rule));
            assert_eq!(before.outcome, Outcome::Refused(Refusal::Invalid));
            let after = failure(Error::RefusedAfterSend(rule));
            assert_eq!(after.rule, Some(rule));
            assert_eq!(
                after.outcome,
                Outcome::Unavailable {
                    why: Passing::Server,
                    sent: Sent::Maybe,
                }
            );
        }
        for error in [
            Error::Timeout(WorldSent::Maybe),
            Error::Unavailable(WorldSent::No),
            Error::TooLarge,
            Error::Cut,
            Error::Spent,
        ] {
            assert_eq!(failure(error).rule, None, "{error:?}");
        }
    }
}
