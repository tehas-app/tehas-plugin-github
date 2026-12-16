//! The world's bindings for the whole crate (R8): the types and
//! functions `wit_bindgen` writes from `wit/`, the world's own at `tehas`
//! and the exported side at `exports`, and what the ports' outcome is in
//! the world's words. The core, the typed seam, the shell and the export
//! each take the world from here, so no module of the core reaches the
//! shell to read a type. Nothing here calls the world: the one call of
//! `http.request` is the shell's.

use tehas_ports::{Lost, Outcome, Passing, Pool, Refusal, Sent, Unread};

wit_bindgen::generate!({
    path: "wit",
    world: "adapter",
});

use tehas::adapter::outcome as world;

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

/// The world's outcome, in the ports' shape: the inverse of
/// [`outcome_to_world`], as [`sent_from_world`] is the inverse of
/// [`sent_to_world`]. An import that answers a failure gives it; the
/// `blobs.read` of the shell does (wit/blobs.wit). The world is the
/// type owner and frozen here, so the match is exhaustive: a re-copy
/// that grows an enum asks this table to say what the new word means.
pub(crate) fn outcome_from_world(outcome: world::Outcome) -> Outcome {
    match outcome {
        world::Outcome::NotFound => Outcome::NotFound,
        world::Outcome::Conflict(lost) => Outcome::Conflict(lost_from_world(lost)),
        world::Outcome::Refused(refusal) => Outcome::Refused(refusal_from_world(refusal)),
        world::Outcome::Forbidden => Outcome::Forbidden,
        world::Outcome::SignedOut => Outcome::SignedOut,
        world::Outcome::Spent(spent) => Outcome::Spent {
            pool: pool_from_world(spent.pool),
            until: tehas_ports::At::new(spent.until),
        },
        world::Outcome::Unavailable(got) => Outcome::Unavailable {
            why: passing_from_world(got.why),
            sent: sent_from_world(got.sent),
        },
        world::Outcome::Unread(unread) => Outcome::Unread(unread_from_world(unread)),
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

fn pool_from_world(pool: world::Pool) -> Pool {
    match pool {
        world::Pool::Calls => Pool::Calls,
        world::Pool::Priced => Pool::Priced,
        world::Pool::Search => Pool::Search,
        world::Pool::Writes => Pool::Writes,
        world::Pool::Unknown => Pool::Unknown,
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

fn unread_from_world(unread: world::Unread) -> Unread {
    match unread {
        world::Unread::Cut => Unread::Cut,
        world::Unread::Inconsistent => Unread::Inconsistent,
        world::Unread::TooLarge => Unread::TooLarge,
        world::Unread::Malformed => Unread::Malformed,
        world::Unread::Unknown => Unread::Unknown,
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

    /// Each of the eight outcomes of the world reads as its own case of
    /// the ports, with what it carries whole: the inverse of the table
    /// above, which an import that answers a failure reads through
    /// (10.2, the type owner is the world).
    #[test]
    fn every_outcome_of_the_world_reads_as_its_own_case() {
        assert_eq!(
            outcome_from_world(world::Outcome::NotFound),
            Outcome::NotFound
        );
        assert_eq!(
            outcome_from_world(world::Outcome::Conflict(world::Lost::HeadMoved)),
            Outcome::Conflict(Lost::HeadMoved)
        );
        assert_eq!(
            outcome_from_world(world::Outcome::Refused(world::Refusal::NotMergeable)),
            Outcome::Refused(Refusal::NotMergeable)
        );
        assert_eq!(
            outcome_from_world(world::Outcome::Forbidden),
            Outcome::Forbidden
        );
        assert_eq!(
            outcome_from_world(world::Outcome::SignedOut),
            Outcome::SignedOut
        );
        assert_eq!(
            outcome_from_world(world::Outcome::Spent(world::OutcomeSpent {
                pool: world::Pool::Priced,
                until: 7,
            })),
            Outcome::Spent {
                pool: Pool::Priced,
                until: tehas_ports::At::new(7),
            }
        );
        assert_eq!(
            outcome_from_world(world::Outcome::Unavailable(world::OutcomeUnavailable {
                why: world::Passing::Timeout,
                sent: world::Sent::Maybe,
            })),
            Outcome::Unavailable {
                why: Passing::Timeout,
                sent: Sent::Maybe,
            }
        );
        assert_eq!(
            outcome_from_world(world::Outcome::Unread(world::Unread::Cut)),
            Outcome::Unread(Unread::Cut)
        );
    }
}
