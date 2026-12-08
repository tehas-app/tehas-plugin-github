//! The export of the adapter world (spec 10.2): what the host calls.
//!
//! Every method of the three resources answers through one funnel,
//! [`answer`], and the funnel decides from the mapping alone: an
//! operation the mapping does not name, or one it names but that is not
//! yet readable, is not served, and the ports' `Refused(Unsupported)`
//! stands (10.2: ports not served answer as the trait says). Nothing here
//! answers from a guess: no number, name or link is made up at this seam.
//! The `readable` set is empty until the caller work (tehas-factory#3325)
//! registers the operations whose arguments the host fills and whose
//! answers this crate decodes; when it lands, the operations join
//! [`readable`] beside the port that owns them and the send path below
//! starts carrying requests to the shell.
//!
//! `cite`, `link` and `new_ticket_link` answer without asking the funnel:
//! they build no request at all (they name a web address, not a call),
//! and with no configuration to read them from they answer as unwired —
//! an empty cite, no link, an empty new-ticket link — which every reader
//! holds as "nothing to show", never as a refusal.
//!
//! The send path is compiled and linked even while `readable` is empty:
//! whether an operation asks it is a runtime lookup over the mapping, not
//! a constant, so the funnel's call of [`crate::routes::request`] and of
//! the shell's [`Transport`] stays a static edge, and the world's
//! `http.request` import survives the build (the recipe in `BUILD.md`
//! keeps link-time folding off for this reason).

use std::collections::BTreeSet;
use std::sync::OnceLock;

use tehas_ports::{Outcome, Refusal, Unread};

use crate::bindings::exports::tehas::adapter::site as wit_site;
use crate::routes::{self, Call};
use crate::transport::{self, Outbound, Transport};
use crate::wit_shell::Gate;

/// One method's answer, in the world's shape.
type Answer<T> = Result<T, wit_site::Outcome>;

/// The world's `site`: a realm is chosen by [`realms`](wit_site::Guest::realms)
/// and answered by one of the three resources below.
pub struct Site;

/// The identity realm's resource: accounts and standing, unwired.
pub struct Identity;

/// The tickets realm's resource: tickets, notes, marks, deltas, unwired.
pub struct Tickets;

/// The code host realm's resource: changes, checks, releases, unwired.
pub struct CodeHost;

/// The tickets realm's writes, unwired. This resource and the four below
/// are new in the world, and they wait for the caller work
/// (tehas-app/tehas-factory#3325): none opens, and every method that
/// answers an outcome asks [`answer`], so it is the ports'
/// `Refused(Unsupported)`.
pub struct TicketWrites;

/// The blueprints realm's reads, unwired (see [`TicketWrites`]).
pub struct Blueprints;

/// The blueprints realm's writes, unwired (see [`TicketWrites`]).
pub struct BlueprintWrites;

/// The code host realm's writes, unwired (see [`TicketWrites`]).
pub struct CodeHostWrites;

/// The joined reads, unwired (see [`TicketWrites`]).
pub struct Board;

/// The one answerer of [`Transport`], held by the shell, named here as
/// the sender the registration below keeps reachable.
type Ask = fn(&mut Gate, &Outbound) -> Result<transport::Answer, transport::Error>;

/// The registered answerer, as a [`Transport`]: what the funnel carries a
/// request through, so the same [`ask`] runs over the shell in the
/// component and over a fake host in the tests.
struct Shell(Ask);

impl Transport for Shell {
    fn request(&mut self, request: &Outbound) -> Result<transport::Answer, transport::Error> {
        (self.0)(&mut Gate, request)
    }
}

/// The shell's answerer, registered once by [`Site::realms`]. The
/// registration is not decoration: the world's `http.request` import
/// survives only while the call of it survives, and a call whose
/// condition the build can read as always-refused is folded out of the
/// component, taking the import with it. Naming the function where the
/// host always calls (the realms of the world) makes the import a fact
/// of the bytes rather than a fact of the optimiser's mood.
static SHELL: OnceLock<Ask> = OnceLock::new();

/// The mapping, parsed once from the committed bytes. A mapping that
/// would not parse answers every operation as not named, which is the
/// ports' `Refused(Unsupported)` — fail closed, never fail open. The
/// bytes themselves are pinned by the manifest test, so the empty case
/// cannot arrive from a build that passed it.
fn mapping() -> Option<&'static routes::Mapping> {
    static MAPPING: OnceLock<Option<routes::Mapping>> = OnceLock::new();
    MAPPING
        .get_or_init(|| routes::parse(include_str!("routes.json")).ok())
        .as_ref()
}

/// How many operations answer through the shell, the registration word
/// of the caller work (tehas-factory#3325): an operation joins
/// [`readable`] and raises this count together, never one without the
/// other. The load below is sequential-consistent, so no build may
/// reason about its value: the send path must stay linked whatever the
/// empty set reads as now, or the world's `http.request` import would
/// be folded out of the component and the host would have nothing to
/// vet (10.3, R13).
static SERVED: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// The operations that answer through the shell, by their mapping name
/// (`port.method`). Empty until the caller work (tehas-factory#3325):
/// each entry needs the host's instance words and query keys on its way
/// in and a decoder for its answer on its way out, and both arrive
/// there, together with the raising of [`SERVED`].
fn readable() -> &'static BTreeSet<String> {
    static READABLE: OnceLock<BTreeSet<String>> = OnceLock::new();
    READABLE.get_or_init(BTreeSet::new)
}

/// One call of the funnel: the mapping's answer for `port.method`, and
/// only where the operation is named and readable, the one request the
/// mapping builds for it carried to the host through the shell. The
/// caller's words are the caller work's to give (#3325); until then no
/// operation reaches [`ask`].
fn answer(port: &str, method: &str) -> wit_site::Outcome {
    let operation = format!("{port}.{method}");
    let refused = || crate::bindings::outcome_to_world(Outcome::Refused(Refusal::Unsupported));
    let Some(mapping) = mapping() else {
        return refused();
    };
    let served = SERVED.load(std::sync::atomic::Ordering::SeqCst);
    if mapping.route(&operation).is_none()
        || served == 0
        || !readable().contains(operation.as_str())
    {
        return refused();
    }
    let call = Call {
        arguments: Vec::new(),
        query: Vec::new(),
        variables: Vec::new(),
        body: None,
        trigger: None,
    };
    let mut shell = Shell(*SHELL.get_or_init(|| <Gate as Transport>::request));
    ask(&mut shell, mapping, &operation, &call)
}

/// The request the mapping builds for `operation` from the caller's
/// words, asked of `host` once. Words the request cannot be built from
/// are the plugin's own bad input and answer `Refused(Invalid)`: nothing
/// reaches the host.
fn ask<T: Transport>(
    host: &mut T,
    mapping: &routes::Mapping,
    operation: &str,
    call: &Call,
) -> wit_site::Outcome {
    match routes::request(mapping, operation, call) {
        Ok(request) => send(host, &request),
        Err(_) => crate::bindings::outcome_to_world(Outcome::Refused(Refusal::Invalid)),
    }
}

/// One request, asked of `host` once and never again on its own. An
/// answer of any status is the site's, read by the decode arm; until
/// decoding joins with #3325 it reads as bytes the component cannot read
/// (10.2's `Unread`), never as a made-up value. An error is the host's,
/// read by the one table, `transport::failure`.
fn send<T: Transport>(host: &mut T, request: &Outbound) -> wit_site::Outcome {
    let outcome = match host.request(request) {
        Ok(_) => Outcome::Unread(Unread::Malformed),
        Err(error) => transport::failure(error).outcome,
    };
    crate::bindings::outcome_to_world(outcome)
}

impl wit_site::Guest for Site {
    type Identity = Identity;
    type Tickets = Tickets;
    type CodeHost = CodeHost;
    type TicketWrites = TicketWrites;
    type Blueprints = Blueprints;
    type BlueprintWrites = BlueprintWrites;
    type CodeHostWrites = CodeHostWrites;
    type Board = Board;

    /// The three realms, in the order the manifest names them: the code
    /// host, an issues supplier that is not it, the tickets supplier.
    /// The call also registers the shell's answerer, which is where the
    /// world's `http.request` import keeps its place in the bytes (see
    /// [`SHELL`]).
    fn realms() -> Vec<wit_site::Realm> {
        SHELL.get_or_init(|| <Gate as Transport>::request);
        vec![
            wit_site::Realm::CodeHost,
            wit_site::Realm::Issues,
            wit_site::Realm::Tickets,
        ]
    }

    /// No call is made, so the meter has no row.
    fn meter() -> Vec<wit_site::MeterRow> {
        Vec::new()
    }

    /// Unwired, like the tickets resource's `cite`: a word this copy does
    /// not name answers `""`, which is never written.
    fn mark_name(_mark: wit_site::Mark) -> String {
        String::new()
    }

    /// Unwired: an adapter that writes no marker names every marker `""`.
    fn marker_text(_marker: wit_site::Marker) -> String {
        String::new()
    }
}

impl wit_site::GuestIdentity for Identity {
    /// Opening asks the funnel: identity is not served yet, so the
    /// host's `open` comes back refused, not with a made-up account.
    fn open(_by: wit_site::Actor, _caller: wit_site::Caller) -> Answer<wit_site::Identity> {
        Err(answer("identity", "open"))
    }

    fn take_reports(&self) -> Vec<wit_site::Report> {
        Vec::new()
    }

    fn me(&self) -> Answer<wit_site::Account> {
        Err(answer("identity", "me"))
    }

    fn standing(&self, _who: wit_site::AccountId) -> Answer<wit_site::Standing> {
        Err(answer("identity", "standing"))
    }

    fn account(&self, _who: wit_site::AccountId) -> Answer<wit_site::Account> {
        Err(answer("identity", "account"))
    }

    fn account_by_login(&self, _login: wit_site::Login) -> Answer<wit_site::Account> {
        Err(answer("identity", "account-by-login"))
    }

    fn is_organisation(&self, _name: wit_site::Login) -> Answer<bool> {
        Err(answer("identity", "is-organisation"))
    }

    fn assignable(&self, _who: wit_site::AccountId) -> Answer<bool> {
        Err(answer("identity", "assignable"))
    }

    fn sign_in_link(&self, _state: wit_site::SignInState) -> Answer<wit_site::WebLink> {
        Err(answer("identity", "sign-in-link"))
    }
}

impl wit_site::GuestTickets for Tickets {
    fn open(_by: wit_site::Actor, _caller: wit_site::Caller) -> Answer<wit_site::Tickets> {
        Err(answer("tickets", "open"))
    }

    fn take_reports(&self) -> Vec<wit_site::Report> {
        Vec::new()
    }

    /// Unwired: a cite is a web address built from configuration, not a
    /// call, and with nothing configured the honest word is the empty one.
    fn cite(&self, _what: wit_site::Cite) -> String {
        String::new()
    }

    /// Unwired, like [`cite`](wit_site::GuestTickets::cite): no link,
    /// which every reader holds as nothing to show.
    fn link(&self, _what: wit_site::Cite) -> Option<wit_site::WebLink> {
        None
    }

    fn ticket(
        &self,
        _key: wit_site::TicketKey,
        _depth: wit_site::Depth,
        _history: Option<wit_site::Window>,
    ) -> Answer<wit_site::Ticket> {
        Err(answer("tickets", "ticket"))
    }

    fn what_is(&self, _number: String) -> Answer<wit_site::Item> {
        Err(answer("tickets", "what-is"))
    }

    fn what_are(&self, _numbers: Vec<String>) -> Vec<(String, Answer<wit_site::Item>)> {
        let _ = answer("tickets", "what-are");
        Vec::new()
    }

    fn list(
        &self,
        _filter: wit_site::Filter,
        _bound: wit_site::Bound,
    ) -> Answer<wit_site::WholeTicketDigest> {
        Err(answer("tickets", "list"))
    }

    fn recent(&self, _filter: wit_site::Filter, _first: u32) -> Answer<wit_site::TookTicketDigest> {
        Err(answer("tickets", "recent"))
    }

    fn recently_closed(&self, _first: u32) -> Answer<wit_site::TookClosedTicket> {
        Err(answer("tickets", "recently-closed"))
    }

    fn count(&self, _filter: wit_site::Filter) -> Answer<String> {
        Err(answer("tickets", "count"))
    }

    fn several(
        &self,
        _keys: Vec<wit_site::TicketKey>,
    ) -> Vec<(wit_site::TicketKey, Answer<wit_site::TicketDigest>)> {
        let _ = answer("tickets", "several");
        Vec::new()
    }

    fn several_with_closers(
        &self,
        _keys: Vec<wit_site::TicketKey>,
    ) -> Vec<(wit_site::TicketKey, Answer<wit_site::WithCloser>)> {
        let _ = answer("tickets", "several-with-closers");
        Vec::new()
    }

    fn history(
        &self,
        _key: wit_site::TicketKey,
        _window: wit_site::Window,
        _only: Option<Vec<wit_site::HappenedKind>>,
    ) -> Answer<wit_site::TookTicketEvent> {
        Err(answer("tickets", "history"))
    }

    fn notes(
        &self,
        _key: wit_site::TicketKey,
        _window: wit_site::Window,
    ) -> Answer<wit_site::TookComment> {
        Err(answer("tickets", "notes"))
    }

    fn note_edits(
        &self,
        _id: wit_site::CommentId,
        _bound: wit_site::Bound,
    ) -> Answer<wit_site::WholeEdit> {
        Err(answer("tickets", "note-edits"))
    }

    fn blockers(&self, _key: wit_site::TicketKey) -> Answer<wit_site::WholeBlocker> {
        Err(answer("tickets", "blockers"))
    }

    fn parts(&self, _key: wit_site::TicketKey) -> Answer<wit_site::WholePart> {
        Err(answer("tickets", "parts"))
    }

    fn closed_since(
        &self,
        _filter: wit_site::Filter,
        _since: wit_site::At,
        _bound: wit_site::Bound,
    ) -> Answer<wit_site::WholeClosedTicket> {
        Err(answer("tickets", "closed-since"))
    }

    fn search(
        &self,
        _words: String,
        _within: wit_site::Within,
        _open: Option<bool>,
        _first: u32,
    ) -> Answer<wit_site::TookTicketDigest> {
        Err(answer("tickets", "search"))
    }

    fn filed_by(
        &self,
        _by: wit_site::AccountId,
        _since: wit_site::At,
        _bound: wit_site::Bound,
    ) -> Answer<wit_site::WholeFiled> {
        Err(answer("tickets", "filed-by"))
    }

    fn find_marked(
        &self,
        _mark: wit_site::Mark,
        _kind: wit_site::MarkerKind,
        _key: wit_site::MarkerKey,
        _open: Option<bool>,
    ) -> Answer<wit_site::WholeTicketKey> {
        Err(answer("tickets", "find-marked"))
    }

    fn kinds(&self) -> Answer<wit_site::WholeKind> {
        Err(answer("tickets", "kinds"))
    }

    fn marks(&self, _bound: wit_site::Bound) -> Answer<wit_site::WholeMarkHeld> {
        Err(answer("tickets", "marks"))
    }

    fn targets(&self, _bound: wit_site::Bound) -> Answer<wit_site::WholeTarget> {
        Err(answer("tickets", "targets"))
    }

    fn members(
        &self,
        _target: wit_site::TargetId,
        _bound: wit_site::Bound,
    ) -> Answer<wit_site::WholeTicketDigest> {
        Err(answer("tickets", "members"))
    }

    fn changed(
        &self,
        _since: Option<wit_site::ChangeToken>,
    ) -> Answer<(bool, wit_site::ChangeToken)> {
        Err(answer("tickets", "changed"))
    }

    fn delta(
        &self,
        _from: Option<wit_site::Cursor>,
        _bound: wit_site::Bound,
    ) -> Answer<wit_site::TicketDelta> {
        Err(answer("tickets", "delta"))
    }

    /// Unwired, like [`cite`](wit_site::GuestTickets::cite): an empty
    /// link, which the reader holds as "no page to open".
    fn new_ticket_link(&self, _title: String, _text: String) -> wit_site::WebLink {
        String::new()
    }
}

impl wit_site::GuestCodeHost for CodeHost {
    fn open(_by: wit_site::Actor, _caller: wit_site::Caller) -> Answer<wit_site::CodeHost> {
        Err(answer("code_host", "open"))
    }

    fn take_reports(&self) -> Vec<wit_site::Report> {
        Vec::new()
    }

    /// Unwired, as the tickets resource's `cite` is.
    fn cite(&self, _what: wit_site::Cite) -> String {
        String::new()
    }

    /// Unwired, as the tickets resource's `link` is.
    fn link(&self, _what: wit_site::Cite) -> Option<wit_site::WebLink> {
        None
    }

    fn facts(&self) -> Answer<wit_site::Facts> {
        Err(answer("code_host", "facts"))
    }

    fn branch(&self, _name: wit_site::Branch) -> Answer<Option<wit_site::CommitId>> {
        Err(answer("code_host", "branch"))
    }

    fn compare(
        &self,
        _base: wit_site::CommitId,
        _head: wit_site::CommitId,
    ) -> Answer<wit_site::Compared> {
        Err(answer("code_host", "compare"))
    }

    fn file(
        &self,
        _path: wit_site::RepoPath,
        _at: wit_site::Rev,
        _limit: String,
    ) -> Answer<Vec<u8>> {
        Err(answer("code_host", "file"))
    }

    fn changes(
        &self,
        _filter: wit_site::ChangeFilter,
        _bound: wit_site::Bound,
    ) -> Answer<wit_site::WholeChangeDigest> {
        Err(answer("code_host", "changes"))
    }

    fn change(&self, _no: wit_site::ChangeNo, _bound: wit_site::Bound) -> Answer<wit_site::Change> {
        Err(answer("code_host", "change"))
    }

    fn changed_files(
        &self,
        _no: wit_site::ChangeNo,
        _bound: wit_site::Bound,
    ) -> Answer<wit_site::WholeChangedFile> {
        Err(answer("code_host", "changed-files"))
    }

    fn activity(
        &self,
        _no: wit_site::ChangeNo,
        _window: wit_site::Window,
    ) -> Answer<wit_site::TookChangeEvent> {
        Err(answer("code_host", "activity"))
    }

    fn reviews(
        &self,
        _no: wit_site::ChangeNo,
        _bound: wit_site::Bound,
    ) -> Answer<wit_site::WholeChangeReview> {
        Err(answer("code_host", "reviews"))
    }

    fn review_comments(
        &self,
        _no: wit_site::ChangeNo,
        _bound: wit_site::Bound,
    ) -> Answer<wit_site::WholeReviewComment> {
        Err(answer("code_host", "review-comments"))
    }

    fn conversation(
        &self,
        _no: wit_site::ChangeNo,
        _bound: wit_site::Bound,
    ) -> Answer<wit_site::WholeComment> {
        Err(answer("code_host", "conversation"))
    }

    fn may_write(&self, _who: wit_site::Login) -> Answer<bool> {
        Err(answer("code_host", "may-write"))
    }

    fn checks(&self, _at: wit_site::CommitId, _name: Option<String>) -> Answer<wit_site::Checks> {
        Err(answer("code_host", "checks"))
    }

    fn branch_checks(
        &self,
        _branch: wit_site::Branch,
        _name: Option<String>,
    ) -> Answer<Option<(wit_site::CommitId, wit_site::Checks)>> {
        Err(answer("code_host", "branch-checks"))
    }

    fn tags(&self, _bound: wit_site::Bound) -> Answer<wit_site::WholeTag> {
        Err(answer("code_host", "tags"))
    }

    fn recent_tags(&self, _first: u32) -> Answer<wit_site::TookTag> {
        Err(answer("code_host", "recent-tags"))
    }

    fn resolve_tag(&self, _name: wit_site::TagName) -> Answer<wit_site::CommitId> {
        Err(answer("code_host", "resolve-tag"))
    }

    fn releases(&self, _bound: wit_site::Bound) -> Answer<wit_site::WholeRelease> {
        Err(answer("code_host", "releases"))
    }

    fn recent_releases(&self, _first: u32) -> Answer<wit_site::TookRelease> {
        Err(answer("code_host", "recent-releases"))
    }

    fn latest_release(&self) -> Answer<Option<wit_site::Release>> {
        Err(answer("code_host", "latest-release"))
    }

    fn release(&self, _tag: wit_site::TagName) -> Answer<wit_site::Release> {
        Err(answer("code_host", "release"))
    }

    fn changed(
        &self,
        _since: Option<wit_site::ChangeToken>,
    ) -> Answer<(bool, wit_site::ChangeToken)> {
        Err(answer("code_host", "changed"))
    }

    fn delta(
        &self,
        _from: Option<wit_site::Cursor>,
        _bound: wit_site::Bound,
    ) -> Answer<wit_site::ChangeDelta> {
        Err(answer("code_host", "delta"))
    }

    fn download(
        &self,
        _tag: wit_site::TagName,
        _file: wit_site::FileName,
        _limit: String,
    ) -> Answer<wit_site::Outbound> {
        Err(answer("code_host", "download"))
    }

    fn archive(&self, _at: wit_site::CommitId, _limit: String) -> Answer<wit_site::Outbound> {
        Err(answer("code_host", "archive"))
    }

    fn remote(&self, _access: wit_site::Access) -> Answer<wit_site::GitRemote> {
        Err(answer("code_host", "remote"))
    }
}

impl wit_site::GuestTicketWrites for TicketWrites {
    fn open(_by: wit_site::Actor, _caller: wit_site::Caller) -> Answer<wit_site::TicketWrites> {
        Err(answer("ticket_writes", "open"))
    }

    fn take_reports(&self) -> Vec<wit_site::Report> {
        Vec::new()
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
            stopped: Some((first, answer("ticket_writes", "apply"))),
        };
        (applied, None)
    }

    fn prepare(&self) -> Result<(), wit_site::Unprepared> {
        Err(wit_site::Unprepared {
            mark: None,
            why: answer("ticket_writes", "prepare"),
        })
    }

    fn prepare_one(&self, _mark: wit_site::Mark) -> Answer<()> {
        Err(answer("ticket_writes", "prepare-one"))
    }

    fn ensure_mark(&self, _spec: wit_site::MarkSpec) -> Answer<()> {
        Err(answer("ticket_writes", "ensure-mark"))
    }

    fn mark(&self, _key: wit_site::TicketKey, _mark: wit_site::Mark) -> Answer<()> {
        Err(answer("ticket_writes", "mark"))
    }

    fn unmark(&self, _key: wit_site::TicketKey, _mark: wit_site::Mark) -> Answer<()> {
        Err(answer("ticket_writes", "unmark"))
    }

    fn close(&self, _key: wit_site::TicketKey, _reason: wit_site::CloseReason) -> Answer<()> {
        Err(answer("ticket_writes", "close"))
    }

    fn close_at(
        &self,
        _key: wit_site::TicketKey,
        _reason: wit_site::CloseReason,
    ) -> Answer<Option<wit_site::At>> {
        Err(answer("ticket_writes", "close-at"))
    }

    fn note(
        &self,
        _key: wit_site::TicketKey,
        _body: String,
        _markers: Vec<wit_site::Marker>,
    ) -> Answer<wit_site::PostedCommentId> {
        Err(answer("ticket_writes", "note"))
    }

    fn file(&self, _new: wit_site::NewTicket) -> Answer<wit_site::PostedTicketKey> {
        Err(answer("ticket_writes", "file"))
    }

    fn edit(
        &self,
        _key: wit_site::TicketKey,
        _title: Option<String>,
        _text: Option<String>,
        _markers: wit_site::MarkerEdit,
        _since: wit_site::Revision,
    ) -> Answer<wit_site::WebLink> {
        Err(answer("ticket_writes", "edit"))
    }

    fn reopen(&self, _key: wit_site::TicketKey) -> Answer<()> {
        Err(answer("ticket_writes", "reopen"))
    }

    fn set_kind(&self, _key: wit_site::TicketKey, _kind: Option<wit_site::Kind>) -> Answer<()> {
        Err(answer("ticket_writes", "set-kind"))
    }

    fn set_priority(&self, _key: wit_site::TicketKey, _p: wit_site::Priority) -> Answer<()> {
        Err(answer("ticket_writes", "set-priority"))
    }

    fn wait_on(&self, _key: wit_site::TicketKey, _on: wit_site::Item) -> Answer<()> {
        Err(answer("ticket_writes", "wait-on"))
    }

    fn stop_waiting(&self, _key: wit_site::TicketKey, _on: wit_site::Item) -> Answer<()> {
        Err(answer("ticket_writes", "stop-waiting"))
    }

    fn assign(&self, _key: wit_site::TicketKey, _who: wit_site::AccountId) -> Answer<()> {
        Err(answer("ticket_writes", "assign"))
    }

    fn add_part(&self, _parent: wit_site::TicketKey, _child: wit_site::TicketKey) -> Answer<()> {
        Err(answer("ticket_writes", "add-part"))
    }

    fn remove_part(&self, _parent: wit_site::TicketKey, _child: wit_site::TicketKey) -> Answer<()> {
        Err(answer("ticket_writes", "remove-part"))
    }

    fn new_target(&self, _title: String, _due: Option<wit_site::At>) -> Answer<wit_site::TargetId> {
        Err(answer("ticket_writes", "new-target"))
    }

    fn edit_target(&self, _id: wit_site::TargetId, _edit: wit_site::TargetEdit) -> Answer<()> {
        Err(answer("ticket_writes", "edit-target"))
    }

    fn set_target(
        &self,
        _key: wit_site::TicketKey,
        _target: Option<wit_site::TargetId>,
    ) -> Answer<()> {
        Err(answer("ticket_writes", "set-target"))
    }
}

impl wit_site::GuestBlueprints for Blueprints {
    fn open(_by: wit_site::Actor, _caller: wit_site::Caller) -> Answer<wit_site::Blueprints> {
        Err(answer("blueprints", "open"))
    }

    fn take_reports(&self) -> Vec<wit_site::Report> {
        Vec::new()
    }

    /// Unwired, as the tickets resource's `cite` is.
    fn cite(&self, _what: wit_site::Cite) -> String {
        String::new()
    }

    /// Unwired, as the tickets resource's `link` is.
    fn link(&self, _what: wit_site::Cite) -> Option<wit_site::WebLink> {
        None
    }

    fn blueprint(
        &self,
        _no: wit_site::BlueprintNo,
        _depth: wit_site::Depth,
    ) -> Answer<wit_site::Blueprint> {
        Err(answer("blueprints", "blueprint"))
    }

    fn several(
        &self,
        _nos: Vec<wit_site::BlueprintNo>,
        _depth: wit_site::Depth,
    ) -> Vec<(wit_site::BlueprintNo, Answer<wit_site::Blueprint>)> {
        let _ = answer("blueprints", "several");
        Vec::new()
    }

    fn comments(
        &self,
        _no: wit_site::BlueprintNo,
        _bound: wit_site::Bound,
    ) -> Answer<wit_site::WholeComment> {
        Err(answer("blueprints", "comments"))
    }

    fn comments_by_id(
        &self,
        _ids: Vec<wit_site::CommentId>,
    ) -> Vec<(wit_site::CommentId, Answer<wit_site::Comment>)> {
        let _ = answer("blueprints", "comments-by-id");
        Vec::new()
    }

    fn body_edits(
        &self,
        _no: wit_site::BlueprintNo,
        _bound: wit_site::Bound,
    ) -> Answer<wit_site::WholeEdit> {
        Err(answer("blueprints", "body-edits"))
    }

    fn comment_edits(
        &self,
        _id: wit_site::CommentId,
        _bound: wit_site::Bound,
    ) -> Answer<wit_site::WholeEdit> {
        Err(answer("blueprints", "comment-edits"))
    }

    fn body_edits_of(
        &self,
        _nos: Vec<wit_site::BlueprintNo>,
        _bound: wit_site::Bound,
    ) -> Vec<(wit_site::BlueprintNo, Answer<wit_site::WholeEdit>)> {
        let _ = answer("blueprints", "body-edits-of");
        Vec::new()
    }

    fn body_edits_together(
        &self,
        _nos: Vec<wit_site::BlueprintNo>,
        _bound: wit_site::Bound,
    ) -> Answer<Vec<(wit_site::BlueprintNo, Answer<wit_site::WholeEdit>)>> {
        Err(answer("blueprints", "body-edits-together"))
    }

    fn comment_edits_of(
        &self,
        _ids: Vec<wit_site::CommentId>,
        _bound: wit_site::Bound,
    ) -> Vec<(wit_site::CommentId, Answer<wit_site::WholeEdit>)> {
        let _ = answer("blueprints", "comment-edits-of");
        Vec::new()
    }

    fn search(
        &self,
        _words: String,
        _within: wit_site::Within,
        _open: Option<bool>,
        _first: u32,
    ) -> Answer<wit_site::TookBlueprintHit> {
        Err(answer("blueprints", "search"))
    }

    fn attachments(&self, _no: wit_site::BlueprintNo) -> Answer<wit_site::WholeAttachment> {
        Err(answer("blueprints", "attachments"))
    }

    /// Unwired, as `cite` is: no request, and no attachment named.
    fn attachments_in(&self, _text: String) -> Vec<wit_site::Attachment> {
        Vec::new()
    }

    fn fetch(&self, _a: wit_site::AttachmentId, _limit: String) -> Answer<wit_site::Outbound> {
        Err(answer("blueprints", "fetch"))
    }

    fn changed(
        &self,
        _since: Option<wit_site::ChangeToken>,
    ) -> Answer<(bool, wit_site::ChangeToken)> {
        Err(answer("blueprints", "changed"))
    }

    fn delta(
        &self,
        _from: Option<wit_site::Cursor>,
        _bound: wit_site::Bound,
    ) -> Answer<wit_site::BlueprintDelta> {
        Err(answer("blueprints", "delta"))
    }
}

impl wit_site::GuestBlueprintWrites for BlueprintWrites {
    fn open(_by: wit_site::Actor, _caller: wit_site::Caller) -> Answer<wit_site::BlueprintWrites> {
        Err(answer("blueprint_writes", "open"))
    }

    fn take_reports(&self) -> Vec<wit_site::Report> {
        Vec::new()
    }

    fn open_blueprint(&self, _new: wit_site::NewBlueprint) -> Answer<wit_site::PostedBlueprintNo> {
        Err(answer("blueprint_writes", "open-blueprint"))
    }

    fn edit(
        &self,
        _no: wit_site::BlueprintNo,
        _title: Option<String>,
        _body: Option<String>,
        _markers: wit_site::MarkerEdit,
        _since: wit_site::Revision,
    ) -> Answer<wit_site::WebLink> {
        Err(answer("blueprint_writes", "edit"))
    }

    fn comment(
        &self,
        _no: wit_site::BlueprintNo,
        _body: String,
        _markers: Vec<wit_site::Marker>,
    ) -> Answer<wit_site::PostedCommentId> {
        Err(answer("blueprint_writes", "comment"))
    }

    fn edit_comment(
        &self,
        _id: wit_site::CommentId,
        _body: String,
        _markers: wit_site::MarkerEdit,
        _since: wit_site::Revision,
    ) -> Answer<wit_site::WebLink> {
        Err(answer("blueprint_writes", "edit-comment"))
    }

    fn close(&self, _no: wit_site::BlueprintNo, _done: bool) -> Answer<()> {
        Err(answer("blueprint_writes", "close"))
    }
}

impl wit_site::GuestCodeHostWrites for CodeHostWrites {
    fn open(_by: wit_site::Actor, _caller: wit_site::Caller) -> Answer<wit_site::CodeHostWrites> {
        Err(answer("code_host_writes", "open"))
    }

    fn take_reports(&self) -> Vec<wit_site::Report> {
        Vec::new()
    }

    fn open_change(&self, _new: wit_site::NewChange) -> Answer<wit_site::PostedChangeNo> {
        Err(answer("code_host_writes", "open-change"))
    }

    fn edit_change(
        &self,
        _no: wit_site::ChangeNo,
        _title: Option<String>,
        _body: Option<String>,
        _markers: wit_site::MarkerEdit,
    ) -> Answer<wit_site::WebLink> {
        Err(answer("code_host_writes", "edit-change"))
    }

    fn mark_change(&self, _no: wit_site::ChangeNo, _mark: wit_site::Mark) -> Answer<()> {
        Err(answer("code_host_writes", "mark-change"))
    }

    fn unmark_change(&self, _no: wit_site::ChangeNo, _mark: wit_site::Mark) -> Answer<()> {
        Err(answer("code_host_writes", "unmark-change"))
    }

    fn comment_change(
        &self,
        _no: wit_site::ChangeNo,
        _body: String,
        _markers: Vec<wit_site::Marker>,
    ) -> Answer<wit_site::PostedCommentId> {
        Err(answer("code_host_writes", "comment-change"))
    }

    fn close_change(&self, _no: wit_site::ChangeNo) -> Answer<()> {
        Err(answer("code_host_writes", "close-change"))
    }

    fn merge(
        &self,
        _no: wit_site::ChangeNo,
        _head: wit_site::CommitId,
        _how: wit_site::MergeHow,
    ) -> Answer<()> {
        Err(answer("code_host_writes", "merge"))
    }

    /// Nothing is made: the proposal stops at its first part, the branch.
    fn propose(
        &self,
        _p: wit_site::Proposal,
    ) -> Result<wit_site::Proposed, wit_site::AppliedProposalPart> {
        Err(wit_site::AppliedProposalPart {
            done: Vec::new(),
            stopped: Some((
                wit_site::ProposalPart::Branch,
                answer("code_host_writes", "propose"),
            )),
        })
    }

    fn tag(&self, _name: wit_site::TagName, _at: wit_site::CommitId) -> Answer<()> {
        Err(answer("code_host_writes", "tag"))
    }

    fn set_status(&self, _at: wit_site::CommitId, _status: wit_site::Status) -> Answer<()> {
        Err(answer("code_host_writes", "set-status"))
    }

    fn new_release(&self, _new: wit_site::NewRelease) -> Answer<wit_site::PostedReleaseId> {
        Err(answer("code_host_writes", "new-release"))
    }

    fn upload(
        &self,
        _release: wit_site::ReleaseId,
        _name: wit_site::FileName,
        _file: wit_site::Sum,
    ) -> Answer<()> {
        Err(answer("code_host_writes", "upload"))
    }

    fn publish_release(&self, _release: wit_site::ReleaseId) -> Answer<()> {
        Err(answer("code_host_writes", "publish-release"))
    }
}

impl wit_site::GuestBoard for Board {
    fn open(_by: wit_site::Actor, _caller: wit_site::Caller) -> Answer<wit_site::Board> {
        Err(answer("board", "open"))
    }

    fn take_reports(&self) -> Vec<wit_site::Report> {
        Vec::new()
    }

    fn open_work(
        &self,
        _ask: wit_site::BoardAsk,
        _bound: wit_site::Bound,
    ) -> Answer<wit_site::OpenWork> {
        Err(answer("board", "open-work"))
    }

    fn work_item(
        &self,
        _key: wit_site::TicketKey,
        _ask: wit_site::BoardAsk,
    ) -> Answer<wit_site::WorkItem> {
        Err(answer("board", "work-item"))
    }

    fn closed_work(
        &self,
        _ask: wit_site::BoardAsk,
        _since: wit_site::At,
        _bound: wit_site::Bound,
    ) -> Answer<wit_site::WholeTupleTicketKeyResultWorkItemOutcome> {
        Err(answer("board", "closed-work"))
    }

    fn target_work(
        &self,
        _ask: wit_site::BoardAsk,
        _target: wit_site::TargetId,
        _bound: wit_site::Bound,
    ) -> Answer<wit_site::WholeTupleTicketKeyResultWorkItemOutcome> {
        Err(answer("board", "target-work"))
    }

    fn open_changes(
        &self,
        _ask: wit_site::ChangeAsk,
        _bound: wit_site::Bound,
    ) -> Answer<wit_site::WholeChangeItem> {
        Err(answer("board", "open-changes"))
    }

    fn as_blockers(&self, _numbers: Vec<String>) -> Vec<(String, Answer<wit_site::Blocker>)> {
        let _ = answer("board", "as-blockers");
        Vec::new()
    }
}

crate::bindings::export!(Site with_types_in crate::bindings);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::transport::{failure, Answer, Error, Outbound, Rule};
    use wit_site::{
        GuestBlueprintWrites, GuestBlueprints, GuestBoard, GuestCodeHost, GuestCodeHostWrites,
        GuestIdentity, GuestTicketWrites, GuestTickets,
    };

    /// What every unwired method answers, in the world's words: the
    /// outcome is the world's own, shared through the outcome interface.
    fn refused(outcome: &wit_site::Outcome) {
        assert!(
            matches!(
                outcome,
                wit_site::Outcome::Refused(
                    crate::bindings::tehas::adapter::outcome::Refusal::Unsupported
                )
            ),
            "{outcome:?}"
        );
    }

    /// The three realms, in the order the manifest names them, so the
    /// host's realm of the instance meets the one the supplier answers.
    #[test]
    fn the_realms_are_the_manifests_three_in_order() {
        assert_eq!(
            <Site as wit_site::Guest>::realms(),
            vec![
                wit_site::Realm::CodeHost,
                wit_site::Realm::Issues,
                wit_site::Realm::Tickets,
            ]
        );
    }

    /// The committed mapping reads: the component can answer from it
    /// without a file, a network or a clock (10.2: the core is pure,
    /// these bytes are its whole knowledge of the routes).
    #[test]
    fn the_committed_mapping_reads() {
        assert!(mapping().is_some(), "the component cannot read its mapping");
    }

    /// Nothing is readable yet: the send path exists for the caller
    /// work (tehas-factory#3325) and answers nothing before it lands.
    #[test]
    fn nothing_answers_through_the_shell_yet() {
        assert!(readable().is_empty());
        assert_eq!(
            SERVED.load(std::sync::atomic::Ordering::SeqCst),
            0,
            "an operation answers while none is registered"
        );
    }

    /// The registration names the shell's own answerer: the function
    /// that carries a request to the world's `http.request` is the
    /// shell's `Gate`, held where the host always reaches (the realms).
    #[test]
    fn the_shell_answers_with_the_gate() {
        let ask: Ask = *SHELL.get_or_init(|| <Gate as Transport>::request);
        let want: Ask = <Gate as Transport>::request;
        assert!(std::ptr::fn_addr_eq(ask, want));
    }

    /// A method the mapping does not name at all answers as the trait
    /// says: the ports' `Refused(Unsupported)`.
    #[test]
    fn a_method_outside_the_mapping_refuses() {
        refused(&answer("identity", "me"));
        refused(&answer("code_host", "facts"));
    }

    /// A method the mapping names but nothing has wired answers the
    /// same way: naming a route is not serving it (10.2).
    #[test]
    fn a_named_but_unreadable_method_refuses() {
        refused(&answer("tickets", "notes"));
        refused(&answer("code_host", "releases"));
    }

    /// No resource opens: the host's `open` comes back refused, never
    /// with a made-up account (10.2).
    #[test]
    fn no_resource_opens_yet() {
        for outcome in [
            Identity::open(wit_site::Actor::Given(String::new()), String::new()).err(),
            Tickets::open(wit_site::Actor::Given(String::new()), String::new()).err(),
            CodeHost::open(wit_site::Actor::Given(String::new()), String::new()).err(),
        ] {
            let outcome = outcome.expect("an opening that is refused");
            refused(&outcome);
        }
    }

    /// The resources the world grew wait for the caller work
    /// (tehas-app/tehas-factory#3325): none opens, each refused as not
    /// served, never with a made-up handle (10.2).
    #[test]
    fn no_new_resource_opens_yet() {
        let by = || wit_site::Actor::Given(String::new());
        for outcome in [
            TicketWrites::open(by(), String::new()).err(),
            Blueprints::open(by(), String::new()).err(),
            BlueprintWrites::open(by(), String::new()).err(),
            CodeHostWrites::open(by(), String::new()).err(),
            Board::open(by(), String::new()).err(),
        ] {
            let outcome = outcome.expect("an opening that is refused");
            refused(&outcome);
        }
    }

    /// The code host's new reads answer through the funnel, the one the
    /// mapping names among them: naming a route is not serving it.
    #[test]
    fn the_code_hosts_new_reads_refuse() {
        let host = CodeHost;
        refused(
            &host
                .download(String::new(), String::new(), String::new())
                .expect_err("refused"),
        );
        refused(
            &host
                .archive(String::new(), String::new())
                .expect_err("refused"),
        );
        refused(&host.remote(wit_site::Access::Fetch).expect_err("refused"));
    }

    /// A step stops at its first part, in the world's order, with the
    /// refusal, and nothing is done or posted.
    #[test]
    fn a_step_stops_at_its_first_part_refused() {
        let step =
            |note: Option<String>, unmark: Vec<wit_site::Mark>, mark: Vec<wit_site::Mark>| {
                wit_site::Step {
                    note,
                    markers: Vec::new(),
                    unmark,
                    mark,
                    close: None,
                }
            };
        let m = wit_site::Mark::Unknown;
        for (given, first) in [
            (
                step(Some(String::new()), vec![m.clone()], Vec::new()),
                "Note",
            ),
            (step(None, vec![m.clone()], vec![m.clone()]), "Unmark"),
            (step(None, Vec::new(), vec![m.clone()]), "Mark"),
            (step(None, Vec::new(), Vec::new()), "Close"),
        ] {
            let (applied, posted) =
                TicketWrites.apply(wit_site::TicketKey::Number(String::new()), given);
            assert!(applied.done.is_empty());
            assert!(posted.is_none());
            let (part, outcome) = applied.stopped.expect("a step that stops");
            assert!(
                format!("{part:?}").starts_with(&format!("StepPart::{first}")),
                "{part:?}"
            );
            refused(&outcome);
        }
    }

    /// `prepare` fails before it tries a mark, refused.
    #[test]
    fn a_prepare_is_refused_before_any_mark() {
        let why = TicketWrites.prepare().expect_err("refused");
        assert!(why.mark.is_none());
        refused(&why.why);
    }

    /// A fake host: it keeps every request it is asked and answers each
    /// with the one answer it was given.
    struct Fake {
        asked: Vec<Outbound>,
        reply: Result<Answer, Error>,
    }

    impl Transport for Fake {
        fn request(&mut self, request: &Outbound) -> Result<Answer, Error> {
            self.asked.push(request.clone());
            self.reply.clone()
        }
    }

    fn fake(reply: Result<Answer, Error>) -> Fake {
        Fake {
            asked: Vec::new(),
            reply,
        }
    }

    fn status(status: u16) -> Result<Answer, Error> {
        Ok(Answer {
            status,
            headers: vec![("etag".to_string(), "\"a\"".to_string())],
            body: b"{}".to_vec(),
        })
    }

    /// The world's outcome as one comparable word.
    fn word(outcome: &wit_site::Outcome) -> String {
        format!("{outcome:?}")
    }

    /// The caller's words of one notes read.
    fn notes_call() -> Call {
        Call {
            arguments: vec![("number".to_string(), "12".to_string())],
            query: vec![("per_page".to_string(), "100".to_string())],
            variables: Vec::new(),
            body: None,
            trigger: None,
        }
    }

    /// Every field of the request reaches the host whole: the shell adds,
    /// drops and rewrites nothing on the way.
    #[test]
    fn every_outbound_field_crosses_whole() {
        let request = Outbound {
            origin: "api".to_string(),
            method: "PATCH".to_string(),
            path: "/repos/{owner}/{repo}/labels/{name}".to_string(),
            args: vec![("name".to_string(), "a/b c".to_string())],
            query: vec![("page".to_string(), "2".to_string())],
            headers: vec![("accept".to_string(), "application/json".to_string())],
            body: Some(b"{}".to_vec()),
        };
        let mut host = fake(status(200));
        let _ = send(&mut host, &request);
        assert_eq!(host.asked.len(), 1);
        let asked = &host.asked[0];
        assert_eq!(asked.origin, request.origin);
        assert_eq!(asked.method, request.method);
        assert_eq!(asked.path, request.path);
        assert_eq!(asked.args, request.args);
        assert_eq!(asked.query, request.query);
        assert_eq!(asked.headers, request.headers);
        assert_eq!(asked.body, request.body);
    }

    /// The request the mapping builds is the one the host is asked.
    #[test]
    fn the_mapping_s_request_reaches_the_host_unchanged() {
        let m = mapping().expect("the committed mapping");
        let mut host = fake(status(200));
        let _ = ask(&mut host, m, "tickets.notes", &notes_call());
        assert_eq!(host.asked.len(), 1);
        let asked = &host.asked[0];
        assert_eq!(asked.origin, "api");
        assert_eq!(asked.method, "GET");
        assert_eq!(asked.path, "/repos/{owner}/{repo}/issues/{number}/comments");
        assert_eq!(asked.args, vec![("number".to_string(), "12".to_string())]);
        assert_eq!(
            asked.query,
            vec![("per_page".to_string(), "100".to_string())]
        );
        assert!(asked.headers.is_empty());
        assert!(asked.body.is_none());
    }

    /// A status of any kind is an answer of the site, read by the decode
    /// arm, never by the host's error table: until decoding joins with
    /// tehas-factory#3325 every answer reads as bytes it cannot read.
    #[test]
    fn a_non_2xx_status_is_an_answer() {
        let unread = word(&crate::bindings::outcome_to_world(Outcome::Unread(
            Unread::Malformed,
        )));
        for code in [200, 204, 304, 404, 422, 500, 503] {
            assert_eq!(
                word(&send(
                    &mut fake(status(code)),
                    &Outbound {
                        origin: "api".to_string(),
                        method: "GET".to_string(),
                        path: "/".to_string(),
                        args: Vec::new(),
                        query: Vec::new(),
                        headers: Vec::new(),
                        body: None,
                    }
                )),
                unread,
                "{code}"
            );
        }
    }

    /// Each error of the host answers as its named outcome, and the
    /// adapter asks once: it never sends a request again on its own.
    #[test]
    fn an_error_answers_as_its_named_outcome_and_is_never_retried() {
        use crate::bindings::tehas::adapter::outcome::Sent as WorldSent;
        let m = mapping().expect("the committed mapping");
        for error in [
            Error::Refused(Rule::Route),
            Error::RefusedAfterSend(Rule::Writes),
            Error::Timeout(WorldSent::Maybe),
            Error::Unavailable(WorldSent::No),
            Error::TooLarge,
            Error::Cut,
            Error::Spent,
        ] {
            let mut host = fake(Err(error));
            let got = ask(&mut host, m, "tickets.notes", &notes_call());
            let want = crate::bindings::outcome_to_world(failure(error).outcome);
            assert_eq!(word(&got), word(&want), "{error:?}");
            assert_eq!(host.asked.len(), 1, "{error:?} was asked again");
        }
    }

    /// The plugin's own bad input reaches no host: it answers as an
    /// invalid input, never as a port not served.
    #[test]
    fn the_plugins_own_bad_input_is_refused_as_invalid() {
        let m = mapping().expect("the committed mapping");
        let mut host = fake(status(200));
        let mut bad = notes_call();
        bad.arguments.clear();
        let got = ask(&mut host, m, "tickets.notes", &bad);
        assert!(host.asked.is_empty());
        assert!(
            matches!(
                got,
                wit_site::Outcome::Refused(
                    crate::bindings::tehas::adapter::outcome::Refusal::Invalid
                )
            ),
            "{got:?}"
        );
    }

    /// The two resources that carry reports answer none, and the three
    /// unwired web words answer as nothing to show, never as a refusal.
    #[test]
    fn reports_and_web_words_answer_as_unwired() {
        assert!(Tickets::take_reports(&Tickets).is_empty());
        assert!(CodeHost::take_reports(&CodeHost).is_empty());
        assert_eq!(
            Tickets::new_ticket_link(&Tickets, String::new(), String::new()),
            ""
        );
    }
}

/// Kani proofs of the funnel's pure part (#6): the request a call
/// builds is asked of the host once and never again, the host's answer
/// reads by the one table, and words the request cannot be built from
/// reach no host and answer `Refused(Invalid)`.
#[cfg(kani)]
mod proofs {
    use super::*;
    use crate::bindings::tehas::adapter::outcome as world;
    use crate::transport::proofs::any_error;
    use crate::transport::{failure, Error};

    /// Two outcomes of the world are the same case with the same words.
    fn same(a: &world::Outcome, b: &world::Outcome) -> bool {
        match (a, b) {
            (world::Outcome::NotFound, world::Outcome::NotFound)
            | (world::Outcome::Forbidden, world::Outcome::Forbidden)
            | (world::Outcome::SignedOut, world::Outcome::SignedOut) => true,
            (world::Outcome::Conflict(x), world::Outcome::Conflict(y)) => x == y,
            (world::Outcome::Refused(x), world::Outcome::Refused(y)) => x == y,
            (world::Outcome::Unread(x), world::Outcome::Unread(y)) => x == y,
            (world::Outcome::Spent(x), world::Outcome::Spent(y)) => {
                x.pool == y.pool && x.until == y.until
            }
            (world::Outcome::Unavailable(x), world::Outcome::Unavailable(y)) => {
                x.why == y.why && x.sent == y.sent
            }
            _ => false,
        }
    }

    /// A fake host: it counts what it is asked, keeps whether the
    /// request it was asked is `want`, and answers with the one reply it
    /// holds: an answer of a status with no headers and no body, or an
    /// error of the host. It copies nothing of the request: the proof
    /// compares in place.
    struct Fake<'a> {
        asked: usize,
        as_built: bool,
        want: &'a Outbound,
        reply: Result<u16, Error>,
    }

    impl Transport for Fake<'_> {
        fn request(&mut self, request: &Outbound) -> Result<transport::Answer, Error> {
            self.asked += 1;
            self.as_built = request.origin == self.want.origin
                && request.method == self.want.method
                && request.path == self.want.path
                && request.args == self.want.args
                && request.query == self.want.query
                && request.headers == self.want.headers
                && request.body == self.want.body;
            self.reply.map(|status| transport::Answer {
                status,
                headers: Vec::new(),
                body: Vec::new(),
            })
        }
    }

    /// A reply of the host, chosen freely: an answer of any status, or any error.
    fn any_reply() -> Result<u16, Error> {
        if kani::any() {
            Ok(kani::any())
        } else {
            Err(any_error())
        }
    }

    /// The outcome the funnel owes for one reply: an answer of any status
    /// is the site's and reads as bytes the component cannot read yet;
    /// an error reads by `transport::failure`.
    fn owed(reply: Result<u16, Error>) -> world::Outcome {
        crate::bindings::outcome_to_world(match reply {
            Ok(_) => Outcome::Unread(Unread::Malformed),
            Err(error) => failure(error).outcome,
        })
    }

    /// One request is asked of the host exactly once, as it is, and the
    /// reply reads as owed. Every reply: any status, any error.
    #[kani::proof]
    #[kani::unwind(40)]
    fn a_request_is_asked_once_and_read_by_the_table() {
        let request = Outbound {
            origin: "api".to_string(),
            method: "GET".to_string(),
            path: "/repos/{owner}/{repo}/releases".to_string(),
            args: Vec::new(),
            query: Vec::new(),
            headers: Vec::new(),
            body: None,
        };
        let reply = any_reply();
        let mut host = Fake {
            asked: 0,
            as_built: false,
            want: &request,
            reply,
        };
        let got = send(&mut host, &request);
        assert!(host.asked == 1);
        assert!(host.as_built);
        assert!(same(&got, &owed(reply)));
    }

    /// What the funnel's build proof puts in place of `routes::request`:
    /// a builder that builds, and builds the one request below.
    fn builds(
        _mapping: &routes::Mapping,
        _operation: &str,
        _call: &Call,
    ) -> Result<Outbound, String> {
        Ok(the_request())
    }

    /// What the funnel's refusal proof puts in place of
    /// `routes::request`: a builder that refuses the caller's words.
    fn refuses(
        _mapping: &routes::Mapping,
        _operation: &str,
        _call: &Call,
    ) -> Result<Outbound, String> {
        Err(String::new())
    }

    /// The request of the funnel proofs.
    fn the_request() -> Outbound {
        Outbound {
            origin: "api".to_string(),
            method: "GET".to_string(),
            path: "/{o}/{n}".to_string(),
            args: vec![("n".to_string(), "1".to_string())],
            query: Vec::new(),
            headers: Vec::new(),
            body: None,
        }
    }

    /// The words of the funnel proofs: the funnel hands them to the
    /// builder and reads nothing of them itself.
    fn the_words() -> (routes::Mapping, Call) {
        let mapping = routes::Mapping {
            mapping: routes::MAPPING,
            origins: Vec::new(),
            routes: Vec::new(),
        };
        let call = Call {
            arguments: Vec::new(),
            query: Vec::new(),
            variables: Vec::new(),
            body: None,
            trigger: None,
        };
        (mapping, call)
    }

    /// Where the builder builds, the funnel asks the host once, with
    /// that very request, and the reply reads as owed. Every reply of
    /// the host.
    #[kani::proof]
    #[kani::stub(crate::routes::request, builds)]
    #[kani::unwind(12)]
    fn the_funnel_sends_what_the_builder_built_once() {
        let (mapping, call) = the_words();
        let want = the_request();
        let reply = any_reply();
        let mut host = Fake {
            asked: 0,
            as_built: false,
            want: &want,
            reply,
        };
        let got = ask(&mut host, &mapping, "op", &call);
        assert!(host.asked == 1);
        assert!(host.as_built);
        assert!(same(&got, &owed(reply)));
    }

    /// Where the builder refuses the caller's words, the funnel asks no
    /// host and answers `Refused(Invalid)`. Every reply the host would
    /// have given.
    #[kani::proof]
    #[kani::stub(crate::routes::request, refuses)]
    #[kani::unwind(12)]
    fn the_funnel_refuses_unbuildable_words_and_asks_no_one() {
        let (mapping, call) = the_words();
        let want = the_request();
        let reply = any_reply();
        let mut host = Fake {
            asked: 0,
            as_built: false,
            want: &want,
            reply,
        };
        let got = ask(&mut host, &mapping, "op", &call);
        assert!(host.asked == 0);
        assert!(matches!(
            got,
            world::Outcome::Refused(world::Refusal::Invalid)
        ));
    }
}
