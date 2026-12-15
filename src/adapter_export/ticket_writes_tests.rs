use super::tests::{RefusedCall, by, created, held, key, law, mark, text, through};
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
            ("reopen", held(move |h: &TicketWrites| h.reopen(key()))),
            (
                "set-kind",
                held(move |h: &TicketWrites| h.set_kind(key(), Some(wit_site::Kind::Task))),
            ),
            (
                "set-priority",
                held(move |h: &TicketWrites| h.set_priority(key(), wit_site::Priority::Urgent)),
            ),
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
            (
                "remove-part",
                held(move |h: &TicketWrites| h.remove_part(key(), key())),
            ),
            (
                "new-target",
                held(|h: &TicketWrites| h.new_target("target".to_string(), None)),
            ),
            (
                "edit-target",
                held(|h: &TicketWrites| {
                    h.edit_target("1".to_string(), wit_site::TargetEdit::Close)
                }),
            ),
            (
                "set-target",
                held(move |h: &TicketWrites| h.set_target(key(), None)),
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
            matches!(outcome, wit_site::Outcome::Refused(world::Refusal::Unsupported)),
            "{outcome:?}"
        );
        assert!(asked.is_empty(), "the refused step asked the host: {asked:?}");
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
        let ((applied, posted), asked) = through(vec![issue, timed_out], || {
            tickets.apply(key(), step)
        });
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
            priority: wit_site::Priority::Normal,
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
