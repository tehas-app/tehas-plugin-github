//! The status table (R6): what an answer of each status of the site
//! reads as, in the ports' named outcomes. The host reads a status only
//! where an answer reaches it alone, its sink, and says of every other
//! path that the adapter maps the status itself; that mapping is here,
//! in one pure table, and nowhere else in the system. A raw status
//! never passes up the funnel: each row names an outcome, and every
//! other status fails closed as an unread answer, never as a made-up
//! value. The one status that passes as a 2xx does is the 405 of the
//! writes pool: no read asks on that pool, and that 405 is an answer
//! the write itself reads, the merge's `Refused(NotMergeable)` beside
//! its 409. The table reads the answer's headers through one reader,
//! `read_headers`, and nothing else of them. The table, the reasons of
//! its rows, the no-clock limit on `Spent` and the floor it is proven
//! at are in `docs/architecture.md`, section 8; this module keeps the
//! rule, not the reasons.

use tehas_ports::{At, Lost, Outcome, Passing, Pool, Refusal, Sent, Unread};

/// The ports' `Unread(Malformed)`: an answer that does not read as its
/// document.
pub(crate) fn malformed() -> Outcome {
    unread(Unread::Malformed)
}

/// The ports' `Unread(Inconsistent)`: an answer that disagrees with itself
/// or with what was asked.
pub(crate) fn inconsistent() -> Outcome {
    unread(Unread::Inconsistent)
}

/// An unread answer as the ports' outcome.
pub(crate) fn unread(word: Unread) -> Outcome {
    Outcome::Unread(word)
}

/// The ports' `Refused(Invalid)`: a call that is refused before any request.
pub(crate) fn invalid() -> Outcome {
    Outcome::Refused(Refusal::Invalid)
}

/// The word of a route's pool, as the mapping spells it: the first pool
/// the route names, read to the ports' word. Anything the table does not
/// know reads as the unknown pool, which no budget rule holds as a pool.
pub fn pool(first: Option<&str>) -> Pool {
    match first {
        Some("calls") => Pool::Calls,
        Some("priced") => Pool::Priced,
        Some("search") => Pool::Search,
        Some("writes") => Pool::Writes,
        _ => Pool::Unknown,
    }
}

/// What the answer's headers say to the table, read once by
/// [`read_headers`]: the reset the answer gave, whether its remaining
/// count says the budget is spent, and whether it names a wait. The reader is split from
/// the table so each is proven alone: the reader over the headers,
/// the table over every reading the reader can give.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Headers {
    /// The seconds of `x-ratelimit-reset`, when the header holds a
    /// decimal of digits and nothing else; None when it holds no
    /// readable time. Never a guessed one.
    pub reset: Option<i64>,
    /// Whether `x-ratelimit-remaining` says no budget is left.
    pub no_budget: bool,
    /// Whether the answer carries a `retry-after`, whatever it holds: the
    /// site says it only to a caller it asks to wait.
    pub retry_after: bool,
    /// The second that wait ends at: the `date` the same answer gave and
    /// the seconds of its `retry-after` after it. The component holds no
    /// clock, so the site's own word of now is the one it counts from;
    /// None where either does not read.
    pub wait_ends: Option<i64>,
}

/// The answer's headers, read by their first header of each name,
/// whatever case the host let the name through in. The one reading of
/// the headers: the table asks this and nothing else of them.
pub fn read_headers(headers: &[(String, String)]) -> Headers {
    Headers {
        reset: read_reset(headers),
        no_budget: no_budget_left(headers),
        retry_after: header(headers, b"retry-after").is_some(),
        wait_ends: read_wait(headers),
    }
}

/// What an answer reads as: the status the site gave, the headers the
/// host let through and the body bytes, with the pool the route names
/// first for the budget rows. None for the 2xx that pass to the body
/// arm, whose reader joins with tehas-app/tehas-factory#3325, and for
/// the 405 of the writes pool, which its write reads itself; every
/// other failure status is never that arm. The headers reach the table
/// only through the one reading, [`read_headers`].
pub fn decode(
    status: u16,
    headers: &[(String, String)],
    body: &[u8],
    pool: Pool,
) -> Option<Outcome> {
    decode_read(status, &read_headers(headers), body, pool)
}

/// The table itself, over a reading the headers reader gave. `decode`
/// reads and hands over; the table's proofs drive this arm with a
/// reading chosen freely from the range the reader's proof bounds it
/// to, which stands the reader's stand-in in its place.
fn decode_read(status: u16, read: &Headers, body: &[u8], pool: Pool) -> Option<Outcome> {
    match status {
        200..=299 => None,
        // The 405 of a write is an answer the write's own reader
        // holds, as its 2xx is: GitHub says it to a merge it will not
        // perform, and the merge reads it beside its 409 as
        // `Refused(NotMergeable)` (crates/github-client/src/ports/
        // code_host_writes.rs, `merge_of`). No read asks on the writes
        // pool, so no read is read by this row.
        405 if pool == Pool::Writes => None,
        401 => Some(Outcome::SignedOut),
        403 => {
            if read.no_budget || read.retry_after || says_limit(body) {
                Some(spent_or_passing(read, pool))
            } else {
                Some(Outcome::Forbidden)
            }
        }
        404 | 410 => Some(Outcome::NotFound),
        // A request the site refuses for its content: GitHub's 422
        // Validation Failed and 400 Bad Request are its word that an
        // input of the request keeps no rule of the site (its
        // validation error and its `errors` list name the rule). It is
        // the ports' refusal of content, `Refused(Invalid)`, the same
        // word the writes that read their own 422 and 400 give: an
        // answer that reads and says no, never an answer that does not
        // read.
        400 | 422 => Some(Outcome::Refused(Refusal::Invalid)),
        // A thing that moved: GitHub answers 301 for an issue or a
        // repository transferred to another owner, its `location`
        // naming where the thing stands now. The ports' one named word
        // for moved is `Conflict(Lost::Elsewhere)`, "moved to another
        // project": the thing is no longer where it was, which is what
        // the answer says. Never `Unread(Malformed)`: the answer reads
        // whole, and it says moved.
        301 => Some(Outcome::Conflict(Lost::Elsewhere)),
        429 => Some(spent_or_passing(read, pool)),
        500..=599 => Some(server_maybe()),
        _ => Some(Outcome::Unread(Unread::Malformed)),
    }
}

/// A limit is the pool spent until the time GitHub itself gave; with
/// none readable it is the passing failure of a site that says nothing
/// of when. An answer that names a wait while calls are left is the
/// site's limit on too many calls at once: the reset is the end of the
/// hour's budget, which is not spent, so the wait alone says when. With
/// no calls left the reset says it, and the wait where no reset reads.
/// Nothing is guessed: no word of when, no time. The one
/// rule of a limit row, shared with the persisted answer's body word
/// ([`crate::reads_graphql::spent_budget`]): the component holds no
/// clock, so it carries the time the answer named whole; the hold of
/// a far reset to the cap of an hour is the host's rule, the one the
/// native path read with its clock.
pub(crate) fn spent_or_passing(read: &Headers, pool: Pool) -> Outcome {
    let until = if read.retry_after && !read.no_budget {
        read.wait_ends
    } else {
        read.reset.or(read.wait_ends)
    };
    match until {
        Some(until) => Outcome::Spent {
            pool,
            until: At::new(until),
        },
        None => server_maybe(),
    }
}

fn server_maybe() -> Outcome {
    Outcome::Unavailable {
        why: Passing::Server,
        sent: Sent::Maybe,
    }
}

/// Whether the body carries GitHub's words of a limit, plain or
/// secondary, in any case, the earlier words of a secondary one among
/// them. The other half of the 403 decision: the headers' half is the
/// reader's word, `no_budget`.
fn says_limit(body: &[u8]) -> bool {
    says(body, b"rate limit") || says(body, b"abuse detection")
}

/// Whether the body holds `words`, given in lower case, in any case.
fn says(body: &[u8], words: &[u8]) -> bool {
    if body.len() < words.len() {
        return false;
    }
    let mut at = 0;
    while at + words.len() <= body.len() {
        let mut same = true;
        let mut i = 0;
        while i < words.len() {
            if body[at + i].to_ascii_lowercase() != words[i] {
                same = false;
                break;
            }
            i += 1;
        }
        if same {
            return true;
        }
        at += 1;
    }
    false
}

/// The reset of the answer, when its first header of the name holds
/// one: a decimal of digits and nothing else, read as the seconds
/// GitHub named, never a sign, a space inside the digits or a word.
/// The bytes are read by ASCII steps only: the room is ASCII space,
/// and the digits fold by hand, a fold no `i64` holds reading as no
/// reset the way a failed parse read before. A value ringed by a
/// non-ASCII Unicode space is no room: it reads as no reset.
fn read_reset(headers: &[(String, String)]) -> Option<i64> {
    read_seconds(header(headers, b"x-ratelimit-reset")?)
}

/// The second the answer's wait ends at: its `retry-after`, a decimal as
/// the reset is, past its `date`.
fn read_wait(headers: &[(String, String)]) -> Option<i64> {
    let wait = read_seconds(header(headers, b"retry-after")?)?;
    sent_at(headers)?.checked_add(wait)
}

/// The second an answer was sent in by the site's own clock, None where no
/// `date` says it.
pub fn sent_at(headers: &[(String, String)]) -> Option<i64> {
    read_date(header(headers, b"date")?).filter(|sent| *sent >= 0)
}

/// The second a `date` header names, in the one shape HTTP writes it in
/// now (RFC 9110, 5.6.7): `Sun, 20 Dec 2026 16:08:19 GMT`.
fn read_date(value: &[u8]) -> Option<i64> {
    const MONTHS: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    let text = std::str::from_utf8(value).ok()?.trim();
    let words: Vec<&str> = text.split(' ').collect();
    let [_, day, month, year, time, "GMT"] = words.as_slice() else {
        return None;
    };
    let month = MONTHS.iter().position(|name| name == month)? + 1;
    crate::reads_graphql::from_iso(&format!("{year}-{month:02}-{day}T{time}Z"))
}

/// A count of seconds: a decimal of digits and nothing else.
fn read_seconds(value: &[u8]) -> Option<i64> {
    let value = value.trim_ascii();
    if value.is_empty() {
        return None;
    }
    let mut secs: i64 = 0;
    for byte in value {
        let digit = i64::from(byte.wrapping_sub(b'0'));
        if digit > 9 {
            return None;
        }
        secs = secs.checked_mul(10)?.checked_add(digit)?;
    }
    Some(secs)
}

/// Whether the first `x-ratelimit-remaining` says the budget is spent:
/// the decimal zero, with ASCII room around it and nothing else.
fn no_budget_left(headers: &[(String, String)]) -> bool {
    header(headers, b"x-ratelimit-remaining").is_some_and(|value| value.trim_ascii() == b"0")
}

/// One answer header's bytes, whatever case the host let it through
/// in: the names meet by an ASCII-only case fold, and the value is
/// handed over as the bytes the host was given.
fn header<'a>(headers: &'a [(String, String)], name: &[u8]) -> Option<&'a [u8]> {
    headers
        .iter()
        .find(|(key, _)| key.as_bytes().eq_ignore_ascii_case(name))
        .map(|(_, value)| value.as_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn headers(pairs: &[(&str, &str)]) -> Vec<(String, String)> {
        pairs
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect()
    }

    /// The 2xx pass to the body arm; the arm itself belongs to the
    /// funnel until a reader is served.
    #[test]
    fn the_two_hundred_arm_passes_to_the_body() {
        for code in [200, 204, 299] {
            assert_eq!(decode(code, &[], b"{}", Pool::Calls), None, "{code}");
        }
    }

    /// Each row of the table, with the words the funnel owes for it. A
    /// 403 with no words of a limit is the plain denial; every status
    /// the table names none for fails closed as an unread answer.
    #[test]
    fn each_named_status_reads_as_its_outcome() {
        let cases = [
            (401, Outcome::SignedOut),
            (403, Outcome::Forbidden),
            (404, Outcome::NotFound),
            (410, Outcome::NotFound),
            (500, server_maybe()),
            (599, server_maybe()),
            (301, Outcome::Conflict(Lost::Elsewhere)),
            (418, Outcome::Unread(Unread::Malformed)),
        ];
        for (code, want) in cases {
            assert_eq!(decode(code, &[], b"{}", Pool::Calls), Some(want), "{code}");
        }
    }

    /// A thing that moved is told as moved: GitHub answers 301 for an
    /// issue or a repository transferred to another owner, its
    /// `location` naming where the thing stands now. That is the ports'
    /// `Conflict(Lost::Elsewhere)`, the one named word for moved — not
    /// the unreadable word, and not the absence either.
    #[test]
    fn a_moved_thing_is_told_as_moved() {
        let body = br#"{"message":"Moved Permanently","url":"https://api.github.com/repositories/9876543/issues/7","documentation_url":"https://docs.github.com/rest"}"#;
        for pool in [Pool::Calls, Pool::Priced, Pool::Search] {
            assert_eq!(
                decode(301, &[], body, pool),
                Some(Outcome::Conflict(Lost::Elsewhere)),
                "{pool:?}"
            );
        }
    }

    /// The refusal of content is the ports' refusal, not an unread
    /// answer: GitHub's 422 Validation Failed and 400 Bad Request are
    /// its word that an input of the request keeps no rule of the site,
    /// read as `Refused(Invalid)` — the word the writes that take their
    /// own 422 and 400 already give. The body of GitHub's validation
    /// error changes nothing: the status alone names the refusal.
    #[test]
    fn a_refusal_for_content_reads_as_the_ports_refusal() {
        for body in [
            &b"{}"[..],
            &br#"{"message":"Validation Failed","errors":[{"resource":"Label","code":"custom","field":"name","message":"name already exists"}]}"#[..],
        ] {
            for code in [400u16, 422] {
                for pool in [Pool::Calls, Pool::Writes, Pool::Search] {
                    assert_eq!(
                        decode(code, &[], body, pool),
                        Some(Outcome::Refused(Refusal::Invalid)),
                        "{code} {pool:?}"
                    );
                }
            }
        }
    }

    /// The 405 of the writes pool passes to the write's own reader, as
    /// a 2xx does: the merge reads it as its `Refused(NotMergeable)`.
    /// Every other pool fails closed on it as an unread answer, and a
    /// 404 of the writes pool is still the table's own `NotFound`.
    #[test]
    fn the_405_passes_only_on_the_writes_pool() {
        assert_eq!(decode(405, &[], b"{}", Pool::Writes), None);
        for pool in [Pool::Calls, Pool::Priced, Pool::Search, Pool::Unknown] {
            assert_eq!(
                decode(405, &[], b"{}", pool),
                Some(Outcome::Unread(Unread::Malformed)),
                "{pool:?}"
            );
        }
        assert_eq!(
            decode(404, &[], b"{}", Pool::Writes),
            Some(Outcome::NotFound)
        );
    }

    /// A limit with a readable reset is the pool spent until that very
    /// time: 429, a 403 whose header says no budget left, and a 403
    /// whose body says GitHub's words, each carried the pool it was
    /// given and the reset it was given.
    #[test]
    fn a_limit_with_a_reset_is_spent_until_it() {
        let reset = headers(&[
            ("x-ratelimit-remaining", "0"),
            ("x-ratelimit-reset", "12345"),
        ]);
        let one = headers(&[("x-ratelimit-reset", "12345")]);
        let want = Outcome::Spent {
            pool: Pool::Priced,
            until: At::new(12345),
        };
        let cases = [
            (429u16, reset.clone(), b"{}".to_vec()),
            (403, reset, b"{}".to_vec()),
            (403, one.clone(), b"API Rate Limit exceeded".to_vec()),
            (429, one, b"{}".to_vec()),
        ];
        for (code, given, body) in cases {
            assert_eq!(
                decode(code, &given, &body, Pool::Priced),
                Some(want.clone()),
                "{code} {given:?}"
            );
        }
    }

    /// The reset is read whatever case its name came through in, and a
    /// value with room around its digits still reads.
    #[test]
    fn the_reset_reads_whatever_case_and_room() {
        let given = headers(&[("X-RateLimit-Reset", " 42 ")]);
        assert_eq!(
            decode(429, &given, b"{}", Pool::Search),
            Some(Outcome::Spent {
                pool: Pool::Search,
                until: At::new(42),
            })
        );
    }

    /// A limit with no reset readable is the passing failure, never a
    /// guessed time: no headers at all, a value that is not a decimal,
    /// a sign, a space inside the digits, and a decimal too long to be
    /// a time of the world.
    #[test]
    fn a_limit_without_a_reset_is_a_passing_failure() {
        let cases = [
            (429u16, headers(&[]), b"{}".to_vec()),
            (
                429,
                headers(&[("x-ratelimit-remaining", "0")]),
                b"{}".to_vec(),
            ),
            (
                403,
                headers(&[("x-ratelimit-reset", "")]),
                b"rate limit".to_vec(),
            ),
            (
                403,
                headers(&[("x-ratelimit-reset", "-5")]),
                b"rate limit".to_vec(),
            ),
            (
                429,
                headers(&[("x-ratelimit-reset", "12x")]),
                b"{}".to_vec(),
            ),
            (
                429,
                headers(&[("x-ratelimit-reset", "012 345")]),
                b"{}".to_vec(),
            ),
            (
                429,
                headers(&[("x-ratelimit-reset", "9".repeat(30).as_str())]),
                b"{}".to_vec(),
            ),
        ];
        for (code, given, body) in cases {
            assert_eq!(
                decode(code, &given, &body, Pool::Calls),
                Some(server_maybe()),
                "{code} {given:?}"
            );
        }
    }

    /// GitHub's words of a limit, plain or secondary, in any case, are
    /// the words of a limit; other words, even beside a zero read for
    /// another header, are not.
    #[test]
    fn the_body_words_say_a_limit_whatever_the_case() {
        let reset = headers(&[("x-ratelimit-reset", "12345")]);
        for body in [
            &b"API Rate Limit exceeded"[..],
            &b"a secondary RATE LIMIT"[..],
            &b"HTTP 403\nSecondary rate limit"[..],
            &b"You have triggered an Abuse Detection mechanism."[..],
        ] {
            assert_eq!(
                decode(403, &reset, body, Pool::Calls),
                Some(Outcome::Spent {
                    pool: Pool::Calls,
                    until: At::new(12345),
                }),
                "{body:?}"
            );
        }
        for body in [
            &b"{}"[..],
            &b"limit"[..],
            &b"rate"[..],
            &b"ratelimit"[..],
            &b"abuse"[..],
        ] {
            assert_eq!(
                decode(403, &[], body, Pool::Calls),
                Some(Outcome::Forbidden),
                "{body:?}"
            );
        }
    }

    /// A 403 that carries a `retry-after` is a limit and no denial,
    /// whatever the header holds and whatever case its name has. With
    /// no second read from the wait it is the passing failure, also
    /// beside a reset: that one is the end of a budget which is not
    /// spent. Every other status reads as it did.
    #[test]
    fn a_403_that_names_a_wait_is_a_limit() {
        for (name, value) in [
            ("retry-after", "30"),
            ("Retry-After", ""),
            ("RETRY-AFTER", "soon"),
        ] {
            let wait = headers(&[("x-ratelimit-remaining", "5"), (name, value)]);
            assert_eq!(
                decode(403, &wait, b"{}", Pool::Calls),
                Some(server_maybe()),
                "{name}"
            );
            let reset = headers(&[(name, value), ("x-ratelimit-reset", "12345")]);
            assert_eq!(
                decode(403, &reset, b"{}", Pool::Priced),
                Some(server_maybe()),
                "{name}"
            );
            assert_eq!(
                decode(404, &wait, b"{}", Pool::Calls),
                Some(Outcome::NotFound)
            );
        }
    }

    /// A limit with calls left is spent until the wait it names ends,
    /// counted from the answer's own `date`, and not until the reset of
    /// the hour. With no calls left the reset is the time, and the wait
    /// only where no reset reads. A `date` or a wait of another shape
    /// names no time.
    #[test]
    fn a_limit_with_calls_left_is_spent_until_its_wait_ends() {
        const DATE: (&str, &str) = ("Date", "Sun, 20 Dec 2026 16:08:19 GMT");
        const SENT: i64 = 1_797_782_899;
        let reset = ("x-ratelimit-reset", "1797785000");
        let until = |at| {
            Some(Outcome::Spent {
                pool: Pool::Calls,
                until: At::new(at),
            })
        };
        let left = ("x-ratelimit-remaining", "4900");
        let none = ("x-ratelimit-remaining", "0");
        let wait = ("retry-after", "60");
        for code in [403, 429] {
            for (given, want) in [
                (vec![left, reset, wait, DATE], until(SENT + 60)),
                (vec![reset, wait, DATE], until(SENT + 60)),
                (vec![none, reset, wait, DATE], until(1_797_785_000)),
                (vec![none, wait, DATE], until(SENT + 60)),
                (vec![left, reset, wait], Some(server_maybe())),
                (
                    vec![left, reset, ("retry-after", "soon"), DATE],
                    Some(server_maybe()),
                ),
                (
                    vec![left, reset, wait, ("date", "2026-12-20T16:08:19Z")],
                    Some(server_maybe()),
                ),
                (
                    vec![left, wait, ("date", "Sun, 20 Dez 2026 16:08:19 GMT")],
                    Some(server_maybe()),
                ),
            ] {
                assert_eq!(
                    decode(code, &headers(&given), b"{}", Pool::Calls),
                    want,
                    "{code} {given:?}"
                );
            }
        }
    }

    /// Only a zero of the remaining header says no budget left: five
    /// reads as budget kept, and a zero padded with room reads as zero.
    #[test]
    fn the_remaining_zero_reads_and_anything_else_does_not() {
        let zero = headers(&[("x-ratelimit-remaining", " 0 ")]);
        assert_eq!(decode(403, &zero, b"{}", Pool::Calls), Some(server_maybe()));
        let five = headers(&[("x-ratelimit-remaining", "5")]);
        assert_eq!(
            decode(403, &five, b"{}", Pool::Calls),
            Some(Outcome::Forbidden)
        );
        assert_eq!(decode(429, &five, b"{}", Pool::Calls), Some(server_maybe()));
    }

    /// The reader's own domain, listed whole: every header list the
    /// reader's Kani harness drives (no header, or one, or two, each
    /// of the five names the answer can carry with one of the eight
    /// values, one plus forty plus sixteen hundred lists), and on each
    /// list the same three claims the harness makes: a reset is never
    /// negative, the reset is the one the headers say, and the budget
    /// flag is the one they say. The rule is written again over strs
    /// beside the byte reader, so the test asks the code something it
    /// does not share.
    #[test]
    fn the_reader_reads_every_list_of_the_harness_domain() {
        let names = [
            "x-ratelimit-remaining",
            "X-RateLimit-Remaining",
            "x-ratelimit-reset",
            "X-RateLimit-Reset",
            "etag",
        ];
        let values = ["0", "5", "12345", "-5", "12x", "", " 0 ", "00"];
        let mut options = Vec::new();
        for name in names {
            for value in values {
                options.push((name.to_string(), value.to_string()));
            }
        }
        let mut lists = 0usize;
        let mut holds = |given: &[(String, String)]| {
            lists += 1;
            let read = read_headers(given);
            if let Some(secs) = read.reset {
                assert!(secs >= 0, "a negative reset on {given:?}");
            }
            assert_eq!(read.reset, says_reset(given), "reset on {given:?}");
            assert_eq!(read.no_budget, says_no_budget(given), "budget on {given:?}");
        };
        holds(&[]);
        for a in &options {
            holds(std::slice::from_ref(a));
        }
        for a in &options {
            for b in &options {
                holds(&[a.clone(), b.clone()]);
            }
        }
        assert_eq!(lists, 1641, "the harness's whole domain was not listed");
    }

    /// The headers' own word of the reset, written over strs beside
    /// the byte reader: the first header of the name, whatever its
    /// case, when after its room it holds nothing but the digits of a
    /// seconds count that fits a time.
    fn says_reset(given: &[(String, String)]) -> Option<i64> {
        let value = given
            .iter()
            .find(|(key, _)| key.eq_ignore_ascii_case("x-ratelimit-reset"))?
            .1
            .trim();
        if value.is_empty() || !value.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        value.parse::<i64>().ok()
    }

    /// The headers' own word of the budget, written over strs beside
    /// the byte reader: the first header of the name holds the zero
    /// with room around it and nothing else.
    fn says_no_budget(given: &[(String, String)]) -> bool {
        given
            .iter()
            .find(|(key, _)| key.eq_ignore_ascii_case("x-ratelimit-remaining"))
            .is_some_and(|(_, value)| value.trim() == "0")
    }

    /// The pool words of the mapping read to the ports' pools; a word
    /// the table does not know, and no pool at all, read as the unknown
    /// pool, never as a pool the budget rules hold.
    #[test]
    fn the_pool_words_read() {
        assert_eq!(pool(Some("calls")), Pool::Calls);
        assert_eq!(pool(Some("priced")), Pool::Priced);
        assert_eq!(pool(Some("search")), Pool::Search);
        assert_eq!(pool(Some("writes")), Pool::Writes);
        assert_eq!(pool(Some("graphql")), Pool::Unknown);
        assert_eq!(pool(None), Pool::Unknown);
    }
}

/// The Kani proofs of the table (#6), split with the reader: the
/// table is proven over every reading the reader can give, and the
/// range of that reading is held by the exhaustive test
/// `the_reader_reads_every_list_of_the_harness_domain`, which is the
/// header reader's proof. Together they hold the table total, refusing
/// nothing raw, holding each of its rows, and guessing no time: a
/// `Spent` carries only a reset the answer gave. The body is one of
/// five fixed bodies, chosen freely: an empty one, `{}`, and the plain,
/// the secondary and the earlier secondary words of a limit in mixed
/// case. The body's half of the 403 is proven over those five, not over
/// every body; unit tests hold a few more bodies by example, which is
/// not a proof.
#[cfg(kani)]
mod proofs {
    use super::*;

    /// One of `words`, chosen freely.
    #[cfg(all(kani, kani_reader_heap_free))]
    fn one_of(words: &[&str]) -> String {
        let at: usize = kani::any_where(|i| *i < words.len());
        words[at].to_string()
    }

    /// Headers of the shape the host lets through: none, or up to two
    /// of the names the answer can carry, with values of every shape
    /// that must read and must not. The fixed lists are the bounds the
    /// reader's proof runs over: the exhaustive test lists them whole.
    #[cfg(all(kani, kani_reader_heap_free))]
    fn any_headers() -> Vec<(String, String)> {
        let n: usize = kani::any_where(|n| *n <= 2);
        let names = [
            "x-ratelimit-remaining",
            "X-RateLimit-Remaining",
            "x-ratelimit-reset",
            "X-RateLimit-Reset",
            "etag",
        ];
        let values = ["0", "5", "12345", "-5", "12x", "", " 0 ", "00"];
        let mut given = Vec::new();
        for _ in 0..n {
            given.push((one_of(&names), one_of(&values)));
        }
        given
    }

    /// A body of the words the table reads, chosen freely.
    fn any_body() -> &'static [u8] {
        let at: usize = kani::any_where(|i| *i < 5);
        [
            &b"{}"[..],
            &b""[..],
            &b"API Rate Limit exceeded"[..],
            &b"a secondary RATE LIMIT"[..],
            &b"an ABUSE Detection"[..],
        ][at]
    }

    /// The table proofs' stand-in for the header reader: any reading
    /// the reader can give, and every such reading, chosen freely: the
    /// reset and the wait's end none or the seconds of any non-negative count, the budget
    /// flag and the wait flag either way. It over-approximates on purpose: the reader's
    /// exhaustive test holds that every reading the real reader gives
    /// is one this can give, so a claim of the table proven over every
    /// reading this chooses holds for every header list of the bounds.
    fn any_read() -> Headers {
        Headers {
            reset: if kani::any() {
                Some(kani::any_where(|secs| *secs >= 0))
            } else {
                None
            },
            no_budget: kani::any(),
            retry_after: kani::any(),
            wait_ends: if kani::any() {
                Some(kani::any_where(|secs| *secs >= 0))
            } else {
                None
            },
        }
    }

    /// The stand-in in the shape of `read_headers`, for the harness
    /// that drives `decode` itself with the reader stood in.
    fn any_read_of(_headers: &[(String, String)]) -> Headers {
        any_read()
    }

    /// The first header whose name reads as `name`, whatever case: the
    /// byte-wise fold written out in full, so the rule asked below
    /// shares no line with the reader's own name test.
    #[cfg(all(kani, kani_reader_heap_free))]
    fn first_of<'a>(headers: &'a [(String, String)], name: &[u8]) -> Option<&'a [u8]> {
        for (key, value) in headers {
            let key = key.as_bytes();
            if key.len() == name.len()
                && key
                    .iter()
                    .zip(name)
                    .all(|(k, n)| k.to_ascii_lowercase() == *n)
            {
                return Some(value.as_bytes());
            }
        }
        None
    }

    /// ASCII room, cut by hand from both ends: the rule written out
    /// again, beside the byte trim the reader uses.
    #[cfg(all(kani, kani_reader_heap_free))]
    fn cut_room(value: &[u8]) -> &[u8] {
        let mut low = 0;
        let mut high = value.len();
        while low < high && value[low].is_ascii_whitespace() {
            low += 1;
        }
        while high > low && value[high - 1].is_ascii_whitespace() {
            high -= 1;
        }
        &value[low..high]
    }

    /// The reading the headers owe for the reset: the first header of
    /// the name, whatever case, when after its room it holds nothing
    /// but the digits of a seconds count that fits a time. None when
    /// no header of the name reads. The reader's rule, written beside
    /// it for the proof to ask: the digits fold from the right, the
    /// reader folds from the left, and the two share no line.
    #[cfg(all(kani, kani_reader_heap_free))]
    fn readable_reset(headers: &[(String, String)]) -> Option<i64> {
        let mut value = cut_room(first_of(headers, b"x-ratelimit-reset")?);
        if value.is_empty() {
            return None;
        }
        while value.first() == Some(&b'0') {
            value = &value[1..];
        }
        if value.is_empty() {
            return Some(0);
        }
        let mut secs: i64 = 0;
        let mut place: i64 = 1;
        for byte in value.iter().rev() {
            if !byte.is_ascii_digit() {
                return None;
            }
            let digit = i64::from(*byte - b'0');
            secs = secs.checked_add(digit.checked_mul(place)?)?;
            place = place.checked_mul(10)?;
        }
        Some(secs)
    }

    /// The reading the headers owe for the budget: the first header of
    /// `x-ratelimit-remaining`, whatever case, holds the decimal zero
    /// with room around it and nothing else. The reader's rule,
    /// written beside it for the proof to ask.
    #[cfg(all(kani, kani_reader_heap_free))]
    fn remaining_says_spent(headers: &[(String, String)]) -> bool {
        match first_of(headers, b"x-ratelimit-remaining") {
            Some(value) => cut_room(value) == b"0",
            None => false,
        }
    }

    /// Whether the body carries GitHub's words of a limit, in any case.
    /// The table's rule for the 403, written beside it for the proof
    /// to ask.
    fn body_says_limit(body: &[u8]) -> bool {
        body_holds(body, b"rate limit") || body_holds(body, b"abuse detection")
    }

    fn body_holds<const N: usize>(body: &[u8], words: &[u8; N]) -> bool {
        // Written apart from the table's own search: it walks the start
        // positions from the end and takes each letter in either case,
        // with plain loops and no copy, so the solver unrolls it whole.
        let mut start = body.len();
        while start >= N {
            start -= 1;
            let from = start + 1 - N;
            let mut k = 0;
            let mut all = true;
            while k < N {
                let b = body[from + k];
                let w = words[k];
                if !(b == w || b == w.to_ascii_uppercase()) {
                    all = false;
                    break;
                }
                k += 1;
            }
            if all {
                return true;
            }
        }
        false
    }

    /// The time a limit row owes: the end of the wait where the answer
    /// names one with calls left, else the reset, else that end.
    fn owed(read: &Headers) -> Option<i64> {
        match (read.no_budget, read.retry_after, read.reset) {
            (false, true, _) | (_, _, None) => read.wait_ends,
            (_, _, reset) => reset,
        }
    }

    /// What a limit row owes: the pool spent until the reading's time,
    /// and the passing failure when the reading holds none.
    fn spent_row(read: &Headers) -> Option<Outcome> {
        match owed(read) {
            Some(until) => Some(Outcome::Spent {
                pool: Pool::Search,
                until: At::new(until),
            }),
            None => Some(server_maybe()),
        }
    }

    /// The reader reads the headers alone, and reads nothing of them
    /// beyond what they say. Every reading it gives is one the table
    /// proofs' stand-in can give: a reset of no negative seconds, or
    /// none. And a reset is Some only when a header named
    /// `x-ratelimit-reset`, whatever its case, carries a readable
    /// non-negative number: the very number the first such header
    /// holds. With none carrying one, and with no header of the name,
    /// the reading is None; the budget flag reads spent only when the
    /// first header named `x-ratelimit-remaining` says the zero.
    ///
    /// Kept out of the counted run: this harness needs a heap-free
    /// form of the reader to fit. The solver does not finish it over
    /// the heap-allocated header strings at unwind 30: it ran past
    /// the 24 GiB memory cap of a proof run twice, once over the str
    /// reader and once over the byte reader, and died in propositional
    /// reduction with no failed check
    /// (tehas-app/tehas-plugin-github#6). The proofs jobs and the
    /// release run never set `kani_reader_heap_free`, so the counted
    /// run does not
    /// hold this harness; the header reader's proof is the exhaustive
    /// test `the_reader_reads_every_list_of_the_harness_domain`,
    /// which lists every header list of this domain and asks these
    /// same three claims. Set `kani` together with
    /// `kani_reader_heap_free` to run it again.
    #[cfg(all(kani, kani_reader_heap_free))]
    #[kani::proof]
    #[kani::unwind(30)]
    fn the_header_reader_reads_only_what_the_headers_say() {
        let given = any_headers();
        let read = read_headers(&given);
        if let Some(secs) = read.reset {
            assert!(secs >= 0);
        }
        assert!(read.reset == readable_reset(&given));
        assert!(read.no_budget == remaining_says_spent(&given));
    }

    /// Each row of the table holds, for every status, every reading the
    /// reader can give (the stand-in of the split, its range held by
    /// the reader's exhaustive test) and every body of the words the
    /// table reads: the 2xx pass, the signed-out credential, the plain denial
    /// and the limit that is one, the missing item, the limit with and
    /// without a readable reset, the server's own failure, and every
    /// other status failing closed as an unread answer.
    #[kani::proof]
    #[kani::unwind(30)]
    fn each_row_of_the_table_holds() {
        let status: u16 = kani::any();
        let read = any_read();
        let body = any_body();
        let got = decode_read(status, &read, &body, Pool::Search);
        if (200..=299).contains(&status) {
            assert!(got.is_none());
        } else if status == 401 {
            assert!(got == Some(Outcome::SignedOut));
        } else if status == 403 {
            if read.no_budget || read.retry_after || body_says_limit(&body) {
                assert!(got == spent_row(&read));
            } else {
                assert!(got == Some(Outcome::Forbidden));
            }
        } else if status == 404 || status == 410 {
            assert!(got == Some(Outcome::NotFound));
        } else if status == 400 || status == 422 {
            assert!(got == Some(Outcome::Refused(Refusal::Invalid)));
        } else if status == 301 {
            assert!(got == Some(Outcome::Conflict(Lost::Elsewhere)));
        } else if status == 429 {
            assert!(got == spent_row(&read));
        } else if (500..=599).contains(&status) {
            assert!(got == Some(server_maybe()));
        } else {
            assert!(got == Some(Outcome::Unread(Unread::Malformed)));
        }
    }

    /// The table is total: every status reads, the 2xx pass to the body
    /// arm, every other answer names one of the eight failure outcomes
    /// (the six of the site's conditions beside the ports' refusal of
    /// content and the ports' word for a thing that moved), and every
    /// server status is the passing failure of a site that failed on its
    /// side. Driven through
    /// `decode` itself, with the reader stood in by the over-approximating
    /// `any_read_of`: the rule asked here holds of every reading, so it
    /// holds of the reader's every reading, and so for every header list.
    #[kani::proof]
    #[kani::stub(crate::status::read_headers, any_read_of)]
    #[kani::unwind(30)]
    fn the_table_is_total_and_refuses_nothing_raw() {
        let status: u16 = kani::any();
        let body = any_body();
        let got = decode(status, &[], &body, Pool::Search);
        if (200..=299).contains(&status) {
            assert!(got.is_none());
        } else {
            assert!(matches!(
                got,
                Some(
                    Outcome::SignedOut
                        | Outcome::Forbidden
                        | Outcome::NotFound
                        | Outcome::Conflict(Lost::Elsewhere)
                        | Outcome::Refused(Refusal::Invalid)
                        | Outcome::Spent { .. }
                        | Outcome::Unavailable { .. }
                        | Outcome::Unread(Unread::Malformed)
                )
            ));
        }
        if (500..=599).contains(&status) {
            assert!(matches!(
                got,
                Some(Outcome::Unavailable {
                    why: Passing::Server,
                    sent: Sent::Maybe,
                })
            ));
        }
    }

    /// The table never guesses a time: a `Spent` carries the pool it was
    /// handed and the very time the reader read, a read time is never
    /// negative, and with no time read no answer reads as spent. The
    /// reader's exhaustive test ties a read reset to a header that
    /// carries a readable one, so this holds of every header list too.
    #[kani::proof]
    #[kani::unwind(30)]
    fn a_spent_never_guesses_its_time() {
        let status: u16 = kani::any();
        let read = any_read();
        let body = any_body();
        let got = decode_read(status, &read, &body, Pool::Search);
        match got {
            Some(Outcome::Spent { pool, until }) => {
                assert!(pool == Pool::Search);
                assert!(until.secs() >= 0);
                assert!(owed(&read) == Some(until.secs()));
            }
            _ => {
                if owed(&read).is_none() {
                    assert!(!matches!(got, Some(Outcome::Spent { .. })));
                }
            }
        }
    }
}
