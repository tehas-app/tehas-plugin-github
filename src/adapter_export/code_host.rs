use super::*;
use crate::reads_rest::issue::Ask;
use serde_json::Value;
use std::collections::BTreeSet;

/// The pages the whole releases walk turns at most, the walk's own cap
/// beside the board walker's: a list still saying more at the cap is
/// `Unread(Cut)`, never a part of it handed over as the whole.
const RELEASE_PAGES_MAX: usize = 50;

/// The pages the whole tags walk turns at most, the walk's own cap
/// beside the board walker's: a list still saying more at the cap is
/// `Unread(Cut)`, never a part of it handed over as the whole.
const TAG_PAGES_MAX: usize = 50;

/// The check suites the one question of a branch's checks holds, and each
/// page of the walk over them.
const SUITES_PAGE: u64 = 100;

/// The pages of the walk over the check suites, as many as hold
/// [`SUITES_MAX`](crate::reads_graphql::SUITES_MAX).
const SUITE_PAGES_MAX: u64 = crate::reads_graphql::SUITES_MAX / SUITES_PAGE;

/// How the tags walk stopped short of the whole: a rule of the walk
/// told as it stands, the moved count that asks the read once more, or
/// a failed ask the tally already holds its row for.
enum Stopped {
    Rule(Outcome),
    Drift,
    Asked(wit_site::Outcome),
}

/// The words of one page of the tags walk: the mark the page before
/// answered, where one stands. The first page names none.
fn tags_call(cursor: Option<&str>) -> Call {
    Call {
        arguments: Vec::new(),
        query: Vec::new(),
        variables: cursor
            .map(|mark| vec![("after".to_string(), mark.to_string())])
            .unwrap_or_default(),
        body: None,
        trigger: None,
    }
}

/// The reader of the may-write read: whether the account may write,
/// as the factory's `may_write_of` reads the permission answer
/// (`port/code_host/reviews.rs`): `role_name` answers first, the
/// legacy `permission` word only where `role_name` is missing or
/// null; a role of `admin`, `maintain` or `write` may write, any
/// other role may not, and an answer of neither word is no answer,
/// `Unread(Malformed)` — as an answer that does not parse, or that
/// carries a word which is neither a string nor null.
fn read_may_write(_headers: &[(String, String)], body: &[u8]) -> Got<bool> {
    let v: Value = serde_json::from_slice(body).map_err(|_| Unread::Malformed)?;
    let word = |name: &str| -> Got<Option<&str>> {
        match v.get(name) {
            None | Some(Value::Null) => Ok(None),
            Some(Value::String(word)) => Ok(Some(word.as_str())),
            Some(_) => Err(Unread::Malformed),
        }
    };
    match word("role_name")?.or(word("permission")?) {
        Some("admin") | Some("maintain") | Some("write") => Ok(true),
        Some(_) => Ok(false),
        None => Err(Unread::Malformed),
    }
}

/// The reader of the recent tags read: the first tags of the time-ordered
/// list, with whether the site holds more, which is the page info's word
/// ([`crate::reads_graphql::recent_tags`], the standing recent page read
/// kept whole at this seam).
fn read_recent_tags(_headers: &[(String, String)], body: &[u8]) -> Got<wit_site::TookTag> {
    crate::reads_graphql::recent_tags(body)
}

/// The reader of one page of the tags walk: the page's own count, its
/// word on whether more follows and its cursor to read on from, the
/// page's tags, under [`crate::reads_graphql::tags_page`].
fn read_tags_page(
    _headers: &[(String, String)],
    body: &[u8],
) -> Got<crate::reads_graphql::TagsPage> {
    crate::reads_graphql::tags_page(body)
}

/// The changes of a question by number: the account asking, where the
/// document asks it, and a slot for each number.
type ByNumber = (Option<u64>, Vec<Slot<wit_site::ChangeDigest>>);

impl CodeHost {
    /// The account asking, where the read is of the handle's own author:
    /// the id the document's viewer gives, an answer with none
    /// `Unread(Malformed)`, recorded; None where no viewer is asked.
    fn viewer_asked(&self, me: bool, viewer: Option<u64>) -> Answer<Option<String>> {
        match (me, viewer) {
            (false, _) => Ok(None),
            (true, Some(id)) => Ok(Some(id.to_string())),
            (true, None) => Err(self.recorded("code_host", Outcome::Unread(Unread::Malformed))),
        }
    }

    /// The changes a filter of numbers takes: one question of up to ten
    /// numbers, alias i the i-th number named, each checked before any
    /// request; more numbers than the document's aliases is the ports'
    /// `Refused(Unsupported)`, recorded. A number the site holds not
    /// (a null its NOT_FOUND vouches for) is no change taken, in an
    /// alias the call asked or one it never asked; a node of
    /// another number fails the read `Unread(Inconsistent)`; a node that
    /// cannot be read whole fails it with its own word; the rest of the
    /// filter is held here ([`change_taken`]). The changes come in the
    /// order of their numbers, each once. Where the site gives the one
    /// question no answer that a smaller one may get ([`ask_told`]), each
    /// number is asked alone ([`CodeHost::change_alone`]): every change
    /// has the same fields either way.
    fn changes_by_number(
        &self,
        filter: &wit_site::ChangeFilter,
        bound: wit_site::Bound,
    ) -> Answer<wit_site::WholeChangeDigest> {
        if filter.numbers.len() > ALIASES {
            return Err(self.recorded("code_host", Outcome::Refused(Refusal::Unsupported)));
        }
        let mut numbers = Vec::with_capacity(filter.numbers.len());
        for no in &filter.numbers {
            numbers.push(self.asked_number("code_host", Some(no))?);
        }
        let me = matches!(filter.author, Some(world::Author::Me));
        let (method, read): (&str, Reader<ByNumber>) = match (me, filter.bodies) {
            (false, false) => ("changes-numbers", read_pulls_by_number),
            (true, false) => ("changes-numbers-viewer", read_pulls_by_number),
            (false, true) => ("changes-numbers-bodies", read_pulls_by_number_bodies),
            (true, true) => ("changes-numbers-viewer-bodies", read_pulls_by_number_bodies),
        };
        let (told, smaller) =
            self.read_told("code_host", method, no_words(), Some(NO_PROJECT), read);
        let alone = smaller && numbers.len() > 1;
        let told = match alone {
            true => numbers
                .iter()
                .try_fold((None, Vec::new()), |(_, mut slots), number| {
                    let (viewer, slot) = self.change_alone(*number, read)?;
                    slots.push(slot);
                    Ok((viewer, slots))
                }),
            false => told,
        };
        let (viewer, slots) = told.map_err(|outcome| self.recorded("code_host", outcome))?;
        let viewer = self.viewer_asked(me, viewer)?;
        let mut taken: Vec<wit_site::ChangeDigest> = Vec::new();
        for (index, slot) in slots.into_iter().enumerate() {
            match (numbers.get(index), slot) {
                (None, Slot::Absent) | (None, Slot::NotFound) | (Some(_), Slot::NotFound) => {}
                (Some(asked), Slot::Node(named, change)) => {
                    self.held_to("code_host", &asked.to_string(), &named)?;
                    let change =
                        change.map_err(|word| self.recorded("code_host", Outcome::Unread(word)))?;
                    if change_taken(filter, viewer.as_deref(), &change)
                        && !taken.iter().any(|t| t.no == change.no)
                    {
                        taken.push(change);
                    }
                }
                _ => return Err(self.recorded("code_host", Outcome::Unread(Unread::Malformed))),
            }
        }
        let before = match alone {
            true => 1 + numbers.len(),
            false => 1,
        };
        let read = change_links::Read {
            named: true,
            ..of_list(before, room_beside(&taken))
        };
        list_settled(&mut self.links_asker(), taken.iter_mut().collect(), read)
            .map_err(|outcome| self.recorded("code_host", outcome))?;
        taken.retain(|change| change_taken(filter, viewer.as_deref(), change));
        taken.sort_by_key(|change| change.no.parse::<u64>().unwrap_or(u64::MAX));
        self.within("code_host", taken, bound)
    }

    /// The asker of the questions for links.
    fn links_asker(&self) -> IssueAsk {
        IssueAsk {
            port: "code_host",
            caller: self.caller.clone(),
        }
    }

    /// One change of several, asked alone (`PullByNumber`) and read as the
    /// reader of them all reads it: its slot, beside the account asking.
    fn change_alone(
        &self,
        number: u64,
        read: Reader<ByNumber>,
    ) -> Result<(Option<u64>, Slot<wit_site::ChangeDigest>), Outcome> {
        let mut call = no_words();
        call.variables = vec![("number".to_string(), number.to_string())];
        let (viewer, slots) = self.read_met(
            "code_host",
            "changes-number-alone",
            call,
            Some(NO_PROJECT),
            read,
        )?;
        let slot = slots.into_iter().next().unwrap_or(Slot::Absent);
        Ok((viewer, slot))
    }

    /// The walk of the whole releases list: the first page as today,
    /// and while a page's Link header names a next the walk asks the
    /// next page number, every release held once, a release the pages
    /// tell twice stopping the walk as `Unread(Inconsistent)`. The list
    /// ends on a page that names no next; more kept than the bound is
    /// `Unread(Cut)` with none of the list handed over, never a short
    /// list, and a list still saying more at [`RELEASE_PAGES_MAX`] pages
    /// is the cut too. Stops travel unrecorded like the tags walk's:
    /// [`CodeHost::releases`] records the word that stands.
    fn releases_walked(&self, bound: wit_site::Bound) -> Result<wit_site::WholeRelease, Stopped> {
        let size = bound.clamp(1, PAGE_SIZE_MAX);
        let mut taken: wit_site::WholeRelease = Vec::new();
        let mut seen: BTreeSet<String> = BTreeSet::new();
        let mut pages = 0usize;
        loop {
            let page = match self.read_words(
                "code_host",
                "releases",
                releases_words(size, pages + 1),
                crate::reads_rest::recent_releases,
            ) {
                Ok(page) => page,
                Err(outcome) => return Err(Stopped::Asked(outcome)),
            };
            pages += 1;
            for release in page.items {
                if !seen.insert(release.id.clone()) {
                    return Err(Stopped::Rule(Outcome::Unread(Unread::Inconsistent)));
                }
                taken.push(release);
            }
            if taken.len() > bound as usize {
                return Err(Stopped::Rule(Outcome::Unread(Unread::Cut)));
            }
            if !page.more {
                break;
            }
            if pages >= RELEASE_PAGES_MAX {
                return Err(Stopped::Rule(Outcome::Unread(Unread::Cut)));
            }
        }
        Ok(taken)
    }

    /// The walk of the whole tags list: the pages of `Tags` turned
    /// under the marks the pages themselves answered, the first page
    /// naming no cursor of its own. The first page pins the count the
    /// site says the list holds; a page whose count moved between the
    /// pages stopped the walk as moved, a cursor the pages repeat and a
    /// tag told twice stop it as `Unread(Inconsistent)` kept where they
    /// stand, and more taken than the bound, or a list still saying more
    /// at [`TAG_PAGES_MAX`] pages, stop it as `Unread(Cut)`: never a
    /// part of the list handed over as the whole. A page saying more
    /// names the cursor to read on from, of the host's own shape for
    /// the word or the ports' `Refused(Invalid)`.
    fn tags_walked(&self, bound: wit_site::Bound) -> Result<wit_site::WholeTag, Stopped> {
        let mut taken: wit_site::WholeTag = Vec::new();
        let mut seen: BTreeSet<String> = BTreeSet::new();
        let mut cursors: BTreeSet<String> = BTreeSet::new();
        let mut total: Option<u64> = None;
        let mut listed = 0usize;
        let mut pages = 0usize;
        let mut cursor: Option<String> = None;
        loop {
            let page = match self.read_words(
                "code_host",
                "tags",
                tags_call(cursor.as_deref()),
                read_tags_page,
            ) {
                Ok(page) => page,
                Err(outcome) => return Err(Stopped::Asked(outcome)),
            };
            pages += 1;
            match total {
                None => total = Some(page.total),
                Some(pin) if pin != page.total => return Err(Stopped::Drift),
                Some(_) => {}
            }
            listed += page.listed;
            for tag in page.tags {
                if !seen.insert(tag.name.clone()) {
                    return Err(Stopped::Rule(Outcome::Unread(Unread::Inconsistent)));
                }
                taken.push(tag);
            }
            if taken.len() > bound as usize {
                return Err(Stopped::Rule(Outcome::Unread(Unread::Cut)));
            }
            if !page.more {
                break;
            }
            let next = page
                .cursor
                .ok_or(Stopped::Rule(Outcome::Unread(Unread::Malformed)))?;
            crate::routes::check_value("cursor", &next)
                .map_err(|_| Stopped::Rule(Outcome::Refused(Refusal::Invalid)))?;
            if !cursors.insert(next.clone()) {
                return Err(Stopped::Rule(Outcome::Unread(Unread::Inconsistent)));
            }
            if pages >= TAG_PAGES_MAX {
                return Err(Stopped::Rule(Outcome::Unread(Unread::Cut)));
            }
            cursor = Some(next);
        }
        // A tag of no commit is listed by the site and left out here.
        if listed as u64 != total.unwrap_or_default() {
            return Err(Stopped::Drift);
        }
        Ok(taken)
    }

    /// The walk of all the check suites of the branch's head: the pages
    /// of `BranchChecksPage` from the first, as many as the count needs,
    /// and their runs folded as one list. Every page names the branch
    /// asked, one head and no suite twice, and the suites are as many as the
    /// count at the end; anything else is a head that moved between the
    /// pages. The count may grow where every suite's id is above the one
    /// before: a new suite has the highest id, so one that comes while the
    /// pages are read stands behind them and the walk reads on to it. A
    /// count that grows over suites in another order is a head that moved.
    /// A count over
    /// [`SUITES_MAX`](crate::reads_graphql::SUITES_MAX), or a list
    /// still saying more at [`SUITE_PAGES_MAX`] pages, is `Unread(Cut)`:
    /// never checks read from a part of the suites.
    fn suites_walked(&self, branch: &str) -> Result<crate::reads_graphql::HeadChecks, Stopped> {
        let mut pages: Vec<crate::reads_graphql::HeadPage> = Vec::new();
        let mut seen: BTreeSet<u64> = BTreeSet::new();
        let mut cursor: Option<String> = None;
        let (mut grew, mut ordered) = (false, true);
        loop {
            let read = self
                .read_words(
                    "code_host",
                    "branch-checks-page",
                    tags_call(cursor.as_deref()),
                    read_head_page,
                )
                .map_err(Stopped::Asked)?;
            let page = match read {
                Some((name, page)) if name == branch => {
                    page.map_err(|why| Stopped::Rule(Outcome::Unread(why)))?
                }
                _ => return Err(Stopped::Drift),
            };
            let before = pages.last().unwrap_or(&page);
            if before.head != page.head || before.total > page.total {
                return Err(Stopped::Drift);
            }
            grew |= before.total < page.total;
            for suite in &page.suites {
                ordered &= seen.last().is_none_or(|last| last < suite);
                if !seen.insert(*suite) {
                    return Err(Stopped::Drift);
                }
            }
            if grew && !ordered {
                return Err(Stopped::Drift);
            }
            let (total, more, next) = (page.total, page.more, page.next.clone());
            pages.push(page);
            let malformed = Stopped::Rule(Outcome::Unread(Unread::Malformed));
            let Some(more) = more else {
                return Err(malformed);
            };
            if !more {
                break;
            }
            if seen.len() as u64 >= total {
                return Err(Stopped::Drift);
            }
            if pages.len() as u64 >= SUITE_PAGES_MAX {
                return Err(Stopped::Rule(Outcome::Unread(Unread::Cut)));
            }
            let next = next.ok_or(malformed)?;
            crate::routes::check_value("cursor", &next)
                .map_err(|_| Stopped::Rule(Outcome::Refused(Refusal::Invalid)))?;
            cursor = Some(next);
        }
        if pages.last().map(|page| page.total) != Some(seen.len() as u64) {
            return Err(Stopped::Drift);
        }
        let first = pages.remove(0);
        crate::reads_graphql::head_checks(first, pages)
            .map_err(|why| Stopped::Rule(Outcome::Unread(why)))
    }
}

impl wit_site::GuestCodeHost for CodeHost {
    /// The code host realm's handle opens, bound to the host's instance
    /// and actor; the opening makes the handle and asks nothing of the
    /// site (10.2). The reads on it answer through the funnel, and the
    /// gates keep the ports' `Refused(Unsupported)` over what is not
    /// served.
    fn open(by: wit_site::Actor, caller: wit_site::Caller) -> Answer<wit_site::CodeHost> {
        Ok(wit_site::CodeHost::new(CodeHost {
            by: Some(by),
            caller: Some(caller),
            ..Default::default()
        }))
    }

    fn take_reports(&self) -> Vec<wit_site::Report> {
        self.reports.borrow_mut().drain()
    }

    /// The site's word for the cited item, as the tickets resource's
    /// `cite` answers it.
    fn cite(&self, what: wit_site::Cite) -> String {
        instance()
            .map(|_| crate::web_words::cite(&what, MARKER_RENDER))
            .unwrap_or_default()
    }

    /// The item's page, as the tickets resource's `link` answers it.
    fn link(&self, what: wit_site::Cite) -> Option<wit_site::WebLink> {
        instance().and_then(|words| crate::web_words::link(&words, &what))
    }

    /// What this handle's reads do not tell ([`untold`]), with no request.
    fn untold(&self) -> Vec<wit_site::Untold> {
        untold(self.by.as_ref())
    }

    /// The repository's rest read, its six words whole
    /// (`reads_rest::issue::facts`): the id the pin of a write handle
    /// holds is the repository's own number.
    fn facts(&self) -> Answer<wit_site::Facts> {
        let _call = in_call("code-host.facts");
        let mut host = IssueAsk {
            port: "code_host",
            caller: self.caller.clone(),
        };
        crate::reads_rest::issue::facts(&mut host)
            .map_err(|outcome| self.recorded("code_host", outcome))
    }

    /// A served persisted read: the body names `Branch` and gives no
    /// variable (the host fills the ref from the port call in flight),
    /// and the 2xx answer reads into the port's commit, None when the
    /// site holds no such branch. The name is checked before any
    /// request and the branch answered held to it ([`Handle::asked_ref`],
    /// [`Handle::held_to`]).
    fn branch(&self, name: wit_site::Branch) -> Answer<Option<wit_site::CommitId>> {
        let _call = in_call("code-host.branch");
        let prefix = crate::reads_graphql::HEADS;
        self.asked_ref("code_host", "branch", prefix, &name)?;
        let Some((answered, commit)) =
            self.read_words("code_host", "branch", no_words(), read_branch)?
        else {
            return Ok(None);
        };
        let commit = self.held("code_host", name.as_str(), answered.as_str(), commit)?;
        Ok(Some(commit))
    }

    /// The contents of one file at one revision, read over the rest
    /// API as the industry port reads it (`port/code_host.rs`,
    /// `file_of`, `src/reads_file.rs`): the contents read by path with
    /// the revision whole under `ref`, only a file kind answering — a
    /// folder's list, a symlink form or a submodule answers
    /// `NotFound` — a size past the caller's limit refusing
    /// `Unread(TooLarge)` with no second read taken, an inline base64
    /// answer decoding straight, and any other answer following the
    /// blob by the sha the first answer named, the blob's own sha held
    /// to it or the answer `Unread(Inconsistent)`; a blob that is not
    /// base64 or carries no content is `Unread(Malformed)`. Before any
    /// request: the path of no `..` segment, no leading slash, no query
    /// mark and no fragment mark, the revision whole by the table's
    /// `sha` and `ref` rules, and the limit a decimal size — the
    /// ports' `Refused(Invalid)`, recorded, with nothing asked. Every
    /// failure of the read is recorded as the port records them,
    /// through the same asker the other rest readers ride.
    fn file(&self, path: wit_site::RepoPath, at: wit_site::Rev, limit: String) -> Answer<Vec<u8>> {
        let _call = in_call("code-host.file");
        let mut host = IssueAsk {
            port: "code_host",
            caller: self.caller.clone(),
        };
        crate::reads_file::file(&mut host, path.as_str(), &at, limit.as_str())
            .map_err(|outcome| self.recorded("code_host", outcome))
    }

    /// A served persisted read: the body names `PullsList` and gives no
    /// variable but the page cursor the walk carries (the host fills the
    /// states, the head, the marks, the order and the direction from the
    /// port call in flight), and the list is read to its end by the
    /// realm half ([`crate::reads_changes::changes`]): every page's
    /// count the same, every change number once, the walk ending where
    /// the count is met, a thousand changes at most, the bound cutting
    /// what the caller will not take. A page the site gives no answer to, or
    /// one too large, is asked again on the list's twin: a smaller page of a
    /// list with bodies, and of a list without them a page that gives no
    /// merge state and no size. A change that cannot be read whole is no
    /// answer, fail closed. The filter is kept: what the pulls list
    /// cannot carry is refused before any request
    /// ([`change_filter_carried`]), and a list the site filtered that
    /// names a change of another state, head or mark than asked is
    /// `Unread(Inconsistent)` ([`all_asked`]).
    ///
    /// An author, closing blueprints, a merge time, an update time and
    /// more marks than one are filtered here, on the fields the list
    /// selects, as the factory's port filters them; an author of the
    /// handle's own reads the list beside the account asking
    /// (`PullsListViewer`), every page naming the asking account or the
    /// read failing `Unread(Malformed)`. The walk hands back what
    /// [`change_taken`] takes of every page it read, in the order of
    /// their numbers; the site narrows the pages by its own words alone
    /// (its labels taking any of several marks where the ask means every
    /// one, so the every-one holds stands here). Numbers read the
    /// changes by number (`PullsByNumber`, or `PullsByNumberViewer`
    /// beside the account asking), up to the document's ten aliases,
    /// each number answered the one asked or the read
    /// `Unread(Inconsistent)`; a number the site holds not is no change
    /// taken.
    ///
    /// Once the list is read, a change of more links than its page gave is
    /// asked for the rest ([`list_settled`]). One that is not whole then is
    /// left out, beside its word in the log; one whose branch is in the
    /// repository cuts the read instead.
    fn changes(
        &self,
        filter: wit_site::ChangeFilter,
        bound: wit_site::Bound,
    ) -> Answer<wit_site::WholeChangeDigest> {
        let _call = in_call("code-host.changes");
        checked_on(self, "code_host", change_filter_carried(&filter))?;
        if !filter.numbers.is_empty() {
            return self.changes_by_number(&filter, bound);
        }
        let me = matches!(filter.author, Some(world::Author::Me));
        let (operation, read): (&str, crate::reads_changes::PageReader) = match (me, filter.bodies)
        {
            (false, false) => (crate::reads_changes::PULLS_LIST, crate::reads_changes::page),
            (true, false) => (
                crate::reads_changes::PULLS_LIST_VIEWER,
                crate::reads_changes::page,
            ),
            (false, true) => (
                crate::reads_changes::PULLS_LIST_BODIES,
                crate::reads_changes::page_bodies,
            ),
            (true, true) => (
                crate::reads_changes::PULLS_LIST_VIEWER_BODIES,
                crate::reads_changes::page_bodies,
            ),
        };
        let filtered = filtered_by_the_component(&filter);
        let mut asker = self.links_asker();
        let mut asker = change_links::Counting::of(&mut asker);
        let mut asking: Option<String> = None;
        let mut keeps = |viewer: Option<&str>, change: &wit_site::ChangeDigest| -> bool {
            if asking.is_none() {
                asking = viewer.map(str::to_string);
            }
            !filtered || change_taken(&filter, viewer, change)
        };
        let mut changes = crate::reads_changes::changes(
            &mut asker, operation, &filter, me, bound, read, &mut keeps,
        )
        .map_err(|outcome| self.recorded("code_host", outcome))?;
        if !filtered && !all_asked(&filter, &changes) {
            return Err(self.recorded("code_host", Outcome::Unread(Unread::Inconsistent)));
        }
        let read = of_list(asker.asked, room_beside(&changes));
        list_settled(&mut asker, changes.iter_mut().collect(), read)
            .map_err(|outcome| self.recorded("code_host", outcome))?;
        changes.retain(|change| {
            !change_links::marked(change)
                && (!filtered || change_taken(&filter, asking.as_deref(), change))
        });
        self.within("code_host", changes, bound)
    }

    /// The pull request's rest read, its pages of conversation
    /// comments, files, reviews and review comments, and the one
    /// question beside them, each list whole up to the bound or
    /// `Unread(Cut)` (`reads_rest::issue::change`, the factory's
    /// `port/code_host/change.rs`); the number is checked before any
    /// request, a read that comes out `Unread(Inconsistent)` is made
    /// once more, and a conversation comment edited since it was
    /// written is refused as the blueprints' comments are.
    fn change(&self, no: wit_site::ChangeNo, bound: wit_site::Bound) -> Answer<wit_site::Change> {
        let _call = in_call("code-host.change");
        let mut host = IssueAsk {
            port: "code_host",
            caller: self.caller.clone(),
        };
        crate::reads_rest::issue::change(&mut host, &no, bound)
            .map_err(|outcome| self.recorded("code_host", outcome))
    }

    /// The files a change changes, whole: every page of the board
    /// document, up to the bound or the most GitHub lists, else
    /// `Unread(Cut)` (`reads_rest::issue::changed_files`). The number
    /// is checked before any request, and each request carries exactly
    /// that number beside the mark of the page before.
    fn changed_files(
        &self,
        no: wit_site::ChangeNo,
        bound: wit_site::Bound,
    ) -> Answer<wit_site::WholeChangedFile> {
        let _call = in_call("code-host.changed_files");
        let mut host = IssueAsk {
            port: "code_host",
            caller: self.caller.clone(),
        };
        crate::reads_rest::issue::changed_files(&mut host, &no, bound)
            .map_err(|outcome| self.recorded("code_host", outcome))
    }

    /// A served persisted read: the body names `PullEvents` and gives
    /// the number as the component's word (the host fills the cursor
    /// and nothing else from the port call in flight), and the 2xx
    /// answer reads into the ports' took of change events, in the
    /// site's order. The window whole reads on page after page to the
    /// activity's end
    /// ([`pull_events_whole`](crate::reads_windows::pull_events_whole)):
    /// more events than the bound, and an activity past the requests of
    /// one call, are `Unread(Cut)`. The
    /// window last walks the last document back from the newest, the
    /// pages carrying the component's number and cursor and the events
    /// keeping the site's order
    /// ([`pull_events_back`](crate::reads_windows::pull_events_back)),
    /// `more` told from the overshoot. The number is checked before any
    /// request, the request carries exactly it, and the pull request
    /// answered is held to it besides ([`Handle::asked_number`]).
    fn activity(
        &self,
        no: wit_site::ChangeNo,
        window: wit_site::Window,
    ) -> Answer<wit_site::TookChangeEvent> {
        let _call = in_call("code-host.activity");
        let number = self.asked_number("code_host", Some(&no))?;
        let mut host = IssueAsk {
            port: "code_host",
            caller: self.caller.clone(),
        };
        if let wit_site::Window::Last(wanted) = window {
            let (items, more) = crate::reads_windows::pull_events_back(
                &mut host,
                crate::reads_windows::PULL_EVENTS_LAST,
                number,
                wanted as usize,
                ASKED_PULL,
            )
            .map_err(|outcome| self.recorded("code_host", outcome))?;
            return Ok(wit_site::TookChangeEvent { items, more });
        }
        let bound = self.whole_window("code_host", &window)?;
        let items = crate::reads_windows::pull_events_whole(
            &mut host,
            crate::reads_windows::PULL_EVENTS,
            number,
            bound as usize,
            crate::reads_windows::WHOLE_PAGES,
            ASKED_PULL,
        )
        .map_err(|outcome| self.recorded("code_host", outcome))?;
        Ok(wit_site::TookChangeEvent { items, more: false })
    }

    /// The review bodies, oldest first, their ids rising, the pending
    /// review left out, whole up to the bound or `Unread(Cut)`
    /// (`reads_rest::issue::reviews`, the factory's
    /// `port/code_host/reviews.rs`).
    fn reviews(
        &self,
        no: wit_site::ChangeNo,
        bound: wit_site::Bound,
    ) -> Answer<wit_site::WholeChangeReview> {
        let _call = in_call("code-host.reviews");
        let mut host = IssueAsk {
            port: "code_host",
            caller: self.caller.clone(),
        };
        crate::reads_rest::issue::reviews(&mut host, &no, bound)
            .map_err(|outcome| self.recorded("code_host", outcome))
    }

    /// The notes reviewers left on the files, whole up to the bound or
    /// `Unread(Cut)` (`reads_rest::issue::review_comments`).
    fn review_comments(
        &self,
        no: wit_site::ChangeNo,
        bound: wit_site::Bound,
    ) -> Answer<wit_site::WholeReviewComment> {
        let _call = in_call("code-host.review_comments");
        let mut host = IssueAsk {
            port: "code_host",
            caller: self.caller.clone(),
        };
        crate::reads_rest::issue::review_comments(&mut host, &no, bound)
            .map_err(|outcome| self.recorded("code_host", outcome))
    }

    /// The conversation of the change: the issue-comment list of the
    /// same number, whole up to the bound or `Unread(Cut)`
    /// (`reads_rest::issue::conversation`).
    fn conversation(
        &self,
        no: wit_site::ChangeNo,
        bound: wit_site::Bound,
    ) -> Answer<wit_site::WholeComment> {
        let _call = in_call("code-host.conversation");
        let mut host = IssueAsk {
            port: "code_host",
            caller: self.caller.clone(),
        };
        crate::reads_rest::issue::conversation(&mut host, &no, bound)
            .map_err(|outcome| self.recorded("code_host", outcome))
    }

    /// Whether the account may write on the instance's own repository,
    /// read over the collaborator permission route the identity realm
    /// registered (the factory's `may_write_of`,
    /// `port/code_host/reviews.rs`): the one permission read of the
    /// handle's own repository, the name encoded for the path the same
    /// way the standing read encodes its login
    /// ([`crate::reads_identity::PERMISSION`]). Before any request: the
    /// name of the account, which stands in the path — a name outside
    /// the login shape is the ports' `Refused(Invalid)`, recorded, with
    /// nothing asked. `role_name` answers first, the legacy permission
    /// word only where it is absent, and every other arm reads by the
    /// two tables.
    fn may_write(&self, who: wit_site::Login) -> Answer<bool> {
        let _call = in_call("code-host.may_write");
        let check = routes::check_value("login", who.as_str()).map_err(|_| Refusal::Invalid);
        checked_on(self, "code_host", check)?;
        let call = Call {
            arguments: vec![("login".to_string(), who.to_string())],
            query: Vec::new(),
            variables: Vec::new(),
            body: None,
            trigger: None,
        };
        self.read_words("code_host", "may-write", call, read_may_write)
    }

    /// The checks of a commit, whole, as the checks reader reads them
    /// over the rest API (`reads_checks::checks`, the factory's
    /// `port/code_host/checks.rs` `checks_of`): the commit's check runs
    /// (`filter=all`, every run on the commit, `check_name` where the
    /// read asks one name) folded to the newest of each fold beside the
    /// newest state of each status context, whole up to the ports'
    /// bound or `Unread(Cut)`; the workflows and events of a held run of
    /// GitHub Actions come from one paged read of the commit's workflow
    /// runs, whose refusal is the ports' `Forbidden`. Before any
    /// request: the commit held to the table's own `sha` rule and an
    /// asked name to the word's length its route lists, the ports'
    /// `Refused(Invalid)`, recorded. Every failure of the read is
    /// recorded as the port records them, through the same asker the
    /// other rest readers ride.
    fn checks(&self, at: wit_site::CommitId, name: Option<String>) -> Answer<wit_site::Checks> {
        let _call = in_call("code-host.checks");
        let check = routes::check_value("sha", at.as_str())
            .map_err(|_| Refusal::Invalid)
            .and_then(|()| match name.as_deref() {
                None => Ok(()),
                Some(name) => routes::check_value("text(255)", name).map_err(|_| Refusal::Invalid),
            });
        checked_on(self, "code_host", check)?;
        let mut host = IssueAsk {
            port: "code_host",
            caller: self.caller.clone(),
        };
        crate::reads_checks::checks(&mut host, at.as_str(), name.as_deref())
            .map_err(|outcome| self.recorded("code_host", outcome))
    }

    /// A served persisted read: the body names `BranchChecks` and gives
    /// no variable, and the 2xx answer reads into the branch's head
    /// beside its checks, None when the site holds no such branch. That
    /// one question holds a hundred check suites. Where the head has more
    /// they are walked ([`CodeHost::suites_walked`]), once more from the
    /// first page where the head moved between two of them, and then
    /// `Unread(Inconsistent)`; more than
    /// [`SUITES_MAX`](crate::reads_graphql::SUITES_MAX) are `Unread(Cut)`
    /// from the count of the first answer, with nothing more asked. The
    /// document requires a check name, so every check of a branch (no
    /// name) cannot be asked: `Refused(Unsupported)`, recorded, before
    /// any request (the factory's document change, an optional check
    /// name, is named in `CHANGELOG.md`). The branch's name is checked
    /// before any request and the branch answered held to it
    /// ([`Handle::asked_ref`], [`Handle::held_to`]).
    fn branch_checks(
        &self,
        branch: wit_site::Branch,
        name: Option<String>,
    ) -> Answer<Option<(wit_site::CommitId, wit_site::Checks)>> {
        let _call = in_call("code-host.branch_checks");
        let named = if name.is_some() {
            Ok(())
        } else {
            Err(Refusal::Unsupported)
        };
        checked_on(self, "code_host", named)?;
        let prefix = crate::reads_graphql::HEADS;
        self.asked_ref("code_host", "branch-checks", prefix, &branch)?;
        let words = no_words();
        let Some((answered, read)) =
            self.read_words("code_host", "branch-checks", words, read_head_page)?
        else {
            return Ok(None);
        };
        let page = self.held("code_host", branch.as_str(), answered.as_str(), read)?;
        let total = page.total;
        let walked = match crate::reads_graphql::head_checks(page, Vec::new()) {
            Err(Unread::Cut) if total > SUITES_PAGE => match self.suites_walked(&branch) {
                Err(Stopped::Drift) => self.suites_walked(&branch),
                walked => walked,
            },
            read => read.map_err(|why| Stopped::Rule(Outcome::Unread(why))),
        };
        match walked {
            Ok(checks) => Ok(Some(checks)),
            Err(Stopped::Drift) => {
                Err(self.recorded("code_host", Outcome::Unread(Unread::Inconsistent)))
            }
            Err(Stopped::Rule(outcome)) => Err(self.recorded("code_host", outcome)),
            Err(Stopped::Asked(outcome)) => Err(outcome),
        }
    }

    /// A served persisted read: the body names `Tags`, and the whole
    /// list arrives by walking its pages under [`CodeHost::tags_walked`],
    /// the component giving the page mark alone from the second page.
    /// The one word that asks the whole read once more is the moved
    /// count: the second word then stands, whole or
    /// `Unread(Inconsistent)`; every other stop stands as told.
    fn tags(&self, bound: wit_site::Bound) -> Answer<wit_site::WholeTag> {
        let _call = in_call("code-host.tags");
        let walked = match self.tags_walked(bound) {
            Err(Stopped::Drift) => self.tags_walked(bound),
            other => other,
        };
        match walked {
            Ok(tags) => Ok(tags),
            Err(Stopped::Drift) => {
                Err(self.recorded("code_host", Outcome::Unread(Unread::Inconsistent)))
            }
            Err(Stopped::Rule(outcome)) => Err(self.recorded("code_host", outcome)),
            Err(Stopped::Asked(outcome)) => Err(outcome),
        }
    }

    /// The newest `first` tags, answered whole over the time-ordered
    /// document: the document asks with the instance's words alone (its
    /// text carries its own page of a hundred, the most one connection
    /// page answers, the way the tags document carries its hundred and
    /// the closed since document its fifty), and the standing recent
    /// page read answers it whole: a page that says more follows
    /// carries the cursor to read on from, a last page gives the count
    /// its nodes give, and what it cannot say is its own word, nothing
    /// half read. Above the answered page the ports' rule (tehas
    /// Decided 128): the timed tags keep the document's order — its
    /// time ordering is what answers the newest made first —, the
    /// untimed follow after them, each group keeping its order within
    /// itself, the list cut to the first asked, and `more` the page
    /// info's own word, never a guess. Before any request: a `first`
    /// of 0 asks none, which is no ask the port has, the ports'
    /// `Refused(Invalid)`, recorded, with nothing asked.
    fn recent_tags(&self, first: u32) -> Answer<wit_site::TookTag> {
        let _call = in_call("code-host.recent_tags");
        let check = if first == 0 {
            Err(Refusal::Invalid)
        } else {
            Ok(())
        };
        checked_on(self, "code_host", check)?;
        let took = self.read_words("code_host", "recent-tags", no_words(), read_recent_tags)?;
        let (mut items, untimed): (Vec<wit_site::Tag>, Vec<wit_site::Tag>) =
            took.items.into_iter().partition(|tag| tag.at.is_some());
        items.extend(untimed);
        items.truncate(first as usize);
        Ok(wit_site::TookTag {
            items,
            more: took.more,
        })
    }

    /// A served persisted read: the body names `OneTag` and gives no
    /// variable (the host fills the ref from the port call in flight),
    /// and the 2xx answer reads into the peeled commit the tag names.
    /// The name is checked before any request and the ref answered held
    /// to it ([`Handle::asked_ref`], [`Handle::held_to`]).
    fn resolve_tag(&self, name: wit_site::TagName) -> Answer<wit_site::CommitId> {
        let _call = in_call("code-host.resolve_tag");
        let prefix = crate::reads_graphql::TAGS;
        self.asked_ref("code_host", "resolve-tag", prefix, &name)?;
        let (answered, commit) =
            self.read_keyed("code_host", "resolve-tag", ASKED_REF, read_one_tag)?;
        self.held("code_host", name.as_str(), answered.as_str(), commit)
    }

    /// A served read: the caller's word is the list's size under the
    /// route's listed key; the 2xx answer reads into the ports' whole
    /// of releases by the walk of [`CodeHost::releases_walked`], and
    /// every other arm reads by the two tables. The one word that asks
    /// the whole walk once more is a release the pages told twice: a
    /// release published between two pages pushes the last one of a
    /// page onto the next, and the second word of the walk then stands,
    /// whole or `Unread(Inconsistent)`; every other stop stands as told.
    fn releases(&self, bound: wit_site::Bound) -> Answer<wit_site::WholeRelease> {
        let _call = in_call("code-host.releases");
        let walked = match self.releases_walked(bound) {
            Err(Stopped::Rule(Outcome::Unread(Unread::Inconsistent))) => {
                self.releases_walked(bound)
            }
            other => other,
        };
        match walked {
            Ok(releases) => Ok(releases),
            Err(Stopped::Rule(outcome)) => Err(self.recorded("code_host", outcome)),
            Err(Stopped::Drift) => {
                Err(self.recorded("code_host", Outcome::Unread(Unread::Inconsistent)))
            }
            Err(Stopped::Asked(outcome)) => Err(outcome),
        }
    }

    /// A served read: the caller's word is the size of the page under
    /// the route's listed keys, the first page of the list; the 2xx
    /// answer reads into the port's took of releases, `more` exactly
    /// where the Link header names a next page. A page holding more
    /// items than the size asked is no answer the page gives, the
    /// ports' `Unread(Malformed)`, recorded. A `first` of 0 asks none:
    /// the answer holds none and says the site holds more where the
    /// page it read held an item or a next page said so.
    fn recent_releases(&self, first: u32) -> Answer<wit_site::TookRelease> {
        let _call = in_call("code-host.recent_releases");
        let size = first.clamp(1, PAGE_SIZE_MAX);
        let call = Call {
            arguments: Vec::new(),
            query: first_page(first),
            variables: Vec::new(),
            body: None,
            trigger: None,
        };
        let took = self.read_words(
            "code_host",
            "recent-releases",
            call,
            crate::reads_rest::recent_releases,
        )?;
        self.at_most("code_host", took.items.len(), size)?;
        if first == 0 {
            return Ok(wit_site::TookRelease {
                items: Vec::new(),
                more: took.more || !took.items.is_empty(),
            });
        }
        Ok(took)
    }

    /// The site's latest release, or none where the site has none to
    /// mark ([`crate::reads_rest::issue::latest_release`]): the 404 of
    /// the latest read tells its two meanings apart by the one read of
    /// the repository, as the ticket's 404 does.
    fn latest_release(&self) -> Answer<Option<wit_site::Release>> {
        let _call = in_call("code-host.latest_release");
        let mut host = IssueAsk {
            port: "code_host",
            caller: self.caller.clone(),
        };
        crate::reads_rest::issue::latest_release(&mut host)
            .map_err(|outcome| self.recorded("code_host", outcome))
    }

    /// A served read: the caller's word is the tag, the one template
    /// variable the route asks; the 2xx answer reads into the release
    /// whole, and the release answered is held to the tag asked — the
    /// release of another tag disagrees with the asking,
    /// `Unread(Inconsistent)`, as a keyed read holds its item.
    fn release(&self, tag: wit_site::TagName) -> Answer<wit_site::Release> {
        let _call = in_call("code-host.release");
        let got = self.read_words(
            "code_host",
            "release",
            release_words(tag.as_str()),
            crate::reads_rest::release_one,
        )?;
        self.held_to("code_host", tag.as_str(), got.tag.as_str())?;
        Ok(got)
    }

    /// The changes since a cursor, oldest first up to the bound, on the
    /// realm half of the cursor and readers ([`crate::reads_delta`]):
    /// the pull requests the site lists, resuming at the page the
    /// cursor holds, and the comments on them from the repository's
    /// comments list. A comment stands on a change when the issue link
    /// its list row carries names one, and a change made between the
    /// two reads with a newer comment behind it stands for the next
    /// pass, which re-reads the items list whole: the cursor never
    /// moves past it (tehas-factory#5006). A cursor this module did not
    /// write is the ports' `Refused(Invalid)`, recorded, before any
    /// request; past the pages one list may read in a pass the read
    /// answers what it has, with `more`, never the cut. With no naming
    /// the read answers the ports' `Refused(Unsupported)` before any
    /// ask: whose items the comments stand on is a word of the named
    /// project.
    fn delta(
        &self,
        from: Option<wit_site::Cursor>,
        bound: wit_site::Bound,
    ) -> Answer<wit_site::ChangeDelta> {
        let _call = in_call("code-host.delta");
        let Some(words) = instance() else {
            return Err(self.recorded("code_host", Outcome::Refused(Refusal::Unsupported)));
        };
        let mut asker = self.links_asker();
        let mut host = |operation: &str, call: Call| {
            let (route, call) = super::tickets::delta_words(operation, call);
            asker.ask(&route, call)
        };
        let mut host = change_links::Counting::of(&mut host);
        let mut delta = crate::reads_delta::changes(&mut host, &words, from.as_deref(), bound)
            .map_err(|outcome| self.recorded("code_host", outcome))?;
        let comments: usize = delta
            .comments
            .iter()
            .map(|(_, comment)| held(comment))
            .sum();
        let room = room_beside(&delta.changes).saturating_sub(comments);
        let read = of_list(host.asked, room);
        list_settled(&mut host, delta.changes.iter_mut().collect(), read)
            .map_err(|outcome| self.recorded("code_host", outcome))?;
        // A change left out is passed by the cursor and given to no one;
        // the comments on it are given.
        delta.changes.retain(|change| !change_links::marked(change));
        Ok(delta)
    }

    /// A sink: the component answers the request that fetches the
    /// bytes and never holds them (10.2). Before any request: the
    /// caller's limit must be a size within the sink route's own byte
    /// limit, else the ports' `Refused(Invalid)`. The release of the
    /// tag is read as the release read reads it and held to the tag
    /// asked; the file named must be one of its assets, each held to
    /// its own words by [`crate::reads_rest::release_assets`], and no
    /// name may answer twice — a file the release does not list is
    /// `NotFound`, a name it lists twice is `Unread(Inconsistent)`,
    /// both recorded. The request is then the asset's own rest read,
    /// built by the one builder from the sink route with the asset's
    /// number as its only word; the host sends it through the gate,
    /// follows the site's redirect and streams the answer, and the
    /// gate follows a redirect only to a host its grant holds: the
    /// host's own line `let origin = self.grant.origin_of(&next)?`
    /// answers no such target, and the hop is refused, never sent.
    fn download(
        &self,
        tag: wit_site::TagName,
        file: wit_site::FileName,
        limit: String,
    ) -> Answer<wit_site::Outbound> {
        let _call = in_call("code-host.download");
        let Serving::Ask { mapping, operation } = serving("code_host", "download-file") else {
            return Err(self.recorded("code_host", Outcome::Refused(Refusal::Unsupported)));
        };
        checked_on(self, "code_host", sink_limit(mapping, &operation, &limit))?;
        let (answered, assets) = self.read_words(
            "code_host",
            "download",
            release_words(tag.as_str()),
            crate::reads_rest::release_assets,
        )?;
        self.held_to("code_host", tag.as_str(), answered.as_str())?;
        let mut hits = assets.iter().filter(|asset| asset.name == file.as_str());
        let Some(asset) = hits.next() else {
            return Err(self.recorded("code_host", Outcome::NotFound));
        };
        if hits.next().is_some() {
            return Err(self.recorded("code_host", Outcome::Unread(Unread::Inconsistent)));
        }
        let call = Call {
            arguments: vec![("asset".to_string(), asset.id.clone())],
            query: Vec::new(),
            variables: Vec::new(),
            body: None,
            trigger: None,
        };
        routes::request(mapping, &operation, &call)
            .map_err(|_| self.recorded("code_host", Outcome::Refused(Refusal::Invalid)))
    }

    /// A sink, like [`download`](wit_site::GuestCodeHost::download):
    /// the commit must be a whole object id, forty or sixty four
    /// lowercase hex bytes ([`full_object_id`]), and the limit a size
    /// within the route's own cap ([`sink_limit`]), both checked before
    /// any request, the ports' `Refused(Invalid)`; a short id is
    /// refused there and wants the whole of it. Nothing is asked of the
    /// site. The answer is the source tarball of the commit at that
    /// commit, its route's one word: the host sends it through the
    /// gate, follows the site's redirect to the source host only where
    /// its grant holds that host and streams the answer.
    fn archive(&self, at: wit_site::CommitId, limit: String) -> Answer<wit_site::Outbound> {
        let _call = in_call("code-host.archive");
        let Serving::Ask { mapping, operation } = serving("code_host", "archive") else {
            return Err(self.recorded("code_host", Outcome::Refused(Refusal::Unsupported)));
        };
        let check =
            full_object_id(at.as_str()).and_then(|()| sink_limit(mapping, &operation, &limit));
        checked_on(self, "code_host", check)?;
        let call = Call {
            arguments: vec![("ref".to_string(), at.to_string())],
            query: Vec::new(),
            variables: Vec::new(),
            body: None,
            trigger: None,
        };
        routes::request(mapping, &operation, &call)
            .map_err(|_| self.recorded("code_host", Outcome::Refused(Refusal::Invalid)))
    }

    /// A sink, like [`archive`](wit_site::GuestCodeHost::archive): the
    /// change's number and the limit ([`diff_limit`]) are checked before
    /// any request, the ports' `Refused(Invalid)`, and nothing is asked
    /// of the site. The answer is the request of the pull request's own
    /// path, on the diff's row: the host sends it with that row's
    /// `accept`, under the credential of the call (the factory's, or a
    /// person's own token where the call is that person's), and streams a
    /// 200 alone, so GitHub's 406 for a diff past its own bounds writes
    /// nothing and is never a short diff.
    fn diff(&self, no: wit_site::ChangeNo, limit: String) -> Answer<wit_site::Outbound> {
        let _call = in_call("code-host.diff");
        let Serving::Ask { mapping, operation } = serving("code_host", "diff") else {
            return Err(self.recorded("code_host", Outcome::Refused(Refusal::Unsupported)));
        };
        let number = self.asked_number("code_host", Some(no.as_str()))?;
        let check = if number == 0 {
            Err(Refusal::Invalid)
        } else {
            diff_limit(&limit)
        };
        checked_on(self, "code_host", check)?;
        let call = Call {
            arguments: vec![("number".to_string(), number.to_string())],
            query: Vec::new(),
            variables: Vec::new(),
            body: None,
            trigger: None,
        };
        routes::request(mapping, &operation, &call)
            .map_err(|_| self.recorded("code_host", Outcome::Refused(Refusal::Invalid)))
    }

    /// The ways the project's settings let a change merge, off the
    /// repository's rest read (`reads_rest::issue::merge_ways`), held to
    /// the project the host named. With no naming the read answers the
    /// ports' `Refused(Unsupported)` before any ask, as the delta does.
    fn merge_ways(&self) -> Answer<wit_site::MergeWays> {
        let _call = in_call("code-host.merge_ways");
        let Some(project) = instance() else {
            return Err(self.recorded("code_host", Outcome::Refused(Refusal::Unsupported)));
        };
        let mut host = IssueAsk {
            port: "code_host",
            caller: self.caller.clone(),
        };
        crate::reads_rest::issue::merge_ways(&mut host, &project)
            .map_err(|outcome| self.recorded("code_host", outcome))
    }

    /// The https clone link the repository's rest read gives
    /// (`reads_rest::issue::remote`), with no credential in it or beside
    /// it.
    fn remote(&self, access: wit_site::Access) -> Answer<wit_site::GitRemote> {
        let _call = in_call("code-host.remote");
        let mut host = IssueAsk {
            port: "code_host",
            caller: self.caller.clone(),
        };
        crate::reads_rest::issue::remote(&mut host, access)
            .map_err(|outcome| self.recorded("code_host", outcome))
    }
}
