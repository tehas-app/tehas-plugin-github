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

    /// The step applied by its realm function, its parts in the order the
    /// world gives: the note, the marks off, the marks on, the close, as
    /// the factory's own step answers. The one stopped part is written to
    /// the tally once; a step the entry's count refuses before its first
    /// send stops at its first part, the refusal recorded once too.
    fn apply(
        &self,
        key: wit_site::TicketKey,
        step: wit_site::Step,
    ) -> (wit_site::AppliedStepPart, Option<wit_site::PostedCommentId>) {
        let _call = in_call("ticket-writes.apply");
        let most = mapping()
            .and_then(|m| m.writes_of(routes::write_methods::TICKET_APPLY))
            .unwrap_or(0);
        let mut given = marked(some_words([step.note.as_ref()]), &step.markers);
        for m in step.unmark.iter().chain(step.mark.iter()) {
            given.extend(mark_words(m));
        }
        if let Some(reason) = &step.close {
            given.extend(reason_words(reason));
        }
        given.push(key_word(&key));
        self.wrote(routes::write_methods::TICKET_APPLY, given, |w| {
            writes_tickets::apply(w, &key, &step, most)
        })
        .map_or_else(
            |why| {
                (
                    wit_site::AppliedStepPart {
                        done: Vec::new(),
                        stopped: Some((first_part(&step), why)),
                    },
                    None,
                )
            },
            |(done, stopped, posted)| {
                let stopped = stopped.map(|(part, why)| (part, self.recorded(Self::PORT, why)));
                (wit_site::AppliedStepPart { done, stopped }, posted)
            },
        )
    }

    /// The one error names the mark the realm stopped at, with the
    /// outcome it met, written to the tally once.
    fn prepare(&self) -> Result<(), wit_site::Unprepared> {
        let _call = in_call("ticket-writes.prepare");
        let mut stopped = None;
        self.wrote(
            routes::write_methods::TICKET_PREPARE,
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
        let _call = in_call("ticket-writes.prepare_one");
        self.wrote(
            routes::write_methods::TICKET_PREPARE_ONE,
            mark_words(&mark),
            |w| writes_marks::prepare_one(w, &mark),
        )
    }

    fn ensure_mark(&self, spec: wit_site::MarkSpec) -> Answer<()> {
        let _call = in_call("ticket-writes.ensure_mark");
        let given = some_words([Some(&spec.name), spec.colour.as_ref(), spec.about.as_ref()]);
        self.wrote(routes::write_methods::TICKET_ENSURE_MARK, given, |w| {
            writes_marks::ensure_mark(w, &spec)
        })
    }

    fn mark(&self, key: wit_site::TicketKey, mark: wit_site::Mark) -> Answer<()> {
        let _call = in_call("ticket-writes.mark");
        let mut given = mark_words(&mark);
        given.push(key_word(&key));
        self.wrote(routes::write_methods::TICKET_MARK, given, |w| {
            writes_marks::mark(w, &key, &mark)
        })
    }

    fn unmark(&self, key: wit_site::TicketKey, mark: wit_site::Mark) -> Answer<()> {
        let _call = in_call("ticket-writes.unmark");
        let mut given = mark_words(&mark);
        given.push(key_word(&key));
        self.wrote(routes::write_methods::TICKET_UNMARK, given, |w| {
            writes_marks::unmark(w, &key, &mark)
        })
    }

    fn close(&self, key: wit_site::TicketKey, reason: wit_site::CloseReason) -> Answer<()> {
        let _call = in_call("ticket-writes.close");
        let mut given = reason_words(&reason);
        given.push(key_word(&key));
        self.wrote(routes::write_methods::TICKET_CLOSE, given, |w| {
            writes_tickets::close(w, &key, &reason)
        })
    }

    fn close_at(
        &self,
        key: wit_site::TicketKey,
        reason: wit_site::CloseReason,
    ) -> Answer<Option<wit_site::At>> {
        let _call = in_call("ticket-writes.close_at");
        let mut given = reason_words(&reason);
        given.push(key_word(&key));
        self.wrote(routes::write_methods::TICKET_CLOSE_AT, given, |w| {
            writes_tickets::close_at(w, &key, &reason)
        })
    }

    fn note(
        &self,
        key: wit_site::TicketKey,
        body: String,
        markers: Vec<wit_site::Marker>,
    ) -> Answer<wit_site::PostedCommentId> {
        let _call = in_call("ticket-writes.note");
        let given = marked(vec![key_word(&key), body.clone()], &markers);
        self.wrote(routes::write_methods::TICKET_NOTE, given, |w| {
            writes_tickets::note(w, &key, &body, &markers)
        })
    }

    /// The ticket filed by its realm function, one `POST`; its key and
    /// link answer what stands. What stops it is written to the tally
    /// once, through the funnel alone.
    fn file(&self, new: wit_site::NewTicket) -> Answer<wit_site::PostedTicketKey> {
        let _call = in_call("ticket-writes.file");
        let mut given = vec![new.title.clone()];
        given.extend(body_words(&new.text));
        let mut given = marked(given, &new.markers);
        for m in &new.marks {
            given.extend(mark_words(m));
        }
        if let Some(wit_site::Kind::Other(name)) = &new.kind {
            given.push(name.clone());
        }
        if let Some(target) = &new.target {
            given.push(target.clone());
        }
        self.wrote(routes::write_methods::TICKET_FILE, given, |w| {
            writes_tickets::file(w, &new)
        })
    }

    fn edit(
        &self,
        key: wit_site::TicketKey,
        title: Option<String>,
        text: Option<String>,
        markers: wit_site::MarkerEdit,
        since: wit_site::Revision,
    ) -> Answer<wit_site::WebLink> {
        let _call = in_call("ticket-writes.edit");
        let mut given = some_words([title.as_ref(), text.as_ref()]);
        given.push(key_word(&key));
        let given = marked(given, &markers.set);
        self.wrote(routes::write_methods::TICKET_EDIT, given, |w| {
            writes_tickets::edit(w, &key, title.as_deref(), text.as_deref(), &markers, &since)
        })
    }

    /// The kind set by its realm function, one `PATCH` of the issue; the
    /// words the call gives are the key and, for a project's own type,
    /// its name. What stops it is written to the tally once.
    fn set_kind(&self, key: wit_site::TicketKey, kind: Option<wit_site::Kind>) -> Answer<()> {
        let _call = in_call("ticket-writes.set_kind");
        let mut given = vec![key_word(&key)];
        if let Some(wit_site::Kind::Other(name)) = &kind {
            given.push(name.clone());
        }
        self.wrote(routes::write_methods::TICKET_SET_KIND, given, |w| {
            writes_tickets::set_kind(w, &key, kind.as_ref())
        })
    }

    /// The ticket made to wait by its realm function, one `POST` after
    /// both issues and both waiting lists are read; the words the call
    /// gives are the key and, for a ticket, the key of the item it
    /// waits on.
    fn wait_on(&self, key: wit_site::TicketKey, on: wit_site::Item) -> Answer<()> {
        let _call = in_call("ticket-writes.wait_on");
        let given = vec![key_word(&key), item_word(&on)];
        self.wrote(routes::write_methods::TICKET_WAIT_ON, given, |w| {
            writes_tickets::wait_on(w, &key, &on)
        })
    }

    /// The ticket taken off its wait by its realm function, one `DELETE`
    /// after both issues and both waiting lists are read; the words the
    /// call gives are the key and, for a ticket, the key of the item it
    /// waited on.
    fn stop_waiting(&self, key: wit_site::TicketKey, on: wit_site::Item) -> Answer<()> {
        let _call = in_call("ticket-writes.stop_waiting");
        let given = vec![key_word(&key), item_word(&on)];
        self.wrote(routes::write_methods::TICKET_STOP_WAITING, given, |w| {
            writes_tickets::stop_waiting(w, &key, &on)
        })
    }

    /// The ticket assigned by its realm function, one `POST` after the
    /// account read; the words the call gives are the key and the id.
    fn assign(&self, key: wit_site::TicketKey, who: wit_site::AccountId) -> Answer<()> {
        let _call = in_call("ticket-writes.assign");
        let given = vec![key_word(&key), who.clone()];
        self.wrote(routes::write_methods::TICKET_ASSIGN, given, |w| {
            writes_tickets::assign(w, &key, &who)
        })
    }

    /// The part added by its realm function, one `POST` after the parent
    /// and child reads; the words the call gives are the two keys.
    fn add_part(&self, parent: wit_site::TicketKey, child: wit_site::TicketKey) -> Answer<()> {
        let _call = in_call("ticket-writes.add_part");
        let given = vec![key_word(&parent), key_word(&child)];
        self.wrote(routes::write_methods::TICKET_ADD_PART, given, |w| {
            writes_tickets::add_part(w, &parent, &child)
        })
    }

    /// The milestone made by its realm function, one `POST`; the words
    /// the call gives are the title and the due date as the realm sends
    /// it, the day at noon UTC, a pure function of the call's own time.
    fn new_target(&self, title: String, due: Option<wit_site::At>) -> Answer<wit_site::TargetId> {
        let _call = in_call("ticket-writes.new_target");
        let mut given = vec![title.clone()];
        if let Some(at) = due {
            if let Ok(word) = writes_tickets::due_text(at) {
                given.push(word);
            }
        }
        self.wrote(routes::write_methods::TICKET_NEW_TARGET, given, |w| {
            writes_tickets::new_target(w, &title, due)
        })
    }

    /// The milestone changed by its realm function, one `PATCH` of that
    /// milestone alone; the words the call gives are its id and, for a
    /// retitle and a due date, the text and the day as the realm sends
    /// them.
    fn edit_target(&self, id: wit_site::TargetId, edit: wit_site::TargetEdit) -> Answer<()> {
        let _call = in_call("ticket-writes.edit_target");
        let mut given = vec![id.clone()];
        if let wit_site::TargetEdit::Retitle(title) = &edit {
            given.push(title.clone());
        }
        if let wit_site::TargetEdit::Due(Some(at)) = &edit {
            if let Ok(word) = writes_tickets::due_text(*at) {
                given.push(word);
            }
        }
        self.wrote(routes::write_methods::TICKET_EDIT_TARGET, given, |w| {
            writes_tickets::edit_target(w, &id, &edit)
        })
    }

    /// The target set by its realm function: the issue read, then one
    /// `PATCH`; the words the call gives are the key and the target's
    /// id when the call carries one.
    fn set_target(
        &self,
        key: wit_site::TicketKey,
        target: Option<wit_site::TargetId>,
    ) -> Answer<()> {
        let _call = in_call("ticket-writes.set_target");
        let mut given = vec![key_word(&key)];
        if let Some(word) = &target {
            given.push(word.clone());
        }
        self.wrote(routes::write_methods::TICKET_SET_TARGET, given, |w| {
            writes_tickets::set_target(w, &key, target.as_ref())
        })
    }
}

/// The word an item gives: the key of a ticket, the number of a
/// change. A change is refused by the realm before its word is asked
/// of anything.
fn item_word(item: &wit_site::Item) -> String {
    match item {
        wit_site::Item::Ticket(key) => key_word(key),
        wit_site::Item::Change(number) => number.clone(),
    }
}

/// The first part of a step, in the order the world gives: the note when
/// it has text or markers, else the first mark taken off, else the first
/// put on, else the close. The part a step refused whole stops at.
fn first_part(step: &wit_site::Step) -> wit_site::StepPart {
    if step.note.is_some() || !step.markers.is_empty() {
        wit_site::StepPart::Note
    } else if let Some(m) = step.unmark.first() {
        wit_site::StepPart::Unmark(m.clone())
    } else if let Some(m) = step.mark.first() {
        wit_site::StepPart::Mark(m.clone())
    } else {
        wit_site::StepPart::Close
    }
}
