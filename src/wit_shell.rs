//! The component's one shell module (R13, spec 10.3): the one module
//! that names the world's `tehas:adapter/http` import, and the one
//! answerer of [`Transport`]. `http.request` is asked here and nowhere
//! else; what crosses is the typed request of `transport` and the typed
//! answer of the world, and this module holds the two directions of that
//! crossing and nothing more. The host owns every rule of the request
//! (10.3): the origin, the credential, the caps. A request made outside a
//! port call in flight, or outside that call's routes, comes back
//! refused, and the refusal arrives as the ports' outcome with its named
//! cause beside it (5.4).
//!
//! The bindings for the whole crate are written here by the macro below
//! (the world's own types at `tehas`, the exported side at `exports`);
//! `adapter_export` takes the exported side from this module.

use tehas_ports::{At, Lost, Outcome, Passing, Pool, Refusal, Sent, Unread};

use crate::transport::{HttpAnswer, HttpRequest, HttpResponse, Transport};

wit_bindgen::generate!({
    path: "wit",
    world: "adapter",
});

use tehas::adapter::{http, outcome as world};

/// The one answerer of [`Transport`]: it carries the request to the
/// world's `http.request` and brings back the answer, translating at the
/// one seam and deciding nothing.
pub struct Gate;

impl Transport for Gate {
    fn request(&mut self, request: &HttpRequest) -> HttpAnswer {
        from_answer(http::request(&to_world(request)))
    }
}

/// The typed request, in the world's shape (10.3): the fields arrive as
/// separate words, the host fills the addresses, the pool names the budget.
fn to_world(request: &HttpRequest) -> http::HttpRequest {
    http::HttpRequest {
        origin: request.origin.clone(),
        host: request.host.clone(),
        method: request.method.clone(),
        path: request.path.clone(),
        query: request.query.clone(),
        headers: request.headers.clone(),
        body: request.body.clone(),
        pool: pool_to_world(request.pool),
        request_id: request.request_id.clone(),
    }
}

/// What the gate answered, in the ports' shape: `Sent` with the
/// allow-list's answer, `Refused` with the outcome and the cause apart,
/// and `Stop` naming the setting the factory holds.
fn from_answer(answer: http::Answer) -> HttpAnswer {
    use http::{Answer, AnswerRefused, AnswerStop};
    match answer {
        Answer::Sent(response) => HttpAnswer::Sent(HttpResponse {
            status: response.status,
            headers: response.headers,
            body: response.body,
        }),
        Answer::Refused(AnswerRefused { outcome, cause }) => HttpAnswer::Refused {
            outcome: outcome_from_world(outcome),
            cause,
        },
        Answer::Stop(AnswerStop { exit, setting }) => HttpAnswer::Stop { exit, setting },
    }
}

/// The budget pool, the ports' word for it.
fn pool_to_world(pool: Pool) -> world::Pool {
    match pool {
        Pool::Calls => world::Pool::Calls,
        Pool::Priced => world::Pool::Priced,
        Pool::Search => world::Pool::Search,
        Pool::Writes => world::Pool::Writes,
        Pool::Unknown => world::Pool::Unknown,
        // The ports' enum may grow; a new word answers as `Unknown`, which
        // the budget rules read as no pool they know, never as a pool.
        _ => world::Pool::Unknown,
    }
}

fn pool_from_world(pool: world::Pool) -> Pool {
    match pool {
        world::Pool::Calls => Pool::Calls,
        world::Pool::Priced => Pool::Priced,
        world::Pool::Search => Pool::Search,
        world::Pool::Writes => Pool::Writes,
        world::Pool::Unknown => Pool::Unknown,
    }
}

/// The ports' outcome, from the world's: the same eight, written once on
/// each side of the seam (10.2, the type owner is the world).
fn outcome_from_world(outcome: world::Outcome) -> Outcome {
    match outcome {
        world::Outcome::NotFound => Outcome::NotFound,
        world::Outcome::Conflict(lost) => Outcome::Conflict(lost_from_world(lost)),
        world::Outcome::Refused(refusal) => Outcome::Refused(refusal_from_world(refusal)),
        world::Outcome::Forbidden => Outcome::Forbidden,
        world::Outcome::SignedOut => Outcome::SignedOut,
        world::Outcome::Spent(s) => Outcome::Spent {
            pool: pool_from_world(s.pool),
            until: At::new(s.until),
        },
        world::Outcome::Unavailable(u) => Outcome::Unavailable {
            why: passing_from_world(u.why),
            sent: sent_from_world(u.sent),
        },
        world::Outcome::Unread(unread) => Outcome::Unread(unread_from_world(unread)),
    }
}

/// The ports' outcome, in the world's shape.
pub(crate) fn outcome_to_world(outcome: Outcome) -> world::Outcome {
    match outcome {
        Outcome::NotFound => world::Outcome::NotFound,
        Outcome::Conflict(lost) => world::Outcome::Conflict(lost_to_world(lost)),
        Outcome::Refused(refusal) => world::Outcome::Refused(refusal_to_world(refusal)),
        Outcome::Forbidden => world::Outcome::Forbidden,
        Outcome::SignedOut => world::Outcome::SignedOut,
        Outcome::Spent { pool, until } => world::Outcome::Spent(world::OutcomeSpent {
            pool: pool_to_world(pool),
            until: until.secs(),
        }),
        Outcome::Unavailable { why, sent } => {
            world::Outcome::Unavailable(world::OutcomeUnavailable {
                why: passing_to_world(why),
                sent: sent_to_world(sent),
            })
        }
        Outcome::Unread(unread) => world::Outcome::Unread(unread_to_world(unread)),
    }
}

fn lost_from_world(lost: world::Lost) -> Lost {
    match lost {
        world::Lost::Changed => Lost::Changed,
        world::Lost::Gone => Lost::Gone,
        world::Lost::HeadMoved => Lost::HeadMoved,
        world::Lost::Elsewhere => Lost::Elsewhere,
    }
}

fn lost_to_world(lost: Lost) -> world::Lost {
    match lost {
        Lost::Changed => world::Lost::Changed,
        Lost::Gone => world::Lost::Gone,
        Lost::HeadMoved => world::Lost::HeadMoved,
        Lost::Elsewhere => world::Lost::Elsewhere,
    }
}

fn refusal_from_world(refusal: world::Refusal) -> Refusal {
    match refusal {
        world::Refusal::Invalid => Refusal::Invalid,
        world::Refusal::Cycle => Refusal::Cycle,
        world::Refusal::NotMergeable => Refusal::NotMergeable,
        world::Refusal::Exists => Refusal::Exists,
        world::Refusal::Unsupported => Refusal::Unsupported,
        world::Refusal::ReadOnly => Refusal::ReadOnly,
        world::Refusal::Unknown => Refusal::Unknown,
    }
}

fn refusal_to_world(refusal: Refusal) -> world::Refusal {
    match refusal {
        Refusal::Invalid => world::Refusal::Invalid,
        Refusal::Cycle => world::Refusal::Cycle,
        Refusal::NotMergeable => world::Refusal::NotMergeable,
        Refusal::Exists => world::Refusal::Exists,
        Refusal::Unsupported => world::Refusal::Unsupported,
        Refusal::ReadOnly => world::Refusal::ReadOnly,
        Refusal::Unknown => world::Refusal::Unknown,
        // The ports' enum may grow; a new word answers `Unknown` (10.2: a
        // reader fails closed on it).
        _ => world::Refusal::Unknown,
    }
}

fn passing_from_world(why: world::Passing) -> Passing {
    match why {
        world::Passing::Timeout => Passing::Timeout,
        world::Passing::Unreachable => Passing::Unreachable,
        world::Passing::Server => Passing::Server,
        world::Passing::Broken => Passing::Broken,
    }
}

fn passing_to_world(why: Passing) -> world::Passing {
    match why {
        Passing::Timeout => world::Passing::Timeout,
        Passing::Unreachable => world::Passing::Unreachable,
        Passing::Server => world::Passing::Server,
        Passing::Broken => world::Passing::Broken,
    }
}

fn sent_from_world(sent: world::Sent) -> Sent {
    match sent {
        world::Sent::No => Sent::No,
        world::Sent::Maybe => Sent::Maybe,
    }
}

fn sent_to_world(sent: Sent) -> world::Sent {
    match sent {
        Sent::No => world::Sent::No,
        Sent::Maybe => world::Sent::Maybe,
    }
}

fn unread_from_world(unread: world::Unread) -> Unread {
    match unread {
        world::Unread::Cut => Unread::Cut,
        world::Unread::Inconsistent => Unread::Inconsistent,
        world::Unread::TooLarge => Unread::TooLarge,
        world::Unread::Malformed => Unread::Malformed,
        world::Unread::Unknown => Unread::Unknown,
    }
}

fn unread_to_world(unread: Unread) -> world::Unread {
    match unread {
        Unread::Cut => world::Unread::Cut,
        Unread::Inconsistent => world::Unread::Inconsistent,
        Unread::TooLarge => world::Unread::TooLarge,
        Unread::Malformed => world::Unread::Malformed,
        Unread::Unknown => world::Unread::Unknown,
        // The ports' enum may grow; a new word answers `Unknown`, which a
        // reader holds as any unread answer (10.2).
        _ => world::Unread::Unknown,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Each of the eight outcomes reaches the world as its own case,
    /// with what it carries whole: the export answers in the world's
    /// words (10.2, the type owner is the world).
    #[test]
    fn every_outcome_reaches_the_world_as_its_own_case() {
        assert!(matches!(
            outcome_to_world(Outcome::NotFound),
            world::Outcome::NotFound
        ));
        assert!(matches!(
            outcome_to_world(Outcome::Conflict(Lost::HeadMoved)),
            world::Outcome::Conflict(world::Lost::HeadMoved)
        ));
        assert!(matches!(
            outcome_to_world(Outcome::Refused(Refusal::NotMergeable)),
            world::Outcome::Refused(world::Refusal::NotMergeable)
        ));
        assert!(matches!(
            outcome_to_world(Outcome::Forbidden),
            world::Outcome::Forbidden
        ));
        assert!(matches!(
            outcome_to_world(Outcome::SignedOut),
            world::Outcome::SignedOut
        ));
        assert!(matches!(
            outcome_to_world(Outcome::Spent {
                pool: Pool::Priced,
                until: At::new(7),
            }),
            world::Outcome::Spent(world::OutcomeSpent {
                pool: world::Pool::Priced,
                until: 7,
            })
        ));
        assert!(matches!(
            outcome_to_world(Outcome::Unavailable {
                why: Passing::Timeout,
                sent: Sent::Maybe,
            }),
            world::Outcome::Unavailable(world::OutcomeUnavailable {
                why: world::Passing::Timeout,
                sent: world::Sent::Maybe,
            })
        ));
        assert!(matches!(
            outcome_to_world(Outcome::Unread(Unread::Cut)),
            world::Outcome::Unread(world::Unread::Cut)
        ));
    }

    /// Each pool of the ports reaches the world as its own word.
    #[test]
    fn every_pool_reaches_the_world_as_its_own_word() {
        assert_eq!(pool_to_world(Pool::Calls), world::Pool::Calls);
        assert_eq!(pool_to_world(Pool::Priced), world::Pool::Priced);
        assert_eq!(pool_to_world(Pool::Search), world::Pool::Search);
        assert_eq!(pool_to_world(Pool::Writes), world::Pool::Writes);
        assert_eq!(pool_to_world(Pool::Unknown), world::Pool::Unknown);
    }

    /// The world's `sent`, which the host's errors carry, reads as the
    /// ports' own.
    #[test]
    fn the_worlds_sent_reads_as_the_ports() {
        assert_eq!(sent_from_world(world::Sent::No), Sent::No);
        assert_eq!(sent_from_world(world::Sent::Maybe), Sent::Maybe);
    }
}
