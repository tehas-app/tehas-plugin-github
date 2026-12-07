//! The component's one shell module (R13, spec 10.3): the one module
//! that names the world's `tehas:adapter/http` import, and the one
//! answerer of [`Transport`]. `http.request` is asked here and nowhere
//! else. The request and the answer are the world's own types, so they
//! cross unchanged and nothing is translated on the way out. The host
//! owns every rule of the request (10.3): the origin, the route, the
//! credential, the caps. A request made outside a port call in flight,
//! or outside that call's routes, comes back as the host's error, and
//! `transport::failure` reads it as the ports' outcome with the rule
//! apart (5.4).
//!
//! The bindings for the whole crate are written here by the macro below
//! (the world's own types at `tehas`, the exported side at `exports`);
//! `adapter_export` takes the exported side from this module. What the
//! export answers in the world's words is written here too: the ports'
//! outcome, in the world's shape.

use tehas_ports::{Lost, Outcome, Passing, Pool, Refusal, Sent, Unread};

use crate::transport::{Answer, Error, Outbound, Transport};

wit_bindgen::generate!({
    path: "wit",
    world: "adapter",
});

use tehas::adapter::{http, outcome as world};

/// The one answerer of [`Transport`]: it hands the request to the
/// world's `http.request` as it is and brings back what the host
/// answered, deciding nothing.
pub struct Gate;

impl Transport for Gate {
    fn request(&mut self, request: &Outbound) -> Result<Answer, Error> {
        http::request(request)
    }
}

/// The budget pool, in the world's word.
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

fn lost_to_world(lost: Lost) -> world::Lost {
    match lost {
        Lost::Changed => world::Lost::Changed,
        Lost::Gone => world::Lost::Gone,
        Lost::HeadMoved => world::Lost::HeadMoved,
        Lost::Elsewhere => world::Lost::Elsewhere,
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

fn passing_to_world(why: Passing) -> world::Passing {
    match why {
        Passing::Timeout => world::Passing::Timeout,
        Passing::Unreachable => world::Passing::Unreachable,
        Passing::Server => world::Passing::Server,
        Passing::Broken => world::Passing::Broken,
    }
}

/// The world's `sent`, which the host's errors carry, in the ports' word.
pub(crate) fn sent_from_world(sent: world::Sent) -> Sent {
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
    use tehas_ports::At;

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
