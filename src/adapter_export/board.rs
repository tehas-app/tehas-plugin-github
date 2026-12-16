use super::*;
use super::tickets::{filter_carried, Carries};

/// The open changes of `all` that close a blueprint of this project
/// `change` closes, `change` itself counted where it is open, as the
/// factory's board reads siblings: more than `each` fails the read
/// `Unread(Cut)`; the siblings are the others, in the list's order.
fn siblings_of(
    change: &wit_site::ChangeDigest,
    all: &[wit_site::ChangeDigest],
    each: wit_site::Bound,
) -> Result<Vec<wit_site::ChangeDigest>, Unread> {
    use world::{ChangeState, RefBlueprintNo};
    let here = |c: &wit_site::ChangeDigest| -> Vec<String> {
        c.closes
            .iter()
            .filter_map(|r| match r {
                RefBlueprintNo::Here(no) => Some(no.clone()),
                RefBlueprintNo::Elsewhere(_) => None,
            })
            .collect()
    };
    let closes = here(change);
    if closes.is_empty() {
        return Ok(Vec::new());
    }
    let same: Vec<&wit_site::ChangeDigest> = all
        .iter()
        .filter(|c| matches!(c.state, ChangeState::Open))
        .filter(|c| here(c).iter().any(|no| closes.contains(no)))
        .collect();
    if same.len() > each as usize {
        return Err(Unread::Cut);
    }
    Ok(same
        .into_iter()
        .filter(|c| c.no != change.no)
        .cloned()
        .collect())
}

/// Whether a change filter is every open change and nothing else: the
/// one filter the board reads siblings beside, since they are read from
/// the list itself.
fn every_open(filter: &wit_site::ChangeFilter) -> bool {
    matches!(filter.states, world::ChangeStates::Open)
        && filter.author.is_none()
        && filter.head.is_none()
        && filter.carrying.is_empty()
        && filter.closing.is_empty()
        && filter.merged_since.is_none()
        && filter.updated_since.is_none()
        && filter.numbers.is_empty()
        && !filter.bodies
}

/// Whether the open work document can fill `ask`, decided before any
/// request. `OpenWork` reads each open ticket cut, with no note, no
/// history and no closing change, and no control ticket beside them: a
/// depth past a cut of no note, a history window, a window kept per
/// kind of happening, the closing changes and a control ticket are the
/// ports' `Refused(Unsupported)`, not an answer of empty lists the ask
/// never meant. The marks not read narrow nothing it reads. The filter
/// is held by [`filter_carried`].
fn open_work_carried(ask: &wit_site::BoardAsk) -> Result<(), Refusal> {
    filter_carried(&ask.filter, Carries::OpenWork)?;
    let cut_alone = matches!(ask.depth, world::Depth::Cut(world::DepthCut { notes: 0 }));
    if !cut_alone
        || ask.history.is_some()
        || !ask.history_by_kind.is_empty()
        || ask.changes.is_some()
        || ask.control.is_some()
    {
        return Err(Refusal::Unsupported);
    }
    Ok(())
}

impl wit_site::GuestBoard for Board {
    /// The board's handle opens, bound to the host's instance and
    /// actor; the opening makes the handle and asks nothing of the site
    /// (10.2). The reads on it answer through the funnel, and the gates
    /// keep the ports' `Refused(Unsupported)` over what is not served.
    fn open(_by: wit_site::Actor, caller: wit_site::Caller) -> Answer<wit_site::Board> {
        Ok(wit_site::Board::new(Board {
            caller: Some(caller),
            ..Default::default()
        }))
    }

    fn take_reports(&self) -> Vec<wit_site::Report> {
        self.reports.borrow_mut().drain()
    }

    /// A served persisted read: the body names `OpenWork` and gives no
    /// variable, the host filling the page; the answer names each issue it
    /// holds, and an issue it cannot vouch whole is unread, alone. The
    /// control is none: no host asks it, so a component answers none.
    /// The ask is kept: the document carries no mark, kind or target and
    /// reads each ticket cut, with no note, history or closing change, so
    /// an ask that names one is refused before any request
    /// ([`open_work_carried`]).
    fn open_work(
        &self,
        ask: wit_site::BoardAsk,
        bound: wit_site::Bound,
    ) -> Answer<wit_site::OpenWork> {
        checked_on(self, "board", open_work_carried(&ask))?;
        let items = self.read_words("board", "open-work", no_words(), read_open_work)?;
        let items = self.within("board", items, bound)?;
        Ok(wit_site::OpenWork {
            items: items
                .into_iter()
                .map(|(number, item)| (wit_site::TicketKey::Number(number), entry_answer(item)))
                .collect(),
            control: None,
        })
    }

    /// The one ticket of the queue, held by the queue page's own guard:
    /// the page reads each item cut, with no note, no history and no
    /// closing change, so an ask that names one is refused before any
    /// request ([`open_work_carried`]), and a key that is no number is
    /// refused with it. The read is the ticket read's own, under the
    /// board's name
    /// ([`crate::reads_rest::issue::work_item`]), answering the queue
    /// page's shape beside the ticket.
    fn work_item(
        &self,
        key: wit_site::TicketKey,
        ask: wit_site::BoardAsk,
    ) -> Answer<wit_site::WorkItem> {
        checked_on(self, "board", open_work_carried(&ask))?;
        let mut host = IssueAsk {
            port: "board",
            caller: self.caller.clone(),
        };
        crate::reads_rest::issue::work_item(&mut host, &key)
            .map_err(|outcome| self.recorded("board", outcome))
    }

    fn closed_work(
        &self,
        _ask: wit_site::BoardAsk,
        _since: wit_site::At,
        _bound: wit_site::Bound,
    ) -> Answer<wit_site::WholeTupleTicketKeyResultWorkItemOutcome> {
        Err(self.answered("board", "closed-work"))
    }

    fn target_work(
        &self,
        _ask: wit_site::BoardAsk,
        _target: wit_site::TargetId,
        _bound: wit_site::Bound,
    ) -> Answer<wit_site::WholeTupleTicketKeyResultWorkItemOutcome> {
        Err(self.answered("board", "target-work"))
    }

    /// A served persisted read: the body names `BoardPulls` and gives no
    /// variable, the host filling the states, the branch and the page; the
    /// 2xx answer reads into the changes, in the order of their numbers.
    /// The ask is kept: the documents carry the states and the head alone
    /// and read no closing blueprints or activity, so an ask of either, or
    /// a filter past the states and the head, is refused before any
    /// request ([`change_filter_carried`]). Files are read on the files
    /// document (`BoardPullsFiles`), each change's first page: more than
    /// the ask's bound fails the read `Unread(Cut)`, and a change whose
    /// files run to a second page is refused, `Refused(Unsupported)`,
    /// since that page's cursor is no word the host fills. Siblings are
    /// read from the list itself, as the factory's board reads them, so
    /// they are answered beside every open change alone (any other filter
    /// is refused before any request), and only from a whole list: a page
    /// that says more follows is refused, never a part of the list read
    /// as the whole. A list that names a change of another state or head
    /// than asked is `Unread(Inconsistent)` on every path ([`all_asked`]).
    fn open_changes(
        &self,
        ask: wit_site::ChangeAsk,
        bound: wit_site::Bound,
    ) -> Answer<wit_site::WholeChangeItem> {
        let unread = ask.closing
            || ask.activity.is_some()
            || (ask.siblings.is_some() && !every_open(&ask.filter));
        let check = if unread {
            Err(Refusal::Unsupported)
        } else {
            change_filter_carried(&ask.filter, ChangesCarry::BoardPulls)
        };
        checked_on(self, "board", check)?;
        if ask.files.is_none() && ask.siblings.is_none() {
            let changes =
                self.read_words("board", "open-changes", no_words(), read_open_changes)?;
            let digests: Vec<wit_site::ChangeDigest> =
                changes.iter().map(|item| item.change.clone()).collect();
            if !all_asked(&ask.filter, &digests) {
                return Err(self.recorded("board", Outcome::Unread(Unread::Inconsistent)));
            }
            return self.within("board", changes, bound);
        }
        let method = if ask.files.is_some() {
            "open-changes-files"
        } else {
            "open-changes"
        };
        let page = self.read_words("board", method, no_words(), read_board_page)?;
        let failed = |outcome| Err(self.recorded("board", outcome));
        if page.more {
            return failed(if ask.siblings.is_some() {
                Outcome::Refused(Refusal::Unsupported)
            } else {
                Outcome::Unread(Unread::Cut)
            });
        }
        let all: Vec<wit_site::ChangeDigest> = page
            .items
            .iter()
            .map(|(change, _)| change.clone())
            .collect();
        if !all_asked(&ask.filter, &all) {
            return failed(Outcome::Unread(Unread::Inconsistent));
        }
        let mut items = Vec::with_capacity(page.items.len());
        for (change, first) in page.items {
            let files = match (ask.files, first) {
                (Some(each), Some(first)) if first.total > u64::from(each) => {
                    return failed(Outcome::Unread(Unread::Cut))
                }
                (Some(_), Some(first)) if first.more => {
                    return failed(Outcome::Refused(Refusal::Unsupported))
                }
                (Some(_), Some(first)) => Some(first.files),
                (Some(_), None) => return failed(Outcome::Unread(Unread::Malformed)),
                (None, _) => None,
            };
            let siblings = match ask.siblings {
                Some(each) => match siblings_of(&change, &all, each) {
                    Ok(siblings) => siblings,
                    Err(word) => return failed(Outcome::Unread(word)),
                },
                None => Vec::new(),
            };
            items.push(wit_site::ChangeItem {
                change,
                files,
                closing: Vec::new(),
                siblings,
                activity: None,
            });
        }
        self.within("board", items, bound)
    }

    /// A served persisted read: the body names `ItemsWithState` and gives
    /// no variable, the host filling each number of the aliased question
    /// from the numbers asked, alias i the i-th number. Each number has
    /// one answer in the order asked: a number that names neither a
    /// ticket nor a change is `NotFound` alone, and a node of another type
    /// or state is unread alone ([`Handle::batch`]).
    fn as_blockers(&self, numbers: Vec<String>) -> Vec<(String, Answer<wit_site::Blocker>)> {
        let answers = self.batch(
            "board",
            "as-blockers",
            &numbers,
            |number| Some(number.as_str()),
            read_as_blockers,
        );
        each_key(&numbers, answers)
    }
}
