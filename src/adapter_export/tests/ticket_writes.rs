use super::super::wit_site::GuestTicketWrites;
use super::status;
use super::Answer;
use super::*;

/// The write cap of the methods map runs: the export gives each write
/// method's writer the most writes its entry names, and a stub realm
/// that would send a second write under an entry of `writes: 1`
/// (`ticket-writes.close`) is stopped before the second request as a
/// write that may have landed, the call already holding the write that
/// went; under an entry of `writes: 2`
/// (`ticket-writes.ensure_mark`) both are sent; under a name the map
/// does not hold nothing has gone, and that call is `Refused(Unsupported)`.
#[test]
fn a_write_past_its_methods_count_is_refused_before_it_is_sent() {
    let m = mapping().expect("the committed mapping");
    let handle = TicketWrites {
        reports: RefCell::default(),
        by: None,
        caller: None,
    };
    let close = crate::writes_rest::Write {
        operation: "issues.update",
        arguments: vec![("no".to_string(), "7".to_string())],
        body: Some(vec![("state", crate::writes_rest::Field::Word("closed"))]),
        trigger: None,
        taken: None,
    };
    let twice = |w: &mut Writer<'_, Fake>| {
        w.send(&close, |_, _, _| Ok(()))?;
        w.send(&close, |_, _, _| Ok(()))
    };
    for (method, sent, answered) in [
        ("ticket-writes.close", 1, false),
        ("ticket-writes.ensure_mark", 2, true),
        ("ticket-writes.no-such-method", 0, false),
    ] {
        let mut host = fake(status(200));
        let got = handle.wrote_by(&mut host, Some(m), method, vec!["7".to_string()], twice);
        assert_eq!(got.is_ok(), answered, "{method}: {got:?}");
        if let Err(outcome) = &got {
            if sent == 0 {
                refused(outcome);
            } else {
                use crate::bindings::tehas::adapter::outcome as wo;
                assert!(
                    matches!(
                        *outcome,
                        wit_site::Outcome::Unavailable(wo::OutcomeUnavailable {
                            why: wo::Passing::Unreachable,
                            sent: wo::Sent::Maybe,
                        })
                    ),
                    "{method}: a cap met after a write went: {outcome:?}"
                );
            }
        }
        assert_eq!(host.asked.len(), sent, "{method}");
    }
}

/// A step that would ask more writes than the method entry carries
/// stops at its first part, in the world's order, with the refusal,
/// before any request: nothing is done, nothing is posted, and the
/// host is not asked.
#[test]
fn a_step_stops_at_its_first_part_refused() {
    let step = |note: Option<String>, unmark: Vec<wit_site::Mark>, mark: Vec<wit_site::Mark>| {
        wit_site::Step {
            note,
            markers: Vec::new(),
            unmark,
            mark,
            close: Some(wit_site::CloseReason::Done),
        }
    };
    // Four marks, the note and the close: six parts against the
    // four writes the entry allows, whichever part comes first.
    let m = wit_site::Mark::Unknown;
    let four = || vec![m.clone(), m.clone(), m.clone(), m.clone()];
    for (given, first) in [
        (step(Some(String::new()), four(), Vec::new()), "Note"),
        (step(None, four(), Vec::new()), "Unmark"),
        (step(None, Vec::new(), four()), "Mark"),
    ] {
        let writes = TicketWrites::default();
        let (applied, posted) = writes.apply(wit_site::TicketKey::Number(String::new()), given);
        assert!(applied.done.is_empty());
        assert!(posted.is_none());
        let (part, outcome) = applied.stopped.expect("a step that stops");
        assert!(
            format!("{part:?}").starts_with(&format!("StepPart::{first}")),
            "{part:?}"
        );
        refused(&outcome);
    }
}

/// A write's calls are metered on the writes pool, under the port
/// of the realm its handle writes.
#[test]
fn a_named_instance_meters_writes_on_the_writes_pool() {
    name_the_instance();
    let handle = TicketWrites {
        reports: RefCell::default(),
        by: Some(wit_site::Actor::Given("someone".to_string())),
        caller: Some("dispatch.poll".to_string()),
    };
    let created = Ok(Answer {
        status: 201,
        headers: Vec::new(),
        body: b"{}".to_vec(),
    });
    let (got, asked) = through(vec![created], || {
        handle.mark(
            wit_site::TicketKey::Number("12".to_string()),
            wit_site::Mark::Act(crate::bindings::tehas::adapter::outcome::Act::Approve),
        )
    });
    got.expect("the mark");
    assert_eq!(asked.len(), 1);
    let rows = <Site as wit_site::Guest>::meter();
    assert_eq!(rows.len(), 1, "{rows:?}");
    assert_eq!(rows[0].caller, "dispatch.poll");
    assert_eq!(rows[0].port, world::PortName::Tickets);
    assert_eq!(rows[0].pool, world::Pool::Writes);
    assert_eq!(rows[0].calls, 1);
    assert_eq!(rows[0].points, 1);
}
