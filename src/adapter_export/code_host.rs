use super::*;
use crate::reads_rest::issue::Ask;
use serde_json::Value;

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
    /// order of their numbers, each once.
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
        type ByNumber = (Option<u64>, Vec<Slot<wit_site::ChangeDigest>>);
        let (method, read): (&str, Reader<ByNumber>) = match (me, filter.bodies) {
            (false, false) => ("changes-numbers", read_pulls_by_number),
            (true, false) => ("changes-numbers-viewer", read_pulls_by_number),
            (false, true) => ("changes-numbers-bodies", read_pulls_by_number_bodies),
            (true, true) => ("changes-numbers-viewer-bodies", read_pulls_by_number_bodies),
        };
        let (viewer, slots) =
            self.read_asked("code_host", method, no_words(), Some(NO_PROJECT), read)?;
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
        taken.sort_by_key(|change| change.no.parse::<u64>().unwrap_or(u64::MAX));
        self.within("code_host", taken, bound)
    }
}

impl wit_site::GuestCodeHost for CodeHost {
    /// The code host realm's handle opens, bound to the host's instance
    /// and actor; the opening makes the handle and asks nothing of the
    /// site (10.2). The reads on it answer through the funnel, and the
    /// gates keep the ports' `Refused(Unsupported)` over what is not
    /// served.
    fn open(_by: wit_site::Actor, caller: wit_site::Caller) -> Answer<wit_site::CodeHost> {
        Ok(wit_site::CodeHost::new(CodeHost {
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

    /// The repository's rest read, its six words whole
    /// (`reads_rest::issue::facts`): the id the pin of a write handle
    /// holds is the repository's own number.
    fn facts(&self) -> Answer<wit_site::Facts> {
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
    /// the count is met, ten pages at most, the bound cutting what the
    /// caller will not take. A change that cannot be read whole is no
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
    fn changes(
        &self,
        filter: wit_site::ChangeFilter,
        bound: wit_site::Bound,
    ) -> Answer<wit_site::WholeChangeDigest> {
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
        let mut asker = IssueAsk {
            port: "code_host",
            caller: self.caller.clone(),
        };
        let mut keeps = |viewer: Option<&str>, change: &wit_site::ChangeDigest| -> bool {
            !filtered || change_taken(&filter, viewer, change)
        };
        let changes = crate::reads_changes::changes(
            &mut asker, operation, &filter, me, bound, read, &mut keeps,
        )
        .map_err(|outcome| self.recorded("code_host", outcome))?;
        if !filtered && !all_asked(&filter, &changes) {
            return Err(self.recorded("code_host", Outcome::Unread(Unread::Inconsistent)));
        }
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
        let mut host = IssueAsk {
            port: "code_host",
            caller: self.caller.clone(),
        };
        crate::reads_rest::issue::change(&mut host, &no, bound)
            .map_err(|outcome| self.recorded("code_host", outcome))
    }

    /// The files a change changes, whole: the number is checked before
    /// any request ([`Handle::asked_number`]) and the request carries
    /// exactly that number — the document (`BoardMoreFiles`) asks its
    /// change by a word of this component, and the first page names no
    /// cursor. Its answer selects no number of its change, so the
    /// request carrying the call's number alone is the hold there is:
    /// no word of the answer can disagree with the number asked, and
    /// none can answer for another change.
    fn changed_files(
        &self,
        no: wit_site::ChangeNo,
        bound: wit_site::Bound,
    ) -> Answer<wit_site::WholeChangedFile> {
        self.asked_number("code_host", Some(&no))?;
        let files = self.read_asked(
            "code_host",
            "changed-files",
            one_number(&no),
            Some(ASKED_PULL),
            read_changed_files,
        )?;
        self.within("code_host", files, bound)
    }

    /// A served persisted read: the body names `PullEvents` and gives
    /// the number as the component's word (the host fills the cursor
    /// and nothing else from the port call in flight), and the 2xx
    /// answer reads into the ports' took of change events, in the
    /// site's order. The window whole, one page: a page that says more
    /// follows, or more events than the bound, is `Unread(Cut)`. The
    /// window last walks the last document back from the newest, the
    /// pages carrying the component's number and cursor and the events
    /// keeping the site's order
    /// ([`pull_events_back`](crate::reads_windows::pull_events_back)),
    /// `more` told from the overshoot. The number is checked before any
    /// request, the request carries exactly it, and the pull request
    /// answered is held to it besides
    /// ([`Handle::asked_number`], [`Handle::read_asked`], [`Handle::held`]).
    fn activity(
        &self,
        no: wit_site::ChangeNo,
        window: wit_site::Window,
    ) -> Answer<wit_site::TookChangeEvent> {
        let number = self.asked_number("code_host", Some(&no))?;
        if let wit_site::Window::Last(wanted) = window {
            let mut host = IssueAsk {
                port: "code_host",
                caller: self.caller.clone(),
            };
            let (items, more) = crate::reads_windows::pull_events_back(
                &mut host,
                crate::reads_windows::PULL_EVENTS_LAST,
                number,
                wanted as usize,
                crate::reads_graphql::Asked::Vouched(&["repository", "pullRequest"]),
            )
            .map_err(|outcome| self.recorded("code_host", outcome))?;
            return Ok(wit_site::TookChangeEvent { items, more });
        }
        let bound = self.whole_window("code_host", &window)?;
        let (answered, item) = self.read_asked(
            "code_host",
            "activity",
            one_number(&no),
            Some(ASKED_PULL),
            read_activity,
        )?;
        let took = self.held("code_host", &number, &answered, item)?;
        if took.more {
            return Err(self.recorded("code_host", Outcome::Unread(Unread::Cut)));
        }
        let items = self.within("code_host", took.items, bound)?;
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
    /// beside its checks, None when the site holds no such branch. The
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
            self.read_words("code_host", "branch-checks", words, read_branch_checks)?
        else {
            return Ok(None);
        };
        let held = self.held("code_host", branch.as_str(), answered.as_str(), read)?;
        Ok(Some(held))
    }

    /// A served persisted read: the body names `Tags` and gives no
    /// variable, and the 2xx answer reads into the ports' whole of
    /// tags: no page that may hold more is answered as whole.
    fn tags(&self, bound: wit_site::Bound) -> Answer<wit_site::WholeTag> {
        let tags = self.read_words("code_host", "tags", no_words(), read_tags)?;
        self.within("code_host", tags, bound)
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
        let prefix = crate::reads_graphql::TAGS;
        self.asked_ref("code_host", "resolve-tag", prefix, &name)?;
        let (answered, commit) =
            self.read_keyed("code_host", "resolve-tag", ASKED_REF, read_one_tag)?;
        self.held("code_host", name.as_str(), answered.as_str(), commit)
    }

    /// A served read: the caller's word is the list's size under the
    /// route's listed key; the 2xx answer reads into the ports' whole
    /// of releases, and every other arm reads by the two tables. One
    /// page: a Link that names a next page, or more releases than the
    /// bound, is `Unread(Cut)`.
    fn releases(&self, bound: wit_site::Bound) -> Answer<wit_site::WholeRelease> {
        let releases = self.read_words(
            "code_host",
            "releases",
            releases_words(bound),
            crate::reads_rest::releases,
        )?;
        self.within("code_host", releases, bound)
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
        let Some(words) = instance() else {
            return Err(self.recorded("code_host", Outcome::Refused(Refusal::Unsupported)));
        };
        let mut asker = IssueAsk {
            port: "code_host",
            caller: self.caller.clone(),
        };
        let mut host = |operation: &str, call: Call| {
            let (route, call) = super::tickets::delta_words(operation, call);
            asker.ask(&route, call)
        };
        crate::reads_delta::changes(&mut host, &words, from.as_deref(), bound)
            .map_err(|outcome| self.recorded("code_host", outcome))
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

    /// The https clone link the repository's rest read gives
    /// (`reads_rest::issue::remote`), with no credential in it or beside
    /// it.
    fn remote(&self, access: wit_site::Access) -> Answer<wit_site::GitRemote> {
        let mut host = IssueAsk {
            port: "code_host",
            caller: self.caller.clone(),
        };
        crate::reads_rest::issue::remote(&mut host, access)
            .map_err(|outcome| self.recorded("code_host", outcome))
    }
}
