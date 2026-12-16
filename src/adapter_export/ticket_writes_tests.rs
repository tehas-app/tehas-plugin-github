use super::tests::{by, created, held, key, law, mark, text, through, RefusedCall};
use super::*;
use crate::bindings::tehas::adapter::outcome::Sent as WorldSent;
use crate::transport::{Answer, Error};
use wit_site::GuestTicketWrites;

/// Every write method on an opened handle answers the ports'
/// `Refused(Unsupported)` while its realm has not landed, and every
/// method the release does not serve answers it for good: the served
/// ones through their realm module's function, the rest through the
/// gates. None asks the host anything, though the fake host would
/// answer every request with a 201, and each call is one count of the
/// handle's one row on its tally. The law that the handles open is the
/// interface test `tests/writes_open.rs`, which drives them through
/// the world's own resource imports.
#[test]
fn every_write_on_an_opened_handle_is_refused_unasked_and_recorded() {
    let tickets = TicketWrites {
        reports: RefCell::default(),
        by: by(),
        caller: None,
    };
    let ticket_calls: Vec<RefusedCall<TicketWrites>> = vec![
        (
            "wait-on",
            held(move |h: &TicketWrites| h.wait_on(key(), wit_site::Item::Ticket(key()))),
        ),
        (
            "stop-waiting",
            held(move |h: &TicketWrites| {
                h.stop_waiting(key(), wit_site::Item::Change("4".to_string()))
            }),
        ),
        (
            "assign",
            held(move |h: &TicketWrites| h.assign(key(), "someone".to_string())),
        ),
        (
            "add-part",
            held(move |h: &TicketWrites| h.add_part(key(), key())),
        ),
    ];
    law(&tickets, ticket_calls, TicketWrites::take_reports, created);
}

/// A step whose parts would ask more writes than the method entry
/// carries stops at its first part, refused, before any request: the
/// count the entry names is held first, nothing of the step goes, and
/// the refusal is one row of the handle's tally under the tickets
/// port word.
#[test]
fn a_step_past_the_entrys_count_stops_at_its_first_part_unasked() {
    let tickets = TicketWrites {
        reports: RefCell::default(),
        by: by(),
        caller: None,
    };
    // Note, three marks off, one on, the close: five parts against
    // the four writes the entry allows.
    let step = wit_site::Step {
        note: Some("note".to_string()),
        markers: Vec::new(),
        unmark: vec![mark(), mark(), mark()],
        mark: vec![mark()],
        close: Some(wit_site::CloseReason::Done),
    };
    let ((applied, posted), asked) = through(Vec::new(), || tickets.apply(key(), step));
    assert!(applied.done.is_empty() && posted.is_none(), "{applied:?}");
    let (part, outcome) = applied.stopped.expect("the step stopped");
    assert!(matches!(part, wit_site::StepPart::Note), "{part:?}");
    assert!(
        matches!(
            outcome,
            wit_site::Outcome::Refused(world::Refusal::Unsupported)
        ),
        "{outcome:?}"
    );
    assert!(
        asked.is_empty(),
        "the refused step asked the host: {asked:?}"
    );
    let rows = tickets.take_reports();
    assert_eq!(rows.len(), 1, "{rows:?}");
    assert_eq!(rows[0].port, world::PortName::Tickets);
    assert_eq!(rows[0].calls, 1, "{rows:?}");
}

/// A step that goes is applied part by part through its realm
/// function; the part that stops it answers with what it met, and
/// that outcome is one row of the handle's tally, under the tickets
/// port word: the note timed out unsettled, so the step stopped at a
/// write that may have landed.
#[test]
fn the_part_that_stops_a_step_is_written_to_the_tally_once() {
    let tickets = TicketWrites {
        reports: RefCell::default(),
        by: by(),
        caller: None,
    };
    let issue = Ok(Answer {
            status: 200,
            headers: Vec::new(),
            body: br#"{"number":7,"html_url":"https://github.com/acme/widget/issues/7","title":"Plan","body":"","state":"open","comments":0}"#.to_vec(),
        });
    let timed_out = Err(Error::Timeout(WorldSent::Maybe));
    let step = wit_site::Step {
        note: Some("note.".to_string()),
        markers: Vec::new(),
        unmark: Vec::new(),
        mark: Vec::new(),
        close: Some(wit_site::CloseReason::Done),
    };
    let ((applied, posted), asked) = through(vec![issue, timed_out], || tickets.apply(key(), step));
    assert!(applied.done.is_empty() && posted.is_none(), "{applied:?}");
    let (part, outcome) = applied.stopped.expect("the step stopped");
    assert!(matches!(part, wit_site::StepPart::Note), "{part:?}");
    assert!(
        matches!(
            outcome,
            wit_site::Outcome::Unavailable(u) if matches!(u.sent, WorldSent::Maybe)
        ),
        "{outcome:?}"
    );
    // The note's read, its POST, and the one settle read of the notes.
    assert_eq!(asked.len(), 3, "{asked:?}");
    let rows = tickets.take_reports();
    assert_eq!(rows.len(), 1, "{rows:?}");
    assert_eq!(rows[0].port, world::PortName::Tickets);
    assert_eq!(rows[0].calls, 1, "{rows:?}");
}

/// A ticket filed goes through the funnel to its one `POST`; the
/// answer that names no filed issue is refused as unread, once, on
/// the handle's tally under the tickets port word.
#[test]
fn a_filed_ticket_asks_its_one_post_and_records_its_failure_once() {
    let tickets = TicketWrites {
        reports: RefCell::default(),
        by: by(),
        caller: None,
    };
    let new = wit_site::NewTicket {
        title: "A plan".to_string(),
        text: text(),
        markers: Vec::new(),
        marks: vec![mark()],
        kind: Some(wit_site::Kind::Bug),
        priority: world::Priority::Normal,
        target: Some("12".to_string()),
        parent: None,
    };
    let (got, asked) = through(vec![created()], || tickets.file(new));
    assert_eq!(asked.len(), 1, "{asked:?}");
    let got = got.expect_err("a 201 with no number files nothing");
    assert!(
        matches!(got, wit_site::Outcome::Unread(world::Unread::Malformed)),
        "{got:?}"
    );
    let rows = tickets.take_reports();
    assert_eq!(rows.len(), 1, "{rows:?}");
    assert_eq!(rows[0].port, world::PortName::Tickets);
    assert_eq!(rows[0].calls, 1, "{rows:?}");
}

/// The kind set goes through the funnel to its one `PATCH`; the answer
/// that names the type asked stands, asked once, with nothing on the
/// handle's tally.
#[test]
fn the_kind_set_asks_its_one_patch_and_stands_on_its_answer() {
    let tickets = TicketWrites {
        reports: RefCell::default(),
        by: by(),
        caller: None,
    };
    let answer = Ok(Answer {
        status: 200,
        headers: Vec::new(),
        body: br#"{"number":7,"type":{"name":"Task"}}"#.to_vec(),
    });
    let (got, asked) = through(vec![answer], || {
        tickets.set_kind(key(), Some(wit_site::Kind::Task))
    });
    got.expect("the kind set");
    assert_eq!(asked.len(), 1, "{asked:?}");
    assert!(tickets.take_reports().is_empty());
}

/// The target set reads the issue first and, finding another milestone
/// on it, sends its one `PATCH`; the answer that names the milestone
/// asked stands, with nothing on the tally.
#[test]
fn the_target_set_reads_the_issue_first_and_sends_one_patch() {
    let tickets = TicketWrites {
        reports: RefCell::default(),
        by: by(),
        caller: None,
    };
    let issue = Ok(Answer {
        status: 200,
        headers: Vec::new(),
        body: br#"{"number":7,"html_url":"https://github.com/acme/widget/issues/7","title":"Plan","body":"","state":"open","comments":0,"milestone":null}"#.to_vec(),
    });
    let answer = Ok(Answer {
        status: 200,
        headers: Vec::new(),
        body: br#"{"number":7,"milestone":{"number":3,"title":"Q1","state":"open","due_on":null}}"#
            .to_vec(),
    });
    let (got, asked) = through(vec![issue, answer], || {
        tickets.set_target(key(), Some("3".to_string()))
    });
    got.expect("the target set");
    assert_eq!(asked.len(), 2, "{asked:?}");
    assert!(tickets.take_reports().is_empty());
}

/// A target the issue already has is done with the read alone: the
/// issue is asked, nothing is sent.
#[test]
fn a_target_already_there_is_done_with_nothing_sent() {
    let tickets = TicketWrites {
        reports: RefCell::default(),
        by: by(),
        caller: None,
    };
    let issue = Ok(Answer {
        status: 200,
        headers: Vec::new(),
        body: br#"{"number":7,"html_url":"https://github.com/acme/widget/issues/7","title":"Plan","body":"","state":"open","comments":0,"milestone":{"number":3,"title":"Q1","state":"open","due_on":null}}"#.to_vec(),
    });
    let (got, asked) = through(vec![issue], || {
        tickets.set_target(key(), Some("3".to_string()))
    });
    got.expect("the target already there");
    assert_eq!(asked.len(), 1, "the set asked beyond the read: {asked:?}");
    assert!(tickets.take_reports().is_empty());
}

/// A milestone made asks its one `POST` and answers its number, the
/// target's id; nothing reaches the tally.
#[test]
fn a_made_target_answers_the_number_of_its_one_post() {
    let tickets = TicketWrites {
        reports: RefCell::default(),
        by: by(),
        caller: None,
    };
    let made = Ok(Answer {
        status: 201,
        headers: Vec::new(),
        body: br#"{"number":5,"title":"Q1","state":"open","due_on":"2026-12-31T12:00:00Z"}"#
            .to_vec(),
    });
    let (got, asked) = through(vec![made], || tickets.new_target("Q1".to_string(), None));
    assert_eq!(got.expect("the milestone made"), "5");
    assert_eq!(asked.len(), 1, "{asked:?}");
    assert!(tickets.take_reports().is_empty());
}

/// A milestone closed asks its one `PATCH`; the answer that shows the
/// state asked stands, with nothing on the tally.
#[test]
fn an_edited_target_asks_its_one_patch_and_stands_on_its_answer() {
    let tickets = TicketWrites {
        reports: RefCell::default(),
        by: by(),
        caller: None,
    };
    let answer = Ok(Answer {
        status: 200,
        headers: Vec::new(),
        body: br#"{"number":1,"title":"Q1","state":"closed","due_on":null}"#.to_vec(),
    });
    let (got, asked) = through(vec![answer], || {
        tickets.edit_target("1".to_string(), wit_site::TargetEdit::Close)
    });
    got.expect("the milestone closed");
    assert_eq!(asked.len(), 1, "{asked:?}");
    assert!(tickets.take_reports().is_empty());
}
