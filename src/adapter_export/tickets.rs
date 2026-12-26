use super::*;

/// The pages the whole notes walk turns at most, the walk's own cap
/// beside the board walker's: a list still saying more at the cap is
/// `Unread(Cut)`, never a part of it handed over as the whole.
const NOTE_PAGES_MAX: usize = 50;

/// How the whole notes walk stopped short of the whole: a rule of the
/// walk told as it stands, or a failed ask whose answer was recorded
/// where it fell.
enum NotesStopped {
    Rule(Outcome),
    Asked(wit_site::Outcome),
}

/// The document a filtered read asks, by what of a filter it carries.
#[derive(Clone, Copy)]
pub(crate) enum Carries {
    /// The site's search (`SearchCount`, `SearchIssues`,
    /// `SearchIssuesPage`): the whole filter rides the component's own
    /// search string — state, marks, kind and target alike — and the
    /// walk keeps what the filter takes from every page.
    Search,
    /// The issues list (`IssueList`): the host fills state, marks and
    /// target from the call, and the walk keeps what the filter takes
    /// from every page, the kind alone among them.
    IssueList,
    /// The closed issues since a time, for the board's closed read
    /// (`ClosedSince`): no mark, no kind and no target; it lists
    /// closed tickets alone.
    ClosedSince,
    /// The closed issues since a time, for the ports' closed-since
    /// walk (`ClosedSince`): closed tickets alone, the host's mark and
    /// milestone words beside the component's stamp, and the walk
    /// keeps what the filter takes.
    ClosedWalk,
    /// The open work page (`OpenWorkCounted`): every open ticket, no mark, no
    /// kind and no target. Its `open` narrows nothing: the board's open
    /// work is open tickets alone, whatever `open` says.
    OpenWork,
}

/// The whole filter is asked of the walked documents now: the host
/// fills the words of the filter the widened texts carry, and the
/// component keeps what the filter takes from every page it read. So
/// this gate holds only what no read can answer at all, decided before
/// any request: `Refused(Invalid)` for the caller's own bad input (a
/// mark of no word, a target that is no number, open tickets asked of
/// the closed read), and the ports' `Refused(Unsupported)` for the
/// open-work page alone, whose read carries no filter words at all. A
/// kind the search words cannot spell (the unknown) is refused by the
/// walks themselves, before their first ask.
pub(crate) fn filter_carried(filter: &wit_site::Filter, by: Carries) -> Result<(), Refusal> {
    let unnamed = filter
        .carrying
        .iter()
        .chain(&filter.carrying_any)
        .any(|mark| crate::table::mark_name(mark).is_empty());
    if unnamed {
        return Err(Refusal::Invalid);
    }
    let any = !filter.carrying_any.is_empty();
    match by {
        Carries::Search | Carries::IssueList => {
            if let Some(target) = &filter.target {
                if routes::check_value("number", target).is_err() {
                    return Err(Refusal::Invalid);
                }
            }
        }
        Carries::ClosedSince => {
            if filter.open == Some(true) {
                return Err(Refusal::Invalid);
            }
            if any
                || !filter.carrying.is_empty()
                || filter.kind.is_some()
                || filter.target.is_some()
            {
                return Err(Refusal::Unsupported);
            }
        }
        Carries::ClosedWalk => {
            if filter.open == Some(true) {
                return Err(Refusal::Invalid);
            }
            if let Some(target) = &filter.target {
                if routes::check_value("number", target).is_err() {
                    return Err(Refusal::Invalid);
                }
            }
        }
        Carries::OpenWork => {
            if any
                || !filter.carrying.is_empty()
                || filter.kind.is_some()
                || filter.target.is_some()
            {
                return Err(Refusal::Unsupported);
            }
        }
    }
    Ok(())
}

impl Tickets {
    /// The filter's check on the handle: what [`filter_carried`] refuses
    /// is recorded and answered before any request.
    fn filtered(&self, filter: &wit_site::Filter, by: Carries) -> Answer<()> {
        checked_on(self, "tickets", filter_carried(filter, by))
    }

    /// The walk of the whole notes list: the route's own fixed hundred
    /// a page and the page numbers rising, until a page says nothing
    /// follows it; each note held once by its rising id and its time
    /// not going back; more than the bound, or a list still saying more
    /// at [`NOTE_PAGES_MAX`] pages, the cut with none of the list handed
    /// over, never a part as the whole. Stops travel unrecorded, like
    /// the tags walk's: [`Tickets::notes`] records the word that stands.
    fn notes_walked(
        &self,
        key: &wit_site::TicketKey,
        bound: wit_site::Bound,
    ) -> Result<Vec<wit_site::Comment>, NotesStopped> {
        let mut items: wit_site::WholeComment = Vec::new();
        let mut before: Option<(u64, i64)> = None;
        let mut pages = 0usize;
        loop {
            let took = match self.read_words(
                "tickets",
                "notes",
                notes_page_words(key, pages + 1),
                crate::reads_rest::comments,
            ) {
                Ok(took) => took,
                Err(outcome) => return Err(NotesStopped::Asked(outcome)),
            };
            pages += 1;
            for comment in took.items {
                let Ok(id) = comment.id.parse::<u64>() else {
                    return Err(NotesStopped::Rule(Outcome::Unread(Unread::Inconsistent)));
                };
                if before.is_some_and(|(prev, at)| id <= prev || comment.created < at) {
                    return Err(NotesStopped::Rule(Outcome::Unread(Unread::Inconsistent)));
                }
                before = Some((id, comment.created));
                items.push(comment);
            }
            if items.len() > bound as usize {
                return Err(NotesStopped::Rule(Outcome::Unread(Unread::Cut)));
            }
            if !took.more {
                break;
            }
            if pages >= NOTE_PAGES_MAX {
                return Err(NotesStopped::Rule(Outcome::Unread(Unread::Cut)));
            }
        }
        Ok(items)
    }
}

/// The instance's project as the search words spell it (`owner/name`),
/// `None` while the host has named no instance: a search string of no
/// project word then, which the walks answer as the sources answer a
/// search of no named repository.
pub(crate) fn project_word() -> Option<String> {
    instance().map(|held| {
        let (owner, name) = held.words();
        format!("{owner}/{name}")
    })
}

impl wit_site::GuestTickets for Tickets {
    /// The tickets realm's handle opens, bound to the host's instance
    /// and actor; the opening makes the handle and asks nothing of the
    /// site (10.2). The reads on it answer through the funnel, and the
    /// gates keep the ports' `Refused(Unsupported)` over what is not
    /// served.
    fn open(_by: wit_site::Actor, caller: wit_site::Caller) -> Answer<wit_site::Tickets> {
        Ok(wit_site::Tickets::new(Tickets {
            caller: Some(caller),
            ..Default::default()
        }))
    }

    fn take_reports(&self) -> Vec<wit_site::Report> {
        self.reports.borrow_mut().drain()
    }

    /// The word the site writes for the cited item, once the host has
    /// named the project ([`crate::web_words::cite`]); while no
    /// instance is named, a cite is a word of a site the component does
    /// not know, and the honest word stays the empty one.
    fn cite(&self, what: wit_site::Cite) -> String {
        instance()
            .map(|_| crate::web_words::cite(&what, MARKER_RENDER))
            .unwrap_or_default()
    }

    /// The page GitHub shows the cited item on, of the named project,
    /// as [`crate::web_words::link`] builds it; while no instance is
    /// named, no link, which every reader holds as nothing to show.
    fn link(&self, what: wit_site::Cite) -> Option<wit_site::WebLink> {
        instance().and_then(|words| crate::web_words::link(&words, &what))
    }

    /// The issue's rest read and the one question beside it
    /// (`reads_rest::issue::ticket`), at depth cut with no window of
    /// history. With a window of history — `history` when given, else
    /// the window the depth gives, whole of the ports' bound at depth
    /// all — the one question is the pages document: the digest's beside
    /// and the first history page are one answer, and the whole window
    /// reads the history's own document on from that page's cursor
    /// ([`events_whole`](crate::reads_windows::events_whole); more
    /// events than the bound are `Unread(Cut)`), while the last window
    /// walks the walked document on from the first page's mark
    /// ([`events_back`](crate::reads_windows::events_back)). The 404 of
    /// the digest is judged for absence by the one repository read
    /// before the pages question is asked.
    fn ticket(
        &self,
        key: wit_site::TicketKey,
        depth: wit_site::Depth,
        history: Option<wit_site::Window>,
    ) -> Answer<wit_site::Ticket> {
        let _call = in_call("tickets.ticket");
        let window = match history {
            Some(window) => Some(window),
            None => match depth {
                wit_site::Depth::Cut(_) => None,
                wit_site::Depth::Last(last) => Some(wit_site::Window::Last(last.notes)),
                wit_site::Depth::All => Some(wit_site::Window::Whole(tehas_ports::ALL_MAX.get())),
            },
        };
        let mut host = IssueAsk {
            port: "tickets",
            caller: self.caller.clone(),
        };
        let Some(window) = window else {
            return crate::reads_rest::issue::ticket(&mut host, &key, &depth, None)
                .map_err(|outcome| self.recorded("tickets", outcome));
        };
        let number = self.asked_number("tickets", ticket_number(&key))?;
        let answer = host
            .ask(
                crate::reads_rest::issue::ISSUES_GET,
                notes_count_call(number),
            )
            .map_err(|why| windowed_visible_or(&mut host, why))
            .map_err(|outcome| self.recorded("tickets", outcome))?;
        let issue = crate::reads_rest::issue::read_issue(number, &answer.body)
            .map_err(|outcome| self.recorded("tickets", outcome))?;
        let question = match window {
            wit_site::Window::Whole(_) => crate::reads_windows::ISSUE_FIRST_WHOLE,
            wit_site::Window::Last(_) => crate::reads_windows::ISSUE_FIRST_LAST,
        };
        let answer = host
            .ask(question, no_words())
            .map_err(|outcome| self.recorded("tickets", outcome))?;
        if crate::reads_graphql::holds_none(&answer.body, ASKED_ISSUE) {
            return Err(self.recorded("tickets", Outcome::NotFound));
        }
        let (answered, beside) = crate::reads_graphql::issue_first(&answer.body)
            .map_err(|word| self.recorded("tickets", Outcome::Unread(word)))?;
        self.held_to("tickets", &number, &answered)?;
        let beside = beside.map_err(|word| self.recorded("tickets", Outcome::Unread(word)))?;
        let history = match window {
            wit_site::Window::Whole(bound) => {
                let items = crate::reads_windows::events_whole(
                    &mut host,
                    crate::reads_windows::ISSUE_EVENTS,
                    number,
                    bound as usize,
                    Some(&answer.body),
                    ASKED_ISSUE,
                    &mut |_| true,
                )
                .map_err(|outcome| self.recorded("tickets", outcome))?;
                wit_site::TookTicketEvent { items, more: false }
            }
            wit_site::Window::Last(wanted) => {
                let first = crate::reads_windows::events_page(&answer.body)
                    .map_err(|word| self.recorded("tickets", Outcome::Unread(word)))?;
                let (events, more) = crate::reads_windows::events_back(
                    &mut host,
                    crate::reads_windows::ISSUE_EVENTS_LAST,
                    number,
                    wanted as usize,
                    Some(first),
                    ASKED_ISSUE,
                    &mut |_| true,
                )
                .map_err(|outcome| self.recorded("tickets", outcome))?;
                let items = events.into_iter().map(|(_, event)| event).collect();
                wit_site::TookTicketEvent { items, more }
            }
        };
        Ok(windowed_ticket(&issue, beside, &depth, history))
    }

    /// A served persisted read: the body names `Items` and gives no
    /// variable, the host filling each number of the aliased question
    /// from the numbers asked, alias i the i-th number. The one question
    /// of the number: the ticket or the change its number names, the
    /// number word taken by its value ([`Handle::batch`], [`what`]).
    ///
    /// [`what`]: crate::reads_graphql::what
    fn what_is(&self, number: String) -> Answer<wit_site::Item> {
        let _call = in_call("tickets.what_is");
        let mut answers = self.batch(
            "tickets",
            "what-is",
            &[number],
            |number| Some(number.as_str()),
            read_what,
        )?;
        answers.pop().map_or_else(
            || Err(self.recorded("tickets", Outcome::Unread(Unread::Inconsistent))),
            |(_, item)| item,
        )
    }

    /// A served persisted read: as [`what_is`](wit_site::GuestTickets::what_is),
    /// one aliased question of every number asked, each answered the item
    /// named at its alias or the word for the one number it fails for
    /// ([`Handle::batch`]).
    fn what_are(&self, numbers: Vec<String>) -> Vec<(String, Answer<wit_site::Item>)> {
        let _call = in_call("tickets.what_are");
        let answers = self.batch(
            "tickets",
            "what-are",
            &numbers,
            |number| Some(number.as_str()),
            read_what,
        );
        each_key(&numbers, answers)
    }

    fn list(
        &self,
        filter: wit_site::Filter,
        bound: wit_site::Bound,
    ) -> Answer<wit_site::WholeTicketDigest> {
        let _call = in_call("tickets.list");
        self.filtered(&filter, Carries::IssueList)?;
        let mut host = IssueAsk {
            port: "tickets",
            caller: self.caller.clone(),
        };
        crate::reads_lists::narrowed_list(&mut host, &filter, bound as usize)
            .map_err(|outcome| self.recorded("tickets", outcome))
    }

    fn recent(&self, filter: wit_site::Filter, first: u32) -> Answer<wit_site::TookTicketDigest> {
        let _call = in_call("tickets.recent");
        self.filtered(&filter, Carries::Search)?;
        let mut host = IssueAsk {
            port: "tickets",
            caller: self.caller.clone(),
        };
        crate::reads_lists::recent_took(&mut host, project_word().as_deref(), &filter, first)
            .map_err(|outcome| self.recorded("tickets", outcome))
    }

    fn count(&self, filter: wit_site::Filter) -> Answer<String> {
        let _call = in_call("tickets.count");
        self.filtered(&filter, Carries::Search)?;
        let mut host = IssueAsk {
            port: "tickets",
            caller: self.caller.clone(),
        };
        crate::reads_lists::site_count(&mut host, project_word().as_deref(), &filter)
            .map_err(|outcome| self.recorded("tickets", outcome))
    }

    /// The host fills each number of the aliased question from the keys
    /// asked, alias i the i-th key; each asked key has one answer, in the
    /// order asked ([`Handle::batch`]).
    fn several(
        &self,
        keys: Vec<wit_site::TicketKey>,
    ) -> Vec<(wit_site::TicketKey, Answer<wit_site::TicketDigest>)> {
        let _call = in_call("tickets.several");
        let answers = self.batch("tickets", "several", &keys, ticket_number, read_several);
        each_key(&keys, answers)
    }

    /// As [`several`](wit_site::GuestTickets::several), each digest with
    /// its closer and its merged changes. A merged change of more links than
    /// its page gave is asked for the rest ([`links_settled`]).
    fn several_with_closers(
        &self,
        keys: Vec<wit_site::TicketKey>,
    ) -> Vec<(wit_site::TicketKey, Answer<wit_site::WithCloser>)> {
        let _call = in_call("tickets.several_with_closers");
        let answers = self
            .batch(
                "tickets",
                "several-with-closers",
                &keys,
                ticket_number,
                read_several_with_closers,
            )
            .and_then(|mut answers| {
                let merged: Vec<_> = answers
                    .iter_mut()
                    .filter_map(|(_, answer)| answer.as_mut().ok())
                    .map(|ticket| merged_changes(&ticket.digest, &mut ticket.merged))
                    .collect();
                let mut host = IssueAsk {
                    port: "tickets",
                    caller: self.caller.clone(),
                };
                let cut = merged_settled(&mut host, 1, merged)
                    .map_err(|outcome| self.recorded("tickets", outcome))?;
                let whole = answers.iter_mut().filter(|(_, answer)| answer.is_ok());
                for ((_, answer), _) in whole.zip(cut).filter(|(_, cut)| *cut) {
                    *answer = Err(self.recorded("tickets", Outcome::Unread(Unread::Cut)));
                }
                Ok(answers)
            });
        each_key(&keys, answers)
    }

    /// The window whole, read page after page on the forward document to
    /// its end ([`events_whole`](crate::reads_windows::events_whole)):
    /// more events than the bound, and a history past the requests of one
    /// call, are `Unread(Cut)`. The window last walks the last document back from
    /// the newest: the pages carry the component's cursor, the walk
    /// stops when it has found more than the window asks or the history
    /// began, and `more` tells the overshoot
    /// ([`events_back`](crate::reads_windows::events_back)). `only` is
    /// kept on both arms: the host fills the document's `$types` from
    /// the call's `only` with the factory port's kind table, and the
    /// read keeps the events of the kinds asked alone: an event of an
    /// item type `only` names that reads as no kind asked is not
    /// answered. The unknown is a ticket's move into this project, asked
    /// of the documents that select one. A kind no item type gives (the
    /// priority) and an empty `only` are refused before any request
    /// ([`history_item_types`](crate::reads_graphql::history_item_types)).
    /// With no `only` every event is answered, of any type. The key is
    /// checked before any request and the issue every page answers held
    /// to it ([`Handle::asked_number`]).
    fn history(
        &self,
        key: wit_site::TicketKey,
        window: wit_site::Window,
        only: Option<Vec<wit_site::HappenedKind>>,
    ) -> Answer<wit_site::TookTicketEvent> {
        let _call = in_call("tickets.history");
        let number = self.asked_number("tickets", ticket_number(&key))?;
        let Some(types) = crate::reads_graphql::history_item_types(only.as_deref()) else {
            return Err(self.recorded("tickets", Outcome::Refused(Refusal::Unsupported)));
        };
        let typenames: Vec<String> = types
            .iter()
            .map(|item| crate::reads_graphql::typename_of(item))
            .collect();
        let asked = |typename: &String, event: &wit_site::TicketEvent| match &only {
            None => true,
            Some(kinds) => {
                typenames.contains(typename)
                    && crate::reads_graphql::of_the_kinds(typename, &event.what)
                    && kinds.contains(&crate::reads_graphql::kind_of_happening(&event.what))
            }
        };
        // A move is selected by documents of their own, asked where `only`
        // names its kind.
        let moves = crate::reads_graphql::asks_moves(only.iter().flatten().copied());
        let (forward, back) = if moves {
            ("IssueEventsMoved", "IssueEventsLastMoved")
        } else {
            (
                crate::reads_windows::ISSUE_EVENTS,
                crate::reads_windows::ISSUE_EVENTS_LAST,
            )
        };
        let mut host = IssueAsk {
            port: "tickets",
            caller: self.caller.clone(),
        };
        if let wit_site::Window::Last(wanted) = window {
            let (events, more) = crate::reads_windows::events_back(
                &mut host,
                back,
                number,
                wanted as usize,
                None,
                ASKED_ISSUE,
                &mut |(typename, event)| asked(typename, event),
            )
            .map_err(|outcome| self.recorded("tickets", outcome))?;
            let items = events.into_iter().map(|(_, event)| event).collect();
            return Ok(wit_site::TookTicketEvent { items, more });
        }
        let bound = self.whole_window("tickets", &window)?;
        let items = crate::reads_windows::events_whole(
            &mut host,
            forward,
            number,
            bound as usize,
            None,
            ASKED_ISSUE,
            &mut |(typename, event)| asked(typename, event),
        )
        .map_err(|outcome| self.recorded("tickets", outcome))?;
        Ok(wit_site::TookTicketEvent { items, more: false })
    }

    /// A served read: the caller's words go to the funnel, the number
    /// of the ticket and the window's page size; the 2xx answer reads
    /// into the ports' took of comments, and every other arm reads by
    /// the two tables. The window whole walks the pages the route
    /// words, the route's own fixed hundred a page and the page
    /// numbers rising, until a page says nothing follows it: each note
    /// held once by its rising id and its time not going back, or
    /// `Unread(Inconsistent)`; more than the bound, or a list still
    /// saying more at [`NOTE_PAGES_MAX`] pages, is `Unread(Cut)`,
    /// never a part of the list as the whole. The one word that asks
    /// the whole walk once more is a note the pages told twice, the way
    /// the tags walk does it: a note published between two pages pushes
    /// the last one of a page onto the next, and the second word of the
    /// walk then stands, whole or `Unread(Inconsistent)`; every other
    /// stop stands as told. The window last reads the
    /// issue's count first and walks the rest pages from the count's
    /// page
    /// ([`notes_back`](crate::reads_windows::notes_back)): the key is
    /// then a number like the count's. The edited notes carry their
    /// editors, by [`with_editors`].
    fn notes(
        &self,
        key: wit_site::TicketKey,
        window: wit_site::Window,
    ) -> Answer<wit_site::TookComment> {
        let _call = in_call("tickets.notes");
        if let wit_site::Window::Last(wanted) = window {
            let number = self.asked_number("tickets", ticket_number(&key))?;
            let mut host = IssueAsk {
                port: "tickets",
                caller: self.caller.clone(),
            };
            let last = |host: &mut IssueAsk| {
                let answer = host.ask(
                    crate::reads_rest::issue::ISSUES_GET,
                    notes_count_call(number),
                )?;
                let issue = crate::reads_rest::issue::read_issue(number, &answer.body)?;
                let operation = crate::reads_rest::issue::NOTES;
                let (count, wanted) = (issue.comments, wanted as usize);
                crate::reads_windows::notes_back(host, operation, number, count, wanted)
                    .map(|(items, more)| wit_site::TookComment { items, more })
            };
            let took = last(&mut host).map_err(|outcome| self.recorded("tickets", outcome))?;
            return with_editors(&mut host, number, took, |host| last(host).ok())
                .map_err(|outcome| self.recorded("tickets", outcome));
        }
        let bound = self.whole_window("tickets", &window)?;
        let walked = match self.notes_walked(&key, bound) {
            Err(NotesStopped::Rule(Outcome::Unread(Unread::Inconsistent))) => {
                self.notes_walked(&key, bound)
            }
            other => other,
        };
        let whole = |items| wit_site::TookComment { items, more: false };
        let took = match walked {
            Ok(items) => whole(items),
            Err(NotesStopped::Rule(outcome)) => return Err(self.recorded("tickets", outcome)),
            Err(NotesStopped::Asked(outcome)) => return Err(outcome),
        };
        if let wit_site::TicketKey::Number(number) = &key {
            if let Ok(number) = number.parse::<u64>() {
                let mut host = IssueAsk {
                    port: "tickets",
                    caller: self.caller.clone(),
                };
                // Where the second walk has no answer the first one stands,
                // and the call met no failure to report.
                let again = |_: &mut IssueAsk| {
                    let told = self.reports.take();
                    let walked = self.notes_walked(&key, bound).ok().map(whole);
                    self.reports.replace(told);
                    walked
                };
                return with_editors(&mut host, number, took, again)
                    .map_err(|outcome| self.recorded("tickets", outcome));
            }
        }
        Ok(took)
    }

    /// The whole edit history of the one comment, oldest first. The id
    /// is a rest number, checked before any ask: a comment the ports
    /// name by no rest number is the ports' `Refused(Unsupported)`,
    /// recorded, and nothing is asked. The single comment read is the
    /// one the by-id reads ride, held to the comment asked; its page
    /// link's last segment gives the number the by-number document is
    /// then asked with, page by page, the component carrying the
    /// cursor, until the comment's database id answers it. A page that
    /// says more and gives no mark is the ports' `Unread(Cut)`,
    /// nothing half read; a history past the hundred the document
    /// holds is the cut too, and none of the further pages is asked; a
    /// failing read is the answer, never a short list. The touched
    /// refusal of the single comment read lifts where the by-number
    /// question has answered the comment, and stands where it has not.
    /// Where a page is too large an answer the comment is asked alone
    /// ([`issue::comment_alone`]), and its own history too large is the
    /// cut.
    fn note_edits(
        &self,
        id: wit_site::CommentId,
        bound: wit_site::Bound,
    ) -> Answer<wit_site::WholeEdit> {
        let _call = in_call("tickets.note_edits");
        let asked = match id.parse::<u64>() {
            Ok(asked) if crate::markers_edit::number(&id, BIGID_DIGITS) => asked,
            _ => {
                return Err(self.recorded("tickets", Outcome::Refused(Refusal::Unsupported)));
            }
        };
        let mut host = IssueAsk {
            port: "tickets",
            caller: self.caller.clone(),
        };
        let (number, touched) = crate::reads_rest::note_edits_comment(&mut host, asked)
            .map_err(|outcome| self.recorded("tickets", outcome))?;
        let mut cursor: Option<String> = None;
        for _page in 1..=EDITS_PAGES {
            let whole = self.read_met(
                "tickets",
                "note-edits",
                edits_call(number, cursor.as_deref()),
                None,
                read_note_edits,
            );
            let page = match whole {
                Err(Outcome::Unread(Unread::TooLarge)) => {
                    issue::comment_alone(&mut host, number, asked, cursor.clone())
                }
                whole => whole,
            }
            .map_err(|outcome| self.recorded("tickets", outcome))?;
            let Some(page) = page else {
                return Err(self.recorded("tickets", Outcome::NotFound));
            };
            if let Some(history) = crate::reads_graphql::note_edits_history(&page, asked) {
                let history =
                    history.map_err(|word| self.recorded("tickets", Outcome::Unread(word)))?;
                if history.len() > bound as usize {
                    return Err(self.recorded("tickets", Outcome::Unread(Unread::Cut)));
                }
                return Ok(history);
            }
            if !page.more {
                let outcome = if touched {
                    Outcome::Refused(Refusal::Unsupported)
                } else {
                    Outcome::Unread(Unread::Inconsistent)
                };
                return Err(self.recorded("tickets", outcome));
            }
            let Some(next) = page.next else {
                return Err(self.recorded("tickets", Outcome::Unread(Unread::Cut)));
            };
            cursor = Some(next);
        }
        Err(self.recorded("tickets", Outcome::Unread(Unread::Cut)))
    }

    /// The ticket's blockers, whole: the key is checked before any
    /// request and the issue answered held to it ([`Handle::asked_number`],
    /// [`Handle::read_numbered`]).
    fn blockers(&self, key: wit_site::TicketKey) -> Answer<wit_site::WholeBlocker> {
        let _call = in_call("tickets.blockers");
        let number = self.asked_number("tickets", ticket_number(&key))?;
        self.read_numbered("tickets", "blockers", number, ASKED_ISSUE, read_blockers)
    }

    /// The ticket's parts, whole, the key checked as the blockers' is,
    /// the document walked page by page ([`crate::reads_lists::parts`])
    /// under the mark the last page answered, the walk sharing the
    /// call's hundred requests with the
    /// [`crate::reads_rest::issue::Counted`] it asks under: a count
    /// that moves between the pages reads once more and the second
    /// such word stands, an item or a mark answered twice is the
    /// inconsistent word, and the ports' whole bound and the page cap
    /// cut, never a short list.
    fn parts(&self, key: wit_site::TicketKey) -> Answer<wit_site::WholePart> {
        let _call = in_call("tickets.parts");
        let number = self.asked_number("tickets", ticket_number(&key))?;
        let mut ask = IssueAsk {
            port: "tickets",
            caller: self.caller.clone(),
        };
        let mut host = crate::reads_rest::issue::Counted {
            inner: &mut ask,
            spent: 0,
        };
        crate::reads_lists::parts(&mut host, number)
            .map_err(|outcome| self.recorded("tickets", outcome))
    }

    /// The tickets closed at or after `since`. The document's `since` is
    /// the site's issue filter, which takes a ticket updated at or after
    /// the time, a ticket closed long before and touched since among
    /// them; so the read compares each ticket's own closing time with
    /// `since` and keeps those closed at or after it, and only then holds
    /// the list to the bound. A page that says more follows stays
    /// `Unread(Cut)`: a later page may hold a ticket closed since. A merged
    /// change of more links than its page gave is asked for the rest
    /// ([`links_settled`]).
    fn closed_since(
        &self,
        filter: wit_site::Filter,
        since: wit_site::At,
        bound: wit_site::Bound,
    ) -> Answer<wit_site::WholeClosedTicket> {
        let _call = in_call("tickets.closed_since");
        self.filtered(&filter, Carries::ClosedWalk)?;
        let mut host = IssueAsk {
            port: "tickets",
            caller: self.caller.clone(),
        };
        let mut host = change_links::Counting::of(&mut host);
        let mut closed =
            crate::reads_lists::closed_since(&mut host, &filter, since, bound as usize)
                .map_err(|outcome| self.recorded("tickets", outcome))?;
        let merged = closed
            .iter_mut()
            .map(|ticket| merged_changes(&ticket.digest, &mut ticket.merged))
            .collect();
        let before = host.asked;
        let cut = merged_settled(&mut host, before, merged)
            .map_err(|outcome| self.recorded("tickets", outcome))?;
        if cut.contains(&true) {
            return Err(self.recorded("tickets", Outcome::Unread(Unread::Cut)));
        }
        Ok(closed)
    }

    /// The site's own search: the one-page document asked with the
    /// search string the component composes itself from the caller's
    /// words, the place of `within` and the state of `open`, the
    /// repository qualifier of the named instance first and whole, each
    /// caller word after, one word apiece, a word the site could read
    /// as syntax standing quoted ([`crate::reads_lists::compose_search`]).
    /// The host fills the `first` alone and holds the answer to it; the
    /// component sends no `first` of its own. With no naming there is no
    /// repository to name in the string: the read is the ports'
    /// `Refused(Unsupported)` before any ask, and a search of no word
    /// of the caller is `Refused(Invalid)`, nothing asked.
    fn search(
        &self,
        words: String,
        within: wit_site::Within,
        open: Option<bool>,
        first: u32,
    ) -> Answer<wit_site::TookTicketDigest> {
        let _call = in_call("tickets.search");
        let call = self.search_call("tickets", &words, within, open)?;
        let (took, given) = self.read_words("tickets", "search", call, read_recent)?;
        self.at_most("tickets", given, first)?;
        Ok(took)
    }

    /// The issues the account opened at or after `since`, so a press
    /// whose answer was lost finds the issue it made: the rest list of
    /// the repository's issues asked with the account's word under
    /// `creator`, every state, sorted newest created first, page by
    /// page until one older than the time, and answered oldest first,
    /// as [`list`](wit_site::GuestTickets::list) is. The account's word
    /// crosses as the world gives it: the site's stable id of the
    /// account, which a rename does not change. An account word GitHub
    /// never gives is the ports' `Refused(Invalid)` before any request,
    /// more items than the bound and more than ten full pages are
    /// `Unread(Cut)`, and an item of another account is
    /// `Unread(Inconsistent)` ([`crate::reads_filed_by::filed_by`]).
    fn filed_by(
        &self,
        by: wit_site::AccountId,
        since: wit_site::At,
        bound: wit_site::Bound,
    ) -> Answer<wit_site::WholeFiled> {
        let _call = in_call("tickets.filed_by");
        let mut host = IssueAsk {
            port: "tickets",
            caller: self.caller.clone(),
        };
        crate::reads_filed_by::filed_by(&mut host, &by, since, bound)
            .map_err(|outcome| self.recorded("tickets", outcome))
    }

    /// The tickets carrying the mark and holding the marker of the kind
    /// and key asked: the list read by the mark's own word under the
    /// state the open word crosses to, then each hit read whole, its
    /// body and its comment pages, every marker of the hit asked of the
    /// seam ([`crate::markers_edit::holds`]) beside the kind and key
    /// the call names. A marker marks where its author is the
    /// component's own account and its text is vouched: never edited,
    /// or last edited by the component's own bot, or last edited by an
    /// account of a triage standing or higher on the project
    /// (tehas-app/tehas-plugin-github#196); an edit below that does
    /// not mark and the search goes on, for a stranger could have
    /// planted it, while an edit the answers leave without an editor,
    /// an editor of no id or an edit or standing question that fails
    /// refuses the whole call, `Refused(Unsupported)`, the refusal
    /// recorded: the caller must not take not knowing for not there.
    /// The mark of no word,
    /// a mark word the route will not take and an asked key outside the
    /// ports' form are `Refused(Invalid)` with no request; more tickets
    /// than the bound, and more pages than the page cap, are
    /// `Unread(Cut)` with none read, never a short list; notes past
    /// their bound fall back to the whole read's own words, the body's,
    /// read before the notes were asked. "Not there" is said only of
    /// lists that did not move while they were read; one that did is read
    /// once more, and is `Unread(Inconsistent)` if it moves again. A
    /// ticket whose notes are not read whole fails the search only where
    /// no other ticket holds the marker and that one could
    /// ([`marked_tickets`]). A read that fails otherwise is the answer: a
    /// ticket not read is never left out. The found keys stand in list
    /// order.
    fn find_marked(
        &self,
        mark: wit_site::Mark,
        kind: wit_site::MarkerKind,
        key: wit_site::MarkerKey,
        open: Option<bool>,
    ) -> Answer<wit_site::WholeTicketKey> {
        let _call = in_call("tickets.find_marked");
        // Every argument is checked before any call: a refusal asks
        // nothing, and is written to the tally once.
        let label = crate::table::mark_name(&mark);
        if label.is_empty() || routes::check_value("label", &label).is_err() {
            return Err(self.recorded("tickets", Outcome::Refused(Refusal::Invalid)));
        }
        if !crate::markers_edit::key_ok(&key) {
            return Err(self.recorded("tickets", Outcome::Refused(Refusal::Invalid)));
        }
        let state = match open {
            Some(true) => "open",
            Some(false) => "closed",
            None => "all",
        };
        let mut host = IssueAsk {
            port: "tickets",
            caller: self.caller.clone(),
        };
        marked_tickets(&mut host, &label, state, &kind, &key)
            .map_err(|outcome| self.recorded("tickets", outcome))
    }

    fn kinds(&self) -> Answer<wit_site::WholeKind> {
        let _call = in_call("tickets.kinds");
        self.read_words("tickets", "kinds", no_words(), read_kinds)
    }

    /// The marks the project holds, walked page by page under the
    /// cursor the last page answered ([`crate::reads_lists::marks_held`]
    /// holds the walk's words): more held marks than the bound, and
    /// more pages than the page cap, are `Unread(Cut)`, never a short
    /// list, and the moving whole count asks once more before it fails.
    fn marks(&self, bound: wit_site::Bound) -> Answer<wit_site::WholeMarkHeld> {
        let _call = in_call("tickets.marks");
        let mut host = IssueAsk {
            port: "tickets",
            caller: self.caller.clone(),
        };
        crate::reads_lists::marks_held(&mut host, bound as usize)
            .map_err(|outcome| self.recorded("tickets", outcome))
    }

    /// A served read, walked page by page
    /// ([`crate::reads_label_names::label_names`]).
    fn label_names(&self, bound: wit_site::Bound) -> Answer<wit_site::LabelNames> {
        let _call = in_call("tickets.label_names");
        let mut host = IssueAsk {
            port: "tickets",
            caller: self.caller.clone(),
        };
        crate::reads_label_names::label_names(&mut host, bound)
            .map_err(|outcome| self.recorded("tickets", outcome))
    }

    /// A served persisted read of ten aliases, the host filling the
    /// numbers ([`crate::reads_parts_since`]): each key its own answer,
    /// the failure of the whole question every key's. No key asks nothing.
    fn parts_since(
        &self,
        keys: Vec<wit_site::TicketKey>,
    ) -> Vec<(wit_site::TicketKey, Answer<wit_site::PartSince>)> {
        let _call = in_call("tickets.parts_since");
        if keys.is_empty() {
            return Vec::new();
        }
        let together = || {
            let numbers = self.asked_numbers("tickets", &keys)?;
            let aliases = self.read_asked(
                "tickets",
                "parts-since",
                no_words(),
                Some(NO_PROJECT),
                |_, body| crate::reads_parts_since::parts_since(body),
            )?;
            let answers = crate::reads_aliases::held(aliases, &numbers)
                .map_err(|word| self.recorded("tickets", Outcome::Unread(word)))?;
            let answers = answers
                .into_iter()
                .map(|answer| answer.map_err(crate::bindings::outcome_to_world));
            Ok(keys.iter().cloned().zip(answers).collect())
        };
        each_key(&keys, together())
    }

    /// A served read, walked page by page ([`crate::reads_lists::targets`]):
    /// every page asks the size of the list under the route's listed
    /// keys beside the state word that takes open and closed milestones
    /// alike and its own number under the page key the route lists, the
    /// twin of the releases read, the walk sharing the call's hundred
    /// requests with the [`crate::reads_rest::issue::Counted`] it asks
    /// under.
    /// A milestone answered on two pages is `Unread(Inconsistent)`;
    /// more targets than the bound, and a walk still running at the
    /// page cap, are `Unread(Cut)`, never a short list.
    fn targets(&self, bound: wit_site::Bound) -> Answer<wit_site::WholeTarget> {
        let _call = in_call("tickets.targets");
        let mut ask = IssueAsk {
            port: "tickets",
            caller: self.caller.clone(),
        };
        let mut host = crate::reads_rest::issue::Counted {
            inner: &mut ask,
            spent: 0,
        };
        crate::reads_lists::targets(&mut host, bound as usize)
            .map_err(|outcome| self.recorded("tickets", outcome))
    }

    /// The tickets since a cursor, oldest first up to the bound, on the
    /// realm half of the cursor and readers ([`crate::reads_delta`]):
    /// the issues the site lists, each whole but for its notes and
    /// history, none of them given twice and none lost when several
    /// change in one second. Notes are none: on the site a ticket and
    /// its blueprint are one item and its comments are the blueprint's,
    /// so this delta asks no list of its own. A cursor this module did
    /// not write is the ports' `Refused(Invalid)`, recorded, before any
    /// request; past the pages one list may read in a pass the read
    /// answers what it has, with `more`, never the cut. With no naming
    /// the read answers the ports' `Refused(Unsupported)` before any
    /// ask: a pass reads for the named project, and nothing is asked of
    /// a site whose project this copy does not know.
    fn delta(
        &self,
        from: Option<wit_site::Cursor>,
        bound: wit_site::Bound,
    ) -> Answer<wit_site::TicketDelta> {
        let _call = in_call("tickets.delta");
        if instance().is_none() {
            return Err(self.recorded("tickets", Outcome::Refused(Refusal::Unsupported)));
        }
        let mut host = Worded {
            words: delta_words,
            asker: IssueAsk {
                port: "tickets",
                caller: self.caller.clone(),
            },
        };
        learning(|learnt| crate::reads_delta::tickets(&mut host, learnt, from.as_deref(), bound))
            .map_err(|outcome| self.recorded("tickets", outcome))
    }

    /// The page that files a ticket on the named project with the
    /// title and the text filled in ([`crate::web_words::new_ticket_link`]).
    /// While the host has named no instance, the component knows no
    /// owner and no name to build the site's page from, and the world's
    /// web link has no failure, so it answers a reserved link
    /// (RFC 6761) that keeps the web link rule and opens nothing
    /// ([`NO_TICKET_LINK`]).
    fn new_ticket_link(&self, title: String, text: String) -> wit_site::WebLink {
        instance().map_or_else(
            || NO_TICKET_LINK.to_string(),
            |words| crate::web_words::new_ticket_link(&words, &title, &text),
        )
    }
}

// ------------------------------------------------------------ the deltas

/// A ticket with the changes that closed it.
fn merged_changes<'a>(
    digest: &wit_site::TicketDigest,
    changes: &'a mut Vec<wit_site::ChangeDigest>,
) -> ticket_closers::Ticket<'a> {
    ticket_closers::Ticket {
        number: crate::reads_lists::number_of(digest).unwrap_or_default(),
        changes,
    }
}

/// The merged changes of each of several tickets, settled together after
/// `before` requests: first those that the page of a ticket did not give
/// ([`ticket_closers::read_closers`]), then the links ([`links_settled`]),
/// where one that is not whole is left out of every ticket. What it gives is of each ticket
/// whether it is cut: not all of its changes are known, or it holds one that
/// must not be left out.
fn merged_settled<A: Ask>(
    host: &mut A,
    before: usize,
    mut tickets: Vec<ticket_closers::Ticket<'_>>,
) -> Result<Vec<bool>, Outcome> {
    let room = |tickets: &[ticket_closers::Ticket<'_>]| {
        let holds: usize = tickets.iter().map(|ticket| held(ticket.changes)).sum();
        LIST_ROOM.saturating_sub(holds)
    };
    let closers = ticket_closers::Read {
        states: ticket_closers::States::Merged,
        pages: before,
        before,
        every: false,
        room: room(&tickets),
    };
    let again = tickets.iter_mut().map(|ticket| ticket_closers::Ticket {
        number: ticket.number,
        changes: ticket.changes,
    });
    let closers = ticket_closers::read_closers(host, again.collect(), &closers)?;
    tell_tickets(&BTreeSet::new(), &closers);
    let read = of_list(before, room(&tickets));
    let changes = tickets
        .iter_mut()
        .flat_map(|ticket| ticket.changes.iter_mut());
    let kept = links_settled(host, changes.collect(), read)?;
    let settled = tickets.into_iter().enumerate().map(|(at, ticket)| {
        let changes = ticket.changes;
        let cut = changes.iter().any(|change| kept.contains(&change.no));
        changes.retain(|change| !change_links::marked(change));
        cut || closers.cut.contains(&at)
    });
    Ok(settled.collect())
}

/// What of a delta question reaches the builder, and as what: the two
/// connections of the persisted documents take their paging words as
/// the component's own variables of the document, the `after` of the
/// changes connection naming the document's `$cursor`; the comments
/// list asks the rest route of the name the read asks it by, and the
/// probes of the standing reads ask their routes as they stand.
pub(crate) fn delta_words(operation: &str, mut call: Call) -> (String, Call) {
    match operation {
        crate::reads_delta::DELTA_ISSUES => {
            move_words(&mut call, &[("since", "since"), ("cursor", "cursor")]);
            ("DeltaIssuesCounted".to_string(), call)
        }
        crate::reads_delta::DELTA_ISSUES_PAGE => {
            let words = [("since", "since"), ("cursor", "cursor"), ("first", "first")];
            move_words(&mut call, &words);
            ("DeltaIssuesPageCounted".to_string(), call)
        }
        crate::reads_delta::DELTA_CHANGES => {
            move_words(&mut call, &[("after", "cursor")]);
            ("DeltaPullsOldest".to_string(), call)
        }
        crate::reads_delta::DELTA_CHANGES_PAGE => {
            move_words(&mut call, &[("after", "cursor"), ("first", "first")]);
            ("DeltaPullsOldestPage".to_string(), call)
        }
        other => (other.to_string(), call),
    }
}

/// The paging words of a connection call, out of the arguments (which
/// only the template's own variables may fill) and into the variables
/// the builder names for the document.
fn move_words(call: &mut Call, taken: &[(&str, &str)]) {
    let mut kept = Vec::new();
    for (name, value) in call.arguments.drain(..) {
        match taken.iter().find(|(from, _)| *from == name) {
            Some((_, to)) => call.variables.push(((*to).to_string(), value)),
            None => kept.push((name, value)),
        }
    }
    call.arguments = kept;
}

// ------------------------------------------------------- the marked read

use crate::reads_rest::issue::{self, Ask};

/// The most tickets the marked read takes: the industry's bound
/// (`FIND_MARKED_MAX`, the reference adapter's `ports/tickets.rs`).
const MARKED_MAX: usize = 200;

/// The size of a page of the list and of the notes, the sibling rest
/// reads' own.
const MARKED_PER_PAGE: usize = 100;

/// The most pages one list, or one ticket's notes, may run, the
/// sibling rest reads' own.
const MARKED_PAGES: u32 = 10;

/// The most notes one ticket may answer: the ports' `ALL_MAX`
/// (crates/tehas-ports/src/bound.rs:47), the bound the industry takes
/// a ticket's comments whole under.
const MARKED_NOTES_MAX: usize = 1_000;

/// The seconds in which a note that a ticket counts may still be missing
/// from the list of its notes: the time the manifest gives a write to be
/// shown, `adapter.settle_seconds`.
const MARKED_SETTLES: i64 = 60;

/// The width of a comment's REST number, the word the comment routes
/// carry under their own type.
const BIGID_DIGITS: usize = 20;

/// The most pages of the by-number comment edits document one read
/// turns, the cap the comment pages keep.
const EDITS_PAGES: usize = 100;

/// The words of a by-number comment edits question: the number of the
/// issue the comment stands on, and the mark of the next page once the
/// walk carries one — the component's plain words and nothing else, the
/// host filling the repository words from the instance.
fn edits_call(number: u64, cursor: Option<&str>) -> Call {
    let mut variables = vec![("number".to_string(), number.to_string())];
    if let Some(cursor) = cursor {
        variables.push(("cursor".to_string(), cursor.to_string()));
    }
    Call {
        arguments: Vec::new(),
        query: Vec::new(),
        variables,
        body: None,
        trigger: None,
    }
}

/// The outcome of the windowed ticket's digest read that failed, judged
/// for absence as the standing read judges it
/// (`reads_rest::issue::visible_or`, the factory's `visible_or`): the
/// 404 of a credential that cannot see the repository is no answer that
/// the ticket is gone, and one read of the repository tells them apart.
fn windowed_visible_or<A: Ask>(host: &mut A, why: Outcome) -> Outcome {
    if why != Outcome::NotFound {
        return why;
    }
    match host.ask(crate::reads_rest::issue::REPOS_GET, no_words()) {
        Ok(_) => Outcome::NotFound,
        Err(Outcome::NotFound) => Outcome::Forbidden,
        Err(other) => other,
    }
}

/// The ticket of an issue read, what stands beside it and its history
/// window, assembled as the standing read assembles it
/// (`reads_rest::issue::ticket_of`), the history of the window answered
/// in place of the empty one: at depth cut the text keeps the factory's
/// bound, the rest of the parts come from the same two answers.
fn windowed_ticket(
    issue: &crate::reads_rest::issue::Issue,
    beside: crate::reads_graphql::Beside,
    depth: &wit_site::Depth,
    history: wit_site::TookTicketEvent,
) -> wit_site::Ticket {
    let state = match issue.open {
        true => world::TicketState::Open,
        false => world::TicketState::Closed(match issue.reason.as_deref() {
            Some("not_planned" | "duplicate") => world::CloseReason::NotPlanned,
            _ => world::CloseReason::Done,
        }),
    };
    let mut marks = Vec::new();
    let mut labels = Vec::new();
    let mut marks_held = Vec::new();
    for (name, id) in &issue.labels {
        labels.push(name.clone());
        if let Some(mark) = crate::reads_graphql::mark_of(name) {
            if let Some(id) = id {
                marks_held.push(wit_site::MarkHeld {
                    mark: mark.clone(),
                    id: id.clone(),
                    // The making time is the site's to keep; the read
                    // does not ask for it and never holds one.
                    created: None,
                });
            }
            marks.push(mark);
        }
    }
    let digest = wit_site::TicketDigest {
        key: wit_site::TicketKey::Number(issue.number.to_string()),
        title: issue.title.clone(),
        state,
        kind: issue.kind.as_deref().map(crate::reads_graphql::kind_of),
        priority: world::Priority::Normal,
        marks,
        labels,
        marks_held,
        target: issue.milestone.clone(),
        author: issue.author.clone(),
        author_relation: issue.relation,
        parent: beside.parent,
        stable_id: None,
        url: Some(issue.link.clone()),
        parent_stable_id: None,
        created: issue.created,
        updated: issue.updated,
        revision: crate::reads_graphql::revision_of(&issue.title, &issue.raw),
        link: issue.link.clone(),
    };
    let (text, markers) = crate::reads_rest::read_markers_of(&issue.raw, Some(issue.number));
    let text = match depth {
        wit_site::Depth::Cut(_) => text.chars().take(CUT_WINDOW_TEXT).collect(),
        _ => text,
    };
    wit_site::Ticket {
        digest,
        text,
        raw: Some(issue.raw.clone()),
        closed: issue.closed,
        closer: match issue.open {
            true => None,
            false => beside.closer,
        },
        parts: beside.parts,
        blockers: beside.blockers,
        assignees: issue.assignees.clone(),
        markers,
        mentioned_by: beside.mentioned_by,
        history,
    }
}

/// How much of a text depth cut keeps, in characters: the same bound as
/// the standing read's `CUT_TEXT`.
const CUT_WINDOW_TEXT: usize = 200;

/// The words of the count read beside the notes walk: the issue's rest
/// read, its own number and no query, the count of comments coming from
/// the body.
fn notes_count_call(number: u64) -> Call {
    Call {
        arguments: vec![("number".to_string(), number.to_string())],
        query: Vec::new(),
        variables: Vec::new(),
        body: None,
        trigger: None,
    }
}

/// The notes page answers its edited items their editors: the notes the
/// page says were edited (their `updated_at` moved from their
/// `created_at`) are looked up in one walk of the by-number document, the
/// component carrying the cursor until the database id of each has
/// answered. An unedited note asks nothing and answers unedited. A
/// question that fails, and pages past [`EDITS_PAGES`], leave the notes
/// still waiting as the page itself answered them, edited at their time
/// with no editor named; once the walk asks for smaller pages
/// ([`issue::ask_comment_edits`]) these two are the read's failure
/// instead. A note that the walk to the end of the list does not meet, and
/// every note of an issue that is gone, keeps its edit time with no editor
/// named at any size. So does one whose answered edit is not the edit of the
/// text the page gave ([`issue::last_edit`]): an editor is never told with
/// words that are not theirs. A note with its editor has the time of that
/// edit; one edited in the second it was written keeps the page's later
/// time, so an edit never looks like none.
fn fill_editors(
    host: &mut IssueAsk,
    number: u64,
    items: &mut [wit_site::Comment],
) -> Result<Filled, Outcome> {
    let mut filled = Filled::Whole;
    let mut waiting: std::collections::BTreeMap<u64, usize> = items
        .iter()
        .enumerate()
        .filter(|(_, item)| {
            item.editor.is_none() && item.edited.is_some_and(|at| at != item.created)
        })
        .filter(|(_, item)| crate::markers_edit::number(&item.id, BIGID_DIGITS))
        .filter_map(|(at, item)| Some((item.id.parse::<u64>().ok()?, at)))
        .collect();
    let mut cursor: Option<String> = None;
    let mut rung = 0usize;
    for _page in 1..=EDITS_PAGES {
        if waiting.is_empty() {
            return Ok(filled);
        }
        let page = issue::ask_comment_edits(host, number, cursor.as_deref(), &mut rung)
            .and_then(|a| crate::reads_graphql::edits_page(&a.body).map_err(Outcome::Unread));
        let page = match page {
            Ok(Some(page)) => page,
            Err(outcome) if rung > 0 => return Err(outcome),
            Ok(None) | Err(_) => return Ok(Filled::Unanswered),
        };
        for node in &page.nodes {
            let Some(item) = waiting.remove(&node.id).map(|at| &mut items[at]) else {
                continue;
            };
            let updated = item.edited.unwrap_or(item.created);
            match issue::last_edit(node, updated, item.raw.as_deref()) {
                issue::LastEdit::By(editor, at) => {
                    item.editor = Some(editor);
                    if at != item.created {
                        item.edited = Some(at);
                    }
                }
                issue::LastEdit::Suspect => filled = Filled::Unmatched,
                issue::LastEdit::Never | issue::LastEdit::Refused => {}
            }
        }
        match page.next.filter(|_| page.more) {
            Some(next) => cursor = Some(next),
            None => return Ok(filled),
        }
    }
    match (rung > 0, waiting.is_empty()) {
        (true, false) => Err(Outcome::Unread(Unread::Cut)),
        (false, false) => Ok(Filled::Unanswered),
        (_, true) => Ok(filled),
    }
}

/// How the walk of [`fill_editors`] ended.
#[derive(PartialEq)]
enum Filled {
    /// Every note it met is answered.
    Whole,
    /// A note's text and its answered edit do not agree.
    Unmatched,
    /// A question had no answer, or pages were left.
    Unanswered,
}

/// The notes read, each edited one with its editor ([`fill_editors`]). Where
/// an answered edit is not the one of the text its page gave, the notes are
/// read once more by `again` and their editors asked once more, so an edit
/// between the two questions is told with its own editor. What does not agree
/// even then stays as the page gave it, edited at its time with no editor
/// named. Where asking again has no answer, for the notes or for their
/// editors, the first one stands.
fn with_editors(
    host: &mut IssueAsk,
    number: u64,
    mut took: wit_site::TookComment,
    again: impl FnOnce(&mut IssueAsk) -> Option<wit_site::TookComment>,
) -> Result<wit_site::TookComment, Outcome> {
    if fill_editors(host, number, &mut took.items)? != Filled::Unmatched {
        return Ok(took);
    }
    let Some(mut fresh) = again(host) else {
        return Ok(took);
    };
    Ok(match fill_editors(host, number, &mut fresh.items) {
        Ok(Filled::Whole | Filled::Unmatched) => fresh,
        Ok(Filled::Unanswered) | Err(_) => took,
    })
}

/// The tickets carrying the mark and holding the marker, in list order:
/// each of [`marked_list`], whole and its notes, asked of [`marked_hit`],
/// a ticket that changed while it was read once more.
///
/// The answer is whole or it is none: a caller takes it for every ticket
/// there is, and the first filed of them, which GitHub lists last, for the
/// one to keep. So a ticket that could hold the marker and is not read whole
/// makes the search unread, also where the marker stands on another one:
/// `Unread(Cut)` where its notes are past their bound ([`Hit::TooMany`]) or
/// no request is left to read it, else `Unread(Inconsistent)` where it moved
/// twice. A key that names another item cannot stand on it
/// ([`crate::markers_edit::names_other`]): such a ticket is passed over.
///
/// A question that is `Unread(Cut)`, the call having no requests left or the
/// host having cut the answer, ends the search. What is found stands where
/// no ticket that is left could hold the marker. A search that found none
/// does not know.
fn marked_tickets(
    host: &mut IssueAsk,
    label: &str,
    state: &str,
    kind: &wit_site::MarkerKind,
    key: &wit_site::MarkerKey,
) -> Result<wit_site::WholeTicketKey, Outcome> {
    let hits = issue::twice(host, |host| marked_list(host, label, state))?;
    // The standing of an editor that is not ours is asked once per
    // account within one search: the same maintainer mending several
    // hits costs one permission read (tehas-app/tehas-plugin-github#196).
    let mut standing: std::collections::BTreeMap<u64, bool> = std::collections::BTreeMap::new();
    let mut found = Vec::new();
    let mut moved = false;
    let other = |number: &u64| crate::markers_edit::names_other(kind, key, *number);
    for (at, &number) in hits.iter().enumerate() {
        let mut short = None;
        match issue::twice(host, |host| {
            marked_hit(host, &mut standing, &mut short, number, kind, key)
        }) {
            Ok(Hit::Marked) => found.push(wit_site::TicketKey::Number(number.to_string())),
            Ok(Hit::Unmarked) => {}
            Ok(Hit::TooMany) if !other(&number) => return Err(Outcome::Unread(Unread::Cut)),
            Ok(Hit::TooMany) => {}
            Err(Outcome::Unread(Unread::Inconsistent)) => moved |= !other(&number),
            Err(Outcome::Unread(Unread::Cut))
                if !found.is_empty() && hits[at..].iter().all(other) =>
            {
                break;
            }
            Err(why) => return Err(why),
        }
    }
    if moved {
        return Err(Outcome::Unread(Unread::Inconsistent));
    }
    Ok(found)
}

/// What one ticket is to the search.
enum Hit {
    /// The marker stands on it.
    Marked,
    /// The marker does not stand on it.
    Unmarked,
    /// Its notes are past their bound, and what was read has no marker.
    TooMany,
}

/// The numbers of the tickets carrying the mark, in list order: the list
/// read under the mark's and the state's own words, pull requests left
/// out, as long as a page names a next one, for a page may give fewer
/// items than it has places, or is full. More tickets than the bound and
/// more pages than the page cap are both `Unread(Cut)`. GitHub gives no
/// count of the list, and a ticket that leaves it moves the later ones over
/// a page's edge: every page but the last is read again at the end, and one
/// that does not hold the same items is `Unread(Inconsistent)`.
fn marked_list(host: &mut IssueAsk, label: &str, state: &str) -> Result<Vec<u64>, Outcome> {
    let mut hits: Vec<u64> = Vec::new();
    let mut pages: Vec<Vec<u64>> = Vec::new();
    loop {
        // More pages than the page cap is `Unread(Cut)`, never a short
        // list: here the tenth page was not the last one.
        if pages.len() == MARKED_PAGES as usize {
            return Err(Outcome::Unread(Unread::Cut));
        }
        let (page, next) = marked_list_page(host, label, state, pages.len() as u32 + 1)?;
        hits.extend(page.iter().filter(|(_, ticket)| *ticket).map(|(no, _)| no));
        if hits.len() > MARKED_MAX {
            return Err(Outcome::Unread(Unread::Cut));
        }
        if !next && page.len() < MARKED_PER_PAGE {
            break;
        }
        pages.push(page.into_iter().map(|(no, _)| no).collect());
    }
    for (at, held) in (1..).zip(&pages) {
        let (again, _) = marked_list_page(host, label, state, at)?;
        if !again.iter().map(|(no, _)| no).eq(held) {
            return Err(Outcome::Unread(Unread::Inconsistent));
        }
    }
    Ok(hits)
}

/// The items of one page of the list, each its number and whether it is a
/// ticket, a pull request being none; and whether the page names a next one.
fn marked_list_page(
    host: &mut IssueAsk,
    label: &str,
    state: &str,
    page: u32,
) -> Result<(Vec<(u64, bool)>, bool), Outcome> {
    let malformed = Outcome::Unread(Unread::Malformed);
    let answer = host.ask("tickets.find_marked", marked_list_call(label, state, page))?;
    let root: serde_json::Value =
        serde_json::from_slice(&answer.body).map_err(|_| malformed.clone())?;
    let items = root.as_array().ok_or(malformed.clone())?;
    if items.len() > MARKED_PER_PAGE {
        return Err(Outcome::Unread(Unread::Inconsistent));
    }
    let read = items.iter().map(|item| {
        let number = item.get("number").and_then(serde_json::Value::as_u64);
        let ticket = item.get("pull_request").is_none_or(|p| p.is_null());
        Some((number.filter(|n| *n > 0)?, ticket))
    });
    let read = read.collect::<Option<_>>().ok_or(malformed)?;
    Ok((read, crate::reads_rest::has_next(&answer.headers)))
}

/// One page of the list: the mark's word under `labels`, the state
/// word the open word crossed to, and the size of the page and its
/// number under the route's listed keys; the route holds no template
/// variable of the caller's.
fn marked_list_call(label: &str, state: &str, page: u32) -> Call {
    Call {
        arguments: Vec::new(),
        query: vec![
            ("labels".to_string(), label.to_string()),
            ("state".to_string(), state.to_string()),
            ("per_page".to_string(), MARKED_PER_PAGE.to_string()),
            ("page".to_string(), page.to_string()),
        ],
        variables: Vec::new(),
        body: None,
        trigger: None,
    }
}

/// Whether the ticket `number` is marked: its whole read first, its
/// notes next. The body's own marker, asked of the seam, settles the
/// hit before the notes are asked: ours and the issue never moved it
/// marks, and no note is asked; where the issue moved, its text and the
/// text's last edit are asked in one question and settle it
/// (tehas-app/tehas-plugin-github#196): the marker has to stand in that
/// text too; a body never edited marks, an editor that is a bot of the
/// site marks with no standing asked (ours or another: only an account
/// with write on the project, or an App the project gave write on
/// issues, can move the text of our bot), and an editor of any other
/// account marks only of a triage standing or higher, the
/// maintainer mending a filed report being the ordinary case; below
/// triage the body does not mark and the notes are read yet, for a
/// stranger could have planted it. An editor the answer gives no id
/// for, or no editor at all where an edit stands, or an edit question
/// that fails, is no answer: the whole call refuses, unread and never
/// a short list, the caller not to take not knowing for not there. A
/// marker of an author who is not ours simply does not mark. The body
/// not vouching, the notes are read page by page; past their bound,
/// and past the page cap, the whole read's own words had their say
/// before the notes were asked and did not vouch, and the ticket is
/// [`Hit::TooMany`], never a short answer (the industry, whose cut
/// re-read without notes keeps the hit where the body vouches and cuts
/// where it does not). A read that fails is the answer: a ticket not
/// read is never left out.
fn marked_hit(
    host: &mut IssueAsk,
    standing: &mut std::collections::BTreeMap<u64, bool>,
    short: &mut Option<ShortNotes>,
    number: u64,
    kind: &wit_site::MarkerKind,
    key: &wit_site::MarkerKey,
) -> Result<Hit, Outcome> {
    let (whole, sent) = marked_issue(host, number)?;
    let (_, body) = crate::reads_rest::read_markers_of(&whole.raw, Some(number));
    if crate::markers_edit::holds(&body, kind, key) && marked_ours(&whole.author) {
        if whole.updated == whole.created {
            return Ok(Hit::Marked);
        }
        // The issue moved since it opened: the body's own last edit
        // settles the marker, the labels having moved the issue being
        // no edit of the body at all (tehas-app/tehas-plugin-github#196).
        if body_vouch(host, standing, number, kind, key)? {
            return Ok(Hit::Marked);
        }
    }
    // Past the bound the notes are no read taken whole: the body had
    // its say above, and did not vouch.
    if whole.comments > MARKED_NOTES_MAX {
        return Ok(Hit::TooMany);
    }
    let settled = sent.is_some_and(|sent| sent - whole.updated > MARKED_SETTLES);
    marked_note(host, standing, short, (&whole, settled), kind, key)
}

/// A reading of a ticket's notes that gave fewer than the ticket counts:
/// that count, when the ticket last changed, and the notes in their order.
type ShortNotes = (usize, i64, Vec<String>);

/// The own read of ticket `number`, and when it was sent, where it says so.
fn marked_issue(host: &mut IssueAsk, number: u64) -> Result<(issue::Issue, Option<i64>), Outcome> {
    let answer = host.ask(
        "tickets.find_marked_issue",
        Call {
            arguments: vec![("number".to_string(), number.to_string())],
            query: Vec::new(),
            variables: Vec::new(),
            body: None,
            trigger: None,
        },
    )?;
    let sent = crate::status::sent_at(&answer.headers);
    Ok((issue::read_issue(number, &answer.body)?, sent))
}

/// Whether a note of the ticket marks it, its notes read page by page.
/// `Unread(Inconsistent)` where a note's text and its last edit do not
/// agree ([`note_vouch`]), and where no note marks it but the notes are not
/// known to be all: fewer than the ticket's own read `whole` counts, or,
/// over more than one page, where a note deleted between two pages moves
/// the later ones over the edge, a ticket that a read after the last page
/// does not give with the count and the time `whole` has. The caller then
/// reads the ticket once more, and an answer that still is so stands.
///
/// But a count that stays above the notes GitHub lists is no doubt for
/// ever. A note that is counted may be a new one that is not listed yet: the
/// ticket has to be `settled`, its last change, which a new note is, more
/// than [`MARKED_SETTLES`] before its read was sent. Then one page is the
/// answer, for it is of one moment and no note leaves it for another. More
/// pages are where a second reading gives the same count and time of the
/// ticket and the same notes in the same order as the first, kept in
/// `short`: a note deleted between two pages is on a page before that edge
/// in the first reading and gone from the second.
fn marked_note(
    host: &mut IssueAsk,
    standing: &mut std::collections::BTreeMap<u64, bool>,
    short: &mut Option<ShortNotes>,
    (whole, settled): (&issue::Issue, bool),
    kind: &wit_site::MarkerKind,
    key: &wit_site::MarkerKey,
) -> Result<Hit, Outcome> {
    let number = whole.number;
    let mut seen: Vec<String> = Vec::new();
    let mut pages = 0u32;
    loop {
        pages += 1;
        let answer = host.ask(
            "tickets.find_marked_comments",
            Call {
                arguments: vec![("number".to_string(), number.to_string())],
                query: vec![
                    ("per_page".to_string(), MARKED_PER_PAGE.to_string()),
                    ("page".to_string(), pages.to_string()),
                ],
                variables: Vec::new(),
                body: None,
                trigger: None,
            },
        )?;
        let page = crate::reads_rest::issue_comments(number, &answer.headers, &answer.body)
            .map_err(Outcome::Unread)?;
        let edited = edited_notes(&answer.body)?;
        for comment in &page.comments {
            if !crate::markers_edit::holds(&comment.markers, kind, key) {
                continue;
            }
            if !marked_ours(&comment.author) {
                continue;
            }
            if !edited.contains(&comment.id) {
                return Ok(Hit::Marked);
            }
            // The marker is ours and the page says the note was
            // edited: its last edit settles the vouch as the body's own
            // edit settles the body (tehas-app/tehas-plugin-github#196).
            let mut stamps = page.touched_items.iter();
            let stamp = stamps.find(|(id, _)| id.to_string() == comment.id);
            let updated = stamp.map_or(comment.created, |(_, at)| *at);
            if note_vouch(host, standing, number, comment, updated)? {
                return Ok(Hit::Marked);
            }
            // Below triage the note does not mark and the search goes
            // on: a stranger could have planted it.
        }
        seen.extend(page.comments.into_iter().map(|comment| comment.id));
        if !page.next {
            break;
        }
        // Past the bound, and past the page cap, the notes are no read
        // taken whole: the body had its say before they were asked,
        // and did not vouch.
        if seen.len() >= MARKED_NOTES_MAX || pages >= MARKED_PAGES {
            return Ok(Hit::TooMany);
        }
    }
    let mut all = seen.len() >= whole.comments;
    if !all {
        let now = (whole.comments, whole.updated, seen);
        all = settled && (pages == 1 || short.as_ref() == Some(&now));
        *short = Some(now);
    }
    if all && pages > 1 {
        let (again, _) = marked_issue(host, number)?;
        all = again.comments == whole.comments && again.updated == whole.updated;
    }
    if all {
        Ok(Hit::Unmarked)
    } else {
        Err(Outcome::Unread(Unread::Inconsistent))
    }
}

/// Whether the author is the component's own account: the site's bot
/// with a stable id, the only author the component writes under (the
/// App rule; `writes_blueprints`'s `held_by_host`).
fn marked_ours(author: &Option<wit_site::Account>) -> bool {
    author.as_ref().is_some_and(ours_of)
}

/// Whether an account names the component's own: the site's bot with
/// a stable id, the author and the editor test alike. The author is
/// the only one the component writes under (the App rule;
/// `writes_blueprints`'s `held_by_host`); a bot as the last EDITOR
/// counts too, ours or another, with no standing asked
/// (tehas-app/tehas-plugin-github#196): nobody edits the text of our
/// bot but an account with write on the project or an App the project
/// gave write on issues, so the standing of a bot protects nothing,
/// and its login folds without the bracketed bot word, so a
/// permission ask would go to the wrong name. Every other editor is
/// asked its standing by [`editor_marks`] like any person.
fn ours_of(account: &wit_site::Account) -> bool {
    account.id.is_some() && account.kind == world::AccountKind::Bot
}

/// The failure of an edit or standing question of the marked search,
/// judged for the search: one that ends `NotFound` is no answer
/// either and becomes the refusal of the whole search, never
/// `NotFound` to the caller, who may read it as "there is none"
/// (tehas-app/tehas-plugin-github#196). Limits and time outs pass as
/// they are.
fn no_answer_refused(why: Outcome) -> Outcome {
    match why {
        Outcome::NotFound => Outcome::Refused(Refusal::Unsupported),
        other => other,
    }
}

/// The body's own last edit settles a marker of ours on the body
/// (tehas-app/tehas-plugin-github#196). The body and its last edit are of
/// one answer ([`issue::ask_issue_text`]), and the marker is looked for in
/// that body: where it does not stand there, the body does not mark. A
/// body the answer says was never edited marks, though the issue itself
/// moved for a label or a milestone; an edit by a bot of the site, ours or
/// another, marks with no standing asked; an edit by any other account
/// marks only of a triage standing or higher; an edit with no editor named
/// is no answer and refuses the whole call. Below triage the body does not
/// mark, false, and the notes are read yet.
fn body_vouch(
    host: &mut IssueAsk,
    standing: &mut std::collections::BTreeMap<u64, bool>,
    number: u64,
    kind: &wit_site::MarkerKind,
    key: &wit_site::MarkerKey,
) -> Result<bool, Outcome> {
    let text = issue::ask_issue_text(host, number).map_err(no_answer_refused)?;
    let (_, markers) = crate::reads_rest::read_markers_of(&text.raw, Some(number));
    if !crate::markers_edit::holds(&markers, kind, key) {
        return Ok(false);
    }
    if text.edited.is_none() {
        return Ok(true);
    }
    let Some(editor) = text.editor else {
        return Err(Outcome::Refused(Refusal::Unsupported));
    };
    may_vouch(host, standing, &editor)
}

/// Whether an account that last edited a text vouches for a marker in it:
/// a bot of the site does ([`ours_of`]), any other by its standing
/// ([`editor_marks`]).
fn may_vouch(
    host: &mut IssueAsk,
    standing: &mut std::collections::BTreeMap<u64, bool>,
    editor: &wit_site::Account,
) -> Result<bool, Outcome> {
    Ok(ours_of(editor) || editor_marks(host, standing, editor)?)
}

/// Whether the marker in the text of `note`, which its page calls edited at
/// `updated`, is vouched for by the account of its last edit. The text is
/// held to that edit ([`issue::last_edit`]): where the two do not agree,
/// the answer is `Unread(Inconsistent)`. A last edit whose version is
/// deleted or has no text holds no text: where it is the one the page is
/// of, and its account could not vouch, the note does not mark, whatever
/// its text is; else the whole call refuses. So it does where no last edit
/// is told.
///
/// Where two accounts edited the note within one second, the hold cannot
/// say whose text it is, and the call is refused until the next edit.
///
/// Two things here are GitHub's and not tried by us. We take it that
/// `updated_at` of a comment moves by an edit of its text alone: were it to
/// move by anything else, a note that was never edited would be refused. And
/// GitHub's public help says that the author of a comment and anyone with
/// write access can delete what an edit wrote from its history, and that who
/// made the edit and when still shows.
fn note_vouch(
    host: &mut IssueAsk,
    standing: &mut std::collections::BTreeMap<u64, bool>,
    number: u64,
    note: &wit_site::Comment,
    updated: i64,
) -> Result<bool, Outcome> {
    let refused = Err(Outcome::Refused(Refusal::Unsupported));
    let Some(node) = note_edit(host, number, &note.id)? else {
        return refused;
    };
    match issue::last_edit(&node, updated, note.raw.as_deref()) {
        issue::LastEdit::By(editor, _) => may_vouch(host, standing, &editor),
        issue::LastEdit::Suspect => Err(Outcome::Unread(Unread::Inconsistent)),
        issue::LastEdit::Never => refused,
        issue::LastEdit::Refused => match node.editor.filter(|_| node.last_edited == Some(updated))
        {
            Some(editor) if !may_vouch(host, standing, &editor)? => Ok(false),
            _ => refused,
        },
    }
}

/// The last edit of the note of the hit and its versions: the by-number
/// document, paged by cursor as the note-edits read pages it, until its node answers
/// this comment's own database id; None where the pages end without
/// the answer, which the caller refuses as no answer
/// (tehas-app/tehas-plugin-github#196). An id the search page gives
/// that is no big figure is no note this read can vouch.
fn note_edit(
    host: &mut IssueAsk,
    number: u64,
    id: &str,
) -> Result<Option<crate::reads_graphql::EditsNode>, Outcome> {
    let asked = match id.parse::<u64>() {
        Ok(asked) if crate::markers_edit::number(id, BIGID_DIGITS) => asked,
        _ => return Err(Outcome::Refused(Refusal::Unsupported)),
    };
    let mut cursor: Option<String> = None;
    let mut rung = 0usize;
    for _page in 1..=EDITS_PAGES {
        let answer = issue::ask_comment_edits(host, number, cursor.as_deref(), &mut rung)
            .map_err(no_answer_refused)?;
        // Only this note's own node is held to its words: an edit
        // with no editor on any other node, a deleted account's note
        // of no concern here, means nothing (the ruling
        // tehas-app/tehas-plugin-github#196).
        let page = crate::reads_graphql::edits_page_of_note(&answer.body, asked)
            .map_err(|_| Outcome::Refused(Refusal::Unsupported))?;
        let Some(page) = page else {
            return Ok(None);
        };
        if let Some(node) = page.nodes.into_iter().find(|n| n.id == asked) {
            return Ok(Some(node));
        }
        if !page.more {
            return Ok(None);
        }
        let Some(next) = page.next else {
            return Ok(None);
        };
        cursor = Some(next);
    }
    Ok(None)
}

/// Whether an editor who is not ours still vouches for the marker
/// they last touched (tehas-app/tehas-plugin-github#196): the
/// component's own permission read of the instance's repository, held
/// to the asked id by its reader, triage or higher vouches and less
/// does not; an account of no id, of no login to ask by, or of an
/// answer the reader holds for another account, is no answer and
/// refuses the whole call, unread and never a short list. One ask per
/// account within one search.
fn editor_marks(
    host: &mut IssueAsk,
    standing: &mut std::collections::BTreeMap<u64, bool>,
    editor: &wit_site::Account,
) -> Result<bool, Outcome> {
    let id = match editor.id.as_deref() {
        Some(id) => match id.parse::<u64>() {
            Ok(asked) if crate::markers_edit::number(id, BIGID_DIGITS) => asked,
            _ => return Err(Outcome::Refused(Refusal::Unsupported)),
        },
        None => return Err(Outcome::Refused(Refusal::Unsupported)),
    };
    if let Some(&known) = standing.get(&id) {
        return Ok(known);
    }
    if editor.login.is_empty() {
        return Err(Outcome::Refused(Refusal::Unsupported));
    }
    let answer = host
        .ask(
            "identity.permission",
            Call {
                arguments: vec![("login".to_string(), editor.login.clone())],
                query: Vec::new(),
                variables: Vec::new(),
                body: None,
                trigger: None,
            },
        )
        .map_err(no_answer_refused)?;
    // The marker reads the standing its own way: a custom role with
    // the old word for write or admin counts, one with the old word
    // for read is not known and refuses (the ruling
    // tehas-app/tehas-plugin-github#196; the dispatcher's
    // `read_permission` stands untouched).
    let marks = crate::reads_identity::read_permission_of_marker(&answer.body, id)
        .map(|s| {
            matches!(
                s,
                wit_site::Standing::Triage
                    | wit_site::Standing::Write
                    | wit_site::Standing::Maintain
                    | wit_site::Standing::Admin
            )
        })
        .map_err(|_| Outcome::Refused(Refusal::Unsupported))?;
    standing.insert(id, marks);
    Ok(marks)
}

/// The ids of the comments of a notes page whose own time moved past
/// its making: a note edited after it was posted is the one word a
/// rest answer can carry of an edit, the answer naming no editor (the
/// edit questions are the host's persisted asks this call carries no
/// word of). A comment the answer gives no times for is held
/// unedited, as the sibling readers hold it.
fn edited_notes(body: &[u8]) -> Result<Vec<String>, Outcome> {
    let root: serde_json::Value =
        serde_json::from_slice(body).map_err(|_| Outcome::Unread(Unread::Malformed))?;
    let items = root.as_array().ok_or(Outcome::Unread(Unread::Malformed))?;
    Ok(items
        .iter()
        .filter(|item| {
            item.get("created_at").and_then(serde_json::Value::as_str)
                != item.get("updated_at").and_then(serde_json::Value::as_str)
        })
        .filter_map(|item| item.get("id").and_then(serde_json::Value::as_u64))
        .map(|id| id.to_string())
        .collect())
}
