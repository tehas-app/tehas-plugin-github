use super::*;

/// The document a filtered read asks, by what of a filter it carries.
#[derive(Clone, Copy)]
pub(crate) enum Carries {
    /// The site's search (`SearchCount`, `SearchIssues`): open or
    /// closed, and every mark of `carrying` as a word a hit must hold.
    /// No kind, no target, and no `carrying_any`.
    Search,
    /// The issues list (`IssueList`): open or closed, one mark (its
    /// labels take a ticket carrying any of several, never every one),
    /// and the target. No kind, and no `carrying_any`.
    IssueList,
    /// The closed issues since a time (`ClosedSince`): no mark, no kind
    /// and no target; it lists closed tickets alone.
    ClosedSince,
    /// The open work page (`OpenWork`): every open ticket, no mark, no
    /// kind and no target. Its `open` narrows nothing: the board's open
    /// work is open tickets alone, whatever `open` says.
    OpenWork,
}

/// Whether `by` can express `filter`, decided before any request: the
/// ports' `Refused(Unsupported)` for what the document cannot carry,
/// and `Refused(Invalid)` for the caller's own bad input (a mark of no
/// word, a target that is no number, open tickets asked of the closed
/// read). The filter is kept: the host fills the document's variables
/// from the port call in flight, and only what this rule lets pass is
/// asked at all.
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
        Carries::Search => {
            if any || filter.kind.is_some() || filter.target.is_some() {
                return Err(Refusal::Unsupported);
            }
        }
        Carries::IssueList => {
            if any || filter.kind.is_some() || filter.carrying.len() > 1 {
                return Err(Refusal::Unsupported);
            }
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

    /// A search's hits, only where no hit names a parent: the search
    /// document selects no repository of a hit, so whether a parent is
    /// of this project or another cannot be told, and the read refuses,
    /// `Refused(Unsupported)`, recorded, rather than name a parent of
    /// this project as one of another. The rule: any hit with a parent
    /// refuses the whole answer; a page of hits with none answers.
    fn no_parent_told(
        &self,
        port: &str,
        took: wit_site::TookTicketDigest,
    ) -> Answer<wit_site::TookTicketDigest> {
        if took.items.iter().any(|digest| digest.parent.is_some()) {
            return Err(self.recorded(port, Outcome::Refused(Refusal::Unsupported)));
        }
        Ok(took)
    }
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
    /// history; a window of history is the ports' `Refused(Unsupported)`
    /// before any request.
    fn ticket(
        &self,
        key: wit_site::TicketKey,
        depth: wit_site::Depth,
        history: Option<wit_site::Window>,
    ) -> Answer<wit_site::Ticket> {
        let mut host = IssueAsk {
            port: "tickets",
            caller: self.caller.clone(),
        };
        crate::reads_rest::issue::ticket(&mut host, &key, &depth, history.as_ref())
            .map_err(|outcome| self.recorded("tickets", outcome))
    }

    /// A served persisted read: the body names `Items` and gives no
    /// variable, the host filling each number of the aliased question
    /// from the numbers asked, alias i the i-th number. The one question
    /// of the number: the ticket or the change its number names, the
    /// number word taken by its value ([`Handle::batch`], [`what`]).
    ///
    /// [`what`]: crate::reads_graphql::what
    fn what_is(&self, number: String) -> Answer<wit_site::Item> {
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
        self.filtered(&filter, Carries::IssueList)?;
        let list = self.read_words("tickets", "list", no_words(), read_list)?;
        self.within("tickets", list, bound)
    }

    fn recent(&self, filter: wit_site::Filter, first: u32) -> Answer<wit_site::TookTicketDigest> {
        self.filtered(&filter, Carries::Search)?;
        let (took, given) = self.read_words("tickets", "recent", no_words(), read_recent)?;
        self.at_most("tickets", given, first)?;
        self.no_parent_told("tickets", took)
    }

    fn recently_closed(&self, _first: u32) -> Answer<wit_site::TookClosedTicket> {
        Err(self.answered("tickets", "recently-closed"))
    }

    fn count(&self, filter: wit_site::Filter) -> Answer<String> {
        self.filtered(&filter, Carries::Search)?;
        self.read_words("tickets", "count", no_words(), read_count)
    }

    /// The host fills each number of the aliased question from the keys
    /// asked, alias i the i-th key; each asked key has one answer, in the
    /// order asked ([`Handle::batch`]).
    fn several(
        &self,
        keys: Vec<wit_site::TicketKey>,
    ) -> Vec<(wit_site::TicketKey, Answer<wit_site::TicketDigest>)> {
        let answers = self.batch("tickets", "several", &keys, ticket_number, read_several);
        each_key(&keys, answers)
    }

    /// As [`several`](wit_site::GuestTickets::several), each digest with
    /// its closer and its merged changes.
    fn several_with_closers(
        &self,
        keys: Vec<wit_site::TicketKey>,
    ) -> Vec<(wit_site::TicketKey, Answer<wit_site::WithCloser>)> {
        let answers = self.batch(
            "tickets",
            "several-with-closers",
            &keys,
            ticket_number,
            read_several_with_closers,
        );
        each_key(&keys, answers)
    }

    /// The window whole alone, read in the forward document's one page:
    /// a page that says more follows, or more events than the bound, is
    /// `Unread(Cut)`. The window last is refused: the last document
    /// stays unregistered (tehas-factory#4540). `only` is kept: the host
    /// fills the document's `$types` from the call's `only` with the
    /// factory port's kind table, and the read keeps the events of the
    /// kinds asked alone: an event of an item type `only` names that
    /// reads as no kind asked (the unknown among them) is not answered.
    /// A kind no item type gives (the priority, the unknown) and an empty
    /// `only` are refused before any request
    /// ([`history_item_types`](crate::reads_graphql::history_item_types)).
    /// With no `only` every event is answered, of any type. The key is
    /// checked before any request and the issue answered held to it
    /// ([`Handle::asked_number`], [`Handle::read_numbered`]).
    fn history(
        &self,
        key: wit_site::TicketKey,
        window: wit_site::Window,
        only: Option<Vec<wit_site::HappenedKind>>,
    ) -> Answer<wit_site::TookTicketEvent> {
        let number = self.asked_number("tickets", ticket_number(&key))?;
        let bound = self.whole_window("tickets", &window)?;
        let Some(types) = crate::reads_graphql::history_item_types(only.as_deref()) else {
            return Err(self.recorded("tickets", Outcome::Refused(Refusal::Unsupported)));
        };
        let typenames: Vec<String> = types
            .iter()
            .map(|item| crate::reads_graphql::typename_of(item))
            .collect();
        let took = self.read_numbered("tickets", "history", number, ASKED_ISSUE, read_history)?;
        if took.more {
            return Err(self.recorded("tickets", Outcome::Unread(Unread::Cut)));
        }
        let asked = |typename: &String, event: &wit_site::TicketEvent| match &only {
            None => true,
            Some(kinds) => {
                typenames.contains(typename)
                    && kinds.contains(&crate::reads_graphql::kind_of_happening(&event.what))
            }
        };
        let kept = took
            .events
            .into_iter()
            .filter(|(typename, event)| asked(typename, event))
            .map(|(_, event)| event)
            .collect();
        let items = self.within("tickets", kept, bound)?;
        Ok(wit_site::TookTicketEvent { items, more: false })
    }

    /// A served read: the caller's words go to the funnel, the number
    /// of the ticket and the window's page size; the 2xx answer reads
    /// into the ports' took of comments, and every other arm reads by
    /// the two tables. The window whole alone, one page: a Link that
    /// names a next page, or more notes than the bound, is
    /// `Unread(Cut)`. The window last is refused until the last page
    /// can be read: the comments list reads oldest first.
    fn notes(
        &self,
        key: wit_site::TicketKey,
        window: wit_site::Window,
    ) -> Answer<wit_site::TookComment> {
        let bound = self.whole_window("tickets", &window)?;
        let took = self.read_words(
            "tickets",
            "notes",
            notes_words(&key, &window),
            crate::reads_rest::comments,
        )?;
        if took.more {
            return Err(self.recorded("tickets", Outcome::Unread(Unread::Cut)));
        }
        let items = self.within("tickets", took.items, bound)?;
        Ok(wit_site::TookComment { items, more: false })
    }

    fn note_edits(
        &self,
        _id: wit_site::CommentId,
        _bound: wit_site::Bound,
    ) -> Answer<wit_site::WholeEdit> {
        self.read_words("tickets", "note-edits", no_words(), read_note_edits)
    }

    /// The ticket's blockers, whole: the key is checked before any
    /// request and the issue answered held to it ([`Handle::asked_number`],
    /// [`Handle::read_numbered`]).
    fn blockers(&self, key: wit_site::TicketKey) -> Answer<wit_site::WholeBlocker> {
        let number = self.asked_number("tickets", ticket_number(&key))?;
        self.read_numbered("tickets", "blockers", number, ASKED_ISSUE, read_blockers)
    }

    /// The ticket's parts, whole, the key checked as the blockers' is.
    fn parts(&self, key: wit_site::TicketKey) -> Answer<wit_site::WholePart> {
        let number = self.asked_number("tickets", ticket_number(&key))?;
        self.read_numbered("tickets", "parts", number, ASKED_ISSUE, read_parts)
    }

    /// The tickets closed at or after `since`. The document's `since` is
    /// the site's issue filter, which takes a ticket updated at or after
    /// the time, a ticket closed long before and touched since among
    /// them; so the read compares each ticket's own closing time with
    /// `since` and keeps those closed at or after it, and only then holds
    /// the list to the bound. A page that says more follows stays
    /// `Unread(Cut)`: a later page may hold a ticket closed since.
    fn closed_since(
        &self,
        filter: wit_site::Filter,
        since: wit_site::At,
        bound: wit_site::Bound,
    ) -> Answer<wit_site::WholeClosedTicket> {
        self.filtered(&filter, Carries::ClosedSince)?;
        let read = self.read_words("tickets", "closed-since", no_words(), read_closed_since)?;
        let closed = read
            .into_iter()
            .filter(|ticket| ticket.closed >= since)
            .collect();
        self.within("tickets", closed, bound)
    }

    fn search(
        &self,
        _words: String,
        _within: wit_site::Within,
        _open: Option<bool>,
        first: u32,
    ) -> Answer<wit_site::TookTicketDigest> {
        let (took, given) = self.read_words("tickets", "search", no_words(), read_recent)?;
        self.at_most("tickets", given, first)?;
        self.no_parent_told("tickets", took)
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
        let mut host = IssueAsk {
            port: "tickets",
            caller: self.caller.clone(),
        };
        crate::reads_filed_by::filed_by(&mut host, &by, since, bound)
            .map_err(|outcome| self.recorded("tickets", outcome))
    }

    fn find_marked(
        &self,
        _mark: wit_site::Mark,
        _kind: wit_site::MarkerKind,
        _key: wit_site::MarkerKey,
        _open: Option<bool>,
    ) -> Answer<wit_site::WholeTicketKey> {
        Err(self.answered("tickets", "find-marked"))
    }

    fn kinds(&self) -> Answer<wit_site::WholeKind> {
        self.read_words("tickets", "kinds", no_words(), read_kinds)
    }

    fn marks(&self, bound: wit_site::Bound) -> Answer<wit_site::WholeMarkHeld> {
        let marks = self.read_words("tickets", "marks", no_words(), read_marks_held)?;
        self.within("tickets", marks, bound)
    }

    /// A served read: the caller's words are the size of the list and
    /// the first page under the route's listed keys, beside the state
    /// word that takes open and closed milestones alike; the 2xx answer
    /// reads into the ports' whole of targets, and every other arm
    /// reads by the two tables. One page: a Link that names a next
    /// page, or more targets than the bound, is `Unread(Cut)`.
    fn targets(&self, bound: wit_site::Bound) -> Answer<wit_site::WholeTarget> {
        let targets = self.read_words(
            "tickets",
            "targets",
            targets_words(bound),
            crate::reads_rest::milestones,
        )?;
        self.within("tickets", targets, bound)
    }

    fn members(
        &self,
        _target: wit_site::TargetId,
        _bound: wit_site::Bound,
    ) -> Answer<wit_site::WholeTicketDigest> {
        Err(self.answered("tickets", "members"))
    }

    fn changed(
        &self,
        _since: Option<wit_site::ChangeToken>,
    ) -> Answer<(bool, wit_site::ChangeToken)> {
        Err(self.answered("tickets", "changed"))
    }

    fn delta(
        &self,
        _from: Option<wit_site::Cursor>,
        _bound: wit_site::Bound,
    ) -> Answer<wit_site::TicketDelta> {
        Err(self.answered("tickets", "delta"))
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
