//! The hold of a spent budget: the copy of the two items the adapter's
//! core asks from `console/core/src/retry.rs` at the revision `dist/PROVENANCE`
//! names. The rest of that rule, the retries themselves, stays in the
//! factory; a change to this rule is brought here by a commit that says
//! so.

/// An `until` not ahead of now holds nothing at all: the pool reads healthy
/// again at once and a limited host asks again. A minute is the span the
/// sandbox's limiter resets on, the same span `host/sandbox/gh-shim` waits
/// out of its own: a hold shorter than that clears nothing it waits for,
/// and a longer one idles on no word the answer gave. The one owner of the
/// number: the readers of a limit answer ask [`spent`] - here and
/// `console/ops/src/curl.rs` - and the adapter's cap of a far reset is its
/// own (`console/github/src/rate.rs`).
pub const SPENT_FLOOR: i64 = 60;

/// `pool` spent at `now`: out until `until` - the reset time the answer
/// named, or a `retry-after` count of seconds past `now` - and until
/// [`SPENT_FLOOR`] past `now` when it named none or one already past. No
/// limit holds a budget for less than the floor; a cap on a named time far
/// off is the adapter's to add, over the value this gives.
pub fn spent(pool: tehas_ports::Pool, now: i64, until: Option<i64>) -> tehas_ports::Outcome {
    let until = until
        .filter(|&u| u > now)
        .unwrap_or_else(|| now.saturating_add(SPENT_FLOOR));
    tehas_ports::Outcome::Spent {
        pool,
        until: tehas_ports::At::new(until),
    }
}
