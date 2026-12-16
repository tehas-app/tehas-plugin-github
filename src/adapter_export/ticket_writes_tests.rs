use super::tests::{RefusedCall, by, created, held, key, law, mark, text};
use super::*;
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
                "apply",
                Box::new(move |h: &TicketWrites| {
                    let (applied, posted) = h.apply(
                        key(),
                        wit_site::Step {
                            note: Some("note".to_string()),
                            markers: Vec::new(),
                            unmark: Vec::new(),
                            mark: vec![mark()],
                            close: Some(wit_site::CloseReason::Done),
                        },
                    );
                    assert!(applied.done.is_empty() && posted.is_none());
                    applied.stopped.map(|(_, outcome)| outcome)
                }),
            ),
            (
                "file",
                held(move |h: &TicketWrites| {
                    h.file(wit_site::NewTicket {
                        title: "title".to_string(),
                        text: text(),
                        markers: Vec::new(),
                        marks: Vec::new(),
                        kind: Some(wit_site::Kind::Bug),
                        priority: wit_site::Priority::Normal,
                        target: None,
                        parent: None,
                    })
                }),
            ),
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
