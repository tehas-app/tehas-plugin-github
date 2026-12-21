//! The laws of the status table (R6), pure over recorded answers: the
//! two limit rows answered from recordings under `tests/recorded/rate`
//! — the pool spent until the reset the answer gave, its pool and its
//! until carried whole (the component holds no clock: the hold of a
//! far reset to the cap of an hour is the host's rule, and nothing is
//! ever guessed of when), the spent-budget words of a plain answer
//! read where the table's rows say them, and every status the table
//! names none for untouched, failing closed as an unread answer. The
//! table's inline tests stay beside the table; this file is the law at
//! the interface.

use std::fs;

use github_adapter::status;
use tehas_ports::{At, Outcome, Passing, Pool, Sent, Unread};

/// The status, the headers and the body of a recorded http answer: the
/// status word of the status line, the header lines before the blank
/// line each split at its first colon, and the bytes past it.
fn recorded(path: &str) -> (u16, Vec<(String, String)>, Vec<u8>) {
    let raw = fs::read(format!(
        "{}/tests/recorded/{path}",
        env!("CARGO_MANIFEST_DIR")
    ))
    .unwrap_or_else(|e| panic!("the recording {path} is not there: {e}"));
    let split = raw
        .windows(4)
        .position(|w| w == b"\r\n\r\n")
        .unwrap_or_else(|| panic!("{path}: no header end"));
    let head = String::from_utf8(raw[..split].to_vec()).expect("a recording is utf-8");
    let mut lines = head.lines();
    let status_line = lines.next().expect("a status line");
    let status: u16 = status_line
        .split_whitespace()
        .nth(1)
        .unwrap_or_else(|| panic!("{path}: no status word"))
        .parse()
        .unwrap_or_else(|e| panic!("{path}: no status word: {e}"));
    let headers = lines
        .filter_map(|line| line.split_once(':'))
        .map(|(name, value)| (name.trim().to_string(), value.trim().to_string()))
        .collect();
    (status, headers, raw[split + 4..].to_vec())
}

/// What a recording of the table reads as on the calls pool.
fn read(path: &str, pool: Pool) -> Option<Outcome> {
    let (code, headers, body) = recorded(path);
    status::decode(code, &headers, &body, pool)
}

/// A 403 whose header says the budget spent, and a 429, are each the
/// pool spent until the very reset the answer gave.
#[test]
fn status_the_limit_rows_are_spent_until_the_reset_the_answer_gave() {
    for (path, code) in [
        ("rate/rest/limited-403-reset.answer", 403u16),
        ("rate/rest/limited-429-reset.answer", 429u16),
    ] {
        let (status_word, _, _) = recorded(path);
        assert_eq!(status_word, code, "{path}: the wrong row");
        assert_eq!(
            read(path, Pool::Calls),
            Some(Outcome::Spent {
                pool: Pool::Calls,
                until: At::new(1797500000),
            }),
            "{path}"
        );
    }
}

/// The pool a limit row answers is the pool the read was given: the
/// same 429 spent on the calls pool is the same answer spent on the
/// search pool, its until untouched.
#[test]
fn status_a_limit_row_carries_the_pool_it_was_handed() {
    for pool in [Pool::Calls, Pool::Priced, Pool::Search] {
        assert_eq!(
            read("rate/rest/limited-429-reset.answer", pool),
            Some(Outcome::Spent {
                pool,
                until: At::new(1797500000),
            }),
            "{pool:?}"
        );
    }
}

/// A limit with no reset readable is the passing failure of a site
/// that says nothing of when: no time is made up for it.
#[test]
fn status_a_limit_without_a_reset_guesses_no_time() {
    assert_eq!(
        read("rate/rest/limited-429-no-reset.answer", Pool::Calls),
        Some(Outcome::Unavailable {
            why: Passing::Server,
            sent: Sent::Maybe,
        })
    );
}

/// A reset already past is carried as the answer gave it: the
/// component reads the time the server named and rules no `now` of
/// its own over it; holding a spent budget out past the moment it
/// named is the host's rule with its clock.
#[test]
fn status_a_reset_already_past_is_carried_as_the_answer_gave_it() {
    assert_eq!(
        read("rate/rest/limited-429-reset-past.answer", Pool::Calls),
        Some(Outcome::Spent {
            pool: Pool::Calls,
            until: At::new(100),
        })
    );
}

/// A reset far past any now an hour could reach is carried whole too:
/// with no clock of its own the component holds nothing down, and the
/// cap of an hour past now is the rule of the host that owns the clock.
#[test]
fn status_a_far_reset_is_carried_whole_the_cap_is_the_host_s() {
    assert_eq!(
        read("rate/rest/limited-429-reset-far.answer", Pool::Calls),
        Some(Outcome::Spent {
            pool: Pool::Calls,
            until: At::new(253402300800),
        })
    );
}

/// A 403 whose body says GitHub's words of a limit, secondary here, is
/// a limit row too: spent until the reset the same answer gave, even
/// with a remaining count that says budget kept.
#[test]
fn status_the_body_words_of_a_limit_spent_the_pool_until_the_reset() {
    assert_eq!(
        read("rate/rest/limited-403-body-words.answer", Pool::Calls),
        Some(Outcome::Spent {
            pool: Pool::Calls,
            until: At::new(1797500000),
        })
    );
}

/// The same words with no readable reset answer the passing failure:
/// the words say a limit, only the answer's own time says when.
#[test]
fn status_the_body_words_of_a_limit_guess_no_time_without_a_reset() {
    assert_eq!(
        read(
            "rate/rest/limited-403-body-words-no-reset.answer",
            Pool::Calls
        ),
        Some(Outcome::Unavailable {
            why: Passing::Server,
            sent: Sent::Maybe,
        })
    );
}

/// A 403 that says no limit, by header or body, is the plain denial:
/// a kept remaining count and a body of no limit's words are not a
/// spent pool, whatever rate headers stand beside them.
#[test]
fn status_a_403_that_says_no_limit_is_the_plain_denial() {
    assert_eq!(
        read("rate/rest/forbidden-403.answer", Pool::Calls),
        Some(Outcome::Forbidden)
    );
}

/// A status the table names none for is untouched by the rate rows:
/// the same spent-budget headers that spend a pool on a 429 leave a
/// 418 the unread answer it always was.
#[test]
fn status_a_status_the_table_names_none_for_is_untouched() {
    assert_eq!(
        read("rate/rest/unknown-418.answer", Pool::Calls),
        Some(Outcome::Unread(Unread::Malformed))
    );
}

/// The table hands its readings through the one reader: the headers
/// the table asks are exactly the reset and the spent budget the
/// recording carries, and a reading the reader cannot give answers
/// none of the rows.
#[test]
fn status_the_table_asks_its_reader_nothing_more_than_the_headers_say() {
    let (_, headers, _) = recorded("rate/rest/limited-429-reset.answer");
    let read = status::read_headers(&headers);
    assert_eq!(read.reset, Some(1797500000));
    assert!(read.no_budget);
    let (_, kept, _) = recorded("rate/rest/forbidden-403.answer");
    let kept = status::read_headers(&kept);
    assert_eq!(kept.reset, Some(1797500000));
    assert!(!kept.no_budget, "a kept count is no spent budget");
}
