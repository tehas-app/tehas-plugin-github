use super::*;

impl wit_site::GuestTicketWrites for TicketWrites {
    /// The tickets writes' handle opens, bound to the host's instance and the
    /// actor it names; the opening makes the handle and asks nothing of
    /// the site (10.2).
    fn open(by: wit_site::Actor, caller: wit_site::Caller) -> Answer<wit_site::TicketWrites> {
        Ok(wit_site::TicketWrites::new(TicketWrites {
            reports: RefCell::default(),
            by: Some(by),
            caller: Some(caller),
        }))
    }

    fn take_reports(&self) -> Vec<wit_site::Report> {
        self.reports.borrow_mut().drain()
    }

    /// Nothing is applied: the step stops at its first part, in the order
    /// the world gives (the note, the marks off, the marks on, the close),
    /// as the factory's own refusal of a step stops it.
    fn apply(
        &self,
        _key: wit_site::TicketKey,
        step: wit_site::Step,
    ) -> (wit_site::AppliedStepPart, Option<wit_site::PostedCommentId>) {
        let first = if step.note.is_some() || !step.markers.is_empty() {
            wit_site::StepPart::Note
        } else if let Some(m) = step.unmark.into_iter().next() {
            wit_site::StepPart::Unmark(m)
        } else if let Some(m) = step.mark.into_iter().next() {
            wit_site::StepPart::Mark(m)
        } else {
            wit_site::StepPart::Close
        };
        let applied = wit_site::AppliedStepPart {
            done: Vec::new(),
            stopped: Some((first, self.answered("ticket_writes", "apply"))),
        };
        (applied, None)
    }

    /// The one error names the mark the realm stopped at, with the
    /// outcome it met, written to the tally once.
    fn prepare(&self) -> Result<(), wit_site::Unprepared> {
        let mut stopped = None;
        self.wrote(
            "ticket-writes.prepare",
            writes_marks::prepare_words(),
            |w| {
                writes_marks::prepare(w).map_err(|(mark, outcome)| {
                    stopped = mark;
                    outcome
                })
            },
        )
        .map_err(|why| wit_site::Unprepared { mark: stopped, why })
    }

    fn prepare_one(&self, mark: wit_site::Mark) -> Answer<()> {
        self.wrote("ticket-writes.prepare_one", mark_words(&mark), |w| {
            writes_marks::prepare_one(w, &mark)
        })
    }

    fn ensure_mark(&self, spec: wit_site::MarkSpec) -> Answer<()> {
        let given = some_words([Some(&spec.name), spec.colour.as_ref(), spec.about.as_ref()]);
        self.wrote("ticket-writes.ensure_mark", given, |w| {
            writes_marks::ensure_mark(w, &spec)
        })
    }

    fn mark(&self, key: wit_site::TicketKey, mark: wit_site::Mark) -> Answer<()> {
        let mut given = mark_words(&mark);
        given.push(key_word(&key));
        self.wrote("ticket-writes.mark", given, |w| {
            writes_marks::mark(w, &key, &mark)
        })
    }

    fn unmark(&self, key: wit_site::TicketKey, mark: wit_site::Mark) -> Answer<()> {
        let mut given = mark_words(&mark);
        given.push(key_word(&key));
        self.wrote("ticket-writes.unmark", given, |w| {
            writes_marks::unmark(w, &key, &mark)
        })
    }

    fn close(&self, key: wit_site::TicketKey, reason: wit_site::CloseReason) -> Answer<()> {
        let mut given = reason_words(&reason);
        given.push(key_word(&key));
        self.wrote("ticket-writes.close", given, |w| {
            writes_tickets::close(w, &key, &reason)
        })
    }

    fn close_at(
        &self,
        key: wit_site::TicketKey,
        reason: wit_site::CloseReason,
    ) -> Answer<Option<wit_site::At>> {
        let mut given = reason_words(&reason);
        given.push(key_word(&key));
        self.wrote("ticket-writes.close_at", given, |w| {
            writes_tickets::close_at(w, &key, &reason)
        })
    }

    fn note(
        &self,
        key: wit_site::TicketKey,
        body: String,
        markers: Vec<wit_site::Marker>,
    ) -> Answer<wit_site::PostedCommentId> {
        let given = marked(vec![key_word(&key), body.clone()], &markers);
        self.wrote("ticket-writes.note", given, |w| {
            writes_tickets::note(w, &key, &body, &markers)
        })
    }

    fn file(&self, _new: wit_site::NewTicket) -> Answer<wit_site::PostedTicketKey> {
        Err(self.answered("ticket_writes", "file"))
    }

    fn edit(
        &self,
        key: wit_site::TicketKey,
        title: Option<String>,
        text: Option<String>,
        markers: wit_site::MarkerEdit,
        since: wit_site::Revision,
    ) -> Answer<wit_site::WebLink> {
        let mut given = some_words([title.as_ref(), text.as_ref()]);
        given.push(key_word(&key));
        let given = marked(given, &markers.set);
        self.wrote("ticket-writes.edit", given, |w| {
            writes_tickets::edit(w, &key, title.as_deref(), text.as_deref(), &markers, &since)
        })
    }

    fn reopen(&self, _key: wit_site::TicketKey) -> Answer<()> {
        Err(self.answered("ticket_writes", "reopen"))
    }

    fn set_kind(&self, _key: wit_site::TicketKey, _kind: Option<wit_site::Kind>) -> Answer<()> {
        Err(self.answered("ticket_writes", "set-kind"))
    }

    fn set_priority(&self, _key: wit_site::TicketKey, _p: wit_site::Priority) -> Answer<()> {
        Err(self.answered("ticket_writes", "set-priority"))
    }

    fn wait_on(&self, _key: wit_site::TicketKey, _on: wit_site::Item) -> Answer<()> {
        Err(self.answered("ticket_writes", "wait-on"))
    }

    fn stop_waiting(&self, _key: wit_site::TicketKey, _on: wit_site::Item) -> Answer<()> {
        Err(self.answered("ticket_writes", "stop-waiting"))
    }

    fn assign(&self, _key: wit_site::TicketKey, _who: wit_site::AccountId) -> Answer<()> {
        Err(self.answered("ticket_writes", "assign"))
    }

    fn add_part(&self, _parent: wit_site::TicketKey, _child: wit_site::TicketKey) -> Answer<()> {
        Err(self.answered("ticket_writes", "add-part"))
    }

    fn remove_part(&self, _parent: wit_site::TicketKey, _child: wit_site::TicketKey) -> Answer<()> {
        Err(self.answered("ticket_writes", "remove-part"))
    }

    fn new_target(&self, _title: String, _due: Option<wit_site::At>) -> Answer<wit_site::TargetId> {
        Err(self.answered("ticket_writes", "new-target"))
    }

    fn edit_target(&self, _id: wit_site::TargetId, _edit: wit_site::TargetEdit) -> Answer<()> {
        Err(self.answered("ticket_writes", "edit-target"))
    }

    fn set_target(
        &self,
        _key: wit_site::TicketKey,
        _target: Option<wit_site::TargetId>,
    ) -> Answer<()> {
        Err(self.answered("ticket_writes", "set-target"))
    }
}
