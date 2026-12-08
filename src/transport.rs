//! The shell's typed seam to the host (#3326, part P1): the one shape an
//! HTTP exchange of the adapter takes when it leaves the pure core. The
//! types are the world's own, as the bindings write them from
//! `wit/http.wit`: an [`Outbound`] in, an [`Answer`] or an [`Error`]
//! out, with no copy of them written here. The component build wires
//! [`Transport`] straight to the world's import, and the host answers it
//! with its gate. No module of this library calls [`Transport::request`]
//! but the export's funnel: the decision core builds a request, the one
//! effect shell carries it, and the host decides.
//!
//! [`failure`] is the one table from the host's errors to the ports'
//! outcomes. It keeps the rule a refusal names apart from the outcome
//! (5.4); a rule names no value of the request. A refusal after send, and
//! every `maybe`, say a write may have happened: the host never sends a
//! request again on its own, and neither does the adapter.

pub use crate::wit_shell::tehas::adapter::http::{Answer, Error, Outbound, Rule};
use tehas_ports::{Outcome, Passing, Refusal, Sent, Unread};

use crate::wit_shell::sent_from_world;

/// The one effect the split core asks for an HTTP exchange: the world's
/// request in, the site's answer or the host's error out. A status of
/// any kind is an answer; only the host's own refusals and failures are
/// errors. The component build implements it over the world's
/// `http.request` import.
pub trait Transport {
    /// Ask for `request` and answer as the host did. The call sends
    /// nothing by itself: what leaves the process is the host's, under
    /// the gate's every check.
    fn request(&mut self, request: &Outbound) -> Result<Answer, Error>;
}

/// What one host error means in the ports' words: the outcome, and apart
/// from it the rule the host named when it refused.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Failure {
    /// The ports' outcome the port call answers with.
    pub outcome: Outcome,
    /// The host's rule, for a refusal; None for every other error.
    pub rule: Option<Rule>,
}

/// The host's error, as the ports' outcome with the rule kept apart.
///
/// `refused` means nothing left the host and the request broke a rule of
/// the host, so it is an input that does not keep its rule. With
/// `refused-after-send` the request went out and the host refused its
/// answer, so a write may have happened: unavailable, sent `maybe`.
/// `timeout` and `unavailable` keep the host's `sent`. `too-large` is an
/// answer too large to give whole; `cut`, the paging limit, is more than
/// the bound. `spent` carries no pool and no time, so it cannot be the
/// ports' `Spent` without a made-up value: it reads as unreachable, sent
/// `no`.
pub fn failure(error: Error) -> Failure {
    let (outcome, rule) = match error {
        Error::Refused(rule) => (Outcome::Refused(Refusal::Invalid), Some(rule)),
        Error::RefusedAfterSend(rule) => (
            Outcome::Unavailable {
                why: Passing::Server,
                sent: Sent::Maybe,
            },
            Some(rule),
        ),
        Error::Timeout(sent) => (
            Outcome::Unavailable {
                why: Passing::Timeout,
                sent: sent_from_world(sent),
            },
            None,
        ),
        Error::Unavailable(sent) => (
            Outcome::Unavailable {
                why: Passing::Unreachable,
                sent: sent_from_world(sent),
            },
            None,
        ),
        Error::TooLarge => (Outcome::Unread(Unread::TooLarge), None),
        Error::Cut => (Outcome::Unread(Unread::Cut), None),
        Error::Spent => (
            Outcome::Unavailable {
                why: Passing::Unreachable,
                sent: Sent::No,
            },
            None,
        ),
    };
    Failure { outcome, rule }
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
            (
                Error::Refused(Rule::Query),
                Outcome::Refused(Refusal::Invalid),
            ),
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

/// Kani proofs of [`failure`] (#6): for every error the host can give,
/// the table answers, keeps the rule apart from the outcome, and says
/// `Sent::Maybe` exactly where a write may have happened.
#[cfg(kani)]
pub(crate) mod proofs {
    use super::*;
    use crate::wit_shell::tehas::adapter::outcome::Sent as WorldSent;

    /// A rule of the host: the world's fourteen, chosen freely.
    pub(crate) fn any_rule() -> Rule {
        match kani::any::<u8>() % 14 {
            0 => Rule::NoCall,
            1 => Rule::Origin,
            2 => Rule::Method,
            3 => Rule::Route,
            4 => Rule::Path,
            5 => Rule::Query,
            6 => Rule::Header,
            7 => Rule::Body,
            8 => Rule::Writes,
            9 => Rule::Redirect,
            10 => Rule::Secret,
            11 => Rule::Paging,
            12 => Rule::Budget,
            _ => Rule::Unknown,
        }
    }

    /// A `sent` of the world, chosen freely.
    pub(crate) fn any_sent() -> WorldSent {
        if kani::any() {
            WorldSent::No
        } else {
            WorldSent::Maybe
        }
    }

    /// An error of the host, chosen freely: each of the seven cases, with any rule or
    /// `sent` it carries.
    pub(crate) fn any_error() -> Error {
        match kani::any::<u8>() % 7 {
            0 => Error::Refused(any_rule()),
            1 => Error::RefusedAfterSend(any_rule()),
            2 => Error::Timeout(any_sent()),
            3 => Error::Unavailable(any_sent()),
            4 => Error::TooLarge,
            5 => Error::Cut,
            _ => Error::Spent,
        }
    }

    /// `failure` is total, and the rule is kept apart: the failure names
    /// a rule exactly when the host refused, and it is the rule the host
    /// named; the outcome names no rule. Only a refusal before the first
    /// byte is the request's own bad input.
    #[kani::proof]
    fn failure_is_total_and_keeps_the_rule_apart() {
        let error = any_error();
        let got = failure(error);
        match error {
            Error::Refused(rule) | Error::RefusedAfterSend(rule) => {
                assert!(got.rule == Some(rule));
            }
            _ => {
                assert!(got.rule.is_none());
            }
        }
        let refused_before = matches!(error, Error::Refused(_));
        assert!(refused_before == (got.outcome == Outcome::Refused(Refusal::Invalid)));
        assert!(!matches!(got.outcome, Outcome::Refused(r) if r != Refusal::Invalid));
    }

    /// `Sent::Maybe` exactly where a write may have happened: a refusal
    /// after send, and a timeout or an unreachable origin whose `sent`
    /// was `maybe`. Every other error says nothing left (`Sent::No`) or
    /// is not an unavailable outcome at all.
    #[kani::proof]
    fn sent_maybe_exactly_where_a_write_may_have_happened() {
        let error = any_error();
        let got = failure(error);
        let may_have = matches!(
            error,
            Error::RefusedAfterSend(_)
                | Error::Timeout(WorldSent::Maybe)
                | Error::Unavailable(WorldSent::Maybe)
        );
        let says_maybe = matches!(
            got.outcome,
            Outcome::Unavailable {
                sent: Sent::Maybe,
                ..
            }
        );
        assert!(may_have == says_maybe);
    }
}
