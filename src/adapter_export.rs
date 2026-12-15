//! The export of the adapter world (spec 10.2): what the host calls.
//!
//! Every method of the three resources answers through one funnel,
//! [`answer`], and the funnel decides from the mapping alone: an
//! operation the mapping does not name, or one it names but that is not
//! readable, is not served, and the ports' `Refused(Unsupported)`
//! stands (10.2: ports not served answer as the trait says). Nothing here
//! answers from a guess: no number, name or link is made up at this seam.
//! The `readable` set holds the served reads of the caller work
//! (tehas-factory#3325): [`SERVED_READS`] names each beside the port and
//! method it answers and the operation of the mapping it calls, the
//! raising of [`SERVED`] comes in the same breath, and the send path
//! below carries their requests to the shell. A served read joins the
//! list only when the component answers it whole: its method gives the
//! call its words, and a typed reader reads the 2xx answer into the
//! ports' value, so no served read answers `Unread` for a body that
//! reads. The graphql reads ask through the persisted operations of the
//! corpus: their bodies name the operation, never a document, and give
//! no variable: the host fills every variable of a persisted operation,
//! the owner and the name from the instance and the rest from the port
//! call in flight.
//!
//! `cite`, `link`, `new_ticket_link` and `attachments_in` answer without
//! asking the funnel: they build no request at all (they name a web
//! address, not a call), and they build it from the instance words the
//! host names through `configure-instance` (the web words are
//! `crate::web_words`). A host that names no instance, or names words
//! that are no repository, keeps every one of them answering as unwired,
//! never as a refusal: an empty cite and no link, which a reader holds as
//! nothing to show, no file named in a text, and for the new ticket link
//! the reserved link `https://adapter.invalid/` (RFC 6761), which keeps
//! the web link rule and opens nothing, and which a reader shows as no
//! page. The meter is the meter of an instance too: with no naming there
//! is no instance to meter, and it answers no row.
//!
//! The send path is compiled and linked even while `readable` is empty:
//! whether an operation asks it is a runtime lookup over the mapping, not
//! a constant, so the funnel's call of [`crate::routes::request`] and of
//! the shell's [`Transport`] stays a static edge, and the world's
//! `http.request` import survives the build (the recipe in `BUILD.md`
//! keeps link-time folding off for this reason).

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::OnceLock;

use tehas_ports::{Outcome, Pool, Refusal, Unread};

use crate::bindings::exports::tehas::adapter::site as wit_site;
use crate::bindings::tehas::adapter::outcome as world;
use crate::reads_graphql::{Asked, Slot, ALIASES};
use crate::routes::{self, Call};
use crate::status;
use crate::transport::{self, Outbound, Transport};
use crate::wit_shell::Gate;
use crate::writes_marks::mark_words;
use crate::writes_rest::{Did, Writer};
use crate::{writes_blueprints, writes_change, writes_marks, writes_tickets};

/// One method's answer, in the world's shape.
type Answer<T> = Result<T, wit_site::Outcome>;

/// The world's `site`: a realm is chosen by [`realms`](wit_site::Guest::realms)
/// and answered by one of the three resources below.
pub struct Site;

/// The identity realm's resource: accounts and standing. The handle
/// opens; each read answers through the funnel, refused while the
/// mapping holds no route for it.
#[derive(Default)]
pub struct Identity {
    reports: RefCell<Reports>,
    /// The caller name the handle was opened by: the name its
    /// calls are metered under.
    caller: Option<wit_site::Caller>,
}

/// The tickets realm's resource: tickets, notes, marks, deltas. The
/// handle opens; each read answers through the funnel, refused while
/// the mapping holds no route for it.
#[derive(Default)]
pub struct Tickets {
    reports: RefCell<Reports>,
    /// The caller name the handle was opened by: the name its
    /// calls are metered under.
    caller: Option<wit_site::Caller>,
}

/// The code host realm's resource: changes, checks, releases. The
/// handle opens; each read answers through the funnel, refused while
/// the mapping holds no route for it.
#[derive(Default)]
pub struct CodeHost {
    reports: RefCell<Reports>,
    /// The caller name the handle was opened by: the name its
    /// calls are metered under.
    caller: Option<wit_site::Caller>,
}

/// The tickets realm's writes. The handle opens, bound to the actor the
/// host names; this resource and the two below (the blueprint writes and
/// the code host writes) answer each write the release serves through
/// its realm module ([`Writes::wrote`]), and every other method through
/// [`Handle::answered`], the ports' `Refused(Unsupported)` with no
/// request. A realm module not yet filled refuses the same way.
#[derive(Default)]
pub struct TicketWrites {
    reports: RefCell<Reports>,
    by: Option<wit_site::Actor>,
    /// The caller name the handle was opened by: the name its
    /// calls are metered under.
    caller: Option<wit_site::Caller>,
}

/// The blueprints realm's reads. The handle opens; each read answers
/// through the funnel, refused while the mapping holds no route for it.
#[derive(Default)]
pub struct Blueprints {
    reports: RefCell<Reports>,
    /// The caller name the handle was opened by: the name its
    /// calls are metered under.
    caller: Option<wit_site::Caller>,
}

/// The blueprints realm's writes (see [`TicketWrites`]).
#[derive(Default)]
pub struct BlueprintWrites {
    reports: RefCell<Reports>,
    by: Option<wit_site::Actor>,
    /// The caller name the handle was opened by: the name its
    /// calls are metered under.
    caller: Option<wit_site::Caller>,
}

/// The code host realm's writes (see [`TicketWrites`]).
#[derive(Default)]
pub struct CodeHostWrites {
    reports: RefCell<Reports>,
    by: Option<wit_site::Actor>,
    /// The caller name the handle was opened by: the name its
    /// calls are metered under.
    caller: Option<wit_site::Caller>,
}

/// The joined reads. The handle opens; each read answers through the
/// funnel, refused while the mapping holds no route for it.
#[derive(Default)]
pub struct Board {
    reports: RefCell<Reports>,
    /// The caller name the handle was opened by: the name its
    /// calls are metered under.
    caller: Option<wit_site::Caller>,
}

/// The one answerer of [`Transport`], held by the shell, named here as
/// the sender the registration below keeps reachable.
type Ask = fn(&mut Gate, &Outbound) -> Result<transport::Answer, transport::Error>;

/// The registered answerer, as a [`Transport`]: what the funnel carries a
/// request through, so the same [`ask`] runs over the shell in the
/// component and over a fake host in the tests.
///
/// The shell also stands for the call the host made: the requests it
/// carries are metered as its call, one call and one point apiece,
/// under the caller the handle opened by, the port of the call and the
/// pool the route names. This is the host's own count of its handles:
/// the host meters a read handle's requests by the pool its routes name
/// and a write handle's every request, its reads included, on the one
/// writes line of the realm's port word the host itself spells ("tickets",
/// "blueprints", "code-host"). A shell no handle's call stands behind
/// (the test funnel of [`answer_ports`]) meters nothing.
struct Shell {
    ask: Ask,
    meter: Option<Meter>,
}

/// The line of the meter the requests of one shell grow: the words the
/// call is metered under.
struct Meter {
    /// The caller the handle opened by.
    caller: String,
    /// The port word of the call.
    port: String,
    /// The pool the route names.
    pool: Pool,
}

/// The shell over the registered answerer, metering its requests under
/// `meter`.
fn shell(meter: Option<Meter>) -> Shell {
    Shell {
        ask: *SHELL.get_or_init(|| <Gate as Transport>::request),
        meter,
    }
}

impl Transport for Shell {
    fn request(&mut self, request: &Outbound) -> Result<transport::Answer, transport::Error> {
        // One request the shell carries is one call and one point on
        // its line: counted as it leaves, whatever the host answers.
        if let Some(meter) = &self.meter {
            METER.with(|rows| {
                let line = (
                    meter.caller.clone(),
                    meter.port.clone(),
                    pool_word(meter.pool).to_string(),
                );
                let mut rows = rows.borrow_mut();
                let row = rows.entry(line).or_default();
                row.0 = row.0.saturating_add(1);
                row.1 = row.1.saturating_add(1);
            });
        }
        // The unit laws drive the handles themselves: there the shell
        // answers from the fake host the law sets for its thread, and
        // never reaches the world's import, which a native build lacks.
        #[cfg(test)]
        {
            let _ = self.ask;
            tests::faked(request)
        }
        #[cfg(not(test))]
        {
            (self.ask)(&mut Gate, request)
        }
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

/// The mapping, loaded once from the committed bytes and held to its
/// load laws there ([`routes::load`]: owner and name are the instance's
/// on every graphql route, every other variable the port call's). A
/// mapping that would not parse, or that breaks those words, answers
/// every operation as not named, which is the ports'
/// `Refused(Unsupported)`: fail closed, never fail open. The bytes
/// themselves are pinned by the manifest test, so the empty case cannot
/// arrive from a build that passed it.
fn mapping() -> Option<&'static routes::Mapping> {
    static MAPPING: OnceLock<Option<routes::Mapping>> = OnceLock::new();
    MAPPING
        .get_or_init(|| routes::load(include_str!("routes.json")).ok())
        .as_ref()
}

/// How many operations answer through the shell, the registration word
/// of the caller work (tehas-factory#3325): an operation joins
/// [`readable`] and raises this count together, never one without the
/// other, and both come from [`SERVED_READS`] in the same breath. The
/// load below is sequential-consistent, so no build may reason about
/// its value: the send path must stay linked whatever the set reads as
/// now, or the world's `http.request` import would be folded out of the
/// component and the host would have nothing to vet (10.3, R13).
static SERVED: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// One served read: the port and method it answers, and the operation
/// of the mapping it calls. A read joins this list only when the
/// component can answer it whole: its method gives the call its words,
/// the mapping names its route, its document stands in the persisted
/// corpus when it is a graphql read, and a typed reader reads its 2xx
/// answer into the ports' value (the two tables read every other arm).
/// Nothing else is served: every operation outside this list, read or
/// write, keeps the ports' `Refused(Unsupported)`, which is fail closed
/// and never fail open.
struct ServedRead {
    port: &'static str,
    method: &'static str,
    operation: &'static str,
}

/// The served reads. The rest reads of the committed mapping whose words
/// the adapter can give itself: the instance words the host fills, the
/// route's listed query keys and the caller's template arguments. The
/// graphql reads answer through the persisted operations: the request
/// names its document and gives its typed variables, never the text.
const SERVED_READS: &[ServedRead] = &[
    // @registry:begin served-reads: tools/registry.py writes it from src/registry/methods
    ServedRead {
        port: "tickets",
        method: "notes",
        operation: "tickets.notes",
    },
    ServedRead {
        port: "code_host",
        method: "releases",
        operation: "code_host.releases",
    },
    ServedRead {
        port: "identity",
        method: "me",
        operation: "Viewer",
    },
    ServedRead {
        port: "code_host",
        method: "branch",
        operation: "Branch",
    },
    ServedRead {
        port: "code_host",
        method: "resolve-tag",
        operation: "OneTag",
    },
    ServedRead {
        port: "code_host",
        method: "tags",
        operation: "Tags",
    },
    ServedRead {
        port: "code_host",
        method: "branch-checks",
        operation: "BranchChecks",
    },
    // The ticket realm: the history, the links, the lists, the
    // vocabulary, the search and the closers, each on its persisted
    // operation, the host filling every variable. The edits of a note
    // are not served, as the blueprints' comment edits are not (below).
    // The history's `$types`: the host fills it from the call's `only`
    // with the factory port's kind table; the component maps the same
    // table to refuse what no item type gives and to keep the kinds
    // asked, and sends no `$types` of its own.
    ServedRead {
        port: "tickets",
        method: "history",
        operation: "IssueEvents",
    },
    ServedRead {
        port: "tickets",
        method: "blockers",
        operation: "IssueBlockers",
    },
    ServedRead {
        port: "tickets",
        method: "parts",
        operation: "IssueParts",
    },
    ServedRead {
        port: "tickets",
        method: "recent",
        operation: "SearchIssues",
    },
    ServedRead {
        port: "tickets",
        method: "search",
        operation: "SearchIssues",
    },
    ServedRead {
        port: "tickets",
        method: "closed-since",
        operation: "ClosedSince",
    },
    ServedRead {
        port: "tickets",
        method: "kinds",
        operation: "IssueTypes",
    },
    ServedRead {
        port: "tickets",
        method: "marks",
        operation: "LabelsWithIds",
    },
    ServedRead {
        port: "tickets",
        method: "list",
        operation: "IssueList",
    },
    ServedRead {
        port: "tickets",
        method: "count",
        operation: "SearchCount",
    },
    ServedRead {
        port: "tickets",
        method: "several-with-closers",
        operation: "IssuesWithClosers",
    },
    ServedRead {
        port: "tickets",
        method: "several",
        operation: "IssuesWithClosers",
    },
    // What a number names, and what each of several numbers names, in
    // one aliased question of the document that shares the number space
    // of issues and changes: the host fills each alias's number from the
    // numbers asked.
    ServedRead {
        port: "tickets",
        method: "what-is",
        operation: "Items",
    },
    ServedRead {
        port: "tickets",
        method: "what-are",
        operation: "Items",
    },
    // The blueprint realm: its search beside the tickets' own, and the
    // edits of its bodies on the aliased-body document. The edits of a
    // comment are not served: the comment-history document asks by a
    // global id that names no repository, and selects none of the
    // comment's, so no answer could be held to the instance's project
    // (the factory's document change is named in `CHANGELOG.md`).
    ServedRead {
        port: "blueprints",
        method: "search",
        operation: "SearchIssues",
    },
    ServedRead {
        port: "blueprints",
        method: "body-edits",
        operation: "BodiesHistory",
    },
    ServedRead {
        port: "blueprints",
        method: "body-edits-of",
        operation: "BodiesHistory",
    },
    ServedRead {
        port: "blueprints",
        method: "body-edits-together",
        operation: "BodiesHistory",
    },
    // The board's files, which the code host answers through the board
    // document that names one change's files.
    ServedRead {
        port: "code_host",
        method: "changed-files",
        operation: "BoardMoreFiles",
    },
    // The board realm: the queue page, the aliased blockers and the open
    // changes, each on its persisted operation, the host filling every
    // variable.
    ServedRead {
        port: "board",
        method: "open-work",
        operation: "OpenWork",
    },
    ServedRead {
        port: "board",
        method: "as-blockers",
        operation: "ItemsWithState",
    },
    ServedRead {
        port: "board",
        method: "open-changes",
        operation: "BoardPulls",
    },
    // The board's open changes with each change's first page of files,
    // the document the factory's board reads them on.
    ServedRead {
        port: "board",
        method: "open-changes-files",
        operation: "BoardPullsFiles",
    },
    // The code host realm: the changes page and the change's timeline,
    // each on its persisted operation, the host filling every variable.
    // The changes read on the document of its filter: the list, the list
    // beside the account asking (an author of the handle's own), or the
    // changes by number (alone, or beside the account asking).
    ServedRead {
        port: "code_host",
        method: "changes",
        operation: "PullsList",
    },
    ServedRead {
        port: "code_host",
        method: "changes-viewer",
        operation: "PullsListViewer",
    },
    ServedRead {
        port: "code_host",
        method: "changes-numbers",
        operation: "PullsByNumber",
    },
    ServedRead {
        port: "code_host",
        method: "changes-numbers-viewer",
        operation: "PullsByNumberViewer",
    },
    ServedRead {
        port: "code_host",
        method: "activity",
        operation: "PullEvents",
    },
    // The changes with their bodies, each on the Bodies twin of the
    // document its filter reads on.
    ServedRead {
        port: "code_host",
        method: "changes-bodies",
        operation: "PullsListBodies",
    },
    ServedRead {
        port: "code_host",
        method: "changes-viewer-bodies",
        operation: "PullsListViewerBodies",
    },
    ServedRead {
        port: "code_host",
        method: "changes-numbers-bodies",
        operation: "PullsByNumberBodies",
    },
    ServedRead {
        port: "code_host",
        method: "changes-numbers-viewer-bodies",
        operation: "PullsByNumberViewerBodies",
    },
    // The reads of one repository and one issue over the rest API
    // (`reads_rest::issue`): the facts and the remote on the
    // repository's read; the blueprint, its comments and the ticket on
    // the issue's, each with the questions the factory asks beside it,
    // named here by the port's own words for them.
    ServedRead {
        port: "code_host",
        method: "facts",
        operation: "repos.get",
    },
    ServedRead {
        port: "code_host",
        method: "remote",
        operation: "repos.get",
    },
    ServedRead {
        port: "blueprints",
        method: "blueprint",
        operation: "issues.get",
    },
    ServedRead {
        port: "blueprints",
        method: "blueprint-edit",
        operation: "BodyEdit",
    },
    ServedRead {
        port: "blueprints",
        method: "blueprint-notes",
        operation: "tickets.notes",
    },
    ServedRead {
        port: "blueprints",
        method: "comments",
        operation: "issues.get",
    },
    ServedRead {
        port: "tickets",
        method: "ticket",
        operation: "issues.get",
    },
    ServedRead {
        port: "tickets",
        method: "ticket-beside",
        operation: "IssueFirst",
    },
    // Each comment by its REST number, the number the comment writes
    // take.
    ServedRead {
        port: "blueprints",
        method: "comments-by-id",
        operation: "comments.get",
    },
    // The one read of the repository a ticket's 404 takes, to tell the
    // issue's absence from a refused read (tehas-app/tehas-factory#4083).
    ServedRead {
        port: "tickets",
        method: "ticket-seen",
        operation: "repos.get",
    },
    // The targets, on GitHub's milestone list, and the change whole:
    // the pull request's rest read, its pages of conversation comments,
    // files, reviews and review comments, and its one question beside
    // them, each part named by a row of its own as the blueprint's edit
    // and notes are; the three list reads, on their one page each.
    ServedRead {
        port: "tickets",
        method: "targets",
        operation: "tickets.targets",
    },
    ServedRead {
        port: "code_host",
        method: "change",
        operation: "pulls.get",
    },
    ServedRead {
        port: "code_host",
        method: "change-comments",
        operation: "tickets.notes",
    },
    ServedRead {
        port: "code_host",
        method: "change-files",
        operation: "BoardMoreFiles",
    },
    ServedRead {
        port: "code_host",
        method: "change-reviews",
        operation: "pulls.reviews",
    },
    ServedRead {
        port: "code_host",
        method: "change-notes",
        operation: "pulls.review_comments",
    },
    ServedRead {
        port: "code_host",
        method: "change-edits",
        operation: "ChangeEdits",
    },
    ServedRead {
        port: "code_host",
        method: "reviews",
        operation: "pulls.reviews",
    },
    ServedRead {
        port: "code_host",
        method: "review-comments",
        operation: "pulls.review_comments",
    },
    ServedRead {
        port: "code_host",
        method: "conversation",
        operation: "tickets.notes",
    },
    // The releases singles: the one release of a tag, the site's latest,
    // and a first page of the list.
    ServedRead {
        port: "code_host",
        method: "release",
        operation: "code_host.release",
    },
    ServedRead {
        port: "code_host",
        method: "latest-release",
        operation: "code_host.latest_release",
    },
    ServedRead {
        port: "code_host",
        method: "latest-release-seen",
        operation: "repos.get",
    },
    ServedRead {
        port: "code_host",
        method: "recent-releases",
        operation: "code_host.recent_releases",
    },
    // The file of a release, which the release read names and the sink
    // fetches, and the source archive at a commit.
    ServedRead {
        port: "code_host",
        method: "download",
        operation: "code_host.release",
    },
    ServedRead {
        port: "code_host",
        method: "download-file",
        operation: "code_host.release_file",
    },
    ServedRead {
        port: "code_host",
        method: "archive",
        operation: "code_host.source_archive",
    },
    // The board's work item of one ticket: the ticket read's own, the
    // board's name for them.
    ServedRead {
        port: "board",
        method: "work-item",
        operation: "issues.get",
    },
    ServedRead {
        port: "board",
        method: "work-item-beside",
        operation: "IssueFirst",
    },
    ServedRead {
        port: "board",
        method: "work-item-edit",
        operation: "BodyEdit",
    },
    ServedRead {
        port: "board",
        method: "work-item-seen",
        operation: "repos.get",
    },
    // @registry:end served-reads
];

/// The operations that answer through the shell, made once from
/// [`SERVED_READS`] together with the raising of [`SERVED`], never one
/// without the other.
fn readable() -> &'static BTreeSet<String> {
    static READABLE: OnceLock<BTreeSet<String>> = OnceLock::new();
    READABLE.get_or_init(|| {
        let set: BTreeSet<String> = SERVED_READS
            .iter()
            .map(|read| read.operation.to_string())
            .collect();
        SERVED.store(set.len(), std::sync::atomic::Ordering::SeqCst);
        set
    })
}

/// What the gates answer for one `port.method`: whether the operation
/// answers through the shell, and with which words. The one gatekeeper
/// of the funnel (10.2): an operation the mapping does not name, one it
/// names while nothing is served, or one not yet readable, is not
/// served, and the ports' `Refused(Unsupported)` stands.
enum Serving {
    /// Nothing answers: the ports' `Refused(Unsupported)` stands.
    Refused,
    /// The operation answers through the shell: its mapping and its
    /// mapping name. The caller's words come with the method's own
    /// arguments, which [`Handle::answered_words`] carries along.
    Ask {
        mapping: &'static routes::Mapping,
        operation: String,
    },
}

/// The gates' answer for `port.method`: the mapping's route must name
/// it, something must be served, and it must be readable (the caller
/// work, tehas-factory#3325, registers both together). The gates read
/// the registered set first, and reading it registers it, so the gates
/// prime themselves on a cold component. Where the gates serve, the
/// method gives the caller's words and the request is built from them
/// by [`crate::routes::request`].
fn serving(port: &str, method: &str) -> Serving {
    let Some(read) = SERVED_READS
        .iter()
        .find(|read| read.port == port && read.method == method)
    else {
        return Serving::Refused;
    };
    let operation = read.operation;
    let Some(mapping) = mapping() else {
        return Serving::Refused;
    };
    let set = readable();
    let served = SERVED.load(std::sync::atomic::Ordering::SeqCst);
    if mapping.route(operation).is_none() || served == 0 || !set.contains(operation) {
        return Serving::Refused;
    }
    Serving::Ask {
        mapping,
        operation: operation.to_string(),
    }
}

/// A call of no words of its own: for a gate that serves an operation
/// whose method gives none, so the builder meets exactly what the
/// caller did not give.
fn no_words() -> Call {
    Call {
        arguments: Vec::new(),
        query: Vec::new(),
        variables: Vec::new(),
        body: None,
        trigger: None,
    }
}

/// The caller's words of the notes read: the number of the ticket, the
/// one template variable the route asks of the caller, and the page
/// size of the window and the first page, under the route's listed
/// keys. A ticket named by a key and not a number, or by a number that
/// does not keep the mapping's `number` rule, gives no word for
/// `number`: the request cannot be built, the funnel answers the ports'
/// `Refused(Invalid)` and the host is never asked, fail closed (10.2).
fn notes_words(key: &wit_site::TicketKey, window: &wit_site::Window) -> Call {
    let arguments = match key {
        wit_site::TicketKey::Number(number) if routes::check_value("number", number).is_ok() => {
            vec![("number".to_string(), number.clone())]
        }
        wit_site::TicketKey::Number(_) | wit_site::TicketKey::Key(_) => Vec::new(),
    };
    Call {
        arguments,
        query: first_page(window_page_size(window)),
        variables: Vec::new(),
        body: None,
        trigger: None,
    }
}

/// The caller's words of the releases read: the size of the list and
/// the first page, under the route's listed keys; the route holds no
/// template variable of the caller's.
fn releases_words(bound: wit_site::Bound) -> Call {
    Call {
        arguments: Vec::new(),
        query: first_page(bound),
        variables: Vec::new(),
        body: None,
        trigger: None,
    }
}

/// The caller's words of the targets read: the size of the list and the
/// first page under the route's listed keys, beside the state word that
/// takes open and closed milestones alike; the route holds no template
/// variable of the caller's.
fn targets_words(bound: wit_site::Bound) -> Call {
    let mut query = first_page(bound);
    query.push(("state".to_string(), "all".to_string()));
    Call {
        arguments: Vec::new(),
        query,
        variables: Vec::new(),
        body: None,
        trigger: None,
    }
}

/// The caller's words of the rest read of the one release of a tag: the
/// tag, the one template variable the route asks of the caller; the
/// route lists no keys.
fn release_words(tag: &str) -> Call {
    Call {
        arguments: vec![("tag".to_string(), tag.to_string())],
        query: Vec::new(),
        variables: Vec::new(),
        body: None,
        trigger: None,
    }
}

/// The caller's word of a sink read's limit: a decimal of at most
/// nineteen digits, never 0, and never more than the sink route's own
/// byte limit — the caller asks for the bytes within a size, a limit
/// of none asks for none, and bytes the route itself cannot carry are
/// refused before any request (10.2). The gate holds the route's limit
/// too; the component does not send past it.
fn sink_limit(mapping: &routes::Mapping, operation: &str, limit: &str) -> Result<(), Refusal> {
    if limit.is_empty()
        || limit.len() > 19
        || !limit.bytes().all(|b| b.is_ascii_digit())
        || limit.bytes().all(|b| b == b'0')
    {
        return Err(Refusal::Invalid);
    }
    if let Some(cap) = mapping
        .route(operation)
        .and_then(|route| route.limit.as_deref())
    {
        let asked = limit.parse::<u64>().map_err(|_| Refusal::Invalid)?;
        let cap = cap.parse::<u64>().map_err(|_| Refusal::Invalid)?;
        if asked > cap {
            return Err(Refusal::Invalid);
        }
    }
    Ok(())
}

/// The whole word of a commit for the sink: forty or sixty four
/// lowercase hex bytes, the two object formats a site hands out. A
/// short id is no word of the call: it wants the whole of the id, and
/// is the ports' `Refused(Invalid)` before any request.
fn full_object_id(at: &str) -> Result<(), Refusal> {
    let whole = at.len() == 40 || at.len() == 64;
    let hex = at
        .bytes()
        .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b));
    if whole && hex {
        Ok(())
    } else {
        Err(Refusal::Invalid)
    }
}

/// The page size the window asks for: the newest `last`, or the whole
/// list up to its bound, each read in pages of no more than the size
/// GitHub answers.
fn window_page_size(window: &wit_site::Window) -> u32 {
    match window {
        wit_site::Window::Whole(bound) => *bound,
        wit_site::Window::Last(first) => *first,
    }
}

/// The largest page GitHub answers for a rest list.
const PAGE_SIZE_MAX: u32 = 100;

/// The two query keys both served reads list, the size of the page
/// under its cap and the first page of the list. A size of zero asks a
/// page of one, never zero, which GitHub reads as its default page: the
/// caller of a bound of zero takes none, and one item on the page is
/// enough to see that the list holds more than that.
fn first_page(size: u32) -> Vec<(String, String)> {
    vec![
        (
            "per_page".to_string(),
            size.clamp(1, PAGE_SIZE_MAX).to_string(),
        ),
        ("page".to_string(), "1".to_string()),
    ]
}

/// One call of the funnel: the mapping's answer for `port.method`, and
/// only where the gates serve it, the one request the mapping builds
/// for it carried to the host through the shell. The laws' ask of the
/// gates with no handle to record on; every port call answers on its
/// handle.
#[cfg(test)]
fn answer_ports(port: &str, method: &str) -> Outcome {
    match serving(port, method) {
        Serving::Refused => Outcome::Refused(Refusal::Unsupported),
        Serving::Ask { mapping, operation } => {
            let mut shell = shell(None);
            ask_ports(&mut shell, mapping, &operation, &no_words())
        }
    }
}

/// One call of the funnel in the world's words, as [`answer_ports`].
#[cfg(test)]
fn answer(port: &str, method: &str) -> wit_site::Outcome {
    crate::bindings::outcome_to_world(answer_ports(port, method))
}

/// The request the mapping builds for `operation` from the caller's
/// words, asked of `host` once. Words the request cannot be built from
/// are the plugin's own bad input and answer `Refused(Invalid)`: nothing
/// reaches the host. The funnel's ask of the proofs and of the tests
/// that read outcomes: the same path as [`ask_ports`], with no handle
/// to record on; a call made on a handle records through the handle's
/// own path, [`Handle::answered_by`].
#[cfg(any(test, kani))]
fn ask<T: Transport>(
    host: &mut T,
    mapping: &routes::Mapping,
    operation: &str,
    call: &Call,
) -> wit_site::Outcome {
    crate::bindings::outcome_to_world(ask_ports(host, mapping, operation, call))
}

/// The one ask of the funnel in the ports' words, the one the tally
/// keeps: the request the mapping builds for `operation`, asked of
/// `host` once, its answer and its error read by the two tables.
fn ask_ports<T: Transport>(
    host: &mut T,
    mapping: &routes::Mapping,
    operation: &str,
    call: &Call,
) -> Outcome {
    match routes::request(mapping, operation, call) {
        Ok(request) => send(host, &request, pool_of(mapping, operation)),
        Err(_) => Outcome::Refused(Refusal::Invalid),
    }
}

/// The asker of the issue reads (`reads_rest::issue`) on one port: each
/// operation a read names goes through the gates as the served read of
/// that port that names it, and its request through the funnel's one
/// path; a 2xx answer comes back whole for the read's own reader, and
/// every other answer as the two tables read it. An operation the port
/// does not serve is the ports' `Refused(Unsupported)`.
struct IssueAsk {
    port: &'static str,
    /// The caller the handle opened by: the name these calls are
    /// metered under.
    caller: Option<wit_site::Caller>,
}

impl crate::reads_rest::issue::Ask for IssueAsk {
    fn ask(
        &mut self,
        operation: &str,
        call: Call,
    ) -> Result<crate::reads_rest::issue::Answered, Outcome> {
        let Some(read) = SERVED_READS
            .iter()
            .find(|read| read.port == self.port && read.operation == operation)
        else {
            return Err(Outcome::Refused(Refusal::Unsupported));
        };
        match serving(self.port, read.method) {
            Serving::Refused => Err(Outcome::Refused(Refusal::Unsupported)),
            Serving::Ask { mapping, operation } => {
                let mut shell = shell(Some(Meter {
                    caller: self.caller.clone().unwrap_or_default(),
                    port: self.port.to_string(),
                    pool: pool_of(mapping, &operation),
                }));
                ask_answered(&mut shell, mapping, &operation, &call)
            }
        }
    }
}

/// The request the mapping builds for `operation` from the caller's
/// words, asked of `host` once, as [`ask_value`] asks it: a 2xx answer
/// whole, its headers and its body, and every other answer as the two
/// tables read it.
fn ask_answered<T: Transport>(
    host: &mut T,
    mapping: &routes::Mapping,
    operation: &str,
    call: &Call,
) -> Result<crate::reads_rest::issue::Answered, Outcome> {
    match routes::request(mapping, operation, call) {
        Ok(request) => match host.request(&request) {
            Ok(answer) => match status::decode(
                answer.status,
                &answer.headers,
                &answer.body,
                pool_of(mapping, operation),
            ) {
                Some(outcome) => Err(outcome),
                None => Ok(crate::reads_rest::issue::Answered {
                    headers: answer.headers,
                    body: answer.body,
                }),
            },
            Err(error) => Err(transport::failure(error).outcome),
        },
        Err(_) => Err(Outcome::Refused(Refusal::Invalid)),
    }
}

/// The new ticket link a component answers before the host has named the
/// instance: a reserved link (the `.invalid` name of RFC 6761) that
/// keeps the world's web link rule (`https`, a host, no user, space or
/// control character) and opens nothing. It is answered because the
/// component knows no owner or name to build the site's page from until
/// `configure-instance` says them.
const NO_TICKET_LINK: &str = "https://adapter.invalid/";

/// Where an aliased batch document asks its keys: under the one project,
/// whose null a NOT_FOUND scoped to it vouches for as no project at all,
/// the read's `NotFound`, as a status 404 or 410 is: each key's for the
/// batch reads that answer a list, the whole read's for the together
/// read.
const NO_PROJECT: Asked = Asked::Vouched(&["repository"]);

/// Where the issue documents (`IssueEvents`, `IssueBlockers`,
/// `IssueParts`) ask their one ticket.
const ASKED_ISSUE: Asked = Asked::Vouched(&["repository", "issue"]);

/// Where the change documents (`PullEvents`, `BoardMoreFiles`) ask their
/// one change.
const ASKED_PULL: Asked = Asked::Vouched(&["repository", "pullRequest"]);

/// Where the aliased bodies document (`BodiesHistory`) asks one blueprint
/// alone: the first alias.
const ASKED_ALONE: Asked = Asked::Vouched(&["repository", "s0"]);

/// Where the one tag document (`OneTag`) asks its ref, which the site
/// answers null with no error when it holds no such ref.
const ASKED_REF: Asked = Asked::Null(&["repository", "ref"]);

/// A reader's answer: the ports' value, or the unread word for why the
/// answer is no value.
type Got<V> = Result<V, Unread>;

/// The reader of one served read: the answer's headers and 2xx body in,
/// the ports' value out, or the ports' unread word for why the answer is
/// no value (`Cut`, `Inconsistent`, or `Malformed` for a body that does
/// not parse), which the funnel answers as is, never as a value made up
/// at this seam (10.2).
type Reader<V> = fn(&[(String, String)], &[u8]) -> Got<V>;

/// The reader of the viewer read: a graphql answer needs no header, so
/// the body alone is read, the headers of the funnel's arm given the
/// resting hand they are given for a graphql answer everywhere.
fn read_viewer(_headers: &[(String, String)], body: &[u8]) -> Got<wit_site::Account> {
    crate::reads_graphql::viewer(body)
}

/// The reader of the branch read: the commit the branch names beside
/// the name of the branch answered, or the honest answer that the site
/// holds no such branch.
fn read_branch(
    _headers: &[(String, String)],
    body: &[u8],
) -> Got<crate::reads_graphql::HeldRef<wit_site::CommitId>> {
    crate::reads_graphql::branch_named(body)
}

/// The reader of the tag resolve read: the peeled commit a tag names,
/// beside the name of the ref answered.
fn read_one_tag(
    _headers: &[(String, String)],
    body: &[u8],
) -> Got<(String, Got<wit_site::CommitId>)> {
    crate::reads_graphql::one_tag_named(body)
}

/// The reader of the tags read: the project's tags, whole.
fn read_tags(_headers: &[(String, String)], body: &[u8]) -> Got<wit_site::WholeTag> {
    crate::reads_graphql::tags(body)
}

/// The reader of the branch checks read: the branch's head beside its
/// checks and the name of the branch answered, or the honest answer
/// that the site holds no such branch.
fn read_branch_checks(
    _headers: &[(String, String)],
    body: &[u8],
) -> Got<crate::reads_graphql::HeldRef<crate::reads_graphql::HeadChecks>> {
    crate::reads_graphql::branch_checks_named(body)
}

/// The reader of the history read: the ticket's events, oldest first,
/// beside the number of the issue answered.
fn read_history(
    _headers: &[(String, String)],
    body: &[u8],
) -> Got<(u64, Got<crate::reads_graphql::TypedHistory>)> {
    crate::reads_graphql::history_numbered(body)
}

/// The reader of the note edits read and the blueprint comment edits
/// read: the whole edit history of the one comment.
fn read_note_edits(_headers: &[(String, String)], body: &[u8]) -> Got<wit_site::WholeEdit> {
    crate::reads_graphql::note_edits(body)
}

/// The reader of the batch comment edits read: each comment's own answer,
/// keyed by the id the site names.
fn read_comment_edits_of(
    _headers: &[(String, String)],
    body: &[u8],
) -> Got<Vec<(String, Got<wit_site::WholeEdit>)>> {
    crate::reads_graphql::comment_edits_of(body)
}

/// The reader of the blockers read: what the ticket waits on, whole,
/// beside the number of the issue answered.
fn read_blockers(
    _headers: &[(String, String)],
    body: &[u8],
) -> Got<(u64, Got<wit_site::WholeBlocker>)> {
    crate::reads_graphql::blockers_numbered(body)
}

/// The reader of the parts read: the ticket's parts, whole, beside the
/// number of the issue answered.
fn read_parts(_headers: &[(String, String)], body: &[u8]) -> Got<(u64, Got<wit_site::WholePart>)> {
    crate::reads_graphql::parts_numbered(body)
}

/// The reader of the recent read and the ticket search read: the first
/// digests of the search and the word on whether the site holds more.
fn read_recent(
    _headers: &[(String, String)],
    body: &[u8],
) -> Got<(wit_site::TookTicketDigest, usize)> {
    crate::reads_graphql::recent_given(body)
}

/// The reader of the blueprint search read: the first hits of the search.
fn read_blueprint_hits(
    _headers: &[(String, String)],
    body: &[u8],
) -> Got<(wit_site::TookBlueprintHit, usize)> {
    crate::reads_graphql::blueprint_hits_given(body)
}

/// The reader of the closed-since read: the closed tickets, whole.
fn read_closed_since(
    _headers: &[(String, String)],
    body: &[u8],
) -> Got<wit_site::WholeClosedTicket> {
    crate::reads_graphql::closed_since(body)
}

/// The reader of the kinds read: the types of ticket the site holds.
fn read_kinds(_headers: &[(String, String)], body: &[u8]) -> Got<wit_site::WholeKind> {
    crate::reads_graphql::kinds(body)
}

/// The reader of the marks read: the marks the site holds, with ids.
fn read_marks_held(_headers: &[(String, String)], body: &[u8]) -> Got<wit_site::WholeMarkHeld> {
    crate::reads_graphql::marks_held(body)
}

/// The reader of the list read: the filter's tickets, whole.
fn read_list(_headers: &[(String, String)], body: &[u8]) -> Got<wit_site::WholeTicketDigest> {
    crate::reads_graphql::list(body)
}

/// The reader of the count read: the site's number, as a plain word.
fn read_count(_headers: &[(String, String)], body: &[u8]) -> Got<String> {
    crate::reads_graphql::count(body)
}

/// The reader of the several-with-closers read: each alias's slot, a
/// node with its digest, its closer and its merged changes.
fn read_several_with_closers(
    _headers: &[(String, String)],
    body: &[u8],
) -> Got<Vec<Slot<wit_site::WithCloser>>> {
    crate::reads_graphql::several_with_closers(body)
}

/// The reader of the several read: each alias's slot, a node with its
/// digest.
fn read_several(
    _headers: &[(String, String)],
    body: &[u8],
) -> Got<Vec<Slot<wit_site::TicketDigest>>> {
    crate::reads_graphql::several(body)
}

/// The reader of the body edits read: the whole edit history of the one
/// blueprint, beside its number as answered.
fn read_body_edits(
    _headers: &[(String, String)],
    body: &[u8],
) -> Got<(u64, Got<wit_site::WholeEdit>)> {
    crate::reads_graphql::body_edits_numbered(body)
}

/// The reader of the batch body edits read: each blueprint's own answer.
fn read_body_edits_of(
    _headers: &[(String, String)],
    body: &[u8],
) -> Got<Vec<Slot<wit_site::WholeEdit>>> {
    crate::reads_graphql::body_edits_of(body)
}

/// The reader of the changed-files read: the files a change changes,
/// whole.
fn read_changed_files(
    _headers: &[(String, String)],
    body: &[u8],
) -> Got<wit_site::WholeChangedFile> {
    crate::reads_graphql::changed_files(body)
}

/// The reader of the open work read: the open issues of the one page,
/// each with its own answer.
fn read_open_work(
    _headers: &[(String, String)],
    body: &[u8],
) -> Got<Vec<(String, Got<wit_site::WorkItem>)>> {
    crate::reads_graphql::open_work(body)
}

/// The reader of the as-blockers read: each number the site names, with
/// its state.
fn read_as_blockers(
    _headers: &[(String, String)],
    body: &[u8],
) -> Got<Vec<Slot<wit_site::Blocker>>> {
    crate::reads_graphql::as_blockers(body)
}

/// The reader of the what read: each number the site names, as the item
/// it stands for: a ticket or a change.
fn read_what(_headers: &[(String, String)], body: &[u8]) -> Got<Vec<Slot<wit_site::Item>>> {
    crate::reads_graphql::what(body)
}

/// The reader of the open changes read: the open changes, whole, in the
/// order of their numbers.
fn read_open_changes(_headers: &[(String, String)], body: &[u8]) -> Got<wit_site::WholeChangeItem> {
    crate::reads_graphql::open_changes(body)
}

/// The reader of the changes read: the changes the filter took, whole.
fn read_changes(_headers: &[(String, String)], body: &[u8]) -> Got<wit_site::WholeChangeDigest> {
    crate::reads_graphql::changes(body)
}

/// The reader of the changes read on the Bodies list, each change with its
/// body.
fn read_changes_bodies(
    _headers: &[(String, String)],
    body: &[u8],
) -> Got<wit_site::WholeChangeDigest> {
    crate::reads_graphql::changes_bodies(body)
}

/// The reader of a changes read the component filters itself, on a Bodies
/// list.
fn read_pulls_page_bodies(
    _headers: &[(String, String)],
    body: &[u8],
) -> Got<crate::reads_graphql::PullsPage> {
    crate::reads_graphql::pulls_page_bodies(body)
}

/// The reader of the changes by number, on a Bodies document.
fn read_pulls_by_number_bodies(
    _headers: &[(String, String)],
    body: &[u8],
) -> Got<(Option<u64>, Vec<Slot<wit_site::ChangeDigest>>)> {
    crate::reads_graphql::pulls_by_number_bodies(body)
}

/// The reader of a changes read the component filters itself: the page,
/// whether more follow, and the account asking where the document asks
/// it.
fn read_pulls_page(
    _headers: &[(String, String)],
    body: &[u8],
) -> Got<crate::reads_graphql::PullsPage> {
    crate::reads_graphql::pulls_page(body)
}

/// The reader of the changes by number: the account asking where the
/// document asks it, beside each alias's slot.
fn read_pulls_by_number(
    _headers: &[(String, String)],
    body: &[u8],
) -> Got<(Option<u64>, Vec<Slot<wit_site::ChangeDigest>>)> {
    crate::reads_graphql::pulls_by_number(body)
}

/// The reader of the board's open changes the component fills an ask of
/// itself: the page, whether more follow, and each change's first page
/// of files where the document asks them.
fn read_board_page(
    _headers: &[(String, String)],
    body: &[u8],
) -> Got<crate::reads_graphql::BoardPage> {
    crate::reads_graphql::board_page(body)
}

/// The reader of the activity read: the change's events, in the site's
/// order, with the word on whether the site holds more, beside the
/// number of the pull request answered.
fn read_activity(
    _headers: &[(String, String)],
    body: &[u8],
) -> Got<(u64, Got<wit_site::TookChangeEvent>)> {
    crate::reads_graphql::activity_numbered(body)
}

/// The number of a ticket key, where it is one: a key given by its key
/// text names no number an aliased document can ask.
fn ticket_number(key: &wit_site::TicketKey) -> Option<&str> {
    match key {
        wit_site::TicketKey::Number(number) => Some(number),
        wit_site::TicketKey::Key(_) => None,
    }
}

/// A batch's answers, or the read's failure given to every asked key.
fn each_key<K: Clone, V>(
    keys: &[K],
    answers: Result<Vec<(K, Answer<V>)>, wit_site::Outcome>,
) -> Vec<(K, Answer<V>)> {
    answers.unwrap_or_else(|outcome| keys.iter().map(|key| (key.clone(), Err(outcome))).collect())
}

/// One entry of a batch read: the value the answer vouched for it, or the
/// ports' unread word for the one entry it could not vouch (never
/// recorded: the item's failure is the value's, not a call the handle
/// met).
fn entry_answer<V>(value: Got<V>) -> Answer<V> {
    value.map_err(|word| crate::bindings::outcome_to_world(Outcome::Unread(word)))
}

/// Each number's history held to the bound: a history longer than the
/// bound is that number's `Unread(Cut)`, alone.
fn edits_within(
    answers: Vec<(String, Answer<wit_site::WholeEdit>)>,
    bound: wit_site::Bound,
) -> Vec<(String, Answer<wit_site::WholeEdit>)> {
    answers
        .into_iter()
        .map(|(no, answer)| match answer {
            Ok(edits) if edits.len() > bound as usize => (
                no,
                Err(crate::bindings::outcome_to_world(Outcome::Unread(
                    Unread::Cut,
                ))),
            ),
            answer => (no, answer),
        })
        .collect()
}

/// The batch arm of the edits reads: each number's own answer, a number
/// the reader could not vouch whole carrying the ports' unread word
/// alone (never recorded: the item's failure is the value's, not a call
/// the handle met).
fn item_answers(
    asked: Vec<(String, Got<wit_site::WholeEdit>)>,
) -> Vec<(String, Answer<wit_site::WholeEdit>)> {
    asked
        .into_iter()
        .map(|(number, edits)| (number, entry_answer(edits)))
        .collect()
}

/// The batch comment edits keyed by the ids asked, never by an id the
/// site names alone: each asked id takes the one answer the site gave
/// for it, in the order asked. An id answered that was not asked, an id
/// answered twice and an asked id left out each fail the read,
/// `Unread(Malformed)`: the answer is then no answer of the ids asked.
fn comment_edits_by_ids(
    ids: &[wit_site::CommentId],
    asked: Vec<(String, Got<wit_site::WholeEdit>)>,
) -> Result<Vec<(wit_site::CommentId, Answer<wit_site::WholeEdit>)>, Outcome> {
    let malformed = Outcome::Unread(Unread::Malformed);
    let wanted: BTreeSet<&str> = ids.iter().map(String::as_str).collect();
    let mut given: std::collections::BTreeMap<String, Answer<wit_site::WholeEdit>> =
        std::collections::BTreeMap::new();
    for (id, answer) in item_answers(asked) {
        if !wanted.contains(id.as_str()) || given.contains_key(&id) {
            return Err(malformed);
        }
        given.insert(id, answer);
    }
    let mut answers = Vec::with_capacity(ids.len());
    for id in ids {
        let Some(answer) = given.remove(id) else {
            return Err(malformed);
        };
        answers.push((id.clone(), answer));
    }
    Ok(answers)
}

/// The one ask of the funnel that answers a value: the request the
/// mapping builds for `operation`, asked of `host` once; the failure
/// arms read by the two tables as [`ask_ports`] reads them, and the 2xx
/// arm reads by `read`, its unread word for a body that does not
/// decode. Words the request cannot be built from answer
/// `Refused(Invalid)` and reach no host, as in [`ask_ports`]. A single
/// keyed read names where it `asked` its one item: a 2xx answer that is
/// the site's word that it holds nothing there
/// ([`crate::reads_graphql::holds_none`]) is the ports' `NotFound`,
/// before the reader reads.
fn ask_value<T: Transport, V>(
    host: &mut T,
    mapping: &routes::Mapping,
    operation: &str,
    call: &Call,
    asked: Option<Asked>,
    read: Reader<V>,
) -> Result<V, Outcome> {
    match routes::request(mapping, operation, call) {
        Ok(request) => match host.request(&request) {
            Ok(answer) => match status::decode(
                answer.status,
                &answer.headers,
                &answer.body,
                pool_of(mapping, operation),
            ) {
                Some(outcome) => Err(outcome),
                None if asked
                    .is_some_and(|asked| crate::reads_graphql::holds_none(&answer.body, asked)) =>
                {
                    Err(Outcome::NotFound)
                }
                None => read(&answer.headers, &answer.body).map_err(Outcome::Unread),
            },
            Err(error) => Err(transport::failure(error).outcome),
        },
        Err(_) => Err(Outcome::Refused(Refusal::Invalid)),
    }
}

/// The port word of an operation name (`port.method`).
fn port_of(operation: &str) -> &str {
    operation.split('.').next().unwrap_or(operation)
}

/// The reports a handle keeps, in the ports' shape of the world's
/// `report`: one row per outcome its calls met, in the order the
/// outcomes were first met, with how many calls met it. Every method
/// that answers an outcome records it, and `take_reports` drains the
/// rows, so the host reads each call once and no row is ever lost.
#[derive(Default)]
pub(crate) struct Reports {
    rows: Vec<(String, Outcome, u32)>,
}

impl Reports {
    /// One call of `port` met `outcome`: its row grows by one, or this
    /// row is made here and now. The count holds at the largest number
    /// it can name and never wraps.
    fn record(&mut self, port: &str, outcome: &Outcome) {
        for (row_port, row_outcome, calls) in &mut self.rows {
            if row_port == port && row_outcome == outcome {
                *calls = calls.saturating_add(1);
                return;
            }
        }
        self.rows.push((port.to_string(), outcome.clone(), 1));
    }

    /// Every row, and none left: what the next take reads is only what
    /// the calls met since this one.
    fn drain(&mut self) -> Vec<wit_site::Report> {
        self.rows
            .drain(..)
            .map(|(port, outcome, calls)| wit_site::Report {
                port: port_word(&port),
                outcome: crate::bindings::outcome_to_world(outcome),
                calls,
            })
            .collect()
    }
}

/// The world's port word of a funnel port name. The five ports of the
/// world name themselves; a write resource is none of the five, and
/// names as the one word the host holds as not known.
fn port_word(port: &str) -> world::PortName {
    match port {
        "tickets" => world::PortName::Tickets,
        "blueprints" => world::PortName::Blueprints,
        "code_host" => world::PortName::CodeHost,
        "identity" => world::PortName::Identity,
        "board" => world::PortName::Board,
        _ => world::PortName::Unknown,
    }
}

/// A resource the host can hold a handle to: it keeps the reports of
/// the calls made on it, so `take_reports` can answer what stopped
/// them, counted once each. A handle made now has met no call, so its
/// reports are the empty list, and the tally becomes real with the
/// first outcome a call on it meets.
trait Handle {
    /// The handle's own tally.
    fn reports(&self) -> &RefCell<Reports>;

    /// The caller name the handle was opened by, the name its calls are
    /// metered under; None only for a handle no opening made.
    fn caller(&self) -> Option<&wit_site::Caller> {
        None
    }

    /// The one place a call is written to the tally: the outcome it met
    /// grows its row, or makes one, and comes back in the world's
    /// words. Every outcome a handle records, met or refused, passes
    /// through here and nowhere else.
    fn recorded(&self, port: &str, outcome: Outcome) -> wit_site::Outcome {
        self.reports().borrow_mut().record(port, &outcome);
        crate::bindings::outcome_to_world(outcome)
    }

    /// One method's answer carried through the funnel over `host` and
    /// recorded on the tally: the one path a served call is recorded
    /// by, which production walks with the shell through
    /// [`Handle::answered`] and the interface test drives with a fake
    /// host. The outcome reads by the two tables, as [`ask_ports`]
    /// says.
    fn answered_by<T: Transport>(
        &self,
        host: &mut T,
        mapping: &routes::Mapping,
        operation: &str,
        call: &Call,
    ) -> wit_site::Outcome {
        let outcome = ask_ports(host, mapping, operation, call);
        self.recorded(port_of(operation), outcome)
    }

    /// One method's answer through the gates with the caller's words
    /// it gives and its reader: what is not served records its
    /// refusal; what is served asks the shell and reads the 2xx arm by
    /// `read`, the value coming back whole or the answer failing closed
    /// to its named outcome. Failures write the tally through
    /// [`Handle::recorded`] alone; a value records no row.
    fn read_words<V>(&self, port: &str, method: &str, call: Call, read: Reader<V>) -> Answer<V> {
        self.read_asked(port, method, call, None, read)
    }

    /// A single keyed read through the gates, as [`Handle::read_words`],
    /// with no words of its own and the path it `asked` its one item at:
    /// the site's word that it holds nothing there is the ports'
    /// `NotFound`, recorded ([`ask_value`]).
    fn read_keyed<V>(&self, port: &str, method: &str, asked: Asked, read: Reader<V>) -> Answer<V> {
        self.read_asked(port, method, no_words(), Some(asked), read)
    }

    /// The number a keyed read asks by, checked before any request: a
    /// key that is no number cannot be asked by number,
    /// `Refused(Unsupported)`; a number that breaks the mapping's
    /// `number` rule is `Refused(Invalid)`; each recorded, and no host
    /// asked. A batch read checks each of its keys by it.
    fn asked_number(&self, port: &str, number: Option<&str>) -> Answer<u64> {
        let refused = |refusal| Err(self.recorded(port, Outcome::Refused(refusal)));
        let Some(word) = number else {
            return refused(Refusal::Unsupported);
        };
        match (routes::check_value("number", word), word.parse::<u64>()) {
            (Ok(()), Ok(number)) => Ok(number),
            _ => refused(Refusal::Invalid),
        }
    }

    /// A single keyed read of the one item numbered `number`, as
    /// [`Handle::read_keyed`], its reader giving the number the site
    /// answered beside the item's own value or word: the number is held
    /// first ([`Handle::held`]).
    fn read_numbered<V>(
        &self,
        port: &str,
        method: &str,
        number: u64,
        asked: Asked,
        read: Reader<(u64, Got<V>)>,
    ) -> Answer<V> {
        let (answered, item) = self.read_keyed(port, method, asked, read)?;
        self.held(port, &number, &answered, item)
    }

    /// The item a keyed read answered held to the one it asked before its
    /// own word: an item of another number or name is
    /// `Unread(Inconsistent)` ([`Handle::held_to`]), whatever its own
    /// nodes say, so no word read from another item answers for the one
    /// asked; the item asked gives its value, or its own word, recorded.
    fn held<K: PartialEq + ?Sized, V>(
        &self,
        port: &str,
        asked: &K,
        answered: &K,
        item: Got<V>,
    ) -> Answer<V> {
        self.held_to(port, asked, answered)?;
        item.map_err(|word| self.recorded(port, Outcome::Unread(word)))
    }

    /// The item a keyed read answered held to the one it asked: an item
    /// of another number or name disagrees with the one asked,
    /// `Unread(Inconsistent)`, recorded, as the factory's own port answers
    /// it; `Unread(Malformed)` stays for an answer that does not parse.
    fn held_to<K: PartialEq + ?Sized>(&self, port: &str, asked: &K, answered: &K) -> Answer<()> {
        if answered != asked {
            return Err(self.recorded(port, Outcome::Unread(Unread::Inconsistent)));
        }
        Ok(())
    }

    /// The name a read keyed by a ref asks, checked before any request
    /// by the mapping's own rule for the document's `ref` argument, which
    /// the host fills with the name under `prefix` (`refs/tags/`,
    /// `refs/heads/`): a name whose ref breaks the rule, or a document
    /// with no such argument, is `Refused(Invalid)`, recorded, and no
    /// host asked. A read the gates do not serve answers as they say.
    fn asked_ref(&self, port: &str, method: &str, prefix: &str, name: &str) -> Answer<()> {
        let Serving::Ask { mapping, operation } = serving(port, method) else {
            return Ok(());
        };
        let taken = mapping
            .route(&operation)
            .and_then(|route| {
                route
                    .variables
                    .iter()
                    .find(|variable| variable.name == "ref" && variable.source == "argument")
            })
            .is_some_and(|variable| {
                routes::check_value(&variable.ty, &format!("{prefix}{name}")).is_ok()
            });
        if !taken {
            return Err(self.recorded(port, Outcome::Refused(Refusal::Invalid)));
        }
        Ok(())
    }

    /// The one path of [`Handle::read_words`] and [`Handle::read_keyed`].
    fn read_asked<V>(
        &self,
        port: &str,
        method: &str,
        call: Call,
        asked: Option<Asked>,
        read: Reader<V>,
    ) -> Answer<V> {
        match serving(port, method) {
            Serving::Refused => Err(self.recorded(port, Outcome::Refused(Refusal::Unsupported))),
            Serving::Ask { mapping, operation } => {
                let mut shell = shell(Some(Meter {
                    caller: self.caller().cloned().unwrap_or_default(),
                    port: port.to_string(),
                    pool: pool_of(mapping, &operation),
                }));
                match ask_value(&mut shell, mapping, &operation, &call, asked, read) {
                    Ok(value) => Ok(value),
                    Err(outcome) => Err(self.recorded(port, outcome)),
                }
            }
        }
    }

    /// The bound of a window the forward documents can honour: the
    /// window whole, read in one page. The window last asks the newest,
    /// which a document read oldest first cannot give: the ports'
    /// `Refused(Unsupported)`, recorded, before any request.
    fn whole_window(&self, port: &str, window: &wit_site::Window) -> Answer<u32> {
        match window {
            wit_site::Window::Whole(bound) => Ok(*bound),
            wit_site::Window::Last(_) => {
                Err(self.recorded(port, Outcome::Refused(Refusal::Unsupported)))
            }
        }
    }

    /// A whole list held to the caller's bound: more items than the
    /// bound is the ports' `Unread(Cut)`, recorded, never a list handed
    /// over longer than the caller takes.
    fn within<V>(&self, port: &str, items: Vec<V>, bound: u32) -> Answer<Vec<V>> {
        if items.len() > bound as usize {
            return Err(self.recorded(port, Outcome::Unread(Unread::Cut)));
        }
        Ok(items)
    }

    /// A page of hits held to the `first` the host filled its document
    /// with: more raw nodes than that, counted before a null or a node of
    /// another kind is dropped, is no answer the document gives, the
    /// ports' `Unread(Malformed)`, recorded.
    fn at_most(&self, port: &str, given: usize, first: u32) -> Answer<()> {
        if given > first as usize {
            return Err(self.recorded(port, Outcome::Unread(Unread::Malformed)));
        }
        Ok(())
    }

    /// One batch read of an aliased document, paired with the keys asked:
    /// alias i is the i-th asked key, and each asked key has exactly one
    /// answer in the order asked. Before any request: no keys ask
    /// nothing; more keys than the document's ten aliases are the
    /// caller's bad input, `Refused(Invalid)`; a key that is no number
    /// cannot be asked by number, `Refused(Unsupported)`, and a number
    /// that is no number word is `Refused(Invalid)`. After the answer: a
    /// node is its key's value or its own unread word, and a null the
    /// site's NOT_FOUND vouches for is `NotFound` for its key alone; a
    /// project null that a NOT_FOUND scoped to it vouches for
    /// ([`NO_PROJECT`]) holds no key at all and fails the read
    /// `NotFound`, as a status 404 or 410 does; an answer that leaves an
    /// asked key out, names a number not asked, answers a key at another
    /// alias than the one it was asked at, or holds an alias past the
    /// keys fails the read, `Unread(Malformed)`. A failed read,
    /// refused or met, is recorded once and is the `Err` the caller
    /// answers: each key's for the reads that answer a list
    /// ([`each_key`]), the read's own for the together read, where a
    /// failure the site names no one number for fails the read.
    fn batch<K, V>(
        &self,
        port: &str,
        method: &str,
        keys: &[K],
        number: impl Fn(&K) -> Option<&str>,
        read: Reader<Vec<Slot<V>>>,
    ) -> Result<Vec<(K, Answer<V>)>, wit_site::Outcome>
    where
        K: Clone,
    {
        if keys.is_empty() {
            return Ok(Vec::new());
        }
        let refused = |refusal| Err(self.recorded(port, Outcome::Refused(refusal)));
        if keys.len() > ALIASES {
            return refused(Refusal::Invalid);
        }
        let mut numbers = Vec::with_capacity(keys.len());
        for key in keys {
            numbers.push(self.asked_number(port, number(key))?);
        }
        let slots = self.read_asked(port, method, no_words(), Some(NO_PROJECT), read)?;
        let malformed = || Err(self.recorded(port, Outcome::Unread(Unread::Malformed)));
        let mut answers = Vec::with_capacity(keys.len());
        for (index, slot) in slots.into_iter().enumerate() {
            match (keys.get(index), slot) {
                (None, Slot::Absent) => {}
                (Some(key), Slot::NotFound) => answers.push((
                    key.clone(),
                    Err(crate::bindings::outcome_to_world(Outcome::NotFound)),
                )),
                (Some(key), Slot::Node(named, value)) => {
                    if named.parse::<u64>().ok() != Some(numbers[index]) {
                        return malformed();
                    }
                    answers.push((key.clone(), entry_answer(value)));
                }
                _ => return malformed(),
            }
        }
        if answers.len() != keys.len() {
            return malformed();
        }
        Ok(answers)
    }

    /// One method's answer through the gates with the caller's words
    /// it gives: what is not served records its refusal, what is
    /// served asks the shell through the one recording path with the
    /// call the method brings; both write the tally through
    /// [`Handle::recorded`] alone.
    fn answered_words(&self, port: &str, method: &str, call: Call) -> wit_site::Outcome {
        match serving(port, method) {
            Serving::Refused => self.recorded(port, Outcome::Refused(Refusal::Unsupported)),
            Serving::Ask { mapping, operation } => {
                let mut shell = shell(Some(Meter {
                    caller: self.caller().cloned().unwrap_or_default(),
                    port: port.to_string(),
                    pool: pool_of(mapping, &operation),
                }));
                self.answered_by(&mut shell, mapping, &operation, &call)
            }
        }
    }

    /// One method's answer through the gates with no words of its own:
    /// what is not served records its refusal, what is served asks the
    /// shell with an empty call, the builder then meeting exactly the
    /// words the method did not give.
    fn answered(&self, port: &str, method: &str) -> wit_site::Outcome {
        self.answered_words(port, method, no_words())
    }
}

macro_rules! handles {
    ($($resource:ty),* $(,)?) => {
        $(
            impl Handle for $resource {
                fn reports(&self) -> &RefCell<Reports> {
                    &self.reports
                }

                fn caller(&self) -> Option<&wit_site::Caller> {
                    self.caller.as_ref()
                }
            }
        )*
    };
}

handles!(
    Identity,
    Tickets,
    CodeHost,
    TicketWrites,
    Blueprints,
    BlueprintWrites,
    CodeHostWrites,
    Board,
);

/// A write resource: a [`Handle`] that knows the actor it was opened by
/// and the port word its tally rows name, and answers each write it
/// serves through its realm module.
trait Writes: Handle {
    /// The port word of the resource's tally rows.
    const PORT: &'static str;

    /// The port word the realm's calls are metered under: the port of
    /// the realm its handle writes, whose writes the ports meter names
    /// by the Writes pool.
    const METER_PORT: &'static str;

    /// The actor the handle was opened by.
    fn by(&self) -> Option<&wit_site::Actor>;

    /// One write method's answer: `write`, the realm module's function,
    /// called with a [`Writer`] over the shell that holds `given`, the
    /// words of the call's arguments, and the actor, capped at the most
    /// writes `method`'s entry of the methods map names; what stops it is
    /// written to the tally once. The one path a write is answered by.
    fn wrote<V>(
        &self,
        method: &str,
        given: Vec<String>,
        write: impl FnOnce(&mut Writer<'_, Shell>) -> Did<V>,
    ) -> Answer<V> {
        let mut shell = shell(Some(Meter {
            caller: self.caller().cloned().unwrap_or_default(),
            port: Self::METER_PORT.to_string(),
            pool: Pool::Writes,
        }));
        self.wrote_by(&mut shell, mapping(), method, given, write)
    }

    /// [`Writes::wrote`] over `host` and `mapping`: the path production
    /// walks with the shell and the laws drive with a counting fake. A
    /// method the methods map does not name may make no write.
    fn wrote_by<T: Transport, V>(
        &self,
        host: &mut T,
        mapping: Option<&routes::Mapping>,
        method: &str,
        given: Vec<String>,
        write: impl FnOnce(&mut Writer<'_, T>) -> Did<V>,
    ) -> Answer<V> {
        let most = mapping.and_then(|m| m.writes_of(method)).unwrap_or(0);
        let mut writer = Writer::new(host, mapping, self.by(), given).capped(most);
        write(&mut writer).map_err(|outcome| self.recorded(Self::PORT, outcome))
    }
}

macro_rules! writes {
    ($($resource:ty => ($port:literal, $meter_port:literal)),* $(,)?) => {
        $(
            impl Writes for $resource {
                const PORT: &'static str = $port;

                const METER_PORT: &'static str = $meter_port;

                fn by(&self) -> Option<&wit_site::Actor> {
                    self.by.as_ref()
                }
            }
        )*
    };
}

writes!(
    TicketWrites => ("ticket_writes", "tickets"),
    BlueprintWrites => ("blueprint_writes", "blueprints"),
    CodeHostWrites => ("code_host_writes", "code_host"),
);

/// The word of a ticket key, the number or the key text as the call gave it.
fn key_word(key: &wit_site::TicketKey) -> String {
    match key {
        wit_site::TicketKey::Number(word) | wit_site::TicketKey::Key(word) => word.clone(),
    }
}

/// The render a call's markers give their words by: a pure function of
/// each typed marker, the one render of the factory's
/// markers table the realms write by.
const MARKER_RENDER: crate::writes_rest::Render = crate::markers_edit::render_words;

/// The words of a call with its typed markers: the call's own, then each
/// marker's bytes as [`MARKER_RENDER`] writes them.
fn marked(given: Vec<String>, markers: &[wit_site::Marker]) -> Vec<String> {
    marked_with(given, markers, MARKER_RENDER)
}

/// [`marked`] through `render`.
fn marked_with(
    mut given: Vec<String>,
    markers: &[wit_site::Marker],
    render: crate::writes_rest::Render,
) -> Vec<String> {
    given.extend(crate::writes_rest::marker_words(markers, render));
    given
}

/// The words a close reason gives: the duplicate's key.
fn reason_words(reason: &wit_site::CloseReason) -> Vec<String> {
    match reason {
        wit_site::CloseReason::Duplicate(key) => vec![key_word(key)],
        wit_site::CloseReason::Done | wit_site::CloseReason::NotPlanned => Vec::new(),
    }
}

/// The words a body gives: its text; a summed body is a blob the host
/// holds, whose bytes the call does not give as words.
fn body_words(body: &world::Body) -> Vec<String> {
    match body {
        world::Body::Text(text) => vec![text.clone()],
        world::Body::Summed(_) => Vec::new(),
    }
}

/// The words of the call, each optional word that was given.
fn some_words<'a>(words: impl IntoIterator<Item = Option<&'a String>>) -> Vec<String> {
    words.into_iter().flatten().cloned().collect()
}

/// The pool the status table reads for `operation`: the first pool its
/// route names, in the ports' word. An operation with no route and no
/// pool reads as the unknown pool, never as a pool of the budget.
fn pool_of(mapping: &routes::Mapping, operation: &str) -> Pool {
    status::pool(
        mapping
            .route(operation)
            .and_then(|route| route.pools.first())
            .map(String::as_str),
    )
}

/// One request, asked of `host` once and never again on its own. An
/// answer is the site's, read by the one status table, `status::decode`;
/// the 2xx it passes on read as bytes the component cannot read until a
/// reader is served (10.2's `Unread`). An error is the host's, read by
/// the one table, `transport::failure`. The reasons of both tables are
/// in `docs/architecture.md`, section 8.
fn send<T: Transport>(host: &mut T, request: &Outbound, pool: Pool) -> Outcome {
    match host.request(request) {
        Ok(answer) => status::decode(answer.status, &answer.headers, &answer.body, pool)
            .unwrap_or(Outcome::Unread(Unread::Malformed)),
        Err(error) => transport::failure(error).outcome,
    }
}

// The instance words the host named, held once for the web words that
// build from them, and the meter of this copy: calls and points by
// caller, port and pool, since the component was made. The component
// serves one instance on one thread and answers every call on it, so
// both are held per thread: the unit laws, which run many at once on
// many threads, each name an instance and meter calls of their own.

/// One line of the meter: calls and points under the caller, port and
/// pool words a call is made on.
type MeterRows = BTreeMap<(String, String, String), (u32, u32)>;

thread_local! {
    /// The named instance, until a naming arrives.
    static INSTANCE: RefCell<Option<crate::web_words::Instance>> = const { RefCell::new(None) };
    /// The rows the shell grows as each request leaves.
    static METER: RefCell<MeterRows> = const { RefCell::new(BTreeMap::new()) };
}

/// The instance words the web words build from, when the host has named
/// a project this copy can hold: `None`, until a naming arrives, keeps
/// every web word answering as unwired.
fn instance() -> Option<crate::web_words::Instance> {
    INSTANCE.with(|held| held.borrow().clone())
}

/// The word of a pool, as the mapping spells it: the meter holds the
/// pool by word, and the row reads it back through `status::pool`.
fn pool_word(pool: Pool) -> &'static str {
    match pool {
        Pool::Calls => "calls",
        Pool::Priced => "priced",
        Pool::Search => "search",
        Pool::Writes => "writes",
        Pool::Unknown => "unknown",
        // The ports' enum may grow; a new word names no pool the
        // budget rules read, as the two tables read it.
        _ => "unknown",
    }
}

impl wit_site::Guest for Site {
    /// The host names the project this copy serves. Words the ports'
    /// rule does not hold as one repository name no project, and change
    /// nothing: every web word keeps answering unwired rather than
    /// build a page of a project that cannot be. The first naming that
    /// holds is the one that holds; a later one changes nothing.
    fn configure_instance(words: wit_site::InstanceWords) {
        let Some(held) = crate::web_words::Instance::held(&words) else {
            return;
        };
        INSTANCE.with(|slot| {
            let mut slot = slot.borrow_mut();
            if slot.is_none() {
                *slot = Some(held);
            }
        });
    }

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

    /// Calls and points by caller, port and pool, since the component
    /// was made: the rows the shell grew as each request left, read in
    /// the order its words name them. Without the naming there is no
    /// instance to meter, and no row answers.
    fn meter() -> Vec<wit_site::MeterRow> {
        if instance().is_none() {
            return Vec::new();
        }
        METER.with(|rows| {
            rows.borrow()
                .iter()
                .map(
                    |((caller, port, pool), (calls, points))| wit_site::MeterRow {
                        caller: caller.clone(),
                        port: port_word(port),
                        pool: match status::pool(Some(pool)) {
                            Pool::Calls => world::Pool::Calls,
                            Pool::Priced => world::Pool::Priced,
                            Pool::Search => world::Pool::Search,
                            Pool::Writes => world::Pool::Writes,
                            _ => world::Pool::Unknown,
                        },
                        calls: *calls,
                        points: *points,
                    },
                )
                .collect()
        })
    }

    /// A mark of the closed set names the label of the word table, a
    /// project names its own name when that keeps the rule, and a mark
    /// that is no word names `""`, which is never written (decision
    /// 178; `crate::table` keeps the words).
    fn mark_name(mark: wit_site::Mark) -> String {
        crate::table::mark_name(&mark)
    }

    /// The words the component writes for `marker`, the one render's
    /// bytes ([`MARKER_RENDER`]); `""` for a marker the table cannot
    /// write, a project's own among them, which is never asked.
    fn marker_text(marker: wit_site::Marker) -> String {
        MARKER_RENDER(&marker).unwrap_or_default()
    }
}

impl wit_site::GuestIdentity for Identity {
    /// The identity realm's handle opens: the opening makes the handle
    /// and asks nothing of the site, no request and no made-up account
    /// (10.2). The reads on it answer through the funnel, and the gates
    /// keep the ports' `Refused(Unsupported)` over what is not served.
    fn open(_by: wit_site::Actor, caller: wit_site::Caller) -> Answer<wit_site::Identity> {
        Ok(wit_site::Identity::new(Identity {
            caller: Some(caller),
            ..Default::default()
        }))
    }

    fn take_reports(&self) -> Vec<wit_site::Report> {
        self.reports.borrow_mut().drain()
    }

    /// A served graphql read: the body names the persisted operation
    /// `Viewer` and gives no variable, and the 2xx answer reads into
    /// the ports' account; every other arm reads by the two tables.
    fn me(&self) -> Answer<wit_site::Account> {
        self.read_words("identity", "me", no_words(), read_viewer)
    }

    fn standing(&self, _who: wit_site::AccountId) -> Answer<wit_site::Standing> {
        Err(self.answered("identity", "standing"))
    }

    fn account(&self, _who: wit_site::AccountId) -> Answer<wit_site::Account> {
        Err(self.answered("identity", "account"))
    }

    fn account_by_login(&self, _login: wit_site::Login) -> Answer<wit_site::Account> {
        Err(self.answered("identity", "account-by-login"))
    }

    fn is_organisation(&self, _name: wit_site::Login) -> Answer<bool> {
        Err(self.answered("identity", "is-organisation"))
    }

    fn assignable(&self, _who: wit_site::AccountId) -> Answer<bool> {
        Err(self.answered("identity", "assignable"))
    }

    fn sign_in_link(&self, _state: wit_site::SignInState) -> Answer<wit_site::WebLink> {
        Err(self.answered("identity", "sign-in-link"))
    }
}

/// The document a filtered read asks, by what of a filter it carries.
#[derive(Clone, Copy)]
enum Carries {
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
fn filter_carried(filter: &wit_site::Filter, by: Carries) -> Result<(), Refusal> {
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

/// The document a read of changes asks, by what of a change filter it
/// carries.
#[derive(Clone, Copy)]
enum ChangesCarry {
    /// The pulls list (`PullsList`): the states, the head and one mark
    /// (its labels take a change carrying any of several, where the
    /// filter's `carrying` means every one).
    PullsList,
    /// The board's open changes (`BoardPulls`): the states and the head
    /// alone; it asks no mark.
    BoardPulls,
}

/// Whether `by` can express a change filter, decided before any request,
/// as [`filter_carried`] decides a ticket filter: `Refused(Invalid)` for
/// a mark of no word, the caller's own bad input; the ports'
/// `Refused(Unsupported)` for more marks than the document carries, and
/// for bodies on the board's documents, which select none (the changes
/// read asks bodies on the Bodies twin of its document). The changes read carries an
/// author, closing blueprints, a merge or an update time and numbers,
/// the component filtering on the fields its documents select
/// ([`change_taken`]); the board's open changes carry none of them.
fn change_filter_carried(filter: &wit_site::ChangeFilter, by: ChangesCarry) -> Result<(), Refusal> {
    if filter
        .carrying
        .iter()
        .any(|mark| crate::table::mark_name(mark).is_empty())
    {
        return Err(Refusal::Invalid);
    }
    let (marks, filtered_here) = match by {
        ChangesCarry::PullsList => (1, true),
        ChangesCarry::BoardPulls => (0, false),
    };
    if filter.carrying.len() > marks
        || (!filtered_here
            && (filter.bodies || filtered_by_the_component(filter) || !filter.numbers.is_empty()))
    {
        return Err(Refusal::Unsupported);
    }
    Ok(())
}

/// Whether the component filters a change filter's list itself: an
/// author, closing blueprints, a merge time or an update time, which no
/// pulls document carries as a variable. Such a list is answered only
/// from a whole page: a page that says more follows is refused
/// ([`CodeHost::changes`]).
fn filtered_by_the_component(filter: &wit_site::ChangeFilter) -> bool {
    filter.author.is_some()
        || !filter.closing.is_empty()
        || filter.merged_since.is_some()
        || filter.updated_since.is_some()
}

/// Whether a change filter takes `change`, as the factory's GitHub port
/// takes a pull request (its `takes`): its state among the states, its
/// author the one named (the account asking, by `viewer`, for the
/// handle's own), its head the branch named, every mark of `carrying`
/// held, a blueprint of `closing` of this project among those it closes,
/// merged at or after `merged_since`, updated at or after
/// `updated_since`, and its number among `numbers` where they are named,
/// compared by value ([`number_named`]).
fn change_taken(
    filter: &wit_site::ChangeFilter,
    viewer: Option<&str>,
    change: &wit_site::ChangeDigest,
) -> bool {
    use world::{Author, ChangeState, ChangeStates, RefBlueprintNo};
    let state = matches!(
        (filter.states, &change.state),
        (ChangeStates::All, _)
            | (ChangeStates::Open, ChangeState::Open)
            | (ChangeStates::Merged, ChangeState::Merged(_))
            | (ChangeStates::Closed, ChangeState::Closed(_))
    );
    let by = change.author.as_ref().and_then(|a| a.id.as_deref());
    let author = match &filter.author {
        None => true,
        Some(Author::Me) => viewer.is_some() && by == viewer,
        Some(Author::Account(id)) => by == Some(id.as_str()),
    };
    let marks: Vec<String> = change.marks.iter().map(crate::table::mark_name).collect();
    let carrying = filter
        .carrying
        .iter()
        .all(|mark| marks.contains(&crate::table::mark_name(mark)));
    let closing = filter.closing.is_empty()
        || change.closes.iter().any(
            |closes| matches!(closes, RefBlueprintNo::Here(no) if filter.closing.contains(no)),
        );
    let merged = filter
        .merged_since
        .is_none_or(|since| matches!(&change.state, ChangeState::Merged(m) if m.at >= since));
    state
        && author
        && carrying
        && closing
        && merged
        && filter.head.as_ref().is_none_or(|head| change.head == *head)
        && filter
            .updated_since
            .is_none_or(|since| change.updated >= since)
        && (filter.numbers.is_empty() || number_named(&filter.numbers, &change.no))
}

/// Whether `no` is among the numbers a filter names, by value: each
/// word is asked as the number it parses to ([`Handle::asked_number`]),
/// so a word with a leading zero names the change of its value. A word
/// or a number that does not parse names nothing.
fn number_named(numbers: &[String], no: &str) -> bool {
    no.parse::<u64>()
        .is_ok_and(|no| numbers.iter().any(|n| n.parse::<u64>() == Ok(no)))
}

/// Whether every change of a list the site filtered is one the filter
/// asked ([`change_taken`]): the site was asked those states, that head
/// and that mark, so a change of another is no change of the list, and
/// the read that hands the list back is `Unread(Inconsistent)`.
fn all_asked(filter: &wit_site::ChangeFilter, changes: &[wit_site::ChangeDigest]) -> bool {
    changes
        .iter()
        .all(|change| change_taken(filter, None, change))
}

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

/// A check decided before any request, on a handle: what it refuses is
/// recorded on the handle's tally and answered, and nothing is asked.
fn checked_on<H: Handle>(handle: &H, port: &str, check: Result<(), Refusal>) -> Answer<()> {
    check.map_err(|refusal| handle.recorded(port, Outcome::Refused(refusal)))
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

    fn filed_by(
        &self,
        _by: wit_site::AccountId,
        _since: wit_site::At,
        _bound: wit_site::Bound,
    ) -> Answer<wit_site::WholeFiled> {
        Err(self.answered("tickets", "filed-by"))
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
    /// (a null its NOT_FOUND vouches for) is no change taken; a node of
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
                (None, Slot::Absent) | (Some(_), Slot::NotFound) => {}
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

    fn compare(
        &self,
        _base: wit_site::CommitId,
        _head: wit_site::CommitId,
    ) -> Answer<wit_site::Compared> {
        Err(self.answered("code_host", "compare"))
    }

    fn file(
        &self,
        _path: wit_site::RepoPath,
        _at: wit_site::Rev,
        _limit: String,
    ) -> Answer<Vec<u8>> {
        Err(self.answered("code_host", "file"))
    }

    /// A served persisted read: the body names `PullsList` and gives no
    /// variable (the host fills the states, the head, the mark, the
    /// order and the page from the port call in flight), and the 2xx
    /// answer reads into the ports' whole of changes: a page that may
    /// hold more is no whole answer, and a change that cannot be read
    /// whole is no answer, fail closed. The filter is kept: what the
    /// pulls list cannot carry is refused before any request
    /// ([`change_filter_carried`]), and a list the site filtered that
    /// names a change of another state, head or mark than asked is
    /// `Unread(Inconsistent)` ([`all_asked`]).
    ///
    /// An author, closing blueprints, a merge time and an update time are
    /// filtered here, on the fields the list selects, as the factory's
    /// port filters them; an author of the handle's own reads the list
    /// beside the account asking (`PullsListViewer`). Such a list is
    /// answered from a whole page alone: a page that says more follows
    /// is refused, `Refused(Unsupported)`, recorded, never a part of the
    /// list filtered (the next page's cursor is no word the host fills);
    /// the changes it takes come in the order of their numbers. Numbers
    /// read the changes by number (`PullsByNumber`, or
    /// `PullsByNumberViewer` beside the account asking), up to the
    /// document's ten aliases, each number answered the one asked or
    /// the read `Unread(Inconsistent)`; a number the site holds not is
    /// no change taken.
    fn changes(
        &self,
        filter: wit_site::ChangeFilter,
        bound: wit_site::Bound,
    ) -> Answer<wit_site::WholeChangeDigest> {
        checked_on(
            self,
            "code_host",
            change_filter_carried(&filter, ChangesCarry::PullsList),
        )?;
        if !filter.numbers.is_empty() {
            return self.changes_by_number(&filter, bound);
        }
        if !filtered_by_the_component(&filter) {
            let (method, read): (&str, Reader<wit_site::WholeChangeDigest>) = match filter.bodies {
                true => ("changes-bodies", read_changes_bodies),
                false => ("changes", read_changes),
            };
            let changes = self.read_words("code_host", method, no_words(), read)?;
            if !all_asked(&filter, &changes) {
                return Err(self.recorded("code_host", Outcome::Unread(Unread::Inconsistent)));
            }
            return self.within("code_host", changes, bound);
        }
        let me = matches!(filter.author, Some(world::Author::Me));
        let (method, read): (&str, Reader<crate::reads_graphql::PullsPage>) =
            match (me, filter.bodies) {
                (false, false) => ("changes", read_pulls_page),
                (true, false) => ("changes-viewer", read_pulls_page),
                (false, true) => ("changes-bodies", read_pulls_page_bodies),
                (true, true) => ("changes-viewer-bodies", read_pulls_page_bodies),
            };
        let page = self.read_words("code_host", method, no_words(), read)?;
        if page.more {
            return Err(self.recorded("code_host", Outcome::Refused(Refusal::Unsupported)));
        }
        let viewer = self.viewer_asked(me, page.viewer)?;
        let mut taken: Vec<wit_site::ChangeDigest> = page
            .changes
            .into_iter()
            .filter(|change| change_taken(&filter, viewer.as_deref(), change))
            .collect();
        taken.sort_by_key(|change| change.no.parse::<u64>().unwrap_or(u64::MAX));
        self.within("code_host", taken, bound)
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
    /// any request ([`Handle::asked_number`]). The document
    /// (`BoardMoreFiles`) selects no number of its change, so the answer
    /// cannot be held to the number asked.
    fn changed_files(
        &self,
        no: wit_site::ChangeNo,
        bound: wit_site::Bound,
    ) -> Answer<wit_site::WholeChangedFile> {
        self.asked_number("code_host", Some(&no))?;
        let files =
            self.read_keyed("code_host", "changed-files", ASKED_PULL, read_changed_files)?;
        self.within("code_host", files, bound)
    }

    /// A served persisted read: the body names `PullEvents` and gives no
    /// variable (the host fills the number and the cursor from the port
    /// call in flight), and the 2xx answer reads into the ports' took of
    /// change events, in the site's order. The window whole alone, one
    /// page: a page that says more follows, or more events than the
    /// bound, is `Unread(Cut)`. The window last is refused: the last
    /// document stays unregistered (tehas-factory#4540). The number is
    /// checked before any request and the pull request answered held to
    /// it ([`Handle::asked_number`], [`Handle::read_numbered`]).
    fn activity(
        &self,
        no: wit_site::ChangeNo,
        window: wit_site::Window,
    ) -> Answer<wit_site::TookChangeEvent> {
        let number = self.asked_number("code_host", Some(&no))?;
        let bound = self.whole_window("code_host", &window)?;
        let took =
            self.read_numbered("code_host", "activity", number, ASKED_PULL, read_activity)?;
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

    fn may_write(&self, _who: wit_site::Login) -> Answer<bool> {
        Err(self.answered("code_host", "may-write"))
    }

    /// Not served: the one checks document asks a ref by its name and
    /// requires a check name, so neither a commit nor every check can be
    /// asked (the factory's document change is named in `CHANGELOG.md`).
    fn checks(&self, _at: wit_site::CommitId, _name: Option<String>) -> Answer<wit_site::Checks> {
        Err(self.answered("code_host", "checks"))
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

    /// Not served: the tags document lists refs in the site's order of
    /// names and selects no time of a lightweight tag, so the newest
    /// first cannot be read (the factory's document change is named in
    /// `CHANGELOG.md`).
    fn recent_tags(&self, _first: u32) -> Answer<wit_site::TookTag> {
        Err(self.answered("code_host", "recent-tags"))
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

    fn changed(
        &self,
        _since: Option<wit_site::ChangeToken>,
    ) -> Answer<(bool, wit_site::ChangeToken)> {
        Err(self.answered("code_host", "changed"))
    }

    fn delta(
        &self,
        _from: Option<wit_site::Cursor>,
        _bound: wit_site::Bound,
    ) -> Answer<wit_site::ChangeDelta> {
        Err(self.answered("code_host", "delta"))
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

impl wit_site::GuestBlueprints for Blueprints {
    /// The blueprints realm's handle opens, bound to the host's
    /// instance and actor; the opening makes the handle and asks
    /// nothing of the site (10.2). The reads on it answer through the
    /// funnel, and the gates keep the ports' `Refused(Unsupported)`
    /// over what is not served.
    fn open(_by: wit_site::Actor, caller: wit_site::Caller) -> Answer<wit_site::Blueprints> {
        Ok(wit_site::Blueprints::new(Blueprints {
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

    /// The issue's rest read, its last edit where it changed, and the
    /// pages of its comments the depth takes
    /// (`reads_rest::issue::blueprint`).
    fn blueprint(
        &self,
        no: wit_site::BlueprintNo,
        depth: wit_site::Depth,
    ) -> Answer<wit_site::Blueprint> {
        let mut host = IssueAsk {
            port: "blueprints",
            caller: self.caller.clone(),
        };
        crate::reads_rest::issue::blueprint(&mut host, &no, &depth)
            .map_err(|outcome| self.recorded("blueprints", outcome))
    }

    fn several(
        &self,
        _nos: Vec<wit_site::BlueprintNo>,
        _depth: wit_site::Depth,
    ) -> Vec<(wit_site::BlueprintNo, Answer<wit_site::Blueprint>)> {
        let _ = self.answered("blueprints", "several");
        Vec::new()
    }

    /// The issue's rest read, then one page of its comments, whole or
    /// `Unread(Cut)` (`reads_rest::issue::comments`).
    fn comments(
        &self,
        no: wit_site::BlueprintNo,
        bound: wit_site::Bound,
    ) -> Answer<wit_site::WholeComment> {
        let mut host = IssueAsk {
            port: "blueprints",
            caller: self.caller.clone(),
        };
        crate::reads_rest::issue::comments(&mut host, &no, bound)
            .map_err(|outcome| self.recorded("blueprints", outcome))
    }

    /// Each comment read by its REST number, one `comments.get` each,
    /// in the order asked, each with its own answer, held to the comment
    /// asked (`reads_rest::issue::comments_by_id`); each failure is
    /// recorded on the tally.
    fn comments_by_id(
        &self,
        ids: Vec<wit_site::CommentId>,
    ) -> Vec<(wit_site::CommentId, Answer<wit_site::Comment>)> {
        let mut host = IssueAsk {
            port: "blueprints",
            caller: self.caller.clone(),
        };
        crate::reads_rest::issue::comments_by_id(&mut host, &ids)
            .into_iter()
            .map(|(id, got)| (id, got.map_err(|o| self.recorded("blueprints", o))))
            .collect()
    }

    /// The edits of one body, oldest first: the number is checked before
    /// any request and the blueprint answered held to it
    /// ([`Handle::asked_number`], [`Handle::read_numbered`]).
    fn body_edits(
        &self,
        no: wit_site::BlueprintNo,
        bound: wit_site::Bound,
    ) -> Answer<wit_site::WholeEdit> {
        let number = self.asked_number("blueprints", Some(&no))?;
        let edits = self.read_numbered(
            "blueprints",
            "body-edits",
            number,
            ASKED_ALONE,
            read_body_edits,
        )?;
        self.within("blueprints", edits, bound)
    }

    fn comment_edits(
        &self,
        _id: wit_site::CommentId,
        _bound: wit_site::Bound,
    ) -> Answer<wit_site::WholeEdit> {
        self.read_words("blueprints", "comment-edits", no_words(), read_note_edits)
    }

    /// The host fills each alias from the numbers asked, alias i the i-th
    /// number; each number has one answer in the order asked, a history
    /// that does not read whole, or one longer than the bound, unread for
    /// that number alone ([`Handle::batch`]).
    fn body_edits_of(
        &self,
        nos: Vec<wit_site::BlueprintNo>,
        bound: wit_site::Bound,
    ) -> Vec<(wit_site::BlueprintNo, Answer<wit_site::WholeEdit>)> {
        let answers = self.batch(
            "blueprints",
            "body-edits-of",
            &nos,
            |no| Some(no.as_str()),
            read_body_edits_of,
        );
        each_key(&nos, answers.map(|answers| edits_within(answers, bound)))
    }

    /// As `body-edits-of`, but a failure the site names no one number
    /// for fails the read: a failed request, an error that is no NOT_FOUND
    /// of an alias, an alias the answer leaves out or holds past the
    /// numbers ([`Handle::batch`], which records it once on the tally).
    /// Every word the alias names one number for stays with that number:
    /// a number the site holds not is `NotFound`, and a history that does
    /// not read whole, or one longer than the bound, is that number's
    /// `Unread` alone.
    fn body_edits_together(
        &self,
        nos: Vec<wit_site::BlueprintNo>,
        bound: wit_site::Bound,
    ) -> Answer<Vec<(wit_site::BlueprintNo, Answer<wit_site::WholeEdit>)>> {
        let answers = self.batch(
            "blueprints",
            "body-edits-together",
            &nos,
            |no| Some(no.as_str()),
            read_body_edits_of,
        )?;
        Ok(edits_within(answers, bound))
    }

    fn comment_edits_of(
        &self,
        ids: Vec<wit_site::CommentId>,
        _bound: wit_site::Bound,
    ) -> Vec<(wit_site::CommentId, Answer<wit_site::WholeEdit>)> {
        // Not served while the document names no comment's repository:
        // the refusal, recorded once, is each asked id's answer, one
        // answer per id in the order asked.
        match self.read_words(
            "blueprints",
            "comment-edits-of",
            no_words(),
            read_comment_edits_of,
        ) {
            Ok(asked) => match comment_edits_by_ids(&ids, asked) {
                Ok(answers) => answers,
                Err(outcome) => {
                    let outcome = self.recorded("blueprints", outcome);
                    ids.into_iter().map(|id| (id, Err(outcome))).collect()
                }
            },
            Err(outcome) => ids.into_iter().map(|id| (id, Err(outcome))).collect(),
        }
    }

    fn search(
        &self,
        _words: String,
        _within: wit_site::Within,
        _open: Option<bool>,
        first: u32,
    ) -> Answer<wit_site::TookBlueprintHit> {
        let (took, given) =
            self.read_words("blueprints", "search", no_words(), read_blueprint_hits)?;
        self.at_most("blueprints", given, first)?;
        Ok(took)
    }

    fn attachments(&self, _no: wit_site::BlueprintNo) -> Answer<wit_site::WholeAttachment> {
        Err(self.answered("blueprints", "attachments"))
    }

    /// The files the text links to on the site's own store
    /// ([`crate::web_words::attachments_in`]), once the host has named
    /// the project; while none is named, the store is a word of a site
    /// the component does not know, and no file is named. No request.
    fn attachments_in(&self, text: String) -> Vec<wit_site::Attachment> {
        instance().map_or_else(Vec::new, |_| crate::web_words::attachments_in(&text))
    }

    fn fetch(&self, _a: wit_site::AttachmentId, _limit: String) -> Answer<wit_site::Outbound> {
        Err(self.answered("blueprints", "fetch"))
    }

    fn changed(
        &self,
        _since: Option<wit_site::ChangeToken>,
    ) -> Answer<(bool, wit_site::ChangeToken)> {
        Err(self.answered("blueprints", "changed"))
    }

    fn delta(
        &self,
        _from: Option<wit_site::Cursor>,
        _bound: wit_site::Bound,
    ) -> Answer<wit_site::BlueprintDelta> {
        Err(self.answered("blueprints", "delta"))
    }
}

impl wit_site::GuestBlueprintWrites for BlueprintWrites {
    /// The blueprint writes' handle opens, bound to the host's instance and the
    /// actor it names; the opening makes the handle and asks nothing of
    /// the site (10.2).
    fn open(by: wit_site::Actor, caller: wit_site::Caller) -> Answer<wit_site::BlueprintWrites> {
        Ok(wit_site::BlueprintWrites::new(BlueprintWrites {
            reports: RefCell::default(),
            by: Some(by),
            caller: Some(caller),
        }))
    }

    fn take_reports(&self) -> Vec<wit_site::Report> {
        self.reports.borrow_mut().drain()
    }

    fn open_blueprint(&self, new: wit_site::NewBlueprint) -> Answer<wit_site::PostedBlueprintNo> {
        let mut given = body_words(&new.body);
        given.push(new.title.clone());
        let given = marked(given, &new.markers);
        self.wrote("blueprint-writes.open", given, |w| {
            writes_blueprints::open_blueprint(w, &new)
        })
    }

    fn edit(
        &self,
        no: wit_site::BlueprintNo,
        title: Option<String>,
        body: Option<String>,
        markers: wit_site::MarkerEdit,
        since: wit_site::Revision,
    ) -> Answer<wit_site::WebLink> {
        let mut given = some_words([title.as_ref(), body.as_ref()]);
        given.push(no.clone());
        let given = marked(given, &markers.set);
        self.wrote("blueprint-writes.edit", given, |w| {
            writes_blueprints::edit(w, &no, title.as_deref(), body.as_deref(), &markers, &since)
        })
    }

    fn comment(
        &self,
        no: wit_site::BlueprintNo,
        body: String,
        markers: Vec<wit_site::Marker>,
    ) -> Answer<wit_site::PostedCommentId> {
        let given = marked(vec![no.clone(), body.clone()], &markers);
        self.wrote("blueprint-writes.comment", given, |w| {
            writes_blueprints::comment(w, &no, &body, &markers)
        })
    }

    fn edit_comment(
        &self,
        id: wit_site::CommentId,
        body: String,
        markers: wit_site::MarkerEdit,
        since: wit_site::Revision,
    ) -> Answer<wit_site::WebLink> {
        let given = marked(vec![id.clone(), body.clone()], &markers.set);
        self.wrote("blueprint-writes.edit_comment", given, |w| {
            writes_blueprints::edit_comment(w, &id, &body, &markers, &since)
        })
    }

    fn close(&self, _no: wit_site::BlueprintNo, _done: bool) -> Answer<()> {
        Err(self.answered("blueprint_writes", "close"))
    }
}

impl wit_site::GuestCodeHostWrites for CodeHostWrites {
    /// The code host writes' handle opens, bound to the host's instance and the
    /// actor it names; the opening makes the handle and asks nothing of
    /// the site (10.2).
    fn open(by: wit_site::Actor, caller: wit_site::Caller) -> Answer<wit_site::CodeHostWrites> {
        Ok(wit_site::CodeHostWrites::new(CodeHostWrites {
            reports: RefCell::default(),
            by: Some(by),
            caller: Some(caller),
        }))
    }

    fn take_reports(&self) -> Vec<wit_site::Report> {
        self.reports.borrow_mut().drain()
    }

    fn open_change(&self, new: wit_site::NewChange) -> Answer<wit_site::PostedChangeNo> {
        let mut given = body_words(&new.body);
        given.extend([new.head.clone(), new.base.clone(), new.title.clone()]);
        given.extend(new.closes.iter().cloned());
        self.wrote("code-host-writes.open_change", given, |w| {
            writes_change::open_change(w, &new)
        })
    }

    fn edit_change(
        &self,
        _no: wit_site::ChangeNo,
        _title: Option<String>,
        _body: Option<String>,
        _markers: wit_site::MarkerEdit,
    ) -> Answer<wit_site::WebLink> {
        Err(self.answered("code_host_writes", "edit-change"))
    }

    fn mark_change(&self, no: wit_site::ChangeNo, mark: wit_site::Mark) -> Answer<()> {
        let mut given = mark_words(&mark);
        given.push(no.clone());
        self.wrote("code-host-writes.mark_change", given, |w| {
            writes_marks::mark_change(w, &no, &mark)
        })
    }

    fn unmark_change(&self, no: wit_site::ChangeNo, mark: wit_site::Mark) -> Answer<()> {
        let mut given = mark_words(&mark);
        given.push(no.clone());
        self.wrote("code-host-writes.unmark_change", given, |w| {
            writes_marks::unmark_change(w, &no, &mark)
        })
    }

    fn comment_change(
        &self,
        no: wit_site::ChangeNo,
        body: String,
        markers: Vec<wit_site::Marker>,
    ) -> Answer<wit_site::PostedCommentId> {
        let given = marked(vec![no.clone(), body.clone()], &markers);
        self.wrote("code-host-writes.comment_change", given, |w| {
            writes_change::comment_change(w, &no, &body, &markers)
        })
    }

    fn close_change(&self, _no: wit_site::ChangeNo) -> Answer<()> {
        Err(self.answered("code_host_writes", "close-change"))
    }

    fn merge(
        &self,
        _no: wit_site::ChangeNo,
        _head: wit_site::CommitId,
        _how: wit_site::MergeHow,
    ) -> Answer<()> {
        Err(self.answered("code_host_writes", "merge"))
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
                self.answered("code_host_writes", "propose"),
            )),
        })
    }

    fn tag(&self, _name: wit_site::TagName, _at: wit_site::CommitId) -> Answer<()> {
        Err(self.answered("code_host_writes", "tag"))
    }

    fn set_status(&self, _at: wit_site::CommitId, _status: wit_site::Status) -> Answer<()> {
        Err(self.answered("code_host_writes", "set-status"))
    }

    fn new_release(&self, _new: wit_site::NewRelease) -> Answer<wit_site::PostedReleaseId> {
        Err(self.answered("code_host_writes", "new-release"))
    }

    fn upload(
        &self,
        _release: wit_site::ReleaseId,
        _name: wit_site::FileName,
        _file: wit_site::Sum,
    ) -> Answer<()> {
        Err(self.answered("code_host_writes", "upload"))
    }

    fn publish_release(&self, _release: wit_site::ReleaseId) -> Answer<()> {
        Err(self.answered("code_host_writes", "publish-release"))
    }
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

crate::bindings::export!(Site with_types_in crate::bindings);

/// The recorded transport of `tests/`, which the unit laws below replay
/// the graphql exchanges through: the host of one instance, filling a
/// persisted operation's variables from the port call in flight.
#[cfg(test)]
#[path = "../tests/recorded_transport/mod.rs"]
mod recorded_transport;

#[cfg(test)]
mod tests {
    use super::recorded_transport::{answer_of, exchanges, Form, Recorded};
    use super::*;
    use crate::transport::{failure, Answer, Error, Outbound, Rule};
    use wit_site::{
        GuestBlueprintWrites, GuestBlueprints, GuestBoard, GuestCodeHost, GuestCodeHostWrites,
        GuestTicketWrites, GuestTickets,
    };

    /// The fake host of one thread's law: the requests it was asked, and
    /// the replies it gives in turn, the last one again for every ask
    /// past them.
    type Faked = (Vec<Outbound>, Vec<Result<Answer, Error>>);

    thread_local! {
        static FAKED: RefCell<Option<Faked>> = const { RefCell::new(None) };
        static REPLAY: RefCell<Option<Recorded>> = const { RefCell::new(None) };
    }

    /// A mark gives its label as GitHub spells it, a pure function of the
    /// typed mark by the code's one table, so a write may name the label
    /// in its path; a project's own mark names itself; a mark that is no
    /// word gives none.
    #[test]
    fn a_mark_gives_its_label_as_the_calls_word() {
        use crate::bindings::tehas::adapter::outcome::{Act, State};
        assert_eq!(
            mark_words(&wit_site::Mark::State(State::Running)),
            ["tehas:running"]
        );
        assert_eq!(
            mark_words(&wit_site::Mark::State(State::NeedsPerson)),
            ["needs-human-attention"]
        );
        assert_eq!(
            mark_words(&wit_site::Mark::Act(Act::Approve)),
            ["tehas:ready"]
        );
        assert_eq!(mark_words(&wit_site::Mark::Epic), ["epic"]);
        assert_eq!(
            mark_words(&wit_site::Mark::Project("area-x".to_string())),
            ["area-x"]
        );
        assert!(mark_words(&wit_site::Mark::Unknown).is_empty());
        assert!(mark_words(&wit_site::Mark::Act(Act::Unknown)).is_empty());
    }

    /// A call's markers join its words through the render, each marker
    /// one word after the call's own; the export's render is the one
    /// render of the markers table, and a marker it cannot write gives
    /// none.
    #[test]
    fn a_calls_markers_join_its_words_through_the_render() {
        fn render(marker: &wit_site::Marker) -> Option<String> {
            match marker {
                wit_site::Marker::HoldCleared => Some("<!-- tehas:hold-cleared -->".to_string()),
                _ => None,
            }
        }
        let markers = [wit_site::Marker::HoldCleared, wit_site::Marker::Unknown];
        assert_eq!(
            marked_with(vec!["7".to_string()], &markers, render),
            ["7", "<!-- tehas:hold-cleared -->"]
        );
        assert_eq!(
            marked(vec!["7".to_string()], &markers),
            ["7", "<!-- tehas:hold-cleared -->"]
        );
        let unwritable = [wit_site::Marker::Unknown];
        assert_eq!(marked(vec!["7".to_string()], &unwritable), ["7"]);
        let edit = wit_site::MarkerEdit {
            set: vec![wit_site::Marker::HoldCleared],
            drop: Vec::new(),
        };
        assert_eq!(
            marked_with(Vec::new(), &edit.set, render),
            ["<!-- tehas:hold-cleared -->"]
        );
    }

    /// What the shell answers in a unit law: the thread's recorded host
    /// where the law replays the recorded exchanges, else the thread's
    /// fake host, or, where the law set neither, the host's refusal of a
    /// route it does not hold, so no law ever reaches the world's import.
    pub(super) fn faked(request: &Outbound) -> Result<Answer, Error> {
        let replayed = REPLAY.with(|replay| {
            replay
                .borrow_mut()
                .as_mut()
                .map(|host| host.request(request))
        });
        if let Some(answer) = replayed {
            return answer;
        }
        FAKED.with(|faked| {
            let mut faked = faked.borrow_mut();
            let Some((asked, replies)) = faked.as_mut() else {
                return Err(Error::Refused(Rule::Route));
            };
            composed_graphql_allowed(request);
            asked.push(request.clone());
            match replies.len() {
                0 => Err(Error::Refused(Rule::Route)),
                1 => replies[0].clone(),
                _ => replies.remove(0),
            }
        })
    }

    /// The unit laws that answer a graphql request with an answer
    /// composed in code rather than a recording: each holds a case no
    /// recording of the document's shape holds (a status, a site that
    /// holds nothing, a malformed, cut or inconsistent answer, a node of
    /// another number or name, the one ask a refused filter's twin makes).
    /// The list is closed: a graphql request any other unit law asks is
    /// answered by its exchange through the recorded host ([`replayed`]),
    /// or as the site not reached where a row of
    /// `tests/replay/NOT_SERVED.md` names it, or fails the law.
    ///
    /// The laws past the first twenty two each name their reason above
    /// them. They hold what an answer says, and the factory host's replay
    /// holds the request bodies alone: it checks the body each graphql
    /// exchange sends against what its gate sends, and never what an
    /// answer holds. So the answer side cases need answers composed here
    /// until recordings of them land. The list shrinks as they land under
    /// tehas-app/tehas-factory#4606.
    const COMPOSING_LAWS: &[&str] = &[
        "a_batch_answers_each_asked_key_once_in_the_order_asked",
        "a_batch_read_of_a_project_the_site_holds_not_fails_not_found",
        "a_change_filter_the_pulls_list_cannot_express_is_refused_before_any_request",
        "a_filter_the_document_cannot_express_is_refused_before_any_request",
        "a_history_answers_the_kinds_asked_and_every_event_for_none",
        "a_history_keeps_its_only_and_refuses_a_kind_no_item_type_gives",
        "a_keyed_read_asks_only_a_number_and_answers_only_that_number",
        "a_keyed_read_holds_the_item_asked_before_the_word_of_its_nodes",
        "an_open_changes_ask_the_document_cannot_answer_is_refused_before_any_request",
        "an_open_work_ask_the_document_cannot_fill_is_refused_before_any_request",
        "an_open_work_filter_the_document_cannot_express_is_refused_before_any_request",
        "an_unread_answer_names_its_word_through_the_funnel",
        "a_read_keyed_by_a_name_asks_only_a_name_the_mapping_takes_and_answers_only_that_name",
        "a_search_hit_with_a_parent_is_refused",
        "a_search_of_more_raw_nodes_than_its_first_reads_malformed",
        "a_single_read_of_a_key_the_site_holds_not_is_not_found",
        "a_single_read_of_a_project_the_site_holds_not_is_not_found",
        "a_whole_list_past_its_bound_is_cut",
        "a_window_whole_answers_within_its_bound_or_is_cut",
        // A touched issue, its body's last edit beside it: no recording
        // of the board's own reads of issue 7 exists.
        "a_work_item_is_the_ticket_with_the_queue_pages_shape_beside_it",
        "branch_checks_of_no_check_name_is_refused_before_any_request",
        "closed_since_keeps_the_tickets_closed_since_not_those_touched_since",
        "the_together_read_fails_only_where_no_one_number_is_named",
        // A node of another number or name: the changes by number.
        "the_changes_by_number_hold_each_slot_to_the_number_asked",
        // A node of another state or head: the lists the site filters.
        "a_change_of_another_state_or_head_than_asked_is_inconsistent",
        // Malformed: an answer without the project id its document selects.
        "a_changes_answer_without_its_project_id_is_malformed",
        // A page that says more follow, no recording under this key.
        "a_time_filtered_changes_read_refuses_a_page_that_says_more_follow",
        // The what read: no recording of the aliased question of items
        // stands here yet, and its answer side cases hold what no
        // recording gives.
        "the_items_read_answers_what_each_number_names",
        "the_items_read_asks_the_items_document_of_the_numbers_in_flight",
    ];

    /// A graphql request answered by the thread's fake host fails the law
    /// unless the law is one of [`COMPOSING_LAWS`]: no other law answers a
    /// graphql read with an answer composed in code. A rest request is
    /// not held here.
    fn composed_graphql_allowed(request: &Outbound) {
        if request.path != "/graphql" {
            return;
        }
        let thread = std::thread::current();
        let law = thread
            .name()
            .and_then(|name| name.rsplit("::").next())
            .unwrap_or_default();
        assert!(
            COMPOSING_LAWS.contains(&law),
            "{law}: a graphql request with no exchange and no row of \
             tests/replay/NOT_SERVED.md, answered by a composed answer"
        );
    }

    /// Runs `law` with the handles' shell answering from `replies`, and
    /// gives back what the law returned beside every request it asked.
    fn through<R>(
        replies: Vec<Result<Answer, Error>>,
        law: impl FnOnce() -> R,
    ) -> (R, Vec<Outbound>) {
        FAKED.with(|faked| *faked.borrow_mut() = Some((Vec::new(), replies)));
        let got = law();
        let asked = FAKED
            .with(|faked| faked.borrow_mut().take())
            .map(|(asked, _)| asked)
            .unwrap_or_default();
        (got, asked)
    }

    /// A filter that narrows nothing.
    fn any_filter() -> wit_site::Filter {
        wit_site::Filter {
            open: None,
            carrying: Vec::new(),
            carrying_any: Vec::new(),
            kind: None,
            target: None,
            blocker: None,
            part: None,
            mention: None,
        }
    }

    /// A SearchIssues answer of one hit, its `parent` as given (the
    /// document's own selection shape: the hit selects no repository of
    /// its own, the parent its number and its repository).
    fn search_answer(parent: &str) -> Vec<u8> {
        format!(
            r#"{{"data":{{"search":{{"pageInfo":{{"hasNextPage":false}},"nodes":[{{"number":21,"title":"Part two","body":"","state":"OPEN","stateReason":null,"url":"https://github.com/acme/widget/issues/21","createdAt":"2026-02-02T09:00:00Z","updatedAt":"2026-02-03T09:00:00Z","author":null,"issueType":null,"milestone":null,"labels":{{"totalCount":0,"nodes":[]}},"parent":{parent}}}]}}}}}}"#
        )
        .into_bytes()
    }

    /// Whether an answer is the ports' `Refused(Invalid)`.
    fn invalid(outcome: &wit_site::Outcome) -> bool {
        matches!(
            outcome,
            wit_site::Outcome::Refused(crate::bindings::tehas::adapter::outcome::Refusal::Invalid)
        )
    }

    /// The filters of the laws: the marks it carries every one of, the
    /// marks it carries any of, a kind and a target, each as given.
    fn filter_of(
        open: Option<bool>,
        carrying: Vec<wit_site::Mark>,
        carrying_any: Vec<wit_site::Mark>,
        kind: Option<wit_site::Kind>,
        target: Option<String>,
    ) -> wit_site::Filter {
        wit_site::Filter {
            open,
            carrying,
            carrying_any,
            kind,
            target,
            blocker: None,
            part: None,
            mention: None,
        }
    }

    /// Each filtered read keeps its filter and answers the ports'
    /// `Refused(Unsupported)`, through its handle and before any request,
    /// for a filter its document cannot express. The rules: `count` and
    /// `recent` ask the site's search, which carries open or closed and
    /// every mark of `carrying`, and no kind, target or `carrying_any`;
    /// `list` asks the issues list, which carries open or closed, one
    /// mark (its labels take any of several, never every one) and the
    /// target, and no kind or `carrying_any`; `closed-since` asks the
    /// closed issues since a time, which carries no mark, kind or target,
    /// and a filter that asks for open tickets is `Refused(Invalid)`. A
    /// mark of no word is the caller's bad input, `Refused(Invalid)`. A
    /// filter each read can express asks the host once.
    #[test]
    fn a_filter_the_document_cannot_express_is_refused_before_any_request() {
        use crate::bindings::tehas::adapter::outcome::State;
        let epic = || wit_site::Mark::Epic;
        let running = || wit_site::Mark::State(State::Running);
        let any_of = || filter_of(None, Vec::new(), vec![epic(), running()], None, None);
        let kind = || {
            filter_of(
                None,
                Vec::new(),
                Vec::new(),
                Some(wit_site::Kind::Bug),
                None,
            )
        };
        let target = || filter_of(None, Vec::new(), Vec::new(), None, Some("3".to_string()));
        let two = || filter_of(None, vec![epic(), running()], Vec::new(), None, None);
        let one = || filter_of(Some(true), vec![epic()], Vec::new(), None, None);
        let at = 1_770_000_000;
        let none = || answered(200, &[], b"{}");
        for filter in [any_of(), kind(), target()] {
            let (got, asked) = through(vec![none()], || Tickets::default().count(filter.clone()));
            refused(&got.expect_err("count refused"));
            assert!(asked.is_empty(), "count asked for {filter:?}");
            let (got, asked) = through(vec![none()], || {
                Tickets::default().recent(filter.clone(), 10)
            });
            refused(&got.expect_err("recent refused"));
            assert!(asked.is_empty(), "recent asked for {filter:?}");
        }
        for filter in [any_of(), kind(), two()] {
            let (got, asked) =
                through(vec![none()], || Tickets::default().list(filter.clone(), 50));
            refused(&got.expect_err("list refused"));
            assert!(asked.is_empty(), "list asked for {filter:?}");
        }
        for filter in [
            any_of(),
            kind(),
            target(),
            two(),
            filter_of(None, vec![epic()], Vec::new(), None, None),
        ] {
            let (got, asked) = through(vec![none()], || {
                Tickets::default().closed_since(filter.clone(), at, 50)
            });
            refused(&got.expect_err("closed-since refused"));
            assert!(asked.is_empty(), "closed-since asked for {filter:?}");
        }
        let open = filter_of(Some(true), Vec::new(), Vec::new(), None, None);
        let (got, asked) = through(vec![none()], || {
            Tickets::default().closed_since(open, at, 50)
        });
        assert!(invalid(&got.expect_err("closed-since of open tickets")));
        assert!(asked.is_empty());
        let unknown = filter_of(None, vec![wit_site::Mark::Unknown], Vec::new(), None, None);
        let (got, asked) = through(vec![none()], || Tickets::default().count(unknown));
        assert!(invalid(&got.expect_err("a mark of no word")));
        assert!(asked.is_empty());
        // What each document expresses asks the host, once.
        let (_, asked) = through(vec![none()], || Tickets::default().count(two()));
        assert_eq!(asked.len(), 1, "count of every one of two marks");
        let (_, asked) = through(vec![none()], || Tickets::default().recent(two(), 10));
        assert_eq!(asked.len(), 1, "recent of every one of two marks");
        let (_, asked) = through(vec![none()], || Tickets::default().list(one(), 50));
        assert_eq!(asked.len(), 1, "list of one mark");
        let (_, asked) = through(vec![none()], || Tickets::default().list(target(), 50));
        assert_eq!(asked.len(), 1, "list of a target");
        let closed = filter_of(Some(false), Vec::new(), Vec::new(), None, None);
        let (_, asked) = through(vec![none()], || {
            Tickets::default().closed_since(closed, at, 50)
        });
        assert_eq!(asked.len(), 1, "closed-since of every close");
    }

    /// A change filter that narrows nothing past the states it takes.
    fn change_filter(states: world::ChangeStates) -> wit_site::ChangeFilter {
        wit_site::ChangeFilter {
            states,
            author: None,
            head: None,
            carrying: Vec::new(),
            closing: Vec::new(),
            merged_since: None,
            updated_since: None,
            numbers: Vec::new(),
            bodies: false,
        }
    }

    /// The change filters past the states, the head and one mark, each
    /// beside its name: an author, closing blueprints, a merge time, an
    /// update time, numbers, more than one mark (the labels take a change
    /// carrying any of several, where `carrying` means every one) and
    /// bodies (no document selects one). The board's open changes carry
    /// none of them; the changes read carries the first five, filtering
    /// them itself, and refuses the last two.
    fn change_filters_no_list_carries() -> Vec<(&'static str, wit_site::ChangeFilter)> {
        use crate::bindings::tehas::adapter::outcome::State;
        let base = || change_filter(world::ChangeStates::Open);
        vec![
            (
                "author",
                wit_site::ChangeFilter {
                    author: Some(world::Author::Me),
                    ..base()
                },
            ),
            (
                "closing",
                wit_site::ChangeFilter {
                    closing: vec!["3".to_string()],
                    ..base()
                },
            ),
            (
                "merged since",
                wit_site::ChangeFilter {
                    merged_since: Some(1_770_000_000),
                    ..base()
                },
            ),
            (
                "updated since",
                wit_site::ChangeFilter {
                    updated_since: Some(1_770_000_000),
                    ..base()
                },
            ),
            (
                "numbers",
                wit_site::ChangeFilter {
                    numbers: vec!["9".to_string()],
                    ..base()
                },
            ),
            (
                "two marks",
                wit_site::ChangeFilter {
                    carrying: vec![wit_site::Mark::Epic, wit_site::Mark::State(State::Running)],
                    ..base()
                },
            ),
            (
                "bodies",
                wit_site::ChangeFilter {
                    bodies: true,
                    ..base()
                },
            ),
        ]
    }

    /// Whether the handle's tally holds the one row of the ports'
    /// `Refused(Unsupported)`, met once.
    fn tallied_unsupported(rows: &[wit_site::Report]) -> bool {
        rows.len() == 1 && rows[0].calls == 1 && {
            let outcome = &rows[0].outcome;
            matches!(
                outcome,
                wit_site::Outcome::Refused(
                    crate::bindings::tehas::adapter::outcome::Refusal::Unsupported
                )
            )
        }
    }

    /// One closed ticket node of the ClosedSince document's shape, closed
    /// and last updated at the times given.
    fn closed_node(number: u64, closed: &str, updated: &str) -> String {
        format!(
            r#"{{"number":{number},"title":"r","body":"","state":"CLOSED","stateReason":"COMPLETED","url":"https://github.com/acme/widget/issues/{number}","createdAt":"2025-01-01T00:00:00Z","updatedAt":"{updated}","author":null,"issueType":null,"milestone":null,"labels":{{"totalCount":0,"nodes":[]}},"parent":null,"closedAt":"{closed}","closes":{{"nodes":[]}},"subIssues":{{"totalCount":0}},"closedByPullRequestsReferences":{{"totalCount":0,"nodes":[]}}}}"#
        )
    }

    /// The closed-since document's `since` is the site's issue filter,
    /// which takes a ticket updated at or after the time, not one closed
    /// then. The read keeps the tickets whose closing time is at or after
    /// `since` alone, a ticket closed before it and touched after it left
    /// out, and only then holds the list to the bound: the ticket left out
    /// is never counted toward a cut.
    #[test]
    fn closed_since_keeps_the_tickets_closed_since_not_those_touched_since() {
        let since = 1_796_083_200; // 2026-12-01T00:00:00Z
        let body = format!(
            r#"{{"data":{{"repository":{{"databaseId":7001,"issues":{{"pageInfo":{{"hasNextPage":false,"endCursor":null}},"nodes":[{},{},{}]}}}}}}}}"#,
            closed_node(3, "2025-06-01T00:00:00Z", "2026-12-05T00:00:00Z"),
            closed_node(4, "2026-12-01T00:00:00Z", "2026-12-01T00:00:00Z"),
            closed_node(5, "2026-12-03T00:00:00Z", "2026-12-03T00:00:00Z"),
        );
        let closed = filter_of(Some(false), Vec::new(), Vec::new(), None, None);
        let (got, asked) = through(vec![answered(200, &[], body.as_bytes())], || {
            Tickets::default().closed_since(closed.clone(), since, 2)
        });
        assert_eq!(asked.len(), 1);
        let got = got.expect("the tickets closed since");
        let numbers: Vec<String> = got
            .iter()
            .map(|ticket| format!("{:?}", ticket.digest.key))
            .collect();
        assert_eq!(
            numbers,
            [
                format!("{:?}", wit_site::TicketKey::Number("4".to_string())),
                format!("{:?}", wit_site::TicketKey::Number("5".to_string())),
            ]
        );
        assert!(got.iter().all(|ticket| ticket.closed >= since));
    }

    /// The branch checks document requires a check name: with none, every
    /// check of the branch cannot be asked, and the read answers the
    /// ports' `Refused(Unsupported)`, recorded on the handle's tally,
    /// before any request. With a name it asks once.
    #[test]
    fn branch_checks_of_no_check_name_is_refused_before_any_request() {
        let none = || answered(200, &[], b"{}");
        let handle = CodeHost::default();
        let (got, asked) = through(vec![none()], || {
            handle.branch_checks("main".to_string(), None)
        });
        refused(&got.expect_err("every check refused"));
        assert!(asked.is_empty(), "branch checks of no name asked");
        assert!(tallied_unsupported(&CodeHost::take_reports(&handle)));
        let (_, asked) = through(vec![none()], || {
            CodeHost::default().branch_checks("main".to_string(), Some("build".to_string()))
        });
        assert_eq!(asked.len(), 1, "branch checks of one name");
    }

    /// A single read's answer: a null at `repository.<field>` beside the
    /// errors given.
    fn null_at(field: &str, errors: &str) -> Vec<u8> {
        format!(
            r#"{{"data":{{"repository":{{"databaseId":1,"{field}":null}}}},"errors":{errors}}}"#
        )
        .into_bytes()
    }

    /// One error of the given type, scoped to `repository.<field>`.
    fn error_at(kind: &str, field: &str) -> String {
        format!(r#"[{{"type":"{kind}","path":["repository","{field}"],"message":"x"}}]"#)
    }

    /// One single read run through its handle: its failure, if it fails.
    type SingleRead = Box<dyn Fn() -> Option<wit_site::Outcome>>;

    /// The single keyed graphql reads, each beside the field its document
    /// asks the one item at, run through its handle.
    fn single_reads() -> Vec<(&'static str, &'static str, SingleRead)> {
        let key = || wit_site::TicketKey::Number("999999".to_string());
        vec![
            (
                "history",
                "issue",
                Box::new(move || {
                    Tickets::default()
                        .history(key(), wit_site::Window::Whole(10), None)
                        .err()
                }),
            ),
            (
                "blockers",
                "issue",
                Box::new(move || Tickets::default().blockers(key()).err()),
            ),
            (
                "parts",
                "issue",
                Box::new(move || Tickets::default().parts(key()).err()),
            ),
            (
                "changed-files",
                "pullRequest",
                Box::new(|| {
                    CodeHost::default()
                        .changed_files("999999".to_string(), 10)
                        .err()
                }),
            ),
            (
                "activity",
                "pullRequest",
                Box::new(|| {
                    CodeHost::default()
                        .activity("999999".to_string(), wit_site::Window::Whole(10))
                        .err()
                }),
            ),
            (
                "body-edits",
                "s0",
                Box::new(|| {
                    Blueprints::default()
                        .body_edits("999999".to_string(), 10)
                        .err()
                }),
            ),
        ]
    }

    /// A single keyed graphql read answers the ports' `NotFound` where the
    /// site holds nothing under the key: a null at the asked field that a
    /// NOT_FOUND error scoped to that same field vouches for, the rule the
    /// aliased batch reads hold for one alias. Every other error beside
    /// the null (another type, or a NOT_FOUND scoped elsewhere), and a null
    /// no error vouches for, stays `Unread(Malformed)`. The tag resolve read
    /// asks a ref, which the site answers null with no error when it holds
    /// none: that null is its `NotFound`.
    #[test]
    fn a_single_read_of_a_key_the_site_holds_not_is_not_found() {
        let not_found = word(&crate::bindings::outcome_to_world(Outcome::NotFound));
        let malformed = word(&crate::bindings::outcome_to_world(Outcome::Unread(
            Unread::Malformed,
        )));
        for (name, field, read) in single_reads() {
            let cases = [
                (null_at(field, &error_at("NOT_FOUND", field)), &not_found),
                (null_at(field, &error_at("FORBIDDEN", field)), &malformed),
                (
                    null_at(field, &error_at("NOT_FOUND", "elsewhere")),
                    &malformed,
                ),
                (null_at(field, "null"), &malformed),
            ];
            for (body, want) in cases {
                let (got, asked) = through(vec![answered(200, &[], &body)], &read);
                assert_eq!(asked.len(), 1, "{name}");
                let got = got.map(|outcome| word(&outcome));
                assert_eq!(
                    got.as_ref(),
                    Some(want),
                    "{name}: {}",
                    String::from_utf8_lossy(&body)
                );
            }
        }
        let (got, _) = through(vec![answered(200, &[], &null_at("ref", "null"))], || {
            CodeHost::default().resolve_tag("v9.9.9".to_string())
        });
        assert_eq!(
            got.err().map(|outcome| word(&outcome)).as_ref(),
            Some(&not_found),
            "resolve-tag of a ref the site holds not"
        );
        let (got, _) = through(
            vec![answered(
                200,
                &[],
                &null_at("ref", &error_at("FORBIDDEN", "ref")),
            )],
            || CodeHost::default().resolve_tag("v9.9.9".to_string()),
        );
        assert_eq!(
            got.err().map(|outcome| word(&outcome)).as_ref(),
            Some(&malformed)
        );
        // The NotFound reaches the handle's tally as the read met it.
        let handle = Tickets::default();
        let body = null_at("issue", &error_at("NOT_FOUND", "issue"));
        let _ = through(vec![answered(200, &[], &body)], || {
            handle.parts(wit_site::TicketKey::Number("999999".to_string()))
        });
        let rows = Tickets::take_reports(&handle);
        assert_eq!(rows.len(), 1, "{rows:?}");
        assert_eq!(word(&rows[0].outcome), not_found);
    }

    /// A single keyed read answers the ports' `NotFound` where the site
    /// holds no project at all: `data.repository` null beside a NOT_FOUND
    /// scoped to `["repository"]` holds nothing under any key asked below
    /// it. A repository null with no error, with a FORBIDDEN, or with a
    /// NOT_FOUND scoped to the asked field below it stays
    /// `Unread(Malformed)`. The tag resolve read holds the same rule, and
    /// the NotFound reaches the handle's tally.
    #[test]
    fn a_single_read_of_a_project_the_site_holds_not_is_not_found() {
        let not_found = word(&crate::bindings::outcome_to_world(Outcome::NotFound));
        let malformed = word(&crate::bindings::outcome_to_world(Outcome::Unread(
            Unread::Malformed,
        )));
        let gone = |errors: &str| {
            format!(r#"{{"data":{{"repository":null}},"errors":{errors}}}"#).into_bytes()
        };
        let at_repository =
            |kind: &str| format!(r#"[{{"type":"{kind}","path":["repository"],"message":"x"}}]"#);
        let mut reads: Vec<(&str, &str, SingleRead)> = single_reads();
        reads.push((
            "resolve-tag",
            "ref",
            Box::new(|| CodeHost::default().resolve_tag("v9.9.9".to_string()).err()),
        ));
        for (name, field, read) in reads {
            let cases = [
                (gone(&at_repository("NOT_FOUND")), &not_found),
                (gone(&at_repository("FORBIDDEN")), &malformed),
                (gone("null"), &malformed),
                (gone(&error_at("NOT_FOUND", field)), &malformed),
            ];
            for (body, want) in cases {
                let (got, asked) = through(vec![answered(200, &[], &body)], &read);
                assert_eq!(asked.len(), 1, "{name}");
                let got = got.map(|outcome| word(&outcome));
                assert_eq!(
                    got.as_ref(),
                    Some(want),
                    "{name}: {}",
                    String::from_utf8_lossy(&body)
                );
            }
        }
        let handle = Tickets::default();
        let _ = through(
            vec![answered(200, &[], &gone(&at_repository("NOT_FOUND")))],
            || handle.parts(wit_site::TicketKey::Number("1".to_string())),
        );
        let rows = Tickets::take_reports(&handle);
        assert_eq!(rows.len(), 1, "{rows:?}");
        assert_eq!(word(&rows[0].outcome), not_found);
    }

    /// A single keyed read checks its key before any request, as a batch
    /// read checks each of its keys: a ticket named by its key text names
    /// no number the document can ask, `Refused(Unsupported)`; a number
    /// that breaks the mapping's number rule is `Refused(Invalid)`; each
    /// recorded once and no host asked. After the answer, the item the
    /// site answered must be the one asked: an issue or a pull request of
    /// another number disagrees with the asking, `Unread(Inconsistent)`,
    /// recorded. The asked number itself answers. The changed files'
    /// document selects no number of its change, so that read checks its
    /// key alone.
    #[test]
    fn a_keyed_read_asks_only_a_number_and_answers_only_that_number() {
        let unsupported = word(&crate::bindings::outcome_to_world(Outcome::Refused(
            Refusal::Unsupported,
        )));
        let invalid = word(&crate::bindings::outcome_to_world(Outcome::Refused(
            Refusal::Invalid,
        )));
        let inconsistent = word(&crate::bindings::outcome_to_world(Outcome::Unread(
            Unread::Inconsistent,
        )));
        let seven =
            String::from_utf8(include_bytes!("../tests/recorded/edits/site/issue-7.json").to_vec())
                .expect("utf-8");
        let blockers = br#"{"data":{"repository":{"databaseId":1,"issue":{"number":7,"blockedBy":{"totalCount":0,"nodes":[]}}}}}"#.to_vec();
        let parts = br#"{"data":{"repository":{"databaseId":1,"issue":{"number":7,"subIssues":{"totalCount":0,"pageInfo":{"hasNextPage":false},"nodes":[]}}}}}"#.to_vec();
        let activity = br#"{"data":{"repository":{"pullRequest":{"number":7,"events":{"pageInfo":{"hasNextPage":false,"endCursor":null},"nodes":[]}}}}}"#.to_vec();
        let files = br#"{"data":{"repository":{"pullRequest":{"files":{"totalCount":0,"pageInfo":{"hasNextPage":false},"nodes":[]}}}}}"#.to_vec();
        // Each read by the word it asks: a ticket key text, or a number
        // word; its failure's word, or "ok".
        type KeyedRead = Box<dyn Fn(Key) -> String>;
        enum Key {
            Text,
            Number(&'static str),
        }
        fn ticket(key: Key) -> wit_site::TicketKey {
            match key {
                Key::Text => wit_site::TicketKey::Key("elsewhere/7".to_string()),
                Key::Number(n) => wit_site::TicketKey::Number(n.to_string()),
            }
        }
        fn number(key: Key) -> String {
            match key {
                Key::Text => "elsewhere/7".to_string(),
                Key::Number(n) => n.to_string(),
            }
        }
        fn failed<V>(got: Result<V, wit_site::Outcome>) -> String {
            got.err().map_or("ok".to_string(), |o| word(&o))
        }
        let reads: Vec<(&str, Vec<u8>, bool, KeyedRead)> = vec![
            (
                "history",
                history_answer(1, false),
                true,
                Box::new(|key| {
                    failed(Tickets::default().history(
                        ticket(key),
                        wit_site::Window::Whole(10),
                        None,
                    ))
                }),
            ),
            (
                "blockers",
                blockers,
                true,
                Box::new(|key| failed(Tickets::default().blockers(ticket(key)))),
            ),
            (
                "parts",
                parts,
                true,
                Box::new(|key| failed(Tickets::default().parts(ticket(key)))),
            ),
            (
                "activity",
                activity,
                true,
                Box::new(|key| {
                    failed(CodeHost::default().activity(number(key), wit_site::Window::Whole(10)))
                }),
            ),
            (
                "body-edits",
                aliased_answer(&[("s0", seven)], "[]"),
                true,
                Box::new(|key| failed(Blueprints::default().body_edits(number(key), 10))),
            ),
            (
                "changed-files",
                files,
                false,
                Box::new(|key| failed(CodeHost::default().changed_files(number(key), 10))),
            ),
        ];
        for (name, body, numbered, read) in reads {
            let tickets = matches!(name, "history" | "blockers" | "parts");
            let text_word = if tickets { &unsupported } else { &invalid };
            let before = [
                (Key::Text, text_word),
                (Key::Number("abc"), &invalid),
                (Key::Number("-7"), &invalid),
                (Key::Number(""), &invalid),
            ];
            for (key, want) in before {
                let (got, asked) = through(vec![answered(200, &[], &body)], || read(key));
                assert_eq!(&got, want, "{name}");
                assert!(asked.is_empty(), "{name} asked the host");
            }
            let (got, asked) = through(vec![answered(200, &[], &body)], || read(Key::Number("7")));
            assert_eq!(got, "ok", "{name} of the number asked");
            assert_eq!(asked.len(), 1, "{name}");
            if numbered {
                let (got, asked) =
                    through(vec![answered(200, &[], &body)], || read(Key::Number("8")));
                assert_eq!(got, inconsistent, "{name} answered for another number");
                assert_eq!(asked.len(), 1, "{name}");
            }
        }
        // Each refusal and each answer of another number is recorded once.
        let handle = Tickets::default();
        let _ = through(Vec::new(), || {
            handle.blockers(wit_site::TicketKey::Key("elsewhere/7".to_string()))
        });
        let _ = through(Vec::new(), || {
            handle.parts(wit_site::TicketKey::Number("abc".to_string()))
        });
        let _ = through(vec![answered(200, &[], &history_answer(1, false))], || {
            handle.history(
                wit_site::TicketKey::Number("8".to_string()),
                wit_site::Window::Whole(10),
                None,
            )
        });
        let rows: Vec<(String, u32)> = Tickets::take_reports(&handle)
            .iter()
            .map(|row| (word(&row.outcome), row.calls))
            .collect();
        assert_eq!(rows, [(unsupported, 1), (invalid, 1), (inconsistent, 1)]);
    }

    /// A read keyed by a ref's name checks the name before any request,
    /// by the mapping's own rule for the document's `ref` argument, which
    /// the host fills with the name under its prefix: a name whose ref
    /// breaks the rule (a control byte, or one byte past its bound) is
    /// `Refused(Invalid)`, recorded once, and no host asked. A name whose
    /// ref meets the bound exactly is asked. After the answer, the ref the
    /// site answered must be the one asked: a ref of another name
    /// disagrees with the asking, `Unread(Inconsistent)`, recorded, a name
    /// that differs in case among them. The asked name itself answers.
    #[test]
    fn a_read_keyed_by_a_name_asks_only_a_name_the_mapping_takes_and_answers_only_that_name() {
        let invalid = word(&crate::bindings::outcome_to_world(Outcome::Refused(
            Refusal::Invalid,
        )));
        let inconsistent = word(&crate::bindings::outcome_to_world(Outcome::Unread(
            Unread::Inconsistent,
        )));
        let oid = "0123456789abcdef0123456789abcdef01234567";
        let tag = format!(
            r#"{{"data":{{"repository":{{"ref":{{"name":"v1.0.0","target":{{"__typename":"Commit","oid":"{oid}"}}}}}}}}}}"#
        )
        .into_bytes();
        let branch = format!(
            r#"{{"data":{{"repository":{{"ref":{{"name":"main","prefix":"refs/heads/","target":{{"__typename":"Commit","oid":"{oid}"}}}}}}}}}}"#
        )
        .into_bytes();
        let branch_checks = format!(
            r#"{{"data":{{"repository":{{"ref":{{"name":"main","prefix":"refs/heads/","target":{{"__typename":"Commit","oid":"{oid}","checkSuites":{{"totalCount":0,"nodes":[]}},"status":{{"contexts":[]}}}}}}}}}}}}"#
        )
        .into_bytes();
        fn failed<V>(got: Result<V, wit_site::Outcome>) -> String {
            got.err().map_or("ok".to_string(), |o| word(&o))
        }
        // Each read: its name, the prefix its ref is asked under, the
        // name its answer gives, the answer, and the read by the name.
        type NamedRead = Box<dyn Fn(String) -> String>;
        let reads: Vec<(&str, &str, &str, Vec<u8>, NamedRead)> = vec![
            (
                "resolve-tag",
                crate::reads_graphql::TAGS,
                "v1.0.0",
                tag,
                Box::new(|name| failed(CodeHost::default().resolve_tag(name))),
            ),
            (
                "branch",
                crate::reads_graphql::HEADS,
                "main",
                branch,
                Box::new(|name| failed(CodeHost::default().branch(name))),
            ),
            (
                "branch-checks",
                crate::reads_graphql::HEADS,
                "main",
                branch_checks,
                Box::new(|name| {
                    failed(CodeHost::default().branch_checks(name, Some("build".to_string())))
                }),
            ),
        ];
        for (read_name, prefix, answered_name, body, read) in reads {
            let bound = 255 - prefix.len();
            let broken = [
                format!("{answered_name}\n"),
                format!("{answered_name}\u{7f}"),
                "a".repeat(bound + 1),
            ];
            for name in broken {
                let (got, asked) = through(vec![answered(200, &[], &body)], || read(name.clone()));
                assert_eq!(got, invalid, "{read_name} of {name:?}");
                assert!(asked.is_empty(), "{read_name} asked the host of {name:?}");
            }
            let (_, asked) = through(vec![answered(200, &[], &body)], || read("a".repeat(bound)));
            assert_eq!(asked.len(), 1, "{read_name} of a name at the bound");
            let (got, asked) = through(vec![answered(200, &[], &body)], || {
                read(answered_name.to_string())
            });
            assert_eq!(got, "ok", "{read_name} of the name asked");
            assert_eq!(asked.len(), 1, "{read_name}");
            let (got, asked) = through(vec![answered(200, &[], &body)], || {
                read(format!("{answered_name}x"))
            });
            assert_eq!(got, inconsistent, "{read_name} answered for another name");
            assert_eq!(asked.len(), 1, "{read_name}");
        }
        // A name is held as the site spells it: the recorded answer of
        // `Other-Name` is no answer for `other-name`.
        let other = include_bytes!("../tests/recorded/activity/branch/branch-other-name.json");
        for (asked, want) in [("other-name", inconsistent.as_str()), ("Other-Name", "ok")] {
            let (got, _) = through(vec![answered(200, &[], other)], || {
                failed(CodeHost::default().branch(asked.to_string()))
            });
            assert_eq!(got, want, "branch {asked} answered as Other-Name");
        }
        // Each refusal and each answer of another name is recorded once.
        let handle = CodeHost::default();
        let _ = through(Vec::new(), || handle.resolve_tag("v1\n".to_string()));
        let _ = through(
            vec![answered(
                200,
                &[],
                format!(
                    r#"{{"data":{{"repository":{{"ref":{{"name":"v1.0.0","target":{{"__typename":"Commit","oid":"{oid}"}}}}}}}}}}"#
                )
                .as_bytes(),
            )],
            || handle.resolve_tag("v2.0.0".to_string()),
        );
        let rows: Vec<(String, u32)> = CodeHost::take_reports(&handle)
            .iter()
            .map(|row| (word(&row.outcome), row.calls))
            .collect();
        assert_eq!(rows, [(invalid, 1), (inconsistent, 1)]);
    }

    /// The hold comes first: a keyed read answered for another item than
    /// the one asked is `Unread(Inconsistent)`, recorded once, whatever
    /// word that item's own nodes would give (a page that says more, a
    /// count the nodes do not reach, a node that does not read). No word
    /// read from another item's nodes answers for the item asked. The
    /// same answer for the item asked gives its own word.
    #[test]
    fn a_keyed_read_holds_the_item_asked_before_the_word_of_its_nodes() {
        let inconsistent = word(&crate::bindings::outcome_to_world(Outcome::Unread(
            Unread::Inconsistent,
        )));
        let cut = word(&crate::bindings::outcome_to_world(Outcome::Unread(
            Unread::Cut,
        )));
        let malformed = word(&crate::bindings::outcome_to_world(Outcome::Unread(
            Unread::Malformed,
        )));
        let oid = "0123456789abcdef0123456789abcdef01234567";
        fn rows(reports: Vec<wit_site::Report>) -> Vec<(String, u32)> {
            reports
                .iter()
                .map(|row| (word(&row.outcome), row.calls))
                .collect()
        }
        fn failed<V>(got: Result<V, wit_site::Outcome>) -> String {
            got.err().map_or("ok".to_string(), |o| word(&o))
        }
        let parts = |n: &str| {
            format!(
                r#"{{"data":{{"repository":{{"databaseId":1,"issue":{{"number":{n},"subIssues":{{"totalCount":0,"pageInfo":{{"hasNextPage":true}},"nodes":[]}}}}}}}}}}"#
            )
            .into_bytes()
        };
        let blocker = r#"{"number":23,"state":"OPEN","repository":{"databaseId":1,"nameWithOwner":"acme/widget"}}"#;
        let hundred = vec![blocker; 100].join(",");
        let blockers = |n: &str| {
            format!(
                r#"{{"data":{{"repository":{{"databaseId":1,"issue":{{"number":{n},"blockedBy":{{"totalCount":150,"nodes":[{hundred}]}}}}}}}}}}"#
            )
            .into_bytes()
        };
        let body_edits = |n: &str| {
            aliased_answer(
                &[(
                    "s0",
                    format!(
                        r#"{{"number":{n},"createdAt":"2026-11-20T09:00:00Z","userContentEdits":{{"totalCount":5,"nodes":[]}}}}"#
                    ),
                )],
                "[]",
            )
        };
        let history = |n: &str| {
            format!(
                r#"{{"data":{{"repository":{{"databaseId":1,"issue":{{"number":{n},"events":{{"pageInfo":{{"hasNextPage":false,"endCursor":null}},"nodes":[1]}}}}}}}}}}"#
            )
            .into_bytes()
        };
        let activity = |n: &str| {
            format!(
                r#"{{"data":{{"repository":{{"pullRequest":{{"number":{n},"events":{{"pageInfo":{{"hasNextPage":false,"endCursor":null}},"nodes":[1]}}}}}}}}}}"#
            )
            .into_bytes()
        };
        let branch = |n: &str| {
            format!(
                r#"{{"data":{{"repository":{{"ref":{{"name":"{n}","prefix":"refs/heads/","target":{{"__typename":"Tree","oid":"{oid}"}}}}}}}}}}"#
            )
            .into_bytes()
        };
        let suites = vec!["{}"; 100].join(",");
        let branch_checks = |n: &str| {
            format!(
                r#"{{"data":{{"repository":{{"ref":{{"name":"{n}","prefix":"refs/heads/","target":{{"__typename":"Commit","oid":"{oid}","checkSuites":{{"totalCount":150,"nodes":[{suites}]}},"status":{{"contexts":[]}}}}}}}}}}}}"#
            )
            .into_bytes()
        };
        let tag = |n: &str| {
            format!(
                r#"{{"data":{{"repository":{{"ref":{{"name":"{n}","target":{{"__typename":"Tree","oid":"{oid}"}}}}}}}}}}"#
            )
            .into_bytes()
        };
        // Each read: its name, the item asked, another item, the answer
        // for an item, the word of that answer for the item asked, and
        // the read of the item asked with its tally.
        type HeldRead = Box<dyn Fn() -> (String, Vec<(String, u32)>)>;
        type HeldRow<'a> = (
            &'a str,
            &'a str,
            &'a str,
            Vec<u8>,
            Vec<u8>,
            &'a String,
            HeldRead,
        );
        let ticket = || wit_site::TicketKey::Number("7".to_string());
        let reads: Vec<HeldRow> = vec![
            (
                "parts",
                "7",
                "8",
                parts("8"),
                parts("7"),
                &cut,
                Box::new(move || {
                    let handle = Tickets::default();
                    let got = failed(handle.parts(ticket()));
                    (got, rows(Tickets::take_reports(&handle)))
                }),
            ),
            (
                "blockers",
                "7",
                "8",
                blockers("8"),
                blockers("7"),
                &cut,
                Box::new(move || {
                    let handle = Tickets::default();
                    let got = failed(handle.blockers(ticket()));
                    (got, rows(Tickets::take_reports(&handle)))
                }),
            ),
            (
                "body-edits",
                "7",
                "8",
                body_edits("8"),
                body_edits("7"),
                &cut,
                Box::new(|| {
                    let handle = Blueprints::default();
                    let got = failed(handle.body_edits("7".to_string(), 10));
                    (got, rows(Blueprints::take_reports(&handle)))
                }),
            ),
            (
                "history",
                "7",
                "8",
                history("8"),
                history("7"),
                &malformed,
                Box::new(move || {
                    let handle = Tickets::default();
                    let got = failed(handle.history(ticket(), wit_site::Window::Whole(10), None));
                    (got, rows(Tickets::take_reports(&handle)))
                }),
            ),
            (
                "activity",
                "7",
                "8",
                activity("8"),
                activity("7"),
                &malformed,
                Box::new(|| {
                    let handle = CodeHost::default();
                    let got = failed(handle.activity("7".to_string(), wit_site::Window::Whole(10)));
                    (got, rows(CodeHost::take_reports(&handle)))
                }),
            ),
            (
                "branch",
                "main",
                "other",
                branch("other"),
                branch("main"),
                &malformed,
                Box::new(|| {
                    let handle = CodeHost::default();
                    let got = failed(handle.branch("main".to_string()));
                    (got, rows(CodeHost::take_reports(&handle)))
                }),
            ),
            (
                "branch-checks",
                "main",
                "other",
                branch_checks("other"),
                branch_checks("main"),
                &cut,
                Box::new(|| {
                    let handle = CodeHost::default();
                    let got =
                        failed(handle.branch_checks("main".to_string(), Some("build".to_string())));
                    (got, rows(CodeHost::take_reports(&handle)))
                }),
            ),
            (
                "resolve-tag",
                "v1",
                "v2",
                tag("v2"),
                tag("v1"),
                &malformed,
                Box::new(|| {
                    let handle = CodeHost::default();
                    let got = failed(handle.resolve_tag("v1".to_string()));
                    (got, rows(CodeHost::take_reports(&handle)))
                }),
            ),
        ];
        let mut wrong = Vec::new();
        for (name, asked_item, other, other_body, own_body, own_word, read) in reads {
            let ((got, tally), asked) = through(vec![answered(200, &[], &other_body)], &read);
            if got != inconsistent || tally != [(inconsistent.clone(), 1)] || asked.len() != 1 {
                wrong.push(format!(
                    "{name} of {asked_item} answered for {other}: {got}, {tally:?}, {} asked",
                    asked.len()
                ));
            }
            let ((got, tally), asked) = through(vec![answered(200, &[], &own_body)], &read);
            if &got != own_word || tally != [(own_word.clone(), 1)] || asked.len() != 1 {
                wrong.push(format!(
                    "{name} of {asked_item} answered for itself: {got}, {tally:?}, {} asked",
                    asked.len()
                ));
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    /// The aliased batch reads fail the read `NotFound` where the site
    /// holds no project at all: `data.repository` null beside a
    /// NOT_FOUND scoped to `["repository"]`, as the single keyed reads
    /// do, and a status 404 or 410. The reads that answer a list give it
    /// to every key asked, as a failed read always gave each key; the
    /// together read of body edits fails the whole read `NotFound` at
    /// both, for neither names one number. A repository
    /// null with no error, with a FORBIDDEN, or with a NOT_FOUND scoped
    /// to an alias below it stays `Unread(Malformed)`, and the NotFound
    /// reaches the handle's tally.
    #[test]
    fn a_batch_read_of_a_project_the_site_holds_not_fails_not_found() {
        let not_found = word(&crate::bindings::outcome_to_world(Outcome::NotFound));
        let malformed = word(&crate::bindings::outcome_to_world(Outcome::Unread(
            Unread::Malformed,
        )));
        let gone = |errors: &str| {
            format!(r#"{{"data":{{"repository":null}},"errors":{errors}}}"#).into_bytes()
        };
        let at = |kind: &str, path: &str| {
            format!(r#"[{{"type":"{kind}","path":{path},"message":"x"}}]"#)
        };
        fn numbers() -> Vec<String> {
            vec!["1".to_string(), "2".to_string()]
        }
        fn tickets() -> Vec<wit_site::TicketKey> {
            numbers()
                .into_iter()
                .map(wit_site::TicketKey::Number)
                .collect()
        }
        // Each read's answer, a word per key asked: the outcome's word, or
        // "ok"; a failed together read is its word for the whole.
        fn words<K, V>(answers: Vec<(K, Result<V, wit_site::Outcome>)>) -> Vec<String> {
            answers
                .into_iter()
                .map(|(_, got)| got.err().map_or("ok".to_string(), |o| word(&o)))
                .collect()
        }
        type BatchRead = Box<dyn Fn() -> Result<Vec<String>, String>>;
        let reads: Vec<(&str, BatchRead)> = vec![
            (
                "several",
                Box::new(move || Ok(words(Tickets::default().several(tickets())))),
            ),
            (
                "several-with-closers",
                Box::new(move || Ok(words(Tickets::default().several_with_closers(tickets())))),
            ),
            (
                "body-edits-of",
                Box::new(move || Ok(words(Blueprints::default().body_edits_of(numbers(), 10)))),
            ),
            (
                "body-edits-together",
                Box::new(move || {
                    Blueprints::default()
                        .body_edits_together(numbers(), 10)
                        .map(words)
                        .map_err(|o| word(&o))
                }),
            ),
            (
                "as-blockers",
                Box::new(move || Ok(words(Board::default().as_blockers(numbers())))),
            ),
        ];
        for (name, read) in reads {
            let together = name == "body-edits-together";
            let unread = if together {
                Err(malformed.clone())
            } else {
                Ok(vec![malformed.clone(), malformed.clone()])
            };
            let none = if together {
                Err(not_found.clone())
            } else {
                Ok(vec![not_found.clone(), not_found.clone()])
            };
            let ok = |body: Vec<u8>| (200, body);
            let cases = [
                (
                    ok(gone(&at("NOT_FOUND", r#"["repository"]"#))),
                    none.clone(),
                ),
                ((404, Vec::new()), none.clone()),
                ((410, Vec::new()), none),
                (
                    ok(gone(&at("FORBIDDEN", r#"["repository"]"#))),
                    unread.clone(),
                ),
                (ok(gone("null")), unread.clone()),
                (ok(gone(&at("NOT_FOUND", r#"["repository","s0"]"#))), unread),
            ];
            for ((status, body), want) in cases {
                let (got, asked) = through(vec![answered(status, &[], &body)], &read);
                assert_eq!(asked.len(), 1, "{name}");
                assert_eq!(
                    got,
                    want,
                    "{name}: {status} {}",
                    String::from_utf8_lossy(&body)
                );
            }
        }
        let handle = Tickets::default();
        let _ = through(
            vec![answered(
                200,
                &[],
                &gone(&at("NOT_FOUND", r#"["repository"]"#)),
            )],
            || handle.several(tickets()),
        );
        let rows = Tickets::take_reports(&handle);
        assert_eq!(rows.len(), 1, "{rows:?}");
        assert_eq!(word(&rows[0].outcome), not_found);
    }

    /// The search reads hold the raw nodes of the search to the `first`
    /// the host filled the document with, before a null or a node that is
    /// no issue is dropped: one issue beside ten nodes that are none is
    /// eleven nodes, more than a `first` of one gives, and no answer the
    /// document can give, `Unread(Malformed)`, recorded.
    #[test]
    fn a_search_of_more_raw_nodes_than_its_first_reads_malformed() {
        let padded = String::from_utf8(search_answer("null"))
            .expect("utf-8")
            .replacen(
                r#""nodes":[{"#,
                r#""nodes":[null,null,null,null,null,{},{},{},{},{},{"#,
                1,
            );
        let malformed = word(&crate::bindings::outcome_to_world(Outcome::Unread(
            Unread::Malformed,
        )));
        let reply = || vec![answered(200, &[], padded.as_bytes())];
        let handle = Tickets::default();
        let (got, _) = through(reply(), || handle.recent(any_filter(), 1));
        assert_eq!(word(&got.expect_err("recent")), malformed);
        let rows = Tickets::take_reports(&handle);
        assert_eq!(rows.len(), 1, "{rows:?}");
        let (got, _) = through(reply(), || {
            Tickets::default().search("x".to_string(), world::Within::Everything, None, 1)
        });
        assert_eq!(word(&got.expect_err("tickets search")), malformed);
        let (got, _) = through(reply(), || {
            Blueprints::default().search("x".to_string(), world::Within::Everything, None, 1)
        });
        assert_eq!(word(&got.expect_err("blueprints search")), malformed);
        // Eleven raw nodes are within a `first` of eleven.
        let (got, _) = through(reply(), || Tickets::default().recent(any_filter(), 11));
        assert_eq!(got.expect("eleven within eleven").items.len(), 1);
    }

    /// The batch comment edits answer each asked id once, in the order
    /// asked, keyed by the ids asked and never by an id the site names
    /// alone: an id answered that was not asked, an id answered twice and
    /// an asked id left out each fail the read, `Unread(Malformed)` for
    /// every asked id. The read stays unregistered; this is the rule its
    /// answer arm keeps for the day it is.
    #[test]
    fn the_comment_edits_are_keyed_by_the_ids_asked() {
        let ids = || vec!["IC_a".to_string(), "IC_b".to_string()];
        let edits = |id: &str| (id.to_string(), Ok(Vec::new()));
        let got = comment_edits_by_ids(&ids(), vec![edits("IC_b"), edits("IC_a")])
            .expect("both asked ids answered");
        let keys: Vec<&str> = got.iter().map(|(id, _)| id.as_str()).collect();
        assert_eq!(keys, ["IC_a", "IC_b"]);
        for answered in [
            vec![edits("IC_x")],
            vec![edits("IC_a"), edits("IC_b"), edits("IC_x")],
            vec![edits("IC_a"), edits("IC_a"), edits("IC_b")],
            vec![edits("IC_a")],
        ] {
            let got = comment_edits_by_ids(&ids(), answered);
            assert!(
                matches!(got, Err(Outcome::Unread(Unread::Malformed))),
                "{got:?}"
            );
        }
    }

    /// A board ask of the given filter, reading nothing else.
    fn board_ask(filter: wit_site::Filter) -> wit_site::BoardAsk {
        wit_site::BoardAsk {
            depth: world::Depth::Cut(world::DepthCut { notes: 0 }),
            history: None,
            history_by_kind: Vec::new(),
            changes: None,
            filter,
            control: None,
            marks_not_read: Vec::new(),
        }
    }

    /// A change ask of the given filter, asking nothing beside it.
    fn change_ask(filter: wit_site::ChangeFilter) -> wit_site::ChangeAsk {
        wit_site::ChangeAsk {
            filter,
            files: None,
            closing: false,
            siblings: None,
            activity: None,
        }
    }

    /// `board.open_work` keeps its filter: the open work document asks
    /// every open ticket and carries no mark, kind or target, so a filter
    /// that names one answers the ports' `Refused(Unsupported)`, recorded
    /// on the handle's tally, before any request; a mark of no word is
    /// `Refused(Invalid)`. Its `open` narrows nothing here (open tickets
    /// alone, whatever it says), so a filter of `open` alone asks once.
    #[test]
    fn an_open_work_filter_the_document_cannot_express_is_refused_before_any_request() {
        let none = || answered(200, &[], b"{}");
        let refusing = [
            filter_of(None, vec![wit_site::Mark::Epic], Vec::new(), None, None),
            filter_of(None, Vec::new(), vec![wit_site::Mark::Epic], None, None),
            filter_of(
                None,
                Vec::new(),
                Vec::new(),
                Some(wit_site::Kind::Bug),
                None,
            ),
            filter_of(None, Vec::new(), Vec::new(), None, Some("4".to_string())),
        ];
        for filter in refusing {
            let handle = Board::default();
            let (got, asked) = through(vec![none()], || {
                handle.open_work(board_ask(filter.clone()), 50)
            });
            refused(&got.expect_err("open work refused"));
            assert!(asked.is_empty(), "open work asked for {filter:?}");
            assert!(
                tallied_unsupported(&Board::take_reports(&handle)),
                "{filter:?} is not on the tally"
            );
        }
        let unknown = filter_of(None, vec![wit_site::Mark::Unknown], Vec::new(), None, None);
        let (got, asked) = through(vec![none()], || {
            Board::default().open_work(board_ask(unknown), 50)
        });
        assert!(invalid(&got.expect_err("a mark of no word")));
        assert!(asked.is_empty());
        for open in [None, Some(true), Some(false)] {
            let filter = filter_of(open, Vec::new(), Vec::new(), None, None);
            let (_, asked) = through(vec![none()], || {
                Board::default().open_work(board_ask(filter), 50)
            });
            assert_eq!(asked.len(), 1, "open work of open {open:?}");
        }
    }

    /// `board.open_work` keeps the rest of its ask: the open work
    /// document reads each ticket cut, with no note, no history and no
    /// closing change. A depth past a cut of no note, a history window,
    /// a window kept per kind of happening, the closing changes and a
    /// control ticket each answer the ports' `Refused(Unsupported)`,
    /// recorded on the handle's tally, before any request. The marks not
    /// read narrow nothing the document reads, so they ask once, as the
    /// cut of no note does.
    #[test]
    fn an_open_work_ask_the_document_cannot_fill_is_refused_before_any_request() {
        let none = || answered(200, &[], b"{}");
        let ask = || board_ask(any_filter());
        let refusing: Vec<(&str, wit_site::BoardAsk)> = vec![
            (
                "a cut of notes",
                wit_site::BoardAsk {
                    depth: world::Depth::Cut(world::DepthCut { notes: 5 }),
                    ..ask()
                },
            ),
            (
                "the last notes",
                wit_site::BoardAsk {
                    depth: world::Depth::Last(world::DepthLast { notes: 0 }),
                    ..ask()
                },
            ),
            (
                "every note",
                wit_site::BoardAsk {
                    depth: world::Depth::All,
                    ..ask()
                },
            ),
            (
                "a history",
                wit_site::BoardAsk {
                    history: Some(wit_site::Window::Whole(100)),
                    ..ask()
                },
            ),
            (
                "a history by kind",
                wit_site::BoardAsk {
                    history_by_kind: vec![(
                        wit_site::HappenedKind::Marked,
                        wit_site::Window::Whole(50),
                    )],
                    ..ask()
                },
            ),
            (
                "the closing changes",
                wit_site::BoardAsk {
                    changes: Some((world::ChangeStates::Open, wit_site::Window::Whole(10))),
                    ..ask()
                },
            ),
            (
                "a control ticket",
                wit_site::BoardAsk {
                    control: Some(wit_site::TicketKey::Number("1".to_string())),
                    ..ask()
                },
            ),
        ];
        for (name, refused_ask) in refusing {
            let handle = Board::default();
            let (got, asked) = through(vec![none()], || handle.open_work(refused_ask, 50));
            refused(&got.expect_err(name));
            assert!(asked.is_empty(), "open work asked for {name}");
            assert!(
                tallied_unsupported(&Board::take_reports(&handle)),
                "{name} is not on the tally"
            );
        }
        let not_read = wit_site::BoardAsk {
            marks_not_read: vec![wit_site::Mark::Epic],
            ..ask()
        };
        for kept in [ask(), not_read] {
            let (_, asked) = through(vec![none()], || Board::default().open_work(kept, 50));
            assert_eq!(asked.len(), 1, "open work of a cut of no note");
        }
    }

    /// `board.open_changes` keeps its ask: the board's pulls documents
    /// carry the states and the head alone, and read no closing
    /// blueprints or activity. A filter past the states and the head, a
    /// mark among it, and an ask of either answer the ports'
    /// `Refused(Unsupported)`, recorded on the handle's tally, before any
    /// request. The states and the head ask once, and so do files and
    /// siblings beside every open change.
    #[test]
    fn an_open_changes_ask_the_document_cannot_answer_is_refused_before_any_request() {
        let none = || answered(200, &[], b"{}");
        let open = || change_filter(world::ChangeStates::Open);
        let mut refusing: Vec<(&str, wit_site::ChangeAsk)> = change_filters_no_list_carries()
            .into_iter()
            .map(|(name, filter)| (name, change_ask(filter)))
            .collect();
        refusing.push((
            "one mark",
            change_ask(wit_site::ChangeFilter {
                carrying: vec![wit_site::Mark::Epic],
                ..open()
            }),
        ));
        refusing.push((
            "closing",
            wit_site::ChangeAsk {
                closing: true,
                ..change_ask(open())
            },
        ));
        refusing.push((
            "activity",
            wit_site::ChangeAsk {
                activity: Some(wit_site::Window::Last(50)),
                ..change_ask(open())
            },
        ));
        for (name, ask) in refusing {
            let handle = Board::default();
            let (got, asked) = through(vec![none()], || handle.open_changes(ask.clone(), 50));
            refused(&got.expect_err(name));
            assert!(asked.is_empty(), "open changes asked for {name}");
            assert!(
                tallied_unsupported(&Board::take_reports(&handle)),
                "{name} is not on the tally"
            );
        }
        let ask = change_ask(wit_site::ChangeFilter {
            head: Some("feature".to_string()),
            ..open()
        });
        let (_, asked) = through(vec![none()], || Board::default().open_changes(ask, 50));
        assert_eq!(asked.len(), 1, "open changes of the states and the head");
        for (name, ask) in [
            (
                "files",
                wit_site::ChangeAsk {
                    files: Some(100),
                    ..change_ask(open())
                },
            ),
            (
                "siblings",
                wit_site::ChangeAsk {
                    siblings: Some(10),
                    ..change_ask(open())
                },
            ),
        ] {
            let (_, asked) = through(vec![none()], || Board::default().open_changes(ask, 50));
            assert_eq!(asked.len(), 1, "open changes with {name}");
        }
    }

    /// `code_host.changes` keeps its change filter: the pulls list carries
    /// the states, the head and one mark, and the component filters an
    /// author, closing blueprints, a merge and an update time and numbers
    /// itself. More than one mark and bodies answer the ports'
    /// `Refused(Unsupported)`, recorded on the handle's tally, before any
    /// request; a mark of no word is the caller's bad input,
    /// `Refused(Invalid)`. What it carries asks once.
    #[test]
    fn a_change_filter_the_pulls_list_cannot_express_is_refused_before_any_request() {
        let none = || answered(200, &[], b"{}");
        let (refusing, carried_here): (Vec<_>, Vec<_>) = change_filters_no_list_carries()
            .into_iter()
            .partition(|(name, _)| matches!(*name, "two marks"));
        for (name, filter) in carried_here {
            let (_, asked) = through(vec![none()], || CodeHost::default().changes(filter, 50));
            assert_eq!(asked.len(), 1, "changes of {name}");
        }
        for (name, filter) in refusing {
            let handle = CodeHost::default();
            let (got, asked) = through(vec![none()], || handle.changes(filter.clone(), 50));
            refused(&got.expect_err(name));
            assert!(asked.is_empty(), "changes asked for {name}");
            assert!(
                tallied_unsupported(&CodeHost::take_reports(&handle)),
                "{name} is not on the tally"
            );
        }
        let unknown = wit_site::ChangeFilter {
            carrying: vec![wit_site::Mark::Unknown],
            ..change_filter(world::ChangeStates::Open)
        };
        let (got, asked) = through(vec![none()], || CodeHost::default().changes(unknown, 50));
        assert!(invalid(&got.expect_err("a mark of no word")));
        assert!(asked.is_empty());
        let carried = [
            change_filter(world::ChangeStates::All),
            wit_site::ChangeFilter {
                head: Some("feature".to_string()),
                carrying: vec![wit_site::Mark::Epic],
                ..change_filter(world::ChangeStates::Merged)
            },
        ];
        for filter in carried {
            let (_, asked) = through(vec![none()], || {
                CodeHost::default().changes(filter.clone(), 50)
            });
            assert_eq!(asked.len(), 1, "changes of {filter:?}");
        }
    }

    /// Whether an answer is the ports' unread word `want`.
    fn unread_as(outcome: &wit_site::Outcome, want: Unread) -> bool {
        word(outcome) == word(&crate::bindings::outcome_to_world(Outcome::Unread(want)))
    }

    /// A read's answer names why it is no value, through the funnel and
    /// on the handle's tally: a page that says more follows, or a full
    /// page under a larger count, is `Unread(Cut)`; a count that
    /// disagrees with the nodes the answer gives, or an answer that names
    /// one thing twice, is `Unread(Inconsistent)`; and only an answer that
    /// does not parse as its document is `Unread(Malformed)`.
    #[test]
    fn an_unread_answer_names_its_word_through_the_funnel() {
        let reply = |body: &str| vec![answered(200, &[], body.as_bytes())];
        let filter = || any_filter();
        let key = || wit_site::TicketKey::Number("7".to_string());
        type Case = (
            &'static str,
            Unread,
            Box<dyn Fn() -> Option<wit_site::Outcome>>,
        );
        let cases: Vec<Case> = vec![
            (
                r#"{"data":{"repository":{"databaseId":1,"issues":{"pageInfo":{"hasNextPage":true},"nodes":[]}}}}"#,
                Unread::Cut,
                Box::new(move || Tickets::default().list(filter(), 50).err()),
            ),
            (
                r#"{"data":{"repository":{"databaseId":1,"issues":{"pageInfo":{"hasNextPage":true},"nodes":[]}}}}"#,
                Unread::Cut,
                Box::new(move || {
                    Tickets::default()
                        .closed_since(filter(), 1_770_000_000, 50)
                        .err()
                }),
            ),
            (
                r#"{"data":{"repository":{"issueTypes":{"pageInfo":{"hasNextPage":true},"nodes":[]}}}}"#,
                Unread::Cut,
                Box::new(|| Tickets::default().kinds().err()),
            ),
            (
                r#"{"data":{"repository":{"issueTypes":{"pageInfo":{"hasNextPage":false},"nodes":[{"name":"Bug"},{"name":"Bug"}]}}}}"#,
                Unread::Inconsistent,
                Box::new(|| Tickets::default().kinds().err()),
            ),
            (
                r#"{"data":{"repository":{"labels":{"pageInfo":{"hasNextPage":true},"nodes":[]}}}}"#,
                Unread::Cut,
                Box::new(|| Tickets::default().marks(50).err()),
            ),
            (
                r#"{"data":{"repository":{"databaseId":1,"issue":{"number":7,"subIssues":{"totalCount":3,"pageInfo":{"hasNextPage":false},"nodes":[]}}}}}"#,
                Unread::Inconsistent,
                Box::new(move || Tickets::default().parts(key()).err()),
            ),
            (
                r#"{"data":{"repository":{"databaseId":1,"issue":{"number":7,"blockedBy":{"totalCount":2,"nodes":[]}}}}}"#,
                Unread::Inconsistent,
                Box::new(move || Tickets::default().blockers(key()).err()),
            ),
            (
                r#"{"data":{"repository":{"refs":{"totalCount":150,"pageInfo":{"hasNextPage":true,"endCursor":"c"},"nodes":[]}}}}"#,
                Unread::Cut,
                Box::new(|| CodeHost::default().tags(500).err()),
            ),
            (
                r#"{"data":{"repository":{"refs":{"totalCount":2,"pageInfo":{"hasNextPage":false,"endCursor":null},"nodes":[]}}}}"#,
                Unread::Inconsistent,
                Box::new(|| CodeHost::default().tags(500).err()),
            ),
            (
                r#"{"data":{"repository":{"pullRequest":{"files":{"totalCount":2,"pageInfo":{"hasNextPage":true},"nodes":[]}}}}}"#,
                Unread::Cut,
                Box::new(|| CodeHost::default().changed_files("5".to_string(), 50).err()),
            ),
            (
                r#"{"data":{"repository":{"pullRequest":{"files":{"totalCount":2,"pageInfo":{"hasNextPage":false},"nodes":[]}}}}}"#,
                Unread::Inconsistent,
                Box::new(|| CodeHost::default().changed_files("5".to_string(), 50).err()),
            ),
            (
                "this is no json at all",
                Unread::Malformed,
                Box::new(move || Tickets::default().list(filter(), 50).err()),
            ),
        ];
        for (body, want, read) in cases {
            let (got, asked) = through(reply(body), &read);
            assert_eq!(asked.len(), 1, "{body}");
            assert!(got.is_some(), "a value for {body}");
            let got = got.expect("an unread answer");
            assert!(unread_as(&got, want), "{body}: {got:?}, want {want:?}");
        }
        // The word reaches the handle's tally as the read met it.
        let handle = Tickets::default();
        let body = r#"{"data":{"repository":{"issueTypes":{"pageInfo":{"hasNextPage":true},"nodes":[]}}}}"#;
        let _ = through(reply(body), || handle.kinds());
        let rows = Tickets::take_reports(&handle);
        assert_eq!(rows.len(), 1, "{rows:?}");
        assert!(unread_as(&rows[0].outcome, Unread::Cut), "{rows:?}");
    }

    /// The page of two comments of the recordings.
    const TWO_COMMENTS: &[u8] = include_bytes!("../tests/recorded/edits/site/comments-7.json");

    /// The list of three releases of the recordings.
    const THREE_RELEASES: &[u8] =
        include_bytes!("../tests/recorded/releases/fixture/releases-1.json");

    /// The Link header of a page that has a next one.
    const NEXT: (&str, &str) = (
        "link",
        "<https://api.github.com/repositories/1/issues/7/comments?page=2>; rel=\"next\"",
    );

    /// A history answer of `n` events, the page info saying `more`.
    fn history_answer(n: usize, more: bool) -> Vec<u8> {
        let events = vec![
            r#"{"__typename":"ReopenedEvent","createdAt":"2026-01-01T00:00:00Z","actor":null}"#;
            n
        ];
        format!(
            r#"{{"data":{{"repository":{{"databaseId":1,"issue":{{"number":7,"milestone":null,"events":{{"pageInfo":{{"hasNextPage":{more},"endCursor":"c"}},"nodes":[{}]}}}}}}}}}}"#,
            events.join(",")
        )
        .into_bytes()
    }

    /// A history answer of a reopening, a closing and a marking, as a
    /// host that filled every item type would get it.
    fn history_of_three() -> Vec<u8> {
        let events = [
            r#"{"__typename":"ReopenedEvent","createdAt":"2026-01-01T00:00:00Z","actor":null}"#,
            r#"{"__typename":"ClosedEvent","createdAt":"2026-01-02T00:00:00Z","actor":null,"stateReason":"COMPLETED","closer":null}"#,
            r#"{"__typename":"LabeledEvent","createdAt":"2026-01-03T00:00:00Z","actor":null,"id":"LE_1","label":{"id":"LA_1","name":"epic"}}"#,
        ];
        format!(
            r#"{{"data":{{"repository":{{"databaseId":1,"issue":{{"number":7,"milestone":null,"events":{{"pageInfo":{{"hasNextPage":false,"endCursor":"c"}},"nodes":[{}]}}}}}}}}}}"#,
            events.join(",")
        )
        .into_bytes()
    }

    /// `tickets.history` keeps its `only`: each kind of happening maps
    /// onto the item types of the IssueEvents document's `$types`, which
    /// the host fills from the call's `only`, and the read keeps the
    /// events of the kinds asked alone. A kind no item type gives (the
    /// priority, the unknown) and an empty `only` are the ports'
    /// `Refused(Unsupported)`, recorded on the handle's tally, before any
    /// request. None reads every kind, as before.
    #[test]
    fn a_history_keeps_its_only_and_refuses_a_kind_no_item_type_gives() {
        use wit_site::HappenedKind as K;
        // The item types each kind asks, every one a type the document
        // selects.
        assert_eq!(
            crate::reads_graphql::history_item_types(Some(&[K::Closed, K::Targeted])),
            Some(vec![
                "MILESTONED_EVENT",
                "DEMILESTONED_EVENT",
                "CLOSED_EVENT"
            ])
        );
        let every = crate::reads_graphql::history_item_types(None).expect("every type");
        assert_eq!(every.len(), 14);
        let text = &crate::corpus::document("IssueEvents")
            .expect("the history document")
            .text;
        assert!(text.contains("$types: [IssueTimelineItemsItemType!]!"));
        for item in &every {
            let typename = crate::reads_graphql::typename_of(item);
            assert!(
                text.contains(&format!("... on {typename} ")),
                "{item} is not selected"
            );
        }
        // A kind no item type gives, and an empty only, are refused.
        for only in [
            vec![K::Priority],
            vec![K::Unknown],
            vec![K::Closed, K::Priority],
            vec![],
        ] {
            assert_eq!(crate::reads_graphql::history_item_types(Some(&only)), None);
            let handle = Tickets::default();
            let (got, asked) = through(vec![answered(200, &[], &history_of_three())], || {
                handle.history(
                    wit_site::TicketKey::Number("7".to_string()),
                    wit_site::Window::Whole(10),
                    Some(only.clone()),
                )
            });
            refused(&got.expect_err("an only no item type gives"));
            assert!(asked.is_empty(), "history asked for {only:?}");
            assert!(
                tallied_unsupported(&Tickets::take_reports(&handle)),
                "{only:?} is not on the tally"
            );
        }
        // A subset asks once, the host filling the types, and answers the
        // events of the kinds asked alone.
        let kinds = |only: Option<Vec<K>>| {
            let (got, asked) = through(vec![answered(200, &[], &history_of_three())], || {
                Tickets::default().history(
                    wit_site::TicketKey::Number("7".to_string()),
                    wit_site::Window::Whole(10),
                    only,
                )
            });
            assert_eq!(asked.len(), 1);
            let sent: serde_json::Value =
                serde_json::from_slice(asked[0].body.as_deref().expect("a body")).expect("json");
            // The bytes handed to the http import are exactly the object
            // the host's gate takes: `operation` and empty `variables`,
            // nothing beside them.
            assert_eq!(
                sent,
                serde_json::json!({ "operation": "IssueEvents", "variables": {} }),
                "the history asks with exactly the object the host's gate takes"
            );
            got.expect("the history").items
        };
        let closed = kinds(Some(vec![K::Closed]));
        assert_eq!(closed.len(), 1);
        assert!(matches!(closed[0].what, world::Happened::Closed(_)));
        let two = kinds(Some(vec![K::Reopened, K::Marked]));
        assert_eq!(two.len(), 2);
        assert!(matches!(two[0].what, world::Happened::Reopened));
        assert!(matches!(two[1].what, world::Happened::Marked(_)));
        assert_eq!(kinds(None).len(), 3);
    }

    /// A history answer of nodes of asked item types that read as no kind
    /// of their own: a milestoning of a milestone not the issue's now (the
    /// issue holds none), an assignment of an account that is no user or
    /// bot, a blocker added with no blocker; beside them a demilestoning
    /// and a node of a type no kind gives.
    fn history_of_unknowns() -> Vec<u8> {
        let events = [
            r#"{"__typename":"MilestonedEvent","createdAt":"2026-01-01T00:00:00Z","actor":null,"milestoneTitle":"v1"}"#,
            r#"{"__typename":"AssignedEvent","createdAt":"2026-01-02T00:00:00Z","actor":null,"assignee":{"__typename":"Mannequin","login":"ghost"}}"#,
            r#"{"__typename":"BlockedByAddedEvent","createdAt":"2026-01-03T00:00:00Z","actor":null,"blockingIssue":null}"#,
            r#"{"__typename":"CommentDeletedEvent","createdAt":"2026-01-04T00:00:00Z","actor":null}"#,
            r#"{"__typename":"DemilestonedEvent","createdAt":"2026-01-05T00:00:00Z","actor":null,"milestoneTitle":"v1"}"#,
        ];
        format!(
            r#"{{"data":{{"repository":{{"databaseId":1,"issue":{{"number":7,"milestone":null,"events":{{"pageInfo":{{"hasNextPage":false,"endCursor":"c"}},"nodes":[{}]}}}}}}}}}}"#,
            events.join(",")
        )
        .into_bytes()
    }

    /// `tickets.history` with `only` keeps the events of the kinds asked:
    /// an event of an asked item type that reads as unknown is of no kind
    /// asked and is not answered. With no `only` every event is answered,
    /// of any type, the unknown among them.
    #[test]
    fn a_history_answers_the_kinds_asked_and_every_event_for_none() {
        use wit_site::HappenedKind as K;
        let read = |only: Option<Vec<K>>| {
            let (got, asked) = through(vec![answered(200, &[], &history_of_unknowns())], || {
                Tickets::default().history(
                    wit_site::TicketKey::Number("7".to_string()),
                    wit_site::Window::Whole(10),
                    only,
                )
            });
            assert_eq!(asked.len(), 1);
            got.expect("the history").items
        };
        for only in [
            vec![K::Targeted],
            vec![K::Assigned],
            vec![K::BlockerAdded],
            vec![K::Targeted, K::Assigned, K::BlockerAdded],
        ] {
            let items = read(Some(only.clone()));
            assert!(
                !items
                    .iter()
                    .any(|e| matches!(e.what, world::Happened::Unknown)),
                "{only:?} answered an unknown"
            );
            for event in &items {
                assert!(
                    only.contains(&crate::reads_graphql::kind_of_happening(&event.what)),
                    "{only:?} answered {:?}",
                    event.what
                );
            }
        }
        let targeted = read(Some(vec![K::Targeted]));
        assert_eq!(targeted.len(), 1);
        assert!(matches!(targeted[0].what, world::Happened::Targeted(None)));
        assert!(read(Some(vec![K::Assigned])).is_empty());
        // No only: every event, the unknown type among them.
        let every = read(None);
        assert_eq!(every.len(), 5);
        for event in &every[..4] {
            assert!(matches!(event.what, world::Happened::Unknown));
        }
        assert!(matches!(every[4].what, world::Happened::Targeted(None)));
    }

    /// An activity answer of `n` events, the page info saying `more`.
    fn activity_answer(n: usize, more: bool) -> Vec<u8> {
        let events =
            vec![r#"{"__typename":"ReopenedEvent","createdAt":"2026-01-01T00:00:00Z"}"#; n];
        format!(
            r#"{{"data":{{"repository":{{"pullRequest":{{"number":5,"events":{{"pageInfo":{{"hasNextPage":{more},"endCursor":"c"}},"nodes":[{}]}}}}}}}}}}"#,
            events.join(",")
        )
        .into_bytes()
    }

    /// The window last is refused where the forward documents cannot read
    /// the newest: the history and the activity (the last documents stay
    /// unregistered) and the notes (the comments list reads oldest first,
    /// and no last page is read). Each answers `Refused(Unsupported)`
    /// through its handle and asks no host.
    #[test]
    fn a_window_last_the_documents_cannot_read_is_refused() {
        let key = || wit_site::TicketKey::Number("7".to_string());
        let ok = || answered(200, &[], b"{}");
        let (got, asked) = through(vec![ok()], || {
            Tickets::default().history(key(), wit_site::Window::Last(3), None)
        });
        refused(&got.expect_err("history last"));
        assert!(asked.is_empty());
        let (got, asked) = through(vec![ok()], || {
            CodeHost::default().activity("5".to_string(), wit_site::Window::Last(50))
        });
        refused(&got.expect_err("activity last"));
        assert!(asked.is_empty());
        let (got, asked) = through(vec![ok()], || {
            Tickets::default().notes(key(), wit_site::Window::Last(1))
        });
        refused(&got.expect_err("notes last"));
        assert!(asked.is_empty());
    }

    /// The window whole answers the one page whole, within its bound: the
    /// history and the activity read the forward document's one page, and
    /// a page that says more follows, or more events than the bound, is
    /// `Unread(Cut)`; a page within the bound answers with no word of
    /// more.
    #[test]
    fn a_window_whole_answers_within_its_bound_or_is_cut() {
        let key = || wit_site::TicketKey::Number("7".to_string());
        let whole = wit_site::Window::Whole;
        let reply = |body: Vec<u8>| vec![answered(200, &[], &body)];
        let (got, _) = through(reply(history_answer(2, false)), || {
            Tickets::default().history(key(), whole(10), None)
        });
        let took = got.expect("the whole history");
        assert_eq!(took.items.len(), 2);
        assert!(!took.more);
        for (body, bound) in [(history_answer(2, true), 10), (history_answer(2, false), 1)] {
            let (got, _) = through(reply(body), || {
                Tickets::default().history(key(), whole(bound), None)
            });
            assert!(unread_as(&got.expect_err("cut"), Unread::Cut));
        }
        let (got, _) = through(reply(activity_answer(2, false)), || {
            CodeHost::default().activity("5".to_string(), whole(10))
        });
        let took = got.expect("the whole activity");
        assert_eq!(took.items.len(), 2);
        assert!(!took.more);
        for (body, bound) in [
            (activity_answer(2, true), 10),
            (activity_answer(2, false), 1),
        ] {
            let (got, _) = through(reply(body), || {
                CodeHost::default().activity("5".to_string(), whole(bound))
            });
            assert!(unread_as(&got.expect_err("cut"), Unread::Cut));
        }
    }

    /// The notes and the releases read their one page whole: a Link that
    /// names a next page, or more items than the bound, is `Unread(Cut)`,
    /// never a page passed off as the whole list; a page within its bound
    /// answers whole. No page size of zero is ever asked: a bound of zero
    /// asks a page of one, so an item past it is seen and cut.
    #[test]
    fn the_rest_lists_answer_whole_or_cut_and_never_ask_a_page_of_zero() {
        let key = || wit_site::TicketKey::Number("7".to_string());
        let whole = wit_site::Window::Whole;
        let (got, _) = through(vec![answered(200, &[], TWO_COMMENTS)], || {
            Tickets::default().notes(key(), whole(5))
        });
        let took = got.expect("the whole notes");
        assert_eq!(took.items.len(), 2);
        assert!(!took.more);
        let (got, _) = through(vec![answered(200, &[NEXT], TWO_COMMENTS)], || {
            Tickets::default().notes(key(), whole(5))
        });
        assert!(unread_as(&got.expect_err("cut"), Unread::Cut));
        let (got, asked) = through(vec![answered(200, &[], TWO_COMMENTS)], || {
            Tickets::default().notes(key(), whole(0))
        });
        assert!(unread_as(&got.expect_err("cut"), Unread::Cut));
        assert_eq!(asked[0].query[0], ("per_page".to_string(), "1".to_string()));
        let (got, _) = through(vec![answered(200, &[], THREE_RELEASES)], || {
            CodeHost::default().releases(5)
        });
        assert_eq!(got.expect("the whole releases").len(), 3);
        let (got, _) = through(vec![answered(200, &[NEXT], THREE_RELEASES)], || {
            CodeHost::default().releases(500)
        });
        assert!(unread_as(&got.expect_err("cut"), Unread::Cut));
        let (got, _) = through(vec![answered(200, &[], THREE_RELEASES)], || {
            CodeHost::default().releases(2)
        });
        assert!(unread_as(&got.expect_err("cut"), Unread::Cut));
        let (got, asked) = through(vec![answered(200, &[], THREE_RELEASES)], || {
            CodeHost::default().releases(0)
        });
        assert!(unread_as(&got.expect_err("cut"), Unread::Cut));
        assert_eq!(asked[0].query[0], ("per_page".to_string(), "1".to_string()));
    }

    /// The release of a tag: the caller's word is the tag, the one
    /// template variable the route asks, and the release answered is
    /// held to it. The release of another tag disagrees with the asking,
    /// `Unread(Inconsistent)`, recorded; the release asked answers whole,
    /// its files read with it.
    #[test]
    fn the_release_single_answers_the_tag_asked_and_is_held_to_it() {
        let release = recording("releases/fixture/release-v1.1.0.json");
        let (got, asked) = through(vec![answered(200, &[], &release)], || {
            CodeHost::default().release("v1.1.0".to_string())
        });
        let got = got.expect("the release of the tag");
        assert_eq!(got.tag, "v1.1.0");
        assert_eq!(got.files.len(), 2);
        assert!(!got.draft);
        assert!(got.published.is_some());
        assert_eq!(asked.len(), 1, "one rest read answers the single");
        assert_eq!(asked[0].path, "/repos/{owner}/{repo}/releases/tags/{tag}");
        assert_eq!(
            asked[0].args,
            vec![("tag".to_string(), "v1.1.0".to_string())]
        );
        assert!(asked[0].query.is_empty(), "the route lists no keys");
        let (got, _) = through(vec![answered(200, &[], &release)], || {
            CodeHost::default().release("v9.9.9".to_string())
        });
        assert!(
            unread_as(&got.expect_err("another tag"), Unread::Inconsistent),
            "a release of another tag disagrees with the asking"
        );
    }

    /// The site's latest release: the read carries no word of its own.
    /// A 404 of the latest read tells its two meanings apart by the one
    /// read of the repository: where the repository answers, the site
    /// has no release to mark and the answer is none; where it is
    /// absent too, the site holds no such project, `NotFound`.
    #[test]
    fn the_latest_release_tells_a_site_with_none_from_a_site_not_there() {
        let latest = recording("releases/fixture/latest.json");
        let repo = recording("reads_issue/repos-get-widget.json");
        let (got, asked) = through(vec![answered(200, &[], &latest)], || {
            CodeHost::default().latest_release()
        });
        assert_eq!(got.expect("the latest").expect("some").tag, "v1.1.0");
        assert_eq!(asked[0].path, "/repos/{owner}/{repo}/releases/latest");
        assert!(asked[0].args.is_empty() && asked[0].query.is_empty());
        let (got, asked) = through(vec![status(404), answered(200, &[], &repo)], || {
            CodeHost::default().latest_release()
        });
        assert!(
            got.expect("no latest").is_none(),
            "a site with none answers none"
        );
        assert_eq!(asked.len(), 2, "the repository read tells the absence");
        assert_eq!(asked[1].path, "/repos/{owner}/{repo}");
        let (got, asked) = through(vec![status(404), status(404)], || {
            CodeHost::default().latest_release()
        });
        assert_eq!(
            word(&got.unwrap_err()),
            word(&crate::bindings::outcome_to_world(Outcome::NotFound))
        );
        assert_eq!(asked.len(), 2);
        let (got, asked) = through(vec![status(403)], || CodeHost::default().latest_release());
        assert!(
            got.is_err(),
            "a refusal passes on with the repository not asked"
        );
        assert_eq!(asked.len(), 1);
    }

    /// The first page of the releases: the caller's word is the size of
    /// the page and the first page under the route's listed keys, the
    /// size capped at the hundred GitHub answers. `more` reads exactly
    /// from the Link header; a page holding more items than the size
    /// asked is no answer the page gives, the ports'
    /// `Unread(Malformed)`, recorded; a `first` of 0 asks none and says
    /// the site holds more where the page it read held an item.
    #[test]
    fn the_recent_releases_take_their_first_and_answer_more_from_the_link() {
        let (got, asked) = through(vec![answered(200, &[], THREE_RELEASES)], || {
            CodeHost::default().recent_releases(5)
        });
        let took = got.expect("the first five");
        assert_eq!(took.items.len(), 3);
        assert!(!took.more, "no Link header names a next page");
        assert_eq!(asked[0].query[0], ("per_page".to_string(), "5".to_string()));
        assert_eq!(asked[0].query[1], ("page".to_string(), "1".to_string()));
        let (got, _) = through(vec![answered(200, &[NEXT], THREE_RELEASES)], || {
            CodeHost::default().recent_releases(500)
        });
        let took = got.expect("a page that says more");
        assert!(took.more, "the Link header names a next page");
        let (got, _) = through(vec![answered(200, &[], THREE_RELEASES)], || {
            CodeHost::default().recent_releases(2)
        });
        assert!(
            unread_as(&got.expect_err("more than asked"), Unread::Malformed),
            "three items on a page of two is no answer the page gives"
        );
        let one = {
            let mut page: Vec<serde_json::Value> =
                serde_json::from_slice(THREE_RELEASES).expect("the list answer");
            page.truncate(1);
            serde_json::to_vec(&page).expect("a page of one")
        };
        let (got, asked) = through(vec![answered(200, &[], &one)], || {
            CodeHost::default().recent_releases(0)
        });
        let took = got.expect("none of none");
        assert!(
            took.items.is_empty() && took.more,
            "the site holds more than none"
        );
        assert_eq!(asked[0].query[0], ("per_page".to_string(), "1".to_string()));
    }

    /// The file of a release, a sink: the limit word is checked before
    /// any request, a size past the route's own cap refused there, the
    /// release of the tag is read and held, and the file named must be
    /// one of its assets. A name the release does not list is
    /// `NotFound`, recorded; the answer is the asset's own rest read
    /// through the sink route, its number the one word, and no bytes
    /// are asked of the site by the component.
    #[test]
    fn the_download_answers_the_asset_request_of_the_named_file() {
        let release = recording("releases/fixture/release-v1.1.0.json");
        let (got, asked) = through(vec![answered(200, &[], &release)], || {
            CodeHost::default().download(
                "v1.1.0".to_string(),
                "tehas-v1.1.0-linux-x86_64.tar.gz".to_string(),
                "1048576".to_string(),
            )
        });
        let got = got.expect("the file request");
        assert_eq!(got.origin, "api");
        assert_eq!(got.method, "GET");
        assert_eq!(got.path, "/repos/{owner}/{repo}/releases/assets/{asset}");
        assert_eq!(
            got.args,
            vec![("asset".to_string(), "796197977".to_string())]
        );
        assert_eq!(asked.len(), 1, "the component asks the release alone");
        assert_eq!(asked[0].path, "/repos/{owner}/{repo}/releases/tags/{tag}");
        let (got, _) = through(vec![answered(200, &[], &release)], || {
            CodeHost::default().download(
                "v1.1.0".to_string(),
                "no-such-file.tar.gz".to_string(),
                "1048576".to_string(),
            )
        });
        assert_eq!(
            word(&got.unwrap_err()),
            word(&crate::bindings::outcome_to_world(Outcome::NotFound)),
            "a name the release does not list is no file of it"
        );
        let (got, _) = through(vec![answered(200, &[], &release)], || {
            CodeHost::default().download(
                "v9.9.9".to_string(),
                "tehas-v1.1.0-linux-x86_64.tar.gz".to_string(),
                "1048576".to_string(),
            )
        });
        assert!(
            unread_as(&got.expect_err("another tag"), Unread::Inconsistent),
            "the release answered is held to the tag asked"
        );
        let (got, _) = through(vec![answered(200, &[], &release)], || {
            CodeHost::default().download(
                "v1.1.0".to_string(),
                "tehas-v1.1.0-linux-x86_64.tar.gz".to_string(),
                "1073741824".to_string(),
            )
        });
        got.expect("the file request at the route's own cap");
        for limit in [
            "",
            "abc",
            "0",
            "00",
            "1 024",
            "-1",
            &"1".repeat(20),
            "1073741825",
            "10737418240",
            &"9".repeat(19),
        ] {
            let (got, asked) = through(Vec::new(), || {
                CodeHost::default().download(
                    "v1.1.0".to_string(),
                    "tehas-v1.1.0-linux-x86_64.tar.gz".to_string(),
                    limit.to_string(),
                )
            });
            assert!(
                matches!(
                    got.unwrap_err(),
                    wit_site::Outcome::Refused(
                        crate::bindings::tehas::adapter::outcome::Refusal::Invalid
                    )
                ),
                "{limit:?} is no size"
            );
            assert!(
                asked.is_empty(),
                "{limit:?}: a size checked after a request"
            );
        }
    }

    /// The source archive at a commit, a sink like the file: the commit
    /// must be a whole object id, forty or sixty four lowercase hex
    /// bytes, the two formats a site hands out, and the limit a size
    /// within the route's own cap, both before any request; a short id
    /// is refused before any request and wants the whole id. The answer
    /// is the tarball's request at that commit, asked by nothing.
    #[test]
    fn the_archive_answers_the_tarball_of_the_commit() {
        let at = "0123456789abcdef0123456789abcdef01234567".to_string();
        let (got, asked) = through(Vec::new(), || {
            CodeHost::default().archive(at.clone(), "1048576".to_string())
        });
        let got = got.expect("the tarball request");
        assert_eq!(got.origin, "api");
        assert_eq!(got.method, "GET");
        assert_eq!(got.path, "/repos/{owner}/{repo}/tarball/{ref}");
        assert_eq!(got.args, vec![("ref".to_string(), at.clone())]);
        assert!(asked.is_empty(), "the component asks nothing for the sink");
        let whole = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855".to_string();
        let (got, asked) = through(Vec::new(), || {
            CodeHost::default().archive(whole.clone(), "1048576".to_string())
        });
        let got = got.expect("the tarball request at a sixty four byte object");
        assert_eq!(got.args, vec![("ref".to_string(), whole.clone())]);
        assert!(asked.is_empty(), "the component asks nothing for the sink");
        let invalid = |outcome: wit_site::Outcome| {
            matches!(
                outcome,
                wit_site::Outcome::Refused(
                    crate::bindings::tehas::adapter::outcome::Refusal::Invalid
                )
            )
        };
        for at in [
            "",
            "dead",
            "01234567",
            "deadbeefdeadbeef",
            &"0".repeat(39),
            &"0".repeat(41),
            &"0".repeat(63),
            &"0".repeat(65),
            &"A".repeat(40),
            &"A".repeat(64),
            &"g".repeat(40),
            &"g".repeat(64),
        ] {
            let (got, asked) = through(Vec::new(), || {
                CodeHost::default().archive(at.to_string(), "1048576".to_string())
            });
            assert!(
                invalid(got.unwrap_err()),
                "{at:?} is no whole object id: the short id wants the whole of it"
            );
            assert!(asked.is_empty());
        }
        for limit in ["", "0", "one", "1073741825", "10737418240", &"9".repeat(19)] {
            let (got, asked) = through(Vec::new(), || {
                CodeHost::default().archive(at.clone(), limit.to_string())
            });
            assert!(invalid(got.unwrap_err()), "{limit:?} is no size");
            assert!(asked.is_empty());
        }
    }

    /// The board's work item of one ticket: the queue page's own guard
    /// stands (an ask past the cut of no note, no history and no closing
    /// change, and a key that is no number, are refused before any
    /// request); the read is the ticket read's own and answers the queue
    /// page's shape beside it: the ticket cut with its history empty
    /// with more, its notes empty with more, one blueprint of the
    /// ticket's own number with the issue's comments count for its
    /// `more`, and no closing change. A touched issue asks the body's
    /// last edit beside it.
    #[test]
    fn a_work_item_is_the_ticket_with_the_queue_pages_shape_beside_it() {
        let issue = include_bytes!("../tests/recorded/reads_issue/issues-get-7.json").to_vec();
        let touched =
            include_bytes!("../tests/recorded/reads_issue/issues-get-7-touched.json").to_vec();
        let edit = include_bytes!("../tests/recorded/reads_issue/body-edit-7.json").to_vec();
        let beside = || {
            br#"{"data":{"repository":{"databaseId":7001,"issue":{"number":7,"parent":null,"closes":{"nodes":[]},"blockedBy":{"totalCount":0,"nodes":[]},"subIssues":{"totalCount":0,"pageInfo":{"hasNextPage":false},"nodes":[]},"mentions":{"totalCount":0,"pageInfo":{"hasNextPage":false},"nodes":[]}}}}}"#.to_vec()
        };
        let ask = || board_ask(any_filter());
        let key = || wit_site::TicketKey::Number("7".to_string());
        let (got, asked) = through(
            vec![answered(200, &[], &issue), answered(200, &[], &beside())],
            || Board::default().work_item(key(), ask()),
        );
        let got = got.expect("the work item");
        assert_eq!(got.ticket.digest.title, "A plan");
        assert!(
            matches!(
                &got.ticket.digest.key,
                wit_site::TicketKey::Number(n) if n == "7"
            ),
            "{:?}",
            got.ticket.digest.key
        );
        assert!(got.ticket.history.items.is_empty() && got.ticket.history.more);
        assert!(got.notes.items.is_empty() && got.notes.more);
        assert!(got.changes.items.is_empty() && got.changes.more);
        assert_eq!(
            got.blueprints.len(),
            1,
            "the item carries its own blueprint"
        );
        assert_eq!(got.blueprints[0].no, "7");
        assert!(got.blueprints[0].open);
        assert!(
            got.blueprints[0].comments.items.is_empty() && got.blueprints[0].comments.more,
            "the issue counts two comments, none read at the cut"
        );
        assert_eq!(
            got.blueprints[0].edited, None,
            "the issue was never touched"
        );
        assert_eq!(asked.len(), 2);
        assert_eq!(asked[0].path, "/repos/{owner}/{repo}/issues/{number}");
        assert_eq!(asked[0].args, vec![("number".to_string(), "7".to_string())]);
        assert_eq!(asked[1].path, "/graphql", "the question beside the ticket");
        let (got, asked) = through(
            vec![
                answered(200, &[], &touched),
                answered(200, &[], &beside()),
                answered(200, &[], &edit),
            ],
            || Board::default().work_item(key(), ask()),
        );
        let got = got.expect("the touched work item");
        assert!(got.blueprints[0].edited.is_some(), "the body was edited");
        assert_eq!(
            got.blueprints[0].editor.as_ref().expect("the editor").login,
            "octo-dev"
        );
        assert_eq!(asked.len(), 3, "the edit is asked beside a touched issue");
        assert_eq!(asked[2].path, "/graphql");
        assert!(
            refused_unasked(
                || Board::default().work_item(wit_site::TicketKey::Key("ABC-1".to_string()), ask())
            ),
            "a key that is no number cannot be asked by number"
        );
        for widen in [
            wit_site::BoardAsk {
                depth: world::Depth::All,
                ..board_ask(any_filter())
            },
            wit_site::BoardAsk {
                history: Some(wit_site::Window::Whole(100)),
                ..board_ask(any_filter())
            },
            wit_site::BoardAsk {
                changes: Some((world::ChangeStates::Open, wit_site::Window::Whole(10))),
                ..board_ask(any_filter())
            },
            wit_site::BoardAsk {
                control: Some(wit_site::TicketKey::Number("1".to_string())),
                ..board_ask(any_filter())
            },
        ] {
            assert!(
                refused_unasked(|| Board::default().work_item(key(), widen)),
                "the queue page reads none of these"
            );
        }
    }

    /// A method answers `Unread(Cut)` past its bound: a list the one
    /// answer gives whole but longer than the caller takes is cut, never
    /// handed over longer than the bound. And a search answer of more
    /// hits than the `first` its document was filled with does not parse
    /// as it: `Unread(Malformed)`.
    #[test]
    fn a_whole_list_past_its_bound_is_cut() {
        let reply = |body: &str| vec![answered(200, &[], body.as_bytes())];
        let two_types = r#"{"data":{"repository":{"labels":{"pageInfo":{"hasNextPage":false},"nodes":[{"id":"LA_1","name":"area1"},{"id":"LA_2","name":"area2"}]}}}}"#;
        let (got, _) = through(reply(two_types), || Tickets::default().marks(1));
        assert!(unread_as(&got.expect_err("cut"), Unread::Cut));
        let (got, _) = through(reply(two_types), || Tickets::default().marks(2));
        assert_eq!(got.expect("whole").len(), 2);
        let files = r#"{"data":{"repository":{"pullRequest":{"files":{"totalCount":2,"pageInfo":{"hasNextPage":false},"nodes":[{"path":"a","additions":1,"deletions":0},{"path":"b","additions":1,"deletions":0}]}}}}}"#;
        let (got, _) = through(reply(files), || {
            CodeHost::default().changed_files("5".to_string(), 1)
        });
        assert!(unread_as(&got.expect_err("cut"), Unread::Cut));
        let tags = r#"{"data":{"repository":{"refs":{"totalCount":2,"pageInfo":{"hasNextPage":false,"endCursor":null},"nodes":[{"name":"a","target":{"__typename":"Commit","oid":"aaaaaaa"}},{"name":"b","target":{"__typename":"Commit","oid":"bbbbbbb"}}]}}}}"#;
        let (got, _) = through(reply(tags), || CodeHost::default().tags(1));
        assert!(unread_as(&got.expect_err("cut"), Unread::Cut));
        let node = |n: u32| {
            format!(
                r#"{{"number":{n},"title":"t","body":"","state":"OPEN","stateReason":null,"url":"https://github.com/acme/widget/issues/{n}","createdAt":"2026-02-02T09:00:00Z","updatedAt":"2026-02-03T09:00:00Z","author":null,"issueType":null,"milestone":null,"labels":{{"totalCount":0,"nodes":[]}},"parent":null}}"#
            )
        };
        let list = format!(
            r#"{{"data":{{"repository":{{"databaseId":1,"issues":{{"pageInfo":{{"hasNextPage":false}},"nodes":[{},{}]}}}}}}}}"#,
            node(1),
            node(2)
        );
        let (got, _) = through(reply(&list), || Tickets::default().list(any_filter(), 1));
        assert!(unread_as(&got.expect_err("cut"), Unread::Cut));
        let hits = format!(
            r#"{{"data":{{"search":{{"pageInfo":{{"hasNextPage":false}},"nodes":[{},{}]}}}}}}"#,
            node(1),
            node(2)
        );
        let (got, _) = through(reply(&hits), || Tickets::default().recent(any_filter(), 1));
        assert!(unread_as(&got.expect_err("malformed"), Unread::Malformed));
    }

    /// One open ticket node of the aliased documents, numbered `n`.
    fn ticket_node(n: u64) -> String {
        format!(
            r#"{{"__typename":"Issue","number":{n},"title":"t","body":"","state":"OPEN","stateReason":null,"url":"https://github.com/acme/widget/issues/{n}","createdAt":"2026-02-02T09:00:00Z","updatedAt":"2026-02-03T09:00:00Z","author":null,"issueType":null,"milestone":null,"labels":{{"totalCount":0,"nodes":[]}},"parent":null,"closedByPullRequestsReferences":null,"createdAt":"2026-02-02T09:00:00Z","userContentEdits":{{"totalCount":0,"nodes":[]}}}}"#
        )
    }

    /// An aliased answer: each alias with its node (or `null`), and the
    /// errors the site gave beside them.
    fn aliased_answer(aliases: &[(&str, String)], errors: &str) -> Vec<u8> {
        let joined: Vec<String> = aliases
            .iter()
            .map(|(alias, node)| format!(r#""{alias}":{node}"#))
            .collect();
        format!(
            r#"{{"data":{{"repository":{{"databaseId":1,{}}}}},"errors":{errors}}}"#,
            joined.join(",")
        )
        .into_bytes()
    }

    /// A NOT_FOUND error scoped to one alias's path.
    fn not_found_at(alias: &str) -> String {
        format!(
            r#"{{"type":"NOT_FOUND","path":["repository","{alias}"],"message":"Could not resolve"}}"#
        )
    }

    /// The answers of a batch, each key with its outcome word: `ok`, or
    /// the outcome as the world spells it.
    fn batch_words<K: std::fmt::Debug, V>(
        got: &[(K, Result<V, wit_site::Outcome>)],
    ) -> Vec<String> {
        got.iter()
            .map(|(key, answer)| match answer {
                Ok(_) => format!("{key:?} ok"),
                Err(outcome) => format!("{key:?} {}", word(outcome)),
            })
            .collect()
    }

    /// The batch reads answer the keys asked: alias i is the i-th asked
    /// key, and each asked key has exactly one answer, in the order asked.
    /// A null alias that carries a NOT_FOUND error scoped to its own path
    /// is `NotFound` for that key alone; any other error, an answer that
    /// leaves an asked key out, one that names a number not asked, and
    /// one with an alias past the keys, each fail the read, and every key
    /// then answers the read's outcome, as it does when the host fails.
    /// More than ten keys, the aliases a document holds, are refused,
    /// `Refused(Invalid)` for each, and a key that is no number cannot be
    /// asked by number, `Refused(Unsupported)` for each; neither asks the
    /// host. No key is ever dropped, and none is made up.
    #[test]
    fn a_batch_answers_each_asked_key_once_in_the_order_asked() {
        let n = |k: &str| wit_site::TicketKey::Number(k.to_string());
        let reply = |body: Vec<u8>| vec![answered(200, &[], &body)];
        let found = || {
            aliased_answer(
                &[("s0", ticket_node(7)), ("s1", "null".to_string())],
                &format!("[{}]", not_found_at("s1")),
            )
        };
        let not_found = word(&crate::bindings::outcome_to_world(Outcome::NotFound));
        let malformed = word(&crate::bindings::outcome_to_world(Outcome::Unread(
            Unread::Malformed,
        )));
        let (got, asked) = through(reply(found()), || {
            Tickets::default().several(vec![n("7"), n("31")])
        });
        assert_eq!(asked.len(), 1);
        assert_eq!(
            batch_words(&got),
            [
                format!("{:?} ok", n("7")),
                format!("{:?} {not_found}", n("31"))
            ]
        );
        let (got, _) = through(reply(found()), || {
            Tickets::default().several_with_closers(vec![n("7"), n("31")])
        });
        assert_eq!(
            batch_words(&got),
            [
                format!("{:?} ok", n("7")),
                format!("{:?} {not_found}", n("31"))
            ]
        );
        let blockers = || {
            aliased_answer(
                &[
                    (
                        "s0",
                        r#"{"__typename":"Issue","number":3,"state":"OPEN"}"#.to_string(),
                    ),
                    ("s1", "null".to_string()),
                ],
                &format!("[{}]", not_found_at("s1")),
            )
        };
        let (got, _) = through(reply(blockers()), || {
            Board::default().as_blockers(vec!["3".to_string(), "999999".to_string()])
        });
        assert_eq!(
            batch_words(&got),
            ["\"3\" ok".to_string(), format!("\"999999\" {not_found}")]
        );
        let (got, _) = through(reply(found()), || {
            Blueprints::default().body_edits_of(vec!["7".to_string(), "31".to_string()], 10)
        });
        assert_eq!(
            batch_words(&got),
            ["\"7\" ok".to_string(), format!("\"31\" {not_found}")]
        );
        // What fails the read gives every asked key the read's outcome.
        let failing = [
            aliased_answer(
                &[("s0", ticket_node(7)), ("s1", "null".to_string())],
                r#"[{"type":"FORBIDDEN","path":["repository","s1"]}]"#,
            ),
            aliased_answer(
                &[("s0", ticket_node(7)), ("s1", ticket_node(31))],
                &format!("[{}]", not_found_at("s1")),
            ),
            aliased_answer(
                &[("s0", ticket_node(7)), ("s1", "null".to_string())],
                "null",
            ),
            aliased_answer(&[("s0", ticket_node(7))], "null"),
            aliased_answer(
                &[("s0", ticket_node(7)), ("s1", ticket_node(424242))],
                "null",
            ),
            aliased_answer(
                &[
                    ("s0", ticket_node(7)),
                    ("s1", ticket_node(31)),
                    ("s2", ticket_node(5)),
                ],
                "null",
            ),
        ];
        for body in failing {
            let (got, _) = through(reply(body.clone()), || {
                Tickets::default().several(vec![n("7"), n("31")])
            });
            assert_eq!(
                batch_words(&got),
                [
                    format!("{:?} {malformed}", n("7")),
                    format!("{:?} {malformed}", n("31"))
                ],
                "{}",
                String::from_utf8_lossy(&body)
            );
        }
        let (got, _) = through(vec![answered(503, &[], b"")], || {
            Tickets::default().several(vec![n("7"), n("31")])
        });
        assert_eq!(got.len(), 2, "a failed read still answers each key");
        assert!(got.iter().all(|(_, a)| a.is_err()));
        // More than ten keys, and a key that is no number, ask no host.
        let eleven: Vec<wit_site::TicketKey> = (1..=11).map(|i| n(&i.to_string())).collect();
        let (got, asked) = through(reply(found()), || {
            Tickets::default().several(eleven.clone())
        });
        assert!(asked.is_empty());
        assert_eq!(got.len(), 11);
        assert!(got.iter().all(|(_, a)| a.as_ref().is_err_and(invalid)));
        let keyed = vec![n("7"), wit_site::TicketKey::Key("elsewhere/7".to_string())];
        let (got, asked) = through(reply(found()), || Tickets::default().several(keyed.clone()));
        assert!(asked.is_empty());
        assert_eq!(got.len(), 2);
        for (answer, key) in got.iter().zip(&keyed) {
            assert_eq!(format!("{:?}", answer.0), format!("{key:?}"));
            refused(answer.1.as_ref().expect_err("refused"));
        }
        let numbers: Vec<String> = (1..=11).map(|i| i.to_string()).collect();
        let (got, asked) = through(reply(blockers()), || {
            Board::default().as_blockers(numbers.clone())
        });
        assert!(asked.is_empty());
        assert_eq!(got.len(), 11);
        let (got, asked) = through(reply(found()), || Tickets::default().several(Vec::new()));
        assert!(asked.is_empty());
        assert!(got.is_empty());
    }

    /// The what read, on the one aliased question of the shared number
    /// space: `what_are` asks the numbers it was given once each, alias i
    /// the i-th number, and answers each of them the item the site names
    /// at its alias: a ticket by its number, a change by its number, and
    /// a number the site holds not, the null its own NOT_FOUND scoped to
    /// the alias vouches for, `NotFound` for that number alone. A node of
    /// a type the ports carry not is that number's `Unread(Inconsistent)`
    /// alone. What names no one number fails the read: a node naming
    /// another number than the one asked at its alias, a node naming no
    /// number at all, an asked alias the answer leaves out, an alias past
    /// the numbers asked, a null no error vouches for, an error that is
    /// no NOT_FOUND, and a NOT_FOUND scoped inside a node, each
    /// `Unread(Malformed)` for every number, as when the host fails.
    /// `what_is` is the same question of the one number, a number word
    /// taken by its value. More numbers than the document's ten aliases,
    /// and a number word that is no number, ask no host.
    #[test]
    fn the_items_read_answers_what_each_number_names() {
        let issue = |n: u64| format!(r#"{{"__typename":"Issue","number":{n}}}"#);
        let pull = |n: u64| format!(r#"{{"__typename":"PullRequest","number":{n}}}"#);
        let reply = |body: Vec<u8>| vec![answered(200, &[], &body)];
        let not_found = word(&crate::bindings::outcome_to_world(Outcome::NotFound));
        let inconsistent = word(&crate::bindings::outcome_to_world(Outcome::Unread(
            Unread::Inconsistent,
        )));
        let malformed = word(&crate::bindings::outcome_to_world(Outcome::Unread(
            Unread::Malformed,
        )));
        let both = aliased_answer(&[("s0", issue(7)), ("s1", pull(31))], "null");
        let (got, asked) = through(reply(both.clone()), || {
            Tickets::default().what_are(vec!["7".to_string(), "31".to_string()])
        });
        assert_eq!(asked.len(), 1);
        assert_eq!(
            batch_words(&got),
            ["\"7\" ok".to_string(), "\"31\" ok".to_string()]
        );
        assert!(
            matches!(
                &got[0].1.as_ref().expect("the ticket"),
                wit_site::Item::Ticket(wit_site::TicketKey::Number(n)) if n == "7"
            ),
            "{:?}",
            got[0].1
        );
        assert!(
            matches!(&got[1].1.as_ref().expect("the change"), wit_site::Item::Change(n) if n == "31"),
            "{:?}",
            got[1].1
        );
        // A null the site's own NOT_FOUND scopes to its alias is that
        // number's NotFound alone; the rest answer.
        let gone = aliased_answer(
            &[("s0", issue(7)), ("s1", "null".to_string())],
            &format!("[{}]", not_found_at("s1")),
        );
        let (got, _) = through(reply(gone), || {
            Tickets::default().what_are(vec!["7".to_string(), "31".to_string()])
        });
        assert_eq!(
            batch_words(&got),
            ["\"7\" ok".to_string(), format!("\"31\" {not_found}")]
        );
        // A node of a type the ports carry not is its own entry's word.
        let discussion = aliased_answer(
            &[
                ("s0", issue(7)),
                (
                    "s1",
                    r#"{"__typename":"Discussion","number":31}"#.to_string(),
                ),
            ],
            "null",
        );
        let (got, _) = through(reply(discussion), || {
            Tickets::default().what_are(vec!["7".to_string(), "31".to_string()])
        });
        assert_eq!(
            batch_words(&got),
            ["\"7\" ok".to_string(), format!("\"31\" {inconsistent}")]
        );
        // What names no one number fails the read for every number.
        let failing = [
            // A node naming another number than the one asked at it.
            aliased_answer(&[("s0", issue(7)), ("s1", pull(40))], "null"),
            // A node naming no number at all.
            aliased_answer(
                &[
                    ("s0", issue(7)),
                    ("s1", r#"{"__typename":"PullRequest"}"#.to_string()),
                ],
                "null",
            ),
            // A null the site vouches for nowhere.
            aliased_answer(&[("s0", issue(7)), ("s1", "null".to_string())], "null"),
            // An error that is no NOT_FOUND.
            aliased_answer(
                &[("s0", issue(7)), ("s1", "null".to_string())],
                r#"[{"type":"FORBIDDEN","path":["repository","s1"]}]"#,
            ),
            // A NOT_FOUND scoped inside a node: not the site's word that
            // it holds the item not.
            aliased_answer(
                &[("s0", issue(7)), ("s1", "null".to_string())],
                r#"[{"type":"NOT_FOUND","path":["repository","s1","number"]}]"#,
            ),
            // An alias past the numbers asked.
            aliased_answer(
                &[("s0", issue(7)), ("s1", pull(31)), ("s2", issue(5))],
                "null",
            ),
        ];
        for body in &failing {
            let (got, _) = through(reply(body.clone()), || {
                Tickets::default().what_are(vec!["7".to_string(), "31".to_string()])
            });
            assert_eq!(
                batch_words(&got),
                [format!("\"7\" {malformed}"), format!("\"31\" {malformed}")],
                "{}",
                String::from_utf8_lossy(body)
            );
        }
        // An asked alias the answer leaves out fails the read too: the
        // one alias of the question of two that the answer holds.
        let (got, _) = through(reply(aliased_answer(&[("s0", issue(7))], "null")), || {
            Tickets::default().what_are(vec!["7".to_string(), "31".to_string()])
        });
        assert_eq!(
            batch_words(&got),
            [format!("\"7\" {malformed}"), format!("\"31\" {malformed}")]
        );
        // `what_is` is the one question of the one number: the item it
        // names, the site's vouched absence, and the number word taken
        // by its value.
        let one = aliased_answer(&[("s0", issue(7))], "null");
        let (got, asked) = through(reply(one.clone()), || {
            Tickets::default().what_is("7".to_string())
        });
        assert_eq!(asked.len(), 1);
        let ticket = got.expect("the ticket");
        assert!(
            matches!(
                &ticket,
                wit_site::Item::Ticket(wit_site::TicketKey::Number(n)) if n == "7"
            ),
            "{ticket:?}"
        );
        let (got, _) = through(reply(one.clone()), || {
            Tickets::default().what_is("07".to_string())
        });
        let ticket = got.expect("the ticket by its value");
        assert!(
            matches!(
                &ticket,
                wit_site::Item::Ticket(wit_site::TicketKey::Number(n)) if n == "7"
            ),
            "{ticket:?}"
        );
        let the_pull = aliased_answer(&[("s0", pull(31))], "null");
        let (got, _) = through(reply(the_pull), || {
            Tickets::default().what_is("31".to_string())
        });
        let change = got.expect("the change");
        assert!(
            matches!(&change, wit_site::Item::Change(n) if n == "31"),
            "{change:?}"
        );
        let (got, _) = through(
            reply(aliased_answer(
                &[("s0", "null".to_string())],
                &format!("[{}]", not_found_at("s0")),
            )),
            || Tickets::default().what_is("7".to_string()),
        );
        assert_eq!(
            word(&got.expect_err("the site holds no such number")),
            not_found
        );
        for body in &failing {
            let (got, _) = through(reply(body.clone()), || {
                Tickets::default().what_is("7".to_string())
            });
            assert_eq!(
                word(&got.expect_err("the read fails whole")),
                malformed,
                "{}",
                String::from_utf8_lossy(body)
            );
        }
        // More than ten numbers, a number word that is no number, and no
        // numbers at all ask no host.
        let eleven: Vec<String> = (1..=11).map(|i| i.to_string()).collect();
        let (got, asked) = through(reply(one.clone()), || Tickets::default().what_are(eleven));
        assert!(asked.is_empty());
        assert_eq!(got.len(), 11);
        assert!(got
            .iter()
            .all(|(_, answer)| answer.as_ref().is_err_and(invalid)));
        let (got, asked) = through(reply(one.clone()), || {
            Tickets::default().what_are(vec!["7".to_string(), "x".to_string()])
        });
        assert!(asked.is_empty());
        assert_eq!(got.len(), 2);
        assert!(got
            .iter()
            .all(|(_, answer)| answer.as_ref().is_err_and(invalid)));
        let (got, asked) = through(reply(one), || Tickets::default().what_are(Vec::new()));
        assert!(asked.is_empty());
        assert!(got.is_empty());
    }

    /// The what read asks the one persisted question: the body names
    /// `Items` and gives no variable, and the host fills it as it fills
    /// the changes by number: alias k the k-th number beside `usek` true,
    /// every alias past them `0` beside false. The factory host checks
    /// the request it sends and never the numbers an answer holds, so the
    /// fill is held here, and the operation each read asks is the one
    /// the registration names.
    #[test]
    fn the_items_read_asks_the_items_document_of_the_numbers_in_flight() {
        let filled = super::recorded_transport::host_body(
            "acme",
            "widget",
            "Items",
            &by_number_words(&["21", "22"]),
        );
        let mut want = serde_json::json!({ "owner": "acme", "name": "widget" });
        for k in 0..ALIASES {
            let (n, used) = [(21, true), (22, true)]
                .get(k)
                .copied()
                .unwrap_or((0, false));
            want[format!("n{k}")] = n.into();
            want[format!("use{k}")] = used.into();
        }
        assert_eq!(filled["variables"], want);
        let issue = |n: u64| format!(r#"{{"__typename":"Issue","number":{n}}}"#);
        let both = aliased_answer(&[("s0", issue(21)), ("s1", issue(22))], "null");
        let (got, asked) = through(vec![answered(200, &[], &both)], || {
            Tickets::default().what_are(vec!["21".to_string(), "22".to_string()])
        });
        assert_eq!(asked.len(), 1);
        assert_eq!(operation_of(&asked[0]), "Items");
        assert!(got.iter().all(|(_, answer)| answer.is_ok()));
        let one = aliased_answer(&[("s0", issue(21))], "null");
        let (got, asked) = through(vec![answered(200, &[], &one)], || {
            Tickets::default().what_is("21".to_string())
        });
        assert_eq!(asked.len(), 1);
        assert_eq!(operation_of(&asked[0]), "Items");
        assert!(got.is_ok());
    }

    /// The together read answers each number as `body-edits-of` does: a
    /// history longer than the bound, and one that does not read whole,
    /// are that number's own `Unread`, for the alias names the one number
    /// they fail for, and the rest answer. Only what the site names no one
    /// number for fails the read: a failed request (a status 404 or 410
    /// among them, `NotFound`), a project the site holds not (`NotFound`),
    /// an error that is no NOT_FOUND of an alias, an answer that leaves an
    /// asked number out.
    /// That failure is recorded once on the handle's tally; a number's own
    /// word is the value's and records no row.
    #[test]
    fn the_together_read_fails_only_where_no_one_number_is_named() {
        let text = |bytes: &[u8]| String::from_utf8(bytes.to_vec()).expect("utf-8");
        let seven = text(include_bytes!("../tests/recorded/edits/site/issue-7.json"));
        let eight = text(include_bytes!("../tests/recorded/edits/site/issue-8.json"));
        let off = text(include_bytes!(
            "../tests/recorded/edits/count-off/issue-7.json"
        ));
        let reply = |body: Vec<u8>| vec![answered(200, &[], &body)];
        let cut = word(&crate::bindings::outcome_to_world(Outcome::Unread(
            Unread::Cut,
        )));
        // A history past the bound is that number's Cut alone.
        let handle = Blueprints::default();
        let (got, _) = through(
            reply(aliased_answer(
                &[("s0", eight.clone()), ("s1", seven.clone())],
                "null",
            )),
            || handle.body_edits_together(vec!["8".to_string(), "7".to_string()], 1),
        );
        let got = got.expect("the read answers");
        assert_eq!(
            batch_words(&got),
            ["\"8\" ok".to_string(), format!("\"7\" {cut}")]
        );
        assert!(Blueprints::take_reports(&handle).is_empty());
        // A history that does not read whole is that number's alone.
        let (got, _) = through(
            reply(aliased_answer(
                &[("s0", seven.clone()), ("s1", off)],
                "null",
            )),
            || {
                Blueprints::default()
                    .body_edits_together(vec!["7".to_string(), "7".to_string()], 10)
            },
        );
        let got = got.expect("the read answers");
        assert_eq!(got.len(), 2);
        assert!(got[0].1.is_ok());
        assert!(matches!(got[1].1, Err(wit_site::Outcome::Unread(_))));
        // What names no one number fails the read, recorded once.
        let failing = [
            answered(
                200,
                &[],
                &aliased_answer(
                    &[("s0", seven.clone()), ("s1", "null".to_string())],
                    r#"[{"type":"FORBIDDEN","path":["repository","s1"]}]"#,
                ),
            ),
            answered(200, &[], &aliased_answer(&[("s0", seven.clone())], "null")),
            answered(503, &[], b""),
            answered(404, &[], b""),
            answered(410, &[], b""),
            answered(
                200,
                &[],
                br#"{"data":{"repository":null},"errors":[{"type":"NOT_FOUND","path":["repository"]}]}"#,
            ),
        ];
        for reply in failing {
            let handle = Blueprints::default();
            let (got, _) = through(vec![reply], || {
                handle.body_edits_together(vec!["7".to_string(), "8".to_string()], 10)
            });
            let failed = got.expect_err("the read fails");
            let rows = Blueprints::take_reports(&handle);
            assert_eq!(rows.len(), 1, "{rows:?}");
            assert_eq!(word(&rows[0].outcome), word(&failed));
        }
        let (got, _) = through(
            reply(aliased_answer(
                &[("s0", seven.clone()), ("s1", seven)],
                "null",
            )),
            || {
                Blueprints::default()
                    .body_edits_together(vec!["7".to_string(), "7".to_string()], 10)
            },
        );
        let got = got.expect("together");
        assert_eq!(got.len(), 2);
        assert!(got
            .iter()
            .all(|(_, e)| e.as_ref().is_ok_and(|e| e.len() == 3)));
    }

    /// The ticket's number is the caller's word in the notes route's
    /// template: it must keep the mapping's `number` rule (a decimal of at
    /// most ten digits) or the read answers `Refused(Invalid)` through its
    /// handle and asks no host, so no separator, query word or empty word
    /// ever reaches the template.
    #[test]
    fn a_notes_number_that_is_no_number_is_refused_before_any_request() {
        for number in [
            "1/../../../../user",
            "",
            "12345678901",
            "1?per_page=1",
            "-1",
            "%2e%2e",
        ] {
            let key = wit_site::TicketKey::Number(number.to_string());
            let (got, asked) = through(vec![answered(200, &[], TWO_COMMENTS)], || {
                Tickets::default().notes(key, wit_site::Window::Whole(10))
            });
            assert!(invalid(&got.expect_err("refused")), "{number:?}");
            assert!(asked.is_empty(), "{number:?} asked the host");
        }
    }

    /// The reads the corpus holds no whole document for answer the ports'
    /// `Refused(Unsupported)` through their handles and ask no host: the
    /// checks at a commit (the one checks document asks a ref by name and
    /// a check name it requires) and the recent tags (the tags document
    /// lists refs by name, not by time).
    #[test]
    fn the_reads_of_no_whole_document_refuse_before_any_request() {
        let ok = || answered(200, &[], b"{}");
        let (got, asked) = through(vec![ok()], || {
            CodeHost::default().checks("3f2a9c1e3f2a9c1e3f2a9c1e3f2a9c1e3f2a9c1e".to_string(), None)
        });
        refused(&got.expect_err("refused"));
        assert!(asked.is_empty(), "checks asked the host");
        let (got, asked) = through(vec![ok()], || CodeHost::default().recent_tags(5));
        refused(&got.expect_err("refused"));
        assert!(asked.is_empty(), "recent-tags asked the host");
    }

    /// The search document selects no repository of a hit, so a hit's
    /// parent cannot be told here or elsewhere: the recent and search
    /// reads refuse, `Refused(Unsupported)`, any answer in which a hit
    /// names a parent, rather than name a parent of this project as one
    /// of another. A hit with no parent answers.
    #[test]
    fn a_search_hit_with_a_parent_is_refused() {
        let parent =
            r#"{"number":20,"repository":{"databaseId":7101,"nameWithOwner":"acme/widget"}}"#;
        let with = || answered(200, &[], &search_answer(parent));
        let (got, asked) = through(vec![with()], || Tickets::default().recent(any_filter(), 10));
        refused(&got.expect_err("refused"));
        assert_eq!(asked.len(), 1);
        let (got, _) = through(vec![with()], || {
            Tickets::default().search("importer".to_string(), wit_site::Within::Titles, None, 10)
        });
        refused(&got.expect_err("refused"));
        let without = || answered(200, &[], &search_answer("null"));
        let (got, _) = through(vec![without()], || {
            Tickets::default().recent(any_filter(), 10)
        });
        assert_eq!(got.expect("the hit").items.len(), 1);
        let (got, _) = through(vec![without()], || {
            Tickets::default().search("importer".to_string(), wit_site::Within::Titles, None, 10)
        });
        assert_eq!(got.expect("the hit").items.len(), 1);
    }

    /// The three reads of a comment's history ask the site by the
    /// comment's global id, which names no repository: the answer could
    /// be a comment of any repository the credential reads. Until the
    /// factory's document selects the comment's repository, each answers
    /// the ports' `Refused(Unsupported)` through its handle and asks no
    /// host; the batch answers each asked id so, one answer per id.
    #[test]
    fn the_comment_history_reads_refuse_before_any_request() {
        let body = br#"{"data":{"repository":{"id":"R_kgDOV9AT5Q"},"nodes":[]}}"#;
        let ok = || answered(200, &[], body);
        let (got, asked) = through(vec![ok()], || {
            Tickets::default().note_edits("IC_kwDOV9AT5c8AAAABrNMQ6A".to_string(), 10)
        });
        refused(&got.expect_err("refused"));
        assert!(asked.is_empty(), "note-edits asked the host");
        let (got, asked) = through(vec![ok()], || {
            Blueprints::default().comment_edits("IC_kwDOV9AT5c8AAAABrNMQ6A".to_string(), 10)
        });
        refused(&got.expect_err("refused"));
        assert!(asked.is_empty(), "comment-edits asked the host");
        let ids = vec!["IC_a".to_string(), "IC_b".to_string()];
        let (got, asked) = through(vec![ok()], || {
            Blueprints::default().comment_edits_of(ids.clone(), 10)
        });
        assert!(asked.is_empty(), "comment-edits-of asked the host");
        assert_eq!(got.len(), 2, "one answer per asked id");
        for ((id, answer), want) in got.iter().zip(&ids) {
            assert_eq!(id, want);
            refused(answer.as_ref().expect_err("refused"));
        }
    }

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

    /// The operations that answer through the shell are exactly the
    /// served reads of the mapping, and the registration word counts
    /// them: an operation joins `readable` and raises `SERVED` together,
    /// never one without the other.
    #[test]
    fn the_served_reads_are_registered_together_with_the_count() {
        let want: BTreeSet<String> = SERVED_READS
            .iter()
            .map(|read| read.operation.to_string())
            .collect();
        assert_eq!(*readable(), want);
        assert_eq!(
            SERVED.load(std::sync::atomic::Ordering::SeqCst),
            readable().len(),
            "the count and the set disagree"
        );
    }

    /// The served reads, whole: the two rest reads, the viewer read,
    /// the persisted code host reads, the ticket realm's reads, the
    /// blueprint realm's edits and the board's files, each named beside the
    /// port and method it answers and the operation of the mapping it
    /// calls. A read joins [`SERVED_READS`] only when the component
    /// answers it whole: its method gives the call (a persisted read
    /// gives no word, the host fills every variable of a persisted
    /// operation), the mapping names its route, its document stands in
    /// the corpus, and a typed reader reads its answer into the ports'
    /// value. This law is the list the registration must match.
    #[test]
    fn the_served_reads_are_the_reads_the_component_answers() {
        let want: Vec<(&str, &str, &str)> = vec![
            ("tickets", "notes", "tickets.notes"),
            ("code_host", "releases", "code_host.releases"),
            ("identity", "me", "Viewer"),
            ("code_host", "branch", "Branch"),
            ("code_host", "resolve-tag", "OneTag"),
            ("code_host", "tags", "Tags"),
            ("code_host", "branch-checks", "BranchChecks"),
            // The ticket realm: the history, the edits, the links, the
            // lists, the vocabulary, the search and the closers.
            ("tickets", "history", "IssueEvents"),
            ("tickets", "blockers", "IssueBlockers"),
            ("tickets", "parts", "IssueParts"),
            ("tickets", "recent", "SearchIssues"),
            ("tickets", "search", "SearchIssues"),
            ("tickets", "closed-since", "ClosedSince"),
            ("tickets", "kinds", "IssueTypes"),
            ("tickets", "marks", "LabelsWithIds"),
            ("tickets", "list", "IssueList"),
            ("tickets", "count", "SearchCount"),
            ("tickets", "several-with-closers", "IssuesWithClosers"),
            ("tickets", "several", "IssuesWithClosers"),
            // What a number names, and what each of several numbers
            // names, the one aliased question of the shared number space.
            ("tickets", "what-is", "Items"),
            ("tickets", "what-are", "Items"),
            // The blueprint realm: its edits, beside the tickets' notes.
            ("blueprints", "search", "SearchIssues"),
            ("blueprints", "body-edits", "BodiesHistory"),
            ("blueprints", "body-edits-of", "BodiesHistory"),
            ("blueprints", "body-edits-together", "BodiesHistory"),
            // The board's files, which the code host answers.
            ("code_host", "changed-files", "BoardMoreFiles"),
            // The board realm: the queue page, the aliased blockers and
            // the open changes.
            ("board", "open-work", "OpenWork"),
            ("board", "as-blockers", "ItemsWithState"),
            ("board", "open-changes", "BoardPulls"),
            ("board", "open-changes-files", "BoardPullsFiles"),
            // The code host realm: the changes page on the document of
            // its filter, and the change's timeline.
            ("code_host", "changes", "PullsList"),
            ("code_host", "changes-viewer", "PullsListViewer"),
            ("code_host", "changes-numbers", "PullsByNumber"),
            ("code_host", "changes-numbers-viewer", "PullsByNumberViewer"),
            ("code_host", "activity", "PullEvents"),
            // The changes with their bodies.
            ("code_host", "changes-bodies", "PullsListBodies"),
            (
                "code_host",
                "changes-viewer-bodies",
                "PullsListViewerBodies",
            ),
            ("code_host", "changes-numbers-bodies", "PullsByNumberBodies"),
            (
                "code_host",
                "changes-numbers-viewer-bodies",
                "PullsByNumberViewerBodies",
            ),
            // The reads of one repository and one issue over rest.
            ("code_host", "facts", "repos.get"),
            ("code_host", "remote", "repos.get"),
            ("blueprints", "blueprint", "issues.get"),
            ("blueprints", "blueprint-edit", "BodyEdit"),
            ("blueprints", "blueprint-notes", "tickets.notes"),
            ("blueprints", "comments", "issues.get"),
            ("tickets", "ticket", "issues.get"),
            ("tickets", "ticket-beside", "IssueFirst"),
            ("blueprints", "comments-by-id", "comments.get"),
            ("tickets", "ticket-seen", "repos.get"),
            // The targets, and the change whole and its three lists.
            ("tickets", "targets", "tickets.targets"),
            ("code_host", "change", "pulls.get"),
            ("code_host", "change-comments", "tickets.notes"),
            ("code_host", "change-files", "BoardMoreFiles"),
            ("code_host", "change-reviews", "pulls.reviews"),
            ("code_host", "change-notes", "pulls.review_comments"),
            ("code_host", "change-edits", "ChangeEdits"),
            ("code_host", "reviews", "pulls.reviews"),
            ("code_host", "review-comments", "pulls.review_comments"),
            ("code_host", "conversation", "tickets.notes"),
            // The releases singles, the file and the tarball the sinks
            // answer, and the board's work item under the board's name.
            ("code_host", "release", "code_host.release"),
            ("code_host", "latest-release", "code_host.latest_release"),
            ("code_host", "latest-release-seen", "repos.get"),
            ("code_host", "recent-releases", "code_host.recent_releases"),
            ("code_host", "download", "code_host.release"),
            ("code_host", "download-file", "code_host.release_file"),
            ("code_host", "archive", "code_host.source_archive"),
            ("board", "work-item", "issues.get"),
            ("board", "work-item-beside", "IssueFirst"),
            ("board", "work-item-edit", "BodyEdit"),
            ("board", "work-item-seen", "repos.get"),
        ];
        let got: Vec<(&str, &str, &str)> = SERVED_READS
            .iter()
            .map(|read| (read.port, read.method, read.operation))
            .collect();
        assert_eq!(got, want);
    }

    /// The gates open for each served read: the mapping names its route,
    /// something is served, and it is readable, so the funnel asks the
    /// shell for it rather than refusing. A served read that is not
    /// named `port.method` is a graphql read: its document must stand in
    /// the persisted corpus, or it is not served at all.
    #[test]
    fn the_served_reads_open_the_gates() {
        let m = mapping().expect("the committed mapping");
        for read in SERVED_READS {
            assert!(
                matches!(serving(read.port, read.method), Serving::Ask { .. }),
                "{}.{} is a served read and must ask, not refuse",
                read.port,
                read.method
            );
            assert!(
                m.route(read.operation).is_some(),
                "no route for {}",
                read.operation
            );
            if !read.operation.contains('.') {
                assert!(
                    crate::corpus::document(read.operation).is_some(),
                    "{} is served without a persisted document",
                    read.operation
                );
            }
        }
    }

    /// A graphql operation the corpus does not hold reaches no host: the
    /// funnel reads its unbuildable call as its invalid input, fail
    /// closed, before any request (the route-level law is
    /// `tests/operations_laws.rs`).
    #[test]
    fn an_operation_with_no_document_refuses_before_any_request() {
        let m = routes::Mapping {
            mapping: routes::MAPPING,
            origins: vec![routes::Origin {
                id: "api".to_string(),
                host: String::new(),
                credential: "factory".to_string(),
            }],
            routes: vec![routes::Route {
                operation: "Ghost".to_string(),
                kind: routes::Kind::Graphql,
                method: Some("POST".to_string()),
                path: Some("/graphql".to_string()),
                origin: "api".to_string(),
                keys: Vec::new(),
                pools: vec!["calls".to_string()],
                credential: "factory".to_string(),
                accept: None,
                expect_size: None,
                limit: None,
                when: None,
                variables: Vec::new(),
            }],
            methods: Default::default(),
        };
        let mut host = fake(status(200));
        let got = ask(&mut host, &m, "Ghost", &no_words());
        assert!(host.asked.is_empty(), "a ghost operation asked the host");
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

    /// An operation the component does not register answers as the trait
    /// says, the ports' `Refused(Unsupported)`, whether or not the
    /// mapping happens to hold its route: fail closed, never fail open.
    #[test]
    fn an_unregistered_operation_refuses() {
        // Reads of a realm that opens but whose route the mapping
        // does not hold, so no word can be given for them:
        refused(&answer("code_host", "compare"));
        refused(&answer("tickets", "members"));
        // Routes the mapping holds that this round does not register:
        // the attachments' sinks ride an origin of their own, and the
        // writes wait for their realm to open at all.
        refused(&answer("code_host", "release_download"));
        refused(&answer("labels", "create"));
        refused(&answer("labels", "update"));
    }

    /// Each served read carries the caller's own words to the funnel:
    /// the number of the ticket and the page size of the window for
    /// the notes read, the size of the list for the releases read, and
    /// nothing else. A ticket named by a key and not a number gives no
    /// word for the route's `number`: no host is asked and the answer
    /// is the ports' invalid input, fail closed.
    #[test]
    fn the_served_reads_carry_their_words() {
        let m = mapping().expect("the committed mapping");
        let key = wit_site::TicketKey::Number("12".to_string());
        let window = wit_site::Window::Whole(100);
        let mut host = fake(status(200));
        let _ = ask(&mut host, m, "tickets.notes", &notes_words(&key, &window));
        assert_eq!(host.asked.len(), 1);
        let asked = &host.asked[0];
        assert_eq!(asked.origin, "api");
        assert_eq!(asked.method, "GET");
        assert_eq!(asked.path, "/repos/{owner}/{repo}/issues/{number}/comments");
        assert_eq!(asked.args, vec![("number".to_string(), "12".to_string())]);
        assert_eq!(
            asked.query,
            vec![
                ("per_page".to_string(), "100".to_string()),
                ("page".to_string(), "1".to_string()),
            ]
        );
        assert!(asked.headers.is_empty());
        assert!(asked.body.is_none());

        // The whole window rides the same keys, the first page with it,
        // and no page asks more than the page size GitHub answers.
        let mut host = fake(status(200));
        let _ = ask(
            &mut host,
            m,
            "tickets.notes",
            &notes_words(&key, &wit_site::Window::Whole(50)),
        );
        assert_eq!(
            host.asked[0].query,
            vec![
                ("per_page".to_string(), "50".to_string()),
                ("page".to_string(), "1".to_string()),
            ]
        );
        let mut host = fake(status(200));
        let _ = ask(
            &mut host,
            m,
            "tickets.notes",
            &notes_words(&key, &wit_site::Window::Whole(u32::MAX)),
        );
        assert_eq!(
            host.asked[0].query,
            vec![
                ("per_page".to_string(), "100".to_string()),
                ("page".to_string(), "1".to_string()),
            ]
        );
        let mut host = fake(status(200));
        let _ = ask(&mut host, m, "code_host.releases", &releases_words(100));
        let asked = &host.asked[0];
        assert_eq!(asked.origin, "api");
        assert_eq!(asked.method, "GET");
        assert_eq!(asked.path, "/repos/{owner}/{repo}/releases");
        assert!(asked.args.is_empty());
        assert_eq!(
            asked.query,
            vec![
                ("per_page".to_string(), "100".to_string()),
                ("page".to_string(), "1".to_string()),
            ]
        );
        let mut host = fake(status(200));
        let _ = ask(
            &mut host,
            m,
            "code_host.releases",
            &releases_words(u32::MAX),
        );
        assert_eq!(
            host.asked[0].query,
            vec![
                ("per_page".to_string(), "100".to_string()),
                ("page".to_string(), "1".to_string()),
            ]
        );

        // A keyed ticket has no number for the route: the words build
        // nothing, no host is asked, and the answer is invalid.
        let mut host = fake(status(200));
        let got = ask(
            &mut host,
            m,
            "tickets.notes",
            &notes_words(
                &wit_site::TicketKey::Key("somewhere/else".to_string()),
                &window,
            ),
        );
        assert!(host.asked.is_empty(), "a request left on no number");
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

    /// A served read whose answer the tables cannot decode fails closed
    /// and is never answered as data: a 2xx body the core cannot read
    /// comes back as the ports' unread word, a failure status as its
    /// named outcome, and neither ever as a value made up here.
    #[test]
    fn a_served_read_that_cannot_be_decoded_fails_closed() {
        let m = mapping().expect("the committed mapping");
        let handle = Tickets::default();
        let got = handle.answered_by(
            &mut fake(answered(200, &[], b"no answer of the port")),
            m,
            "tickets.notes",
            &notes_call(),
        );
        assert!(
            matches!(got, wit_site::Outcome::Unread(_)),
            "an undecodable 2xx must read as unread, never as data: {got:?}"
        );
        let got = handle.answered_by(&mut fake(status(404)), m, "tickets.notes", &notes_call());
        assert!(
            matches!(got, wit_site::Outcome::NotFound),
            "a missing item reads as its named outcome: {got:?}"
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
        refused(&answer("identity", "standing"));
        refused(&answer("code_host", "compare"));
    }

    /// The served comment edit through the export, the switch on: a
    /// handle of any actor but ours is `Forbidden` with no request, and
    /// the call is one count of the handle's one row on its tally; the
    /// switch off, it is `Refused(Unsupported)` with no request.
    #[test]
    fn a_served_comment_edit_through_another_handle_is_forbidden_unasked() {
        let handle = BlueprintWrites {
            reports: RefCell::default(),
            by: Some(wit_site::Actor::Given("someone".to_string())),
            caller: None,
        };
        let created = Ok(Answer {
            status: 201,
            headers: Vec::new(),
            body: b"{}".to_vec(),
        });
        let (got, asked) = through(vec![created], || {
            handle.edit_comment(
                "9".to_string(),
                "body".to_string(),
                wit_site::MarkerEdit {
                    set: Vec::new(),
                    drop: Vec::new(),
                },
                "r1".to_string(),
            )
        });
        let got = got.expect_err("refused");
        match writes_blueprints::EDIT_COMMENT_SERVED {
            true => assert!(matches!(got, wit_site::Outcome::Forbidden), "{got:?}"),
            false => refused(&got),
        }
        assert!(asked.is_empty(), "{asked:?}");
        let rows = handle.take_reports();
        assert_eq!(rows.len(), 1, "{rows:?}");
        assert_eq!(rows[0].calls, 1);
    }

    /// The write cap of the methods map runs: the export gives each write
    /// method's writer the most writes its entry names, and a stub realm
    /// that would send a second write under an entry of `writes: 1`
    /// (`ticket-writes.close`) is `Refused(Unsupported)` before the second
    /// request; under an entry of `writes: 2`
    /// (`ticket-writes.ensure_mark`) both are sent; under a name the map
    /// does not hold, none is.
    #[test]
    fn a_write_past_its_methods_count_is_refused_before_it_is_sent() {
        let m = mapping().expect("the committed mapping");
        let handle = TicketWrites {
            reports: RefCell::default(),
            by: None,
            caller: None,
        };
        let close = crate::writes_rest::Write {
            operation: "issues.update",
            arguments: vec![("no".to_string(), "7".to_string())],
            body: Some(vec![("state", crate::writes_rest::Field::Word("closed"))]),
            trigger: None,
            taken: None,
        };
        let twice = |w: &mut Writer<'_, Fake>| {
            w.send(&close, |_, _, _| Ok(()))?;
            w.send(&close, |_, _, _| Ok(()))
        };
        for (method, sent, answered) in [
            ("ticket-writes.close", 1, false),
            ("ticket-writes.ensure_mark", 2, true),
            ("ticket-writes.no-such-method", 0, false),
        ] {
            let mut host = fake(status(200));
            let got = handle.wrote_by(&mut host, Some(m), method, vec!["7".to_string()], twice);
            assert_eq!(got.is_ok(), answered, "{method}: {got:?}");
            if let Err(outcome) = &got {
                refused(outcome);
            }
            assert_eq!(host.asked.len(), sent, "{method}");
        }
    }

    /// The comment edit is not served in this release
    /// (tehas-app/tehas-plugin-github#57): through a handle of `ours`,
    /// the one handle the built path would edit through, the export
    /// answers `Refused(Unsupported)` with no request, though the fake
    /// host would answer the comment's read, and the call is one count
    /// of the handle's one row on its tally.
    #[test]
    fn the_comment_edit_through_ours_is_refused_unsupported_unasked() {
        let handle = BlueprintWrites {
            reports: RefCell::default(),
            by: Some(wit_site::Actor::Ours(
                crate::bindings::tehas::adapter::outcome::Scope::Full,
            )),
            caller: None,
        };
        let comment = Ok(Answer {
            status: 200,
            headers: Vec::new(),
            body: br#"{"id": 9, "body": "body", "user": {"id": 1, "type": "Bot"}}"#.to_vec(),
        });
        let (got, asked) = through(vec![comment], || {
            handle.edit_comment(
                "9".to_string(),
                "body".to_string(),
                wit_site::MarkerEdit {
                    set: Vec::new(),
                    drop: Vec::new(),
                },
                "r1".to_string(),
            )
        });
        refused(&got.expect_err("refused"));
        assert!(asked.is_empty(), "{asked:?}");
        let rows = handle.take_reports();
        assert_eq!(rows.len(), 1, "{rows:?}");
        assert_eq!(rows[0].calls, 1);
    }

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
        let by = || Some(wit_site::Actor::Given("someone".to_string()));
        let key = || wit_site::TicketKey::Number("7".to_string());
        let mark = || wit_site::Mark::Project("needs-work".to_string());
        let text = || world::Body::Text("text".to_string());
        let edit = || wit_site::MarkerEdit {
            set: Vec::new(),
            drop: Vec::new(),
        };
        let sum = || wit_site::Sum {
            sha256: "0".repeat(64),
            len: "1".to_string(),
        };
        let change = move || wit_site::NewChange {
            head: "topic".to_string(),
            base: "main".to_string(),
            title: "title".to_string(),
            body: text(),
            draft: false,
            closes: vec!["3".to_string()],
        };
        let commit = || "a".repeat(40);
        let created = || {
            Ok(Answer {
                status: 201,
                headers: Vec::new(),
                body: b"{}".to_vec(),
            })
        };
        type Asks<H> = Box<dyn Fn(&H) -> Option<wit_site::Outcome>>;
        type Call<H> = (&'static str, Asks<H>);
        fn held<H, V>(f: impl Fn(&H) -> Result<V, wit_site::Outcome> + 'static) -> Asks<H> {
            Box::new(move |h| f(h).err())
        }
        fn law<H: Handle>(
            handle: &H,
            calls: Vec<Call<H>>,
            take: impl Fn(&H) -> Vec<wit_site::Report>,
            created: impl Fn() -> Result<Answer, Error>,
        ) {
            for (name, call) in &calls {
                let (got, asked) = through(vec![created()], || call(handle));
                let got = got.expect("an answer that is refused");
                refused(&got);
                assert!(asked.is_empty(), "{name} asked the host: {asked:?}");
            }
            let rows = take(handle);
            assert_eq!(rows.len(), 1, "{rows:?}");
            assert_eq!(rows[0].port, world::PortName::Unknown);
            refused(&rows[0].outcome);
            assert_eq!(rows[0].calls as usize, calls.len(), "{rows:?}");
        }

        let tickets = TicketWrites {
            reports: RefCell::default(),
            by: by(),
            caller: None,
        };
        let ticket_calls: Vec<Call<TicketWrites>> = vec![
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

        let blueprints = BlueprintWrites {
            reports: RefCell::default(),
            by: by(),
            caller: None,
        };
        let mut blueprint_calls: Vec<Call<BlueprintWrites>> = vec![(
            "close",
            held(|h: &BlueprintWrites| h.close("3".to_string(), true)),
        )];
        // The comment edit is held here only while its switch is off;
        // served, a handle of any actor but ours is `Forbidden` (the law
        // `a_served_comment_edit_through_another_handle_is_forbidden_unasked`).
        if !writes_blueprints::EDIT_COMMENT_SERVED {
            blueprint_calls.push((
                "edit-comment",
                held(move |h: &BlueprintWrites| {
                    h.edit_comment(
                        "9".to_string(),
                        "body".to_string(),
                        edit(),
                        "r1".to_string(),
                    )
                }),
            ));
        }
        law(
            &blueprints,
            blueprint_calls,
            BlueprintWrites::take_reports,
            created,
        );

        let code_host = CodeHostWrites {
            reports: RefCell::default(),
            by: by(),
            caller: None,
        };
        let code_host_calls: Vec<Call<CodeHostWrites>> = vec![
            (
                "edit-change",
                held(move |h: &CodeHostWrites| {
                    h.edit_change("4".to_string(), Some("title".to_string()), None, edit())
                }),
            ),
            (
                "close-change",
                held(|h: &CodeHostWrites| h.close_change("4".to_string())),
            ),
            (
                "merge",
                held(move |h: &CodeHostWrites| {
                    h.merge("4".to_string(), commit(), wit_site::MergeHow::Squash)
                }),
            ),
            (
                "propose",
                Box::new(move |h: &CodeHostWrites| {
                    let stopped = h
                        .propose(wit_site::Proposal {
                            base: commit(),
                            branch: "topic".to_string(),
                            files: vec![("a.txt".to_string(), sum())],
                            message: "message".to_string(),
                            change: change(),
                            takeover: world::Takeover::Never,
                        })
                        .err()?;
                    assert!(stopped.done.is_empty());
                    stopped.stopped.map(|(_, outcome)| outcome)
                }),
            ),
            (
                "tag",
                held(move |h: &CodeHostWrites| h.tag("v1".to_string(), commit())),
            ),
            (
                "set-status",
                held(move |h: &CodeHostWrites| {
                    h.set_status(
                        commit(),
                        wit_site::Status {
                            name: "check".to_string(),
                            state: world::StatusState::Passed,
                            about: "about".to_string(),
                            link: None,
                        },
                    )
                }),
            ),
            (
                "new-release",
                held(move |h: &CodeHostWrites| {
                    h.new_release(wit_site::NewRelease {
                        tag: "v1".to_string(),
                        title: "title".to_string(),
                        notes: text(),
                        draft: false,
                        prerelease: false,
                    })
                }),
            ),
            (
                "upload",
                held(move |h: &CodeHostWrites| {
                    h.upload("1".to_string(), "a.txt".to_string(), sum())
                }),
            ),
            (
                "publish-release",
                held(|h: &CodeHostWrites| h.publish_release("1".to_string())),
            ),
        ];
        law(
            &code_host,
            code_host_calls,
            CodeHostWrites::take_reports,
            created,
        );
    }

    /// The reads with no reader and no route answer the ports'
    /// `Refused(Unsupported)`, recorded, with nothing asked: the changes
    /// and their comments a cursor resumes after, the tickets closed
    /// since a time and a target's tickets, whose lists read no blocker,
    /// part or mention beside them.
    #[test]
    fn the_reads_without_a_reader_refuse() {
        let code = CodeHost::default();
        refused(
            &code
                .delta(None, 5)
                .expect_err("no document answers the changes a cursor resumes after"),
        );
        let board = Board::default();
        refused(
            &board
                .closed_work(board_ask(any_filter()), 0, 5)
                .expect_err("no document answers the closed queue whole"),
        );
        refused(
            &board
                .target_work(board_ask(any_filter()), "3".to_string(), 5)
                .expect_err("no document answers a target's queue whole"),
        );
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
            let writes = TicketWrites::default();
            let (applied, posted) = writes.apply(wit_site::TicketKey::Number(String::new()), given);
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
        let _ = send(&mut host, &request, Pool::Calls);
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

    /// An answer of one host word, with the headers and body it carries.
    fn answered(status: u16, headers: &[(&str, &str)], body: &[u8]) -> Result<Answer, Error> {
        Ok(Answer {
            status,
            headers: headers
                .iter()
                .map(|(k, v)| (k.to_string(), v.to_string()))
                .collect(),
            body: body.to_vec(),
        })
    }

    /// Every status reads through the one table into the ports' named
    /// outcome: the signed-out credential, the denial, the missing item,
    /// the server's own failure, and every other non-2xx failing closed
    /// as an unread answer. A 2xx passes to the body arm, which reads as
    /// bytes the component cannot read until a reader is served
    /// (tehas-factory#3325); a failure status is never that arm.
    #[test]
    fn a_status_answer_decodes_to_its_named_outcome() {
        let m = mapping().expect("the committed mapping");
        let want =
            |outcome: tehas_ports::Outcome| word(&crate::bindings::outcome_to_world(outcome));
        let server = || {
            want(tehas_ports::Outcome::Unavailable {
                why: tehas_ports::Passing::Server,
                sent: tehas_ports::Sent::Maybe,
            })
        };
        let cases = [
            (401, want(tehas_ports::Outcome::SignedOut)),
            (403, want(tehas_ports::Outcome::Forbidden)),
            (404, want(tehas_ports::Outcome::NotFound)),
            (410, want(tehas_ports::Outcome::NotFound)),
            (500, server()),
            (503, server()),
            (304, want(tehas_ports::Outcome::Unread(Unread::Malformed))),
            (422, want(tehas_ports::Outcome::Unread(Unread::Malformed))),
            (200, want(tehas_ports::Outcome::Unread(Unread::Malformed))),
        ];
        for (code, want) in cases {
            let got = ask(&mut fake(status(code)), m, "tickets.notes", &notes_call());
            assert_eq!(word(&got), want, "{code}");
        }
    }

    /// A limit reads as the pool spent until the reset GitHub itself
    /// gave, uncapped: 429, and a 403 whose headers say no budget left or
    /// whose body says GitHub's limit words, each with a readable reset.
    /// The pool is the route's first pool, and the time is the header's
    /// own, in GitHub's words.
    #[test]
    fn a_rate_limit_is_spent_until_the_reset_github_gave() {
        let m = mapping().expect("the committed mapping");
        let want = word(&crate::bindings::outcome_to_world(
            tehas_ports::Outcome::Spent {
                pool: tehas_ports::Pool::Calls,
                until: tehas_ports::At::new(12345),
            },
        ));
        let cases = [
            (
                429u16,
                &[
                    ("x-ratelimit-remaining", "0"),
                    ("x-ratelimit-reset", "12345"),
                ][..],
                &b"{}"[..],
            ),
            (
                403,
                &[
                    ("x-ratelimit-remaining", "0"),
                    ("x-ratelimit-reset", "12345"),
                ][..],
                &b"{}"[..],
            ),
            (
                403,
                &[("x-ratelimit-reset", "12345")][..],
                &b"API Rate Limit exceeded"[..],
            ),
            (429, &[("x-ratelimit-reset", "12345")][..], &b"{}"[..]),
        ];
        for (code, headers, body) in cases {
            let reply = answered(code, headers, body);
            let got = ask(&mut fake(reply), m, "tickets.notes", &notes_call());
            assert_eq!(word(&got), want, "{code} {headers:?}");
        }
    }

    /// A limit with no readable reset is a passing failure, never a
    /// guessed time: 429 with the rate-limit headers absent (the host's
    /// default answer carries none until tehas-factory#3345 grants the
    /// extra), and a reset that is not a decimal of digits.
    #[test]
    fn a_rate_limit_with_no_reset_is_a_passing_failure() {
        let m = mapping().expect("the committed mapping");
        let want = word(&crate::bindings::outcome_to_world(
            tehas_ports::Outcome::Unavailable {
                why: tehas_ports::Passing::Server,
                sent: tehas_ports::Sent::Maybe,
            },
        ));
        let cases = [
            (429u16, &[][..], &b"{}"[..]),
            (429, &[("x-ratelimit-remaining", "0")][..], &b"{}"[..]),
            (403, &[("x-ratelimit-remaining", "0")][..], &b"{}"[..]),
            (
                403,
                &[("x-ratelimit-reset", "not a time")][..],
                &b"secondary rate limit"[..],
            ),
            (429, &[("x-ratelimit-reset", "-5")][..], &b"{}"[..]),
            (429, &[("etag", "\"a\"")][..], &b"API RATE LIMIT"[..]),
        ];
        for (code, headers, body) in cases {
            let reply = answered(code, headers, body);
            let got = ask(&mut fake(reply), m, "tickets.notes", &notes_call());
            assert_eq!(word(&got), want, "{code} {headers:?}");
        }
    }

    /// A 403 that is no limit is the plain denial: no zero remaining, no
    /// limit words, no reset to read.
    #[test]
    fn a_403_that_is_no_limit_is_forbidden() {
        let m = mapping().expect("the committed mapping");
        let want = word(&crate::bindings::outcome_to_world(
            tehas_ports::Outcome::Forbidden,
        ));
        let cases = [
            (&[][..], &b"{}"[..]),
            (&[("x-ratelimit-remaining", "5")][..], &b"{}"[..]),
            (&[("etag", "\"a\"")][..], &b"no words of a limit here"[..]),
        ];
        for (headers, body) in cases {
            let reply = answered(403, headers, body);
            let got = ask(&mut fake(reply), m, "tickets.notes", &notes_call());
            assert_eq!(word(&got), want, "{headers:?}");
        }
    }

    /// An answer header is read whatever case the host let it through in:
    /// the rate-limit words spelled as the spec names them still find the
    /// reset and the zero.
    #[test]
    fn an_answer_header_is_read_whatever_its_case() {
        let m = mapping().expect("the committed mapping");
        let want = word(&crate::bindings::outcome_to_world(
            tehas_ports::Outcome::Spent {
                pool: tehas_ports::Pool::Calls,
                until: tehas_ports::At::new(12345),
            },
        ));
        let reply = answered(
            429,
            &[
                ("X-RateLimit-Remaining", "0"),
                ("X-RateLimit-Reset", "12345"),
            ],
            b"{}",
        );
        let got = ask(&mut fake(reply), m, "tickets.notes", &notes_call());
        assert_eq!(word(&got), want);
    }

    /// A failed call on a handle is counted once per outcome it met, and
    /// taken once: the first take reads one row per port and outcome,
    /// with the calls it met, and the second reads only what the calls
    /// met since. Every row comes through the one recorder production
    /// uses: the status and error rows through [`Handle::answered_by`]
    /// with a fake host, the refusal through a served method's answer.
    #[test]
    fn each_failed_call_is_counted_once_and_taken_once() {
        let m = mapping().expect("the committed mapping");
        let handle = Tickets::default();
        for _ in 0..3 {
            let _ = handle.answered_by(&mut fake(status(404)), m, "tickets.notes", &notes_call());
        }
        let _ = handle.answered_by(
            &mut fake(Err(Error::Cut)),
            m,
            "tickets.notes",
            &notes_call(),
        );
        // A method the mapping does not serve yet answers through the
        // funnel too, and its refusal is a met outcome.
        let _ = handle.members("the target".into(), 100);
        let rows = Tickets::take_reports(&handle);
        let got: Vec<(world::PortName, String, u32)> = rows
            .iter()
            .map(|row| (row.port, word(&row.outcome), row.calls))
            .collect();
        let name =
            |outcome: tehas_ports::Outcome| word(&crate::bindings::outcome_to_world(outcome));
        assert_eq!(
            got,
            vec![
                (
                    world::PortName::Tickets,
                    name(tehas_ports::Outcome::NotFound),
                    3,
                ),
                (
                    world::PortName::Tickets,
                    name(tehas_ports::Outcome::Unread(Unread::Cut)),
                    1,
                ),
                (
                    world::PortName::Tickets,
                    name(tehas_ports::Outcome::Refused(Refusal::Unsupported)),
                    1,
                ),
            ],
            "{got:?}"
        );
        assert!(
            Tickets::take_reports(&handle).is_empty(),
            "a second take read rows that were already taken"
        );

        // A write resource is none of the world's five ports: its row
        // names the one word the host holds as not known.
        let writes = TicketWrites::default();
        let _ = writes.mark(
            wit_site::TicketKey::Number(String::new()),
            wit_site::Mark::Unknown,
        );
        let rows = TicketWrites::take_reports(&writes);
        assert_eq!(rows.len(), 1, "{rows:?}");
        assert_eq!(rows[0].port, world::PortName::Unknown);
        assert_eq!(rows[0].calls, 1);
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

    /// A handle made now has met no call, so its reports are the empty
    /// list, and the three unwired web words answer as unwired, never as
    /// a refusal. The new ticket link is a web link, which the world's
    /// rule holds whole: the component knows no owner or name, so it
    /// answers a reserved link (`.invalid`, RFC 6761) that keeps the rule
    /// and opens nothing, whatever the title and text.
    #[test]
    fn reports_and_web_words_answer_as_unwired() {
        assert!(Tickets::take_reports(&Tickets::default()).is_empty());
        assert!(CodeHost::take_reports(&CodeHost::default()).is_empty());
        for (title, text) in [("", ""), ("A b", "c&d")] {
            let link =
                Tickets::new_ticket_link(&Tickets::default(), title.to_string(), text.to_string());
            assert!(tehas_ports::WebLink::new(&link).is_ok(), "{link:?}");
            assert_eq!(link, "https://adapter.invalid/");
        }
    }

    // ------------------------------------------- the instance's words
    //
    // The web words of the site build from the words the host names of
    // the one project this copy serves. Until the host names them, every
    // one of them answers as unwired: the empty word, no link, the
    // reserved new ticket link, no file named in a text, and no row in
    // the meter.

    /// The words the host names of the project this copy serves.
    fn name_the_instance() {
        <Site as wit_site::Guest>::configure_instance(wit_site::InstanceWords {
            owner: "acme".to_string(),
            name: "widget".to_string(),
        });
    }

    /// The ticket named by its number, as a body cites it.
    fn ticket_cite(number: &str) -> wit_site::Cite {
        wit_site::Cite::Ticket(world::RefTicketKey::Here(wit_site::TicketKey::Number(
            number.to_string(),
        )))
    }

    /// The ticket named by its key, as a body cites it.
    fn ticket_key_cite(key: &str) -> wit_site::Cite {
        wit_site::Cite::Ticket(world::RefTicketKey::Here(wit_site::TicketKey::Key(
            key.to_string(),
        )))
    }

    /// The ticket of another project, as a body cites it.
    fn ticket_elsewhere_cite(project: &str, item: &str) -> wit_site::Cite {
        wit_site::Cite::Ticket(world::RefTicketKey::Elsewhere(
            world::RefTicketKeyElsewhere {
                project: project.to_string(),
                item: item.to_string(),
            },
        ))
    }

    /// The blueprint named by its number, as a body cites it.
    fn blueprint_cite(number: &str) -> wit_site::Cite {
        wit_site::Cite::Blueprint(world::RefBlueprintNo::Here(number.to_string()))
    }

    /// The blueprint of another project, as a body cites it.
    fn blueprint_elsewhere_cite(project: &str, item: &str) -> wit_site::Cite {
        wit_site::Cite::Blueprint(world::RefBlueprintNo::Elsewhere(
            world::RefBlueprintNoElsewhere {
                project: project.to_string(),
                item: item.to_string(),
            },
        ))
    }

    /// The change named by its number, as a body cites it.
    fn change_cite(number: &str) -> wit_site::Cite {
        wit_site::Cite::Change(world::RefChangeNo::Here(number.to_string()))
    }

    /// The change of another project, as a body cites it.
    fn change_elsewhere_cite(project: &str, item: &str) -> wit_site::Cite {
        wit_site::Cite::Change(world::RefChangeNo::Elsewhere(world::RefChangeNoElsewhere {
            project: project.to_string(),
            item: item.to_string(),
        }))
    }

    /// The account, as a body cites it.
    fn account_cite(login: &str) -> wit_site::Cite {
        wit_site::Cite::Account(login.to_string())
    }

    /// What each of the three handles that cites answers to `what`.
    fn cited_by_each_handle(what: &wit_site::Cite) -> Vec<String> {
        vec![
            Tickets::cite(&Tickets::default(), what.clone()),
            CodeHost::cite(&CodeHost::default(), what.clone()),
            Blueprints::cite(&Blueprints::default(), what.clone()),
        ]
    }

    /// What each of the three handles that links answers to `what`.
    fn linked_by_each_handle(what: &wit_site::Cite) -> Vec<Option<String>> {
        vec![
            Tickets::link(&Tickets::default(), what.clone()),
            CodeHost::link(&CodeHost::default(), what.clone()),
            Blueprints::link(&Blueprints::default(), what.clone()),
        ]
    }

    /// Once the host has named the project, a cite is the word GitHub
    /// writes for the item: the number held by a sharp sign for an item
    /// of this project, the project before the sharp sign for an item of
    /// another, the at sign before an account, and the marker or the mark
    /// quoted as code. A mark that is no word cites as nothing, and so
    /// does a marker the table cannot write.
    #[test]
    fn naming_the_instance_makes_every_cite_answer_the_site_word() {
        name_the_instance();
        let cases = [
            (ticket_cite("42"), "#42"),
            (ticket_key_cite("TEH-11"), "#TEH-11"),
            (ticket_elsewhere_cite("other/thang", "9"), "other/thang#9"),
            (blueprint_cite("7"), "#7"),
            (
                blueprint_elsewhere_cite("other/thang", "5"),
                "other/thang#5",
            ),
            (change_cite("8"), "#8"),
            (change_elsewhere_cite("other/thang", "6"), "other/thang#6"),
            (account_cite("octo"), "@octo"),
        ];
        for (what, want) in cases {
            for got in cited_by_each_handle(&what) {
                assert_eq!(got, want, "{what:?}");
            }
        }
    }

    /// A cited marker is the one render's words quoted as code, and a
    /// cited mark is the word table's label quoted as code; a mark or a
    /// marker the table cannot write quotes nothing.
    #[test]
    fn a_cited_marker_and_mark_are_the_quoted_table_words() {
        name_the_instance();
        use crate::bindings::tehas::adapter::outcome::{Act, State};
        let cases = [
            (
                wit_site::Cite::Marker(wit_site::Marker::HoldCleared),
                "`<!-- tehas:hold-cleared -->`",
            ),
            (wit_site::Cite::Marker(wit_site::Marker::Unknown), ""),
            (
                wit_site::Cite::Mark(wit_site::Mark::Act(Act::Approve)),
                "`tehas:ready`",
            ),
            (
                wit_site::Cite::Mark(wit_site::Mark::State(State::NeedsPerson)),
                "`needs-human-attention`",
            ),
            (
                wit_site::Cite::Mark(wit_site::Mark::Project("area/ui".to_string())),
                "`area/ui`",
            ),
            (wit_site::Cite::Mark(wit_site::Mark::Act(Act::Unknown)), ""),
            (
                wit_site::Cite::Mark(wit_site::Mark::Project("bad*name".to_string())),
                "",
            ),
        ];
        for (what, want) in cases {
            for got in cited_by_each_handle(&what) {
                assert_eq!(got, want, "{what:?}");
            }
        }
    }

    /// Without the naming, every cite answers the empty word: the web
    /// words of the site come from the instance and are never guessed.
    #[test]
    fn every_cite_answers_unwired_until_the_instance_is_named() {
        for what in [
            ticket_cite("42"),
            ticket_key_cite("TEH-11"),
            blueprint_cite("7"),
            change_cite("8"),
            account_cite("octo"),
            wit_site::Cite::Marker(wit_site::Marker::HoldCleared),
            wit_site::Cite::Mark(wit_site::Mark::Act(
                crate::bindings::tehas::adapter::outcome::Act::Approve,
            )),
        ] {
            for got in cited_by_each_handle(&what) {
                assert_eq!(got, "", "{what:?}");
            }
        }
    }

    /// Once named, the link of an item of this project is its page on
    /// the site: a ticket's and a blueprint's on the issues page of the
    /// named project, a change's on its pull request page, each a web
    /// link the world's rule holds whole. An item of another project, a
    /// ticket no number, an account, a marker and a mark link nothing:
    /// a page built from these words for another project could be
    /// another project's page, a key has no page of its own, and a login
    /// does not say whose page it is.
    #[test]
    fn naming_the_instance_opens_the_pages_of_its_items() {
        name_the_instance();
        let pages = [
            (
                ticket_cite("42"),
                "https://github.com/acme/widget/issues/42",
            ),
            (
                blueprint_cite("7"),
                "https://github.com/acme/widget/issues/7",
            ),
            (change_cite("8"), "https://github.com/acme/widget/pull/8"),
        ];
        for (what, want) in pages {
            for got in linked_by_each_handle(&what) {
                let got = got.expect("a page");
                assert!(tehas_ports::WebLink::new(&got).is_ok(), "{got:?}");
                assert_eq!(got, want, "{what:?}");
            }
        }
        for what in [
            ticket_key_cite("TEH-11"),
            ticket_elsewhere_cite("other/thang", "9"),
            blueprint_elsewhere_cite("other/thang", "5"),
            change_elsewhere_cite("other/thang", "6"),
            account_cite("octo"),
            wit_site::Cite::Marker(wit_site::Marker::HoldCleared),
        ] {
            for got in linked_by_each_handle(&what) {
                assert!(got.is_none(), "{what:?}: {got:?}");
            }
        }
    }

    /// Without the naming, no link answers: the component knows no owner
    /// and no name to build a page from.
    #[test]
    fn every_link_answers_unwired_until_the_instance_is_named() {
        for what in [ticket_cite("42"), blueprint_cite("7"), change_cite("8")] {
            for got in linked_by_each_handle(&what) {
                assert!(got.is_none(), "{what:?}");
            }
        }
    }

    /// Once named, the new ticket link is the page that files a ticket
    /// on the named project, with the title and the text filled in and
    /// each held out of the query's shape. A link too long for a web
    /// link leaves the text out, then the title, and never breaks the
    /// rule.
    #[test]
    fn naming_the_instance_files_tickets_on_the_projects_page() {
        name_the_instance();
        let link =
            Tickets::new_ticket_link(&Tickets::default(), "A b".to_string(), "c&d".to_string());
        assert!(tehas_ports::WebLink::new(&link).is_ok(), "{link:?}");
        assert_eq!(
            link,
            "https://github.com/acme/widget/issues/new?title=A%20b&body=c%26d"
        );
        let long = "x".repeat(9_000);
        let link =
            Tickets::new_ticket_link(&Tickets::default(), "keep me".to_string(), long.clone());
        assert!(tehas_ports::WebLink::new(&link).is_ok(), "{link:?}");
        assert_eq!(
            link,
            "https://github.com/acme/widget/issues/new?title=keep%20me"
        );
        let link = Tickets::new_ticket_link(&Tickets::default(), long.clone(), long);
        assert!(tehas_ports::WebLink::new(&link).is_ok(), "{link:?}");
        assert_eq!(link, "https://github.com/acme/widget/issues/new");
    }

    /// Once named, the files a text links to on the site's store answer
    /// by the site's link shapes: a file link carries its name and an
    /// image link carries none, each once in the order the text links
    /// them, its id the link as it stands in the text. The store is the
    /// site alone: a link of no store shape, and a link of a store the
    /// manifest grants no origin, name no file.
    #[test]
    fn naming_the_instance_names_the_files_a_text_links_to() {
        name_the_instance();
        let text = "see https://github.com/acme/widget/files/12/report%20one.pdf, \
                    https://github.com/acme/widget/assets/7/deadbeef, \
                    https://github.com/user-attachments/files/3/log.txt, \
                    https://user-images.githubusercontent.com/assets/7/deadbeef and \
                    https://example.com/acme/widget/files/1/skip.png";
        let got = Blueprints::attachments_in(&Blueprints::default(), text.to_string());
        assert_eq!(got.len(), 3, "{got:?}");
        assert!(
            got.iter()
                .all(|a| !a.id.contains("user-images.githubusercontent.com")),
            "a store the manifest grants no origin names no file: {got:?}"
        );
        assert_eq!(
            got[0].id,
            "https://github.com/acme/widget/files/12/report%20one.pdf"
        );
        assert_eq!(got[0].link, got[0].id);
        assert_eq!(got[0].name.as_deref(), Some("report%20one.pdf"));
        assert_eq!(
            got[1].id,
            "https://github.com/acme/widget/assets/7/deadbeef"
        );
        assert_eq!(got[1].name, None);
        assert_eq!(
            got[2].id,
            "https://github.com/user-attachments/files/3/log.txt"
        );
        assert_eq!(got[2].name.as_deref(), Some("log.txt"));
        assert!(got.iter().all(|a| a.size.is_none()));
        let twice = format!("{text} and again {text}");
        assert_eq!(
            Blueprints::attachments_in(&Blueprints::default(), twice).len(),
            3,
            "each file once"
        );
    }

    /// Without the naming, no file is named: the rule of the site's own
    /// store is a word of the site, and the component knows no site.
    #[test]
    fn attachments_in_answer_unwired_until_the_instance_is_named() {
        let text = "see https://github.com/acme/widget/files/12/report.pdf and \
                    https://github.com/user-attachments/assets/7/deadbeef";
        assert!(Blueprints::attachments_in(&Blueprints::default(), text.to_string()).is_empty());
    }

    /// Once named, the meter answers each request a handle made: one
    /// call and one point apiece, held under the caller the handle
    /// opened by, the port of the call and the pool the route names.
    #[test]
    fn naming_the_instance_makes_the_meter_count_each_request() {
        name_the_instance();
        let handle = Tickets {
            reports: RefCell::default(),
            caller: Some("cycle.report".to_string()),
        };
        let (got, asked) = through(
            vec![Ok(Answer {
                status: 200,
                headers: Vec::new(),
                body: b"[]".to_vec(),
            })],
            || {
                handle.notes(
                    wit_site::TicketKey::Number("12".to_string()),
                    wit_site::Window::Whole(10),
                )
            },
        );
        got.expect("the notes read");
        assert_eq!(asked.len(), 1);
        let rows = <Site as wit_site::Guest>::meter();
        assert_eq!(rows.len(), 1, "{rows:?}");
        assert_eq!(rows[0].caller, "cycle.report");
        assert_eq!(rows[0].port, world::PortName::Tickets);
        assert_eq!(rows[0].pool, world::Pool::Calls);
        assert_eq!(rows[0].calls, 1);
        assert_eq!(rows[0].points, 1);
        // A second call grows the one row of its kind, and a call of
        // another handle under another caller makes its own row.
        let other = Tickets {
            reports: RefCell::default(),
            caller: Some("dispatch.poll".to_string()),
        };
        let (got, _) = through(
            vec![
                Ok(Answer {
                    status: 200,
                    headers: Vec::new(),
                    body: b"[]".to_vec(),
                }),
                Ok(Answer {
                    status: 200,
                    headers: Vec::new(),
                    body: b"[]".to_vec(),
                }),
            ],
            || {
                handle
                    .notes(
                        wit_site::TicketKey::Number("12".to_string()),
                        wit_site::Window::Whole(10),
                    )
                    .expect("the notes read");
                other
                    .notes(
                        wit_site::TicketKey::Number("13".to_string()),
                        wit_site::Window::Whole(10),
                    )
                    .expect("the notes read");
                true
            },
        );
        assert!(got);
        let rows = <Site as wit_site::Guest>::meter();
        assert_eq!(rows.len(), 2, "{rows:?}");
        let cycle = rows
            .iter()
            .find(|r| r.caller == "cycle.report")
            .expect("the row");
        assert_eq!(cycle.calls, 2);
        assert_eq!(cycle.points, 2);
        let poll = rows
            .iter()
            .find(|r| r.caller == "dispatch.poll")
            .expect("the row");
        assert_eq!(poll.calls, 1);
    }

    /// A write's calls are metered on the writes pool, under the port
    /// of the realm its handle writes.
    #[test]
    fn a_named_instance_meters_writes_on_the_writes_pool() {
        name_the_instance();
        let handle = TicketWrites {
            reports: RefCell::default(),
            by: Some(wit_site::Actor::Given("someone".to_string())),
            caller: Some("dispatch.poll".to_string()),
        };
        let created = Ok(Answer {
            status: 201,
            headers: Vec::new(),
            body: b"{}".to_vec(),
        });
        let (got, asked) = through(vec![created], || {
            handle.mark(
                wit_site::TicketKey::Number("12".to_string()),
                wit_site::Mark::Act(crate::bindings::tehas::adapter::outcome::Act::Approve),
            )
        });
        got.expect("the mark");
        assert_eq!(asked.len(), 1);
        let rows = <Site as wit_site::Guest>::meter();
        assert_eq!(rows.len(), 1, "{rows:?}");
        assert_eq!(rows[0].caller, "dispatch.poll");
        assert_eq!(rows[0].port, world::PortName::Tickets);
        assert_eq!(rows[0].pool, world::Pool::Writes);
        assert_eq!(rows[0].calls, 1);
        assert_eq!(rows[0].points, 1);
    }

    /// A write handle's reads are metered on the handle's own writes
    /// line, as the host counts them: the pull request the mark of a
    /// change asks for first, and the mark itself, are one line of the
    /// meter under the realm's port word the host spells the code host
    /// by, two calls and two points, with no line of the read pools.
    #[test]
    fn a_write_handle_reads_on_its_own_writes_line() {
        name_the_instance();
        let handle = CodeHostWrites {
            reports: RefCell::default(),
            by: Some(wit_site::Actor::Given("someone".to_string())),
            caller: Some("cycle.report".to_string()),
        };
        let pull = Ok(Answer {
            status: 200,
            headers: Vec::new(),
            body: br#"{"number":7,"state":"open","labels":[{"name":"other"}]}"#.to_vec(),
        });
        let added = Ok(Answer {
            status: 201,
            headers: Vec::new(),
            body: b"{}".to_vec(),
        });
        let (got, asked) = through(vec![pull, added], || {
            handle.mark_change(
                "7".to_string(),
                wit_site::Mark::Act(crate::bindings::tehas::adapter::outcome::Act::Approve),
            )
        });
        got.expect("the mark");
        assert_eq!(asked.len(), 2, "the read and the mark, both on the line");
        let rows = <Site as wit_site::Guest>::meter();
        assert_eq!(rows.len(), 1, "{rows:?}");
        assert_eq!(rows[0].caller, "cycle.report");
        assert_eq!(rows[0].port, world::PortName::CodeHost);
        assert_eq!(rows[0].pool, world::Pool::Writes);
        assert_eq!(rows[0].calls, 2);
        assert_eq!(rows[0].points, 2);
    }

    /// Without the naming, the meter answers no row: it is the meter of
    /// an instance the host never named.
    #[test]
    fn the_meter_answers_unwired_until_the_instance_is_named() {
        let handle = Tickets {
            reports: RefCell::default(),
            caller: Some("cycle.report".to_string()),
        };
        let (got, _) = through(
            vec![Ok(Answer {
                status: 200,
                headers: Vec::new(),
                body: b"[]".to_vec(),
            })],
            || {
                handle.notes(
                    wit_site::TicketKey::Number("12".to_string()),
                    wit_site::Window::Whole(10),
                )
            },
        );
        got.expect("the notes read");
        assert!(<Site as wit_site::Guest>::meter().is_empty());
    }

    /// The first naming holds: a later one changes no answer, and the
    /// web words keep the project the component first heard.
    #[test]
    fn the_first_naming_of_the_instance_holds() {
        name_the_instance();
        <Site as wit_site::Guest>::configure_instance(wit_site::InstanceWords {
            owner: "other".to_string(),
            name: "thang".to_string(),
        });
        assert_eq!(Tickets::cite(&Tickets::default(), ticket_cite("42")), "#42");
        let link = Tickets::link(&Tickets::default(), ticket_cite("42")).expect("a page");
        assert_eq!(link, "https://github.com/acme/widget/issues/42");
    }

    /// Words that are no repository answer as no words: the component
    /// builds no web word from a pair it cannot hold as one project, and
    /// keeps every answer unwired rather than a page of a project that
    /// cannot be.
    #[test]
    fn instance_words_that_are_no_repository_answer_as_unnamed() {
        let cases = [
            ("", "widget"),
            ("acme", ""),
            ("ac me", "widget"),
            ("acme", "wi/dget"),
            (".", "widget"),
            ("acme", ".."),
        ];
        for (owner, name) in cases {
            <Site as wit_site::Guest>::configure_instance(wit_site::InstanceWords {
                owner: owner.to_string(),
                name: name.to_string(),
            });
            assert!(
                Tickets::cite(&Tickets::default(), ticket_cite("42")).is_empty(),
                "{owner:?} {name:?}"
            );
            assert!(
                Tickets::link(&Tickets::default(), ticket_cite("42")).is_none(),
                "{owner:?} {name:?}"
            );
            let link =
                Tickets::new_ticket_link(&Tickets::default(), "a".to_string(), "b".to_string());
            assert_eq!(link, NO_TICKET_LINK, "{owner:?} {name:?}");
            assert!(
                Blueprints::attachments_in(
                    &Blueprints::default(),
                    "https://github.com/acme/widget/files/1/a.txt".to_string()
                )
                .is_empty(),
                "{owner:?} {name:?}"
            );
        }
    }

    /// The marks of the closed set name the labels of the word table,
    /// read through the world's export: the acts, the states, the
    /// choices and the epic, the twenty words, so the host can invert
    /// them and a caller writes no word of its own.
    #[test]
    fn every_mark_of_the_closed_set_names_its_label() {
        use crate::bindings::tehas::adapter::outcome::{Act, Choice, State};
        let cases = [
            (wit_site::Mark::Act(Act::Approve), "tehas:ready"),
            (wit_site::Mark::Act(Act::Plan), "tehas:plan"),
            (wit_site::Mark::Act(Act::Refine), "tehas:refine"),
            (wit_site::Mark::Act(Act::Finish), "tehas:finish"),
            (wit_site::Mark::Act(Act::Block), "tehas:blocked"),
            (wit_site::Mark::Act(Act::Pause), "tehas:pause"),
            (wit_site::Mark::State(State::Running), "tehas:running"),
            (wit_site::Mark::State(State::Planning), "tehas:planning"),
            (wit_site::Mark::State(State::Refreshing), "tehas:refreshing"),
            (
                wit_site::Mark::State(State::AwaitingMerge),
                "tehas:awaiting-merge",
            ),
            (wit_site::Mark::State(State::Shipped), "tehas:shipped"),
            (wit_site::Mark::State(State::Question), "tehas:question"),
            (
                wit_site::Mark::State(State::NeedsPerson),
                "needs-human-attention",
            ),
            (wit_site::Mark::State(State::Replaced), "tehas:replaced"),
            (wit_site::Mark::State(State::Refined), "tehas:refined"),
            (
                wit_site::Mark::State(State::Escalated),
                "tehas:millwright-escalated",
            ),
            (wit_site::Mark::State(State::Proposal), "tehas:improvement"),
            (wit_site::Mark::Choice(Choice::Lean), "tehas:lean"),
            (wit_site::Mark::Choice(Choice::Classic), "tehas:classic"),
            (wit_site::Mark::Epic, "epic"),
        ];
        assert_eq!(cases.len(), 20, "the closed set is twenty words");
        for (mark, want) in cases {
            let named = <Site as wit_site::Guest>::mark_name(mark.clone());
            assert_eq!(named, want, "{mark:?}");
        }
    }

    /// A project names itself when its name keeps the rule of the
    /// world's `mark-name` word, and names nothing when it does not.
    #[test]
    fn a_project_mark_names_itself_only_when_valid() {
        for name in ["area/ui", "tehas ok: 1/A-B_c.d", &"x".repeat(50)] {
            assert_eq!(
                <Site as wit_site::Guest>::mark_name(wit_site::Mark::Project(name.to_string())),
                name,
                "{name:?}"
            );
        }
        for name in ["", &"x".repeat(51), "bad*name", "a\tb", "n\u{e9}me"] {
            assert_eq!(
                <Site as wit_site::Guest>::mark_name(wit_site::Mark::Project(name.to_string())),
                "",
                "{name:?}"
            );
        }
    }

    /// A mark that is no word, and every unknown case, name nothing:
    /// they are never written.
    #[test]
    fn unknown_names_nothing() {
        use crate::bindings::tehas::adapter::outcome::{Act, Choice, State};
        for mark in [
            wit_site::Mark::Unknown,
            wit_site::Mark::Act(Act::Unknown),
            wit_site::Mark::State(State::Unknown),
            wit_site::Mark::Choice(Choice::Unknown),
        ] {
            let named = <Site as wit_site::Guest>::mark_name(mark.clone());
            assert_eq!(named, "", "{mark:?}");
        }
    }

    // The replay of the recorded exchanges (`tests/replay/exchanges.json`)
    // through the handles: each law below asks one served graphql read
    // through its handle, the shell answered by the recorded host of the
    // exchange's instance, the port call in flight named as the host
    // fills the persisted operation's variables from it. A request the
    // host fills to a body no exchange holds fails the law.

    /// The graphql requests a replayed law asked, each its instance and
    /// the body the host sent.
    type Keys = Vec<(String, String, serde_json::Value)>;

    /// Runs `law` with the handles' shell answering as the recorded host
    /// of `owner`/`repo`, the port call in flight filling `filled`, and
    /// gives back what the law returned beside every graphql request the
    /// host answered.
    fn replayed<R>(
        owner: &str,
        repo: &str,
        filled: serde_json::Value,
        law: impl FnOnce() -> R,
    ) -> (R, Keys) {
        let (got, host) = replay_host(owner, repo, filled, law);
        assert_eq!(
            host.graphql_not_served(),
            &[],
            "a request of a NOT_SERVED row"
        );
        (got, host.graphql_asked().to_vec())
    }

    /// As [`replayed`], for a law whose graphql requests no recording of
    /// the document's shape answers: each is named by a row of
    /// `tests/replay/NOT_SERVED.md` and answered as the site not reached.
    /// Gives back what the law returned beside each such request; no
    /// exchange answers any.
    fn replayed_not_served<R>(
        owner: &str,
        repo: &str,
        filled: serde_json::Value,
        law: impl FnOnce() -> R,
    ) -> (R, Keys) {
        let (got, host) = replay_host(owner, repo, filled, law);
        assert_eq!(host.graphql_asked(), &[], "a request an exchange holds");
        (got, host.graphql_not_served().to_vec())
    }

    /// Runs `law` with the handles' shell answering as the recorded host
    /// of `owner`/`repo`, the port call in flight filling `filled`, and
    /// gives back what the law returned beside the host.
    fn replay_host<R>(
        owner: &str,
        repo: &str,
        filled: serde_json::Value,
        law: impl FnOnce() -> R,
    ) -> (R, Recorded) {
        let mut host = Recorded::new(owner, repo, &exchanges());
        host.in_flight(filled);
        REPLAY.with(|replay| *replay.borrow_mut() = Some(host));
        let got = law();
        let host = REPLAY
            .with(|replay| replay.borrow_mut().take())
            .expect("the replay's host");
        (got, host)
    }

    /// The bytes of a recording of the body form.
    fn recording(name: &str) -> Vec<u8> {
        answer_of(name, Form::Body).body
    }

    /// The item types the host fills a history's `$types` with for an
    /// `only` of none: every type, in the factory port's order.
    fn every_item_type() -> serde_json::Value {
        serde_json::json!(crate::reads_graphql::history_item_types(None).expect("every type"))
    }

    /// The states the host fills a pulls document's `$states` with.
    fn pull_states(states: world::ChangeStates) -> serde_json::Value {
        serde_json::json!(match states {
            world::ChangeStates::Open => vec!["OPEN"],
            world::ChangeStates::Merged => vec!["MERGED"],
            world::ChangeStates::Closed => vec!["CLOSED"],
            world::ChangeStates::All => vec!["OPEN", "MERGED", "CLOSED"],
        })
    }

    /// The tags read at the releases fixture (`Tags`, no cursor): the
    /// whole of the recorded tags.
    fn replay_tags() -> Keys {
        let (got, keys) = replayed(
            "tehas-app",
            "tehas-rec-releases",
            serde_json::json!({}),
            || CodeHost::default().tags(50),
        );
        let want = crate::reads_graphql::tags(&recording("releases/fixture/tags.json"))
            .expect("the recorded tags read");
        assert_eq!(format!("{:?}", got.expect("the tags")), format!("{want:?}"));
        keys
    }

    #[test]
    fn the_tags_read_replays_its_recorded_exchange() {
        assert_eq!(replay_tags().len(), 1);
    }

    /// The branch read of `main` (`Branch`, the ref the host fills from
    /// the name under `refs/heads/`): the recorded head.
    fn replay_branch() -> Keys {
        let (got, keys) = replayed(
            "acme",
            "widget",
            serde_json::json!({ "ref": "refs/heads/main" }),
            || CodeHost::default().branch("main".to_string()),
        );
        assert_eq!(
            got.expect("the branch").as_deref(),
            Some("761ea6d6915b74b5479e29e25019d4d9f09e58c7")
        );
        keys
    }

    #[test]
    fn the_branch_read_replays_its_recorded_exchange() {
        assert_eq!(replay_branch().len(), 1);
    }

    /// The whole history of ticket 7 (`IssueEvents`, the number and every
    /// item type, no cursor): the recorded events, oldest first.
    fn replay_history() -> Keys {
        let (got, keys) = replayed(
            "acme",
            "widget",
            serde_json::json!({ "number": 7, "types": every_item_type() }),
            || {
                Tickets::default().history(
                    wit_site::TicketKey::Number("7".to_string()),
                    wit_site::Window::Whole(100),
                    None,
                )
            },
        );
        let want = crate::reads_graphql::history(&recording("issue-7/history.json"))
            .expect("the recorded history reads");
        let got = got.expect("the history");
        assert!(!got.items.is_empty() && !got.more);
        assert_eq!(format!("{:?}", got.items), format!("{:?}", want.items));
        keys
    }

    #[test]
    fn the_history_read_replays_its_recorded_exchange() {
        assert_eq!(replay_history().len(), 1);
    }

    /// Ticket 20 at depth cut: the issue's rest read (`issues.get`), then
    /// what stands beside it (`IssueFirst`, the number, no cursor), each
    /// its recorded exchange.
    fn replay_ticket() -> Keys {
        let (got, keys) = replayed(
            "acme",
            "widget",
            serde_json::json!({ "number": 20 }),
            || {
                Tickets::default().ticket(
                    wit_site::TicketKey::Number("20".to_string()),
                    wit_site::Depth::Cut(world::DepthCut { notes: 0 }),
                    None,
                )
            },
        );
        let got = got.expect("the ticket");
        assert_eq!(got.digest.title, "Ship the importer");
        assert_eq!(got.parts.len(), 3);
        assert_eq!(got.blockers.len(), 1);
        assert!(got.history.items.is_empty() && got.history.more);
        keys
    }

    #[test]
    fn the_ticket_read_replays_its_recorded_exchanges() {
        assert_eq!(replay_ticket().len(), 1);
    }

    /// The facts, the remote and blueprint 7 at depth cut of no notes:
    /// each the rest read its recorded exchange answers, no graphql.
    #[test]
    fn the_rest_reads_of_the_repository_and_the_issue_replay_their_exchanges() {
        let (facts, keys) = replayed("acme", "widget", serde_json::json!({}), || {
            CodeHost::default().facts()
        });
        let facts = facts.expect("the facts");
        assert_eq!(facts.id.as_deref(), Some("7001"));
        assert_eq!(facts.name, "acme/widget");
        assert!(keys.is_empty());
        let (remote, _) = replayed("acme", "widget", serde_json::json!({}), || {
            CodeHost::default().remote(wit_site::Access::Fetch)
        });
        assert_eq!(
            remote.expect("the remote"),
            "https://github.com/acme/widget.git"
        );
        let (blueprint, keys) = replayed("acme", "widget", serde_json::json!({}), || {
            Blueprints::default().blueprint(
                "7".to_string(),
                wit_site::Depth::Cut(world::DepthCut { notes: 0 }),
            )
        });
        let blueprint = blueprint.expect("the blueprint");
        assert_eq!(blueprint.title, "A plan");
        assert!(blueprint.comments.more);
        assert!(keys.is_empty());
    }

    /// The list of every ticket (`IssueList`, no state, label, milestone
    /// or cursor): the recorded list, whole.
    fn replay_list() -> Keys {
        let (got, keys) = replayed("acme", "widget", serde_json::json!({}), || {
            Tickets::default().list(any_filter(), 50)
        });
        let want = crate::reads_graphql::list(&recording("five/list.json"))
            .expect("the recorded list reads");
        assert_eq!(format!("{:?}", got.expect("the list")), format!("{want:?}"));
        keys
    }

    #[test]
    fn the_list_read_replays_its_recorded_exchange() {
        assert_eq!(replay_list().len(), 1);
    }

    /// The kinds (`IssueTypes`, no cursor): the recorded types.
    fn replay_kinds() -> Keys {
        let (got, keys) = replayed("acme", "widget", serde_json::json!({}), || {
            Tickets::default().kinds()
        });
        let want = crate::reads_graphql::kinds(&recording("vocabulary/live/types-first.json"))
            .expect("the recorded kinds read");
        assert_eq!(
            format!("{:?}", got.expect("the kinds")),
            format!("{want:?}")
        );
        keys
    }

    #[test]
    fn the_kinds_read_replays_its_recorded_exchange() {
        assert_eq!(replay_kinds().len(), 1);
    }

    /// The changes of `states` (`PullsList`, oldest created first, no
    /// head, mark or cursor) at the recorded project: `recorded`, whole.
    fn replay_changes(states: world::ChangeStates, recorded: &str) -> Keys {
        let (got, keys) = replayed(
            "acme",
            "widget",
            serde_json::json!({
                "states": pull_states(states),
                "order": "CREATED_AT",
                "direction": "ASC",
            }),
            || CodeHost::default().changes(change_filter(states), 100),
        );
        let want =
            crate::reads_graphql::changes(&recording(recorded)).expect("the recorded changes read");
        assert_eq!(
            format!("{:?}", got.expect("the changes")),
            format!("{want:?}")
        );
        keys
    }

    #[test]
    fn the_changes_reads_replay_their_recorded_exchanges() {
        let all = replay_changes(
            world::ChangeStates::All,
            "code-host/widget/changes-OPEN_CLOSED_MERGED.json",
        );
        let open = replay_changes(
            world::ChangeStates::Open,
            "code-host/widget/changes-OPEN.json",
        );
        assert_eq!((all.len(), open.len()), (1, 1));
    }

    /// Every replayed law, run once.
    fn replay_every_law() -> Keys {
        let mut keys = Vec::new();
        keys.extend(replay_tags());
        keys.extend(replay_branch());
        keys.extend(replay_history());
        keys.extend(replay_list());
        keys.extend(replay_kinds());
        keys.extend(replay_changes(
            world::ChangeStates::All,
            "code-host/widget/changes-OPEN_CLOSED_MERGED.json",
        ));
        keys.extend(replay_changes(
            world::ChangeStates::Open,
            "code-host/widget/changes-OPEN.json",
        ));
        keys.extend(replay_changes_by_me());
        keys.extend(replay_changes_by_account());
        keys.extend(replay_changes_closing());
        keys.extend(replay_changes_merged_since());
        keys.extend(replay_changes_updated_since());
        keys.extend(replay_filtered_more_pages());
        keys.extend(replay_board_files());
        keys.extend(replay_board_siblings());
        keys.extend(replay_board_more_pages());
        keys.extend(replay_ticket());
        keys
    }

    /// Every graphql exchange of `tests/replay/exchanges.json` is asked
    /// by at least one replayed law, and no replayed law asks a graphql
    /// request no exchange holds (the recorded host fails the law on a
    /// miss): the recordings and the laws are one list.
    #[test]
    fn every_graphql_exchange_is_asked_by_a_replayed_law() {
        let asked = replay_every_law();
        let listed: Vec<(String, String, serde_json::Value)> = exchanges()
            .into_iter()
            .filter_map(|x| {
                let body = x.graphql?.body;
                Some((x.owner, x.repo, body))
            })
            .collect();
        let unasked: Vec<&(String, String, serde_json::Value)> =
            listed.iter().filter(|x| !asked.contains(x)).collect();
        assert!(unasked.is_empty(), "exchanges no law asks: {unasked:?}");
        assert!(asked.iter().all(|x| listed.contains(x)));
    }

    /// Every row of the plugin's own law requests in
    /// `tests/replay/NOT_SERVED.md` is asked by a law, and every request
    /// those laws ask is a row: the rows and the laws are one list. A
    /// graphql request of any other unit law is held where it is asked:
    /// the recorded host fails it on a request no exchange and no row
    /// holds, and the fake host fails a composed answer outside
    /// [`COMPOSING_LAWS`].
    #[test]
    fn every_law_request_no_recording_answers_is_a_row_and_asked() {
        let mut asked = replay_changes_by_number();
        asked.extend(replay_time_filtered());
        let rows = super::recorded_transport::not_served_requests();
        assert!(!rows.is_empty(), "no row of the laws' requests");
        let unasked: Vec<_> = rows.iter().filter(|x| !asked.contains(x)).collect();
        assert!(unasked.is_empty(), "rows no law asks: {unasked:?}");
        let unrowed: Vec<_> = asked.iter().filter(|x| !rows.contains(x)).collect();
        assert!(unrowed.is_empty(), "asked with no row: {unrowed:?}");
    }

    // The reads the component filters itself, and the board's files and
    // siblings, each through its handle with its recorded exchange.

    /// The numbers of a whole list of changes, in order.
    fn numbers_of(changes: &[wit_site::ChangeDigest]) -> Vec<&str> {
        changes.iter().map(|change| change.no.as_str()).collect()
    }

    /// The pulls list's words the host fills for `states`, in the order
    /// the filter asks: created oldest first, or updated newest first
    /// where a merge or an update time is named.
    fn pulls_words(states: world::ChangeStates, updated: bool) -> serde_json::Value {
        let (order, direction) = if updated {
            ("UPDATED_AT", "DESC")
        } else {
            ("CREATED_AT", "ASC")
        };
        serde_json::json!({
            "states": pull_states(states),
            "order": order,
            "direction": direction,
        })
    }

    /// 2026-01-03T00:00:00Z.
    const JAN_3: i64 = 1_767_398_400;
    /// 2026-01-05T00:00:00Z.
    const JAN_5: i64 = 1_767_571_200;

    /// A filtered changes read at `owner`/`repo` with the host filling
    /// `words`: what the handle answered beside the requests asked.
    fn replay_filtered(
        owner: &str,
        repo: &str,
        words: serde_json::Value,
        filter: wit_site::ChangeFilter,
    ) -> (Result<wit_site::WholeChangeDigest, wit_site::Outcome>, Keys) {
        replayed(owner, repo, words, || {
            CodeHost::default().changes(filter, 100)
        })
    }

    /// The handle's own changes (`PullsListViewer`): those whose author
    /// is the account asking, every state, from the recorded list beside
    /// its viewer.
    fn replay_changes_by_me() -> Keys {
        let filter = wit_site::ChangeFilter {
            author: Some(world::Author::Me),
            ..change_filter(world::ChangeStates::All)
        };
        let words = pulls_words(world::ChangeStates::All, false);
        let (got, keys) = replay_filtered("acme", "widget", words, filter);
        assert_eq!(
            numbers_of(&got.expect("the changes")),
            ["19", "20", "21", "23"]
        );
        keys
    }

    /// The changes of another account (`PullsList`, filtered here on the
    /// author's id the list selects).
    fn replay_changes_by_account() -> Keys {
        let filter = wit_site::ChangeFilter {
            author: Some(world::Author::Account("102".to_string())),
            ..change_filter(world::ChangeStates::All)
        };
        let words = pulls_words(world::ChangeStates::All, false);
        let (got, keys) = replay_filtered("acme", "widget", words, filter);
        assert_eq!(numbers_of(&got.expect("the changes")), ["22"]);
        keys
    }

    /// The changes that close blueprint 7 of this project (`PullsList`,
    /// filtered here on the closing references the list selects).
    fn replay_changes_closing() -> Keys {
        let filter = wit_site::ChangeFilter {
            closing: vec!["7".to_string()],
            ..change_filter(world::ChangeStates::All)
        };
        let words = pulls_words(world::ChangeStates::All, false);
        let (got, keys) = replay_filtered("acme", "widget", words, filter);
        assert_eq!(numbers_of(&got.expect("the changes")), ["19", "20"]);
        keys
    }

    /// The changes merged since 3 January (`PullsList`, updated newest
    /// first, filtered here on the merge time the list selects).
    fn replay_changes_merged_since() -> Keys {
        let filter = wit_site::ChangeFilter {
            merged_since: Some(JAN_3),
            ..change_filter(world::ChangeStates::All)
        };
        let words = pulls_words(world::ChangeStates::All, true);
        let (got, keys) = replay_filtered("acme", "widget", words, filter);
        assert_eq!(numbers_of(&got.expect("the changes")), ["21"]);
        keys
    }

    /// The open changes updated since 5 January (`PullsList`, updated
    /// newest first, filtered here on the update time the list selects),
    /// in the order of their numbers.
    fn replay_changes_updated_since() -> Keys {
        let filter = wit_site::ChangeFilter {
            updated_since: Some(JAN_5),
            ..change_filter(world::ChangeStates::Open)
        };
        let words = pulls_words(world::ChangeStates::Open, true);
        let (got, keys) = replay_filtered("acme", "widget", words, filter);
        assert_eq!(
            numbers_of(&got.expect("the changes")),
            ["23", "24", "25", "26"]
        );
        keys
    }

    #[test]
    fn the_changes_the_component_filters_replay_their_recorded_exchanges() {
        assert_eq!(replay_changes_by_me().len(), 1);
        assert_eq!(replay_changes_by_account().len(), 1);
        assert_eq!(replay_changes_closing().len(), 1);
        assert_eq!(replay_changes_merged_since().len(), 1);
        assert_eq!(replay_changes_updated_since().len(), 1);
    }

    /// Whether an answer is the ports' `Refused(Unsupported)`.
    fn unsupported<V>(answer: &Result<V, wit_site::Outcome>) -> bool {
        matches!(
            answer,
            Err(wit_site::Outcome::Refused(
                crate::bindings::tehas::adapter::outcome::Refusal::Unsupported
            ))
        )
    }

    /// A read the component filters itself fails closed on a page that
    /// says more follows: it asks once and refuses, never a part of the
    /// list filtered. Recorded: the handle's own changes of a project of
    /// a hundred and one (`PullsListViewer`), and another account's and
    /// a blueprint's closers on a list of two pages (`PullsList`).
    fn replay_filtered_more_pages() -> Keys {
        let mut keys = Vec::new();
        let me = wit_site::ChangeFilter {
            author: Some(world::Author::Me),
            ..change_filter(world::ChangeStates::All)
        };
        let words = pulls_words(world::ChangeStates::All, false);
        let (got, asked) = replay_filtered("acme", "many", words, me);
        assert!(unsupported(&got), "{got:?}");
        assert_eq!(asked.len(), 1);
        keys.extend(asked);
        let account = wit_site::ChangeFilter {
            author: Some(world::Author::Account("101".to_string())),
            ..change_filter(world::ChangeStates::Open)
        };
        let closing = wit_site::ChangeFilter {
            closing: vec!["7".to_string()],
            ..change_filter(world::ChangeStates::Open)
        };
        for filter in [account, closing] {
            let words = pulls_words(world::ChangeStates::Open, false);
            let (got, asked) = replay_filtered("acme", "twice", words, filter);
            assert!(unsupported(&got), "{got:?}");
            assert_eq!(asked.len(), 1);
            keys.extend(asked);
        }
        keys
    }

    #[test]
    fn a_filtered_changes_read_refuses_a_page_that_says_more_follow() {
        assert_eq!(replay_filtered_more_pages().len(), 3);
    }

    /// A merge or an update time asks the list updated newest first
    /// (`PullsList`, `UPDATED_AT` `DESC`): at acme/twice, the project of
    /// a list of two pages, no recording of that order exists (its one
    /// recording is of the list created oldest first), so each request is
    /// a row of `tests/replay/NOT_SERVED.md` and answers as the site not
    /// reached, never a part of the list. The refusal of a page that says
    /// more follows is the one check an author and closing blueprints
    /// replay above (`replay_filtered_more_pages`).
    fn replay_time_filtered() -> Keys {
        let mut keys = Vec::new();
        for (states, filter) in [
            (
                world::ChangeStates::All,
                wit_site::ChangeFilter {
                    merged_since: Some(JAN_3),
                    ..change_filter(world::ChangeStates::All)
                },
            ),
            (
                world::ChangeStates::Open,
                wit_site::ChangeFilter {
                    updated_since: Some(JAN_5),
                    ..change_filter(world::ChangeStates::Open)
                },
            ),
        ] {
            let words = pulls_words(states, true);
            let (got, asked) = replayed_not_served("acme", "twice", words, || {
                CodeHost::default().changes(filter, 100)
            });
            assert!(not_reached(&got), "{got:?}");
            assert_eq!(asked.len(), 1);
            keys.extend(asked);
        }
        keys
    }

    #[test]
    fn a_time_filtered_changes_read_asks_the_list_updated_newest_first() {
        assert_eq!(replay_time_filtered().len(), 2);
    }

    /// Whether an answer is the ports' `Unavailable` of a request never
    /// sent: the site not reached.
    fn not_reached<V: std::fmt::Debug>(answer: &Result<V, wit_site::Outcome>) -> bool {
        matches!(
            answer,
            Err(wit_site::Outcome::Unavailable(unavailable))
                if unavailable.sent == crate::bindings::tehas::adapter::outcome::Sent::No
        )
    }

    /// The words the host fills the aliased changes by number with for
    /// `numbers`, as the factory's port fills them: slot k the k-th
    /// number and `true`, every slot past them `0` and `false`.
    fn by_number_words(numbers: &[&str]) -> serde_json::Value {
        let mut words = serde_json::Map::new();
        for k in 0..ALIASES {
            let (n, used) = match numbers.get(k) {
                Some(n) => (*n, "true"),
                None => ("0", "false"),
            };
            words.insert(format!("n{k}"), n.into());
            words.insert(format!("use{k}"), used.into());
        }
        serde_json::Value::Object(words)
    }

    /// The changes by number (`PullsByNumber`, and `PullsByNumberViewer`
    /// beside an author of the handle's own), numbers 21 and 22 at
    /// acme/widget: the numbers recordings name their aliases by number,
    /// not as the document does, so no exchange points at them; each
    /// request is a row of `tests/replay/NOT_SERVED.md` and answers as the
    /// site not reached. More numbers than ten aliases are refused before
    /// any request.
    fn replay_changes_by_number() -> Keys {
        let numbers = |author| wit_site::ChangeFilter {
            numbers: vec!["21".to_string(), "22".to_string()],
            author,
            ..change_filter(world::ChangeStates::All)
        };
        let mut keys = Vec::new();
        for author in [None, Some(world::Author::Me)] {
            let filter = numbers(author);
            let words = by_number_words(&["21", "22"]);
            let (got, asked) = replayed_not_served("acme", "widget", words, || {
                CodeHost::default().changes(filter, 100)
            });
            assert!(not_reached(&got), "{got:?}");
            assert_eq!(asked.len(), 1);
            keys.extend(asked);
        }
        let eleven = wit_site::ChangeFilter {
            numbers: (1..=11).map(|n| n.to_string()).collect(),
            ..change_filter(world::ChangeStates::All)
        };
        let (got, asked) = replayed("acme", "widget", serde_json::json!({}), || {
            CodeHost::default().changes(eleven, 100)
        });
        assert!(unsupported(&got), "{got:?}");
        assert!(asked.is_empty());
        keys
    }

    #[test]
    fn the_changes_by_number_ask_their_numbers_of_the_aliased_document() {
        assert_eq!(replay_changes_by_number().len(), 2);
    }

    /// A graphql read a law answers with an answer composed in code fails
    /// the law, unless the law is one of [`COMPOSING_LAWS`].
    #[test]
    #[should_panic(expected = "a graphql request with no exchange and no row of")]
    fn a_graphql_answer_composed_in_any_other_law_fails_it() {
        let tags = recording("releases/fixture/tags.json");
        let _ = through(vec![answered(200, &[], &tags)], || {
            CodeHost::default().tags(50)
        });
    }

    /// The board's ask of `files` and `siblings` over every open change.
    fn changes_ask(files: Option<u32>, siblings: Option<u32>) -> wit_site::ChangeAsk {
        wit_site::ChangeAsk {
            filter: change_filter(world::ChangeStates::Open),
            files,
            closing: false,
            siblings,
            activity: None,
        }
    }

    /// The board's open changes with their files (`BoardPullsFiles`):
    /// each change's first page of files, whole.
    fn replay_board_files() -> Keys {
        let (got, keys) = replayed(
            "acme",
            "three-open",
            serde_json::json!({ "states": ["OPEN"] }),
            || Board::default().open_changes(changes_ask(Some(10), None), 50),
        );
        let items = got.expect("the open changes");
        let files: Vec<(&str, usize)> = items
            .iter()
            .map(|item| {
                let files = item.files.as_ref().expect("the files asked");
                (item.change.no.as_str(), files.len())
            })
            .collect();
        assert_eq!(files, [("21", 2), ("22", 1), ("24", 0)]);
        assert!(items.iter().all(|item| item.siblings.is_empty()));
        keys
    }

    /// The board's open changes with their siblings (`BoardPulls`): the
    /// other open changes that close a blueprint of this project each
    /// closes, read from the list itself.
    fn replay_board_siblings() -> Keys {
        let (got, keys) = replayed(
            "acme",
            "three-open",
            serde_json::json!({ "states": ["OPEN"] }),
            || Board::default().open_changes(changes_ask(None, Some(5)), 50),
        );
        let items = got.expect("the open changes");
        let siblings: Vec<(&str, Vec<&str>)> = items
            .iter()
            .map(|item| (item.change.no.as_str(), numbers_of(&item.siblings)))
            .collect();
        assert_eq!(
            siblings,
            [("21", vec!["22"]), ("22", vec!["21"]), ("24", vec![])]
        );
        assert!(items.iter().all(|item| item.files.is_none()));
        keys
    }

    #[test]
    fn the_boards_files_and_siblings_replay_their_recorded_exchanges() {
        assert_eq!(replay_board_files().len(), 1);
        assert_eq!(replay_board_siblings().len(), 1);
    }

    /// The siblings' bound counts every open change that closes a
    /// blueprint the change closes, the change itself among them, as the
    /// factory's board reads siblings: at acme/three-open changes 21 and
    /// 22 close one blueprint, so a bound of one is `Unread(Cut)` and a
    /// bound of two answers each the other. Asked through the recorded
    /// exchange.
    #[test]
    fn the_siblings_bound_counts_the_change_itself() {
        let siblings = |each| {
            replayed(
                "acme",
                "three-open",
                serde_json::json!({ "states": ["OPEN"] }),
                || Board::default().open_changes(changes_ask(None, Some(each)), 50),
            )
        };
        let (got, asked) = siblings(1);
        assert_eq!(asked.len(), 1);
        let got = got.expect_err("more siblings than the bound");
        assert!(unread_as(&got, Unread::Cut), "{got:?}");
        let (got, asked) = siblings(2);
        assert_eq!(asked.len(), 1);
        let items = got.expect("two within a bound of two");
        let paired: Vec<(&str, Vec<&str>)> = items
            .iter()
            .map(|item| (item.change.no.as_str(), numbers_of(&item.siblings)))
            .collect();
        assert_eq!(
            paired,
            [("21", vec!["22"]), ("22", vec!["21"]), ("24", vec![])]
        );
    }

    /// The siblings fail closed on a page that says more follows: they
    /// are read from the list, and a part of it is no list (recorded: a
    /// project of a hundred and one open changes). A change whose files
    /// run to a second page is refused, its page's cursor no word the
    /// host fills; one whose files pass the ask's bound is cut.
    fn replay_board_more_pages() -> Keys {
        let mut keys = Vec::new();
        let (got, asked) = replayed(
            "acme",
            "two-pages",
            serde_json::json!({ "states": ["OPEN"] }),
            || Board::default().open_changes(changes_ask(None, Some(5)), 200),
        );
        assert!(unsupported(&got), "{got:?}");
        assert_eq!(asked.len(), 1);
        keys.extend(asked);
        let (got, asked) = replayed(
            "acme",
            "files-paged",
            serde_json::json!({ "states": ["OPEN"] }),
            || Board::default().open_changes(changes_ask(Some(200), None), 50),
        );
        assert!(unsupported(&got), "{got:?}");
        keys.extend(asked);
        let (got, asked) = replayed(
            "acme",
            "files-paged",
            serde_json::json!({ "states": ["OPEN"] }),
            || Board::default().open_changes(changes_ask(Some(50), None), 50),
        );
        assert!(
            matches!(
                got,
                Err(wit_site::Outcome::Unread(
                    crate::bindings::tehas::adapter::outcome::Unread::Cut
                ))
            ),
            "{got:?}"
        );
        keys.extend(asked);
        keys
    }

    #[test]
    fn the_boards_siblings_and_files_refuse_a_page_they_cannot_read_on() {
        assert_eq!(replay_board_more_pages().len(), 3);
    }

    /// Whether `ask` answers the ports' `Refused(Unsupported)` before any
    /// request.
    fn refused_unasked<V>(ask: impl FnOnce() -> Result<V, wit_site::Outcome>) -> bool {
        let (got, asked) = through(Vec::new(), ask);
        unsupported(&got) && asked.is_empty()
    }

    /// Every filter and ask a served read refuses, `Refused(Unsupported)`,
    /// is a row of `tests/replay/NOT_SERVED.md` with its issue,
    /// tehas-app/tehas-plugin-github#57, and every such row names one of
    /// them. Each refused before any request is asked here; each refused
    /// on what a page answers is held by the law named beside it.
    #[test]
    fn every_filter_or_ask_a_served_read_refuses_is_a_row() {
        use crate::bindings::tehas::adapter::outcome::State;
        let epic = || wit_site::Mark::Epic;
        let running = || wit_site::Mark::State(State::Running);
        let all = || change_filter(world::ChangeStates::All);
        let open = || change_filter(world::ChangeStates::Open);
        let any_of = || filter_of(None, Vec::new(), vec![epic(), running()], None, None);
        let kind = || {
            filter_of(
                None,
                Vec::new(),
                Vec::new(),
                Some(wit_site::Kind::Bug),
                None,
            )
        };
        let target = || filter_of(None, Vec::new(), Vec::new(), None, Some("3".to_string()));
        let one = || filter_of(None, vec![epic()], Vec::new(), None, None);
        let two = || filter_of(None, vec![epic(), running()], Vec::new(), None, None);
        let key = || wit_site::TicketKey::Key("ABC-1".to_string());
        let before: Vec<(&str, bool)> = vec![
            (
                "tickets.ticket with a window of history",
                refused_unasked(|| {
                    Tickets::default().ticket(
                        wit_site::TicketKey::Number("7".to_string()),
                        wit_site::Depth::All,
                        None,
                    )
                }),
            ),
            (
                "code_host.changes carrying more than one mark",
                refused_unasked(|| {
                    CodeHost::default().changes(
                        wit_site::ChangeFilter {
                            carrying: vec![epic(), running()],
                            ..all()
                        },
                        100,
                    )
                }),
            ),
            (
                "code_host.changes with more than ten numbers",
                refused_unasked(|| {
                    CodeHost::default().changes(
                        wit_site::ChangeFilter {
                            numbers: (1..=11).map(|n| n.to_string()).collect(),
                            ..all()
                        },
                        100,
                    )
                }),
            ),
            (
                "board.open-changes with closing blueprints",
                refused_unasked(|| {
                    Board::default().open_changes(
                        wit_site::ChangeAsk {
                            closing: true,
                            ..changes_ask(None, None)
                        },
                        50,
                    )
                }),
            ),
            (
                "board.open-changes with activity",
                refused_unasked(|| {
                    Board::default().open_changes(
                        wit_site::ChangeAsk {
                            activity: Some(wit_site::Window::Whole(50)),
                            ..changes_ask(None, None)
                        },
                        50,
                    )
                }),
            ),
            (
                "board.open-changes with a filter past the states and the head",
                [
                    wit_site::ChangeFilter {
                        bodies: true,
                        ..open()
                    },
                    wit_site::ChangeFilter {
                        carrying: vec![epic()],
                        ..open()
                    },
                    wit_site::ChangeFilter {
                        author: Some(world::Author::Me),
                        ..open()
                    },
                    wit_site::ChangeFilter {
                        closing: vec!["7".to_string()],
                        ..open()
                    },
                    wit_site::ChangeFilter {
                        merged_since: Some(JAN_3),
                        ..open()
                    },
                    wit_site::ChangeFilter {
                        updated_since: Some(JAN_5),
                        ..open()
                    },
                    wit_site::ChangeFilter {
                        numbers: vec!["21".to_string()],
                        ..open()
                    },
                ]
                .into_iter()
                .all(|filter| {
                    refused_unasked(|| {
                        Board::default().open_changes(
                            wit_site::ChangeAsk {
                                filter,
                                ..changes_ask(None, None)
                            },
                            50,
                        )
                    })
                }),
            ),
            (
                "board.open-changes with siblings of any list but every open change",
                refused_unasked(|| {
                    Board::default().open_changes(
                        wit_site::ChangeAsk {
                            filter: all(),
                            ..changes_ask(None, Some(5))
                        },
                        50,
                    )
                }),
            ),
            (
                "board.open-work with a mark, a kind or a target",
                [one(), any_of(), kind(), target()]
                    .into_iter()
                    .all(|filter| refused_unasked(|| Board::default().open_work(board_ask(filter), 50))),
            ),
            (
                "board.open-work with notes, a history, a history by kind, the closing changes or a control ticket",
                [
                    wit_site::BoardAsk {
                        depth: world::Depth::All,
                        ..board_ask(any_filter())
                    },
                    wit_site::BoardAsk {
                        history: Some(wit_site::Window::Whole(100)),
                        ..board_ask(any_filter())
                    },
                    wit_site::BoardAsk {
                        history_by_kind: vec![(
                            wit_site::HappenedKind::Marked,
                            wit_site::Window::Whole(50),
                        )],
                        ..board_ask(any_filter())
                    },
                    wit_site::BoardAsk {
                        changes: Some((world::ChangeStates::Open, wit_site::Window::Whole(10))),
                        ..board_ask(any_filter())
                    },
                    wit_site::BoardAsk {
                        control: Some(wit_site::TicketKey::Number("1".to_string())),
                        ..board_ask(any_filter())
                    },
                ]
                .into_iter()
                .all(|ask| refused_unasked(|| Board::default().open_work(ask, 50))),
            ),
            (
                "board.work-item with notes, a history, a history by kind, the closing changes or a control ticket, and by a key that is no number",
                [
                    wit_site::BoardAsk {
                        depth: world::Depth::All,
                        ..board_ask(any_filter())
                    },
                    wit_site::BoardAsk {
                        history: Some(wit_site::Window::Whole(100)),
                        ..board_ask(any_filter())
                    },
                    wit_site::BoardAsk {
                        history_by_kind: vec![(
                            wit_site::HappenedKind::Marked,
                            wit_site::Window::Whole(50),
                        )],
                        ..board_ask(any_filter())
                    },
                    wit_site::BoardAsk {
                        changes: Some((world::ChangeStates::Open, wit_site::Window::Whole(10))),
                        ..board_ask(any_filter())
                    },
                    wit_site::BoardAsk {
                        control: Some(wit_site::TicketKey::Number("1".to_string())),
                        ..board_ask(any_filter())
                    },
                ]
                .into_iter()
                .all(|ask| {
                    refused_unasked(|| {
                        Board::default().work_item(
                            wit_site::TicketKey::Number("7".to_string()),
                            ask,
                        )
                    })
                })
                    && refused_unasked(|| {
                        Board::default().work_item(key(), board_ask(any_filter()))
                    }),
            ),
            (
                "tickets.list with any of several marks, a kind or more than one mark",
                [any_of(), kind(), two()]
                    .into_iter()
                    .all(|filter| refused_unasked(|| Tickets::default().list(filter, 50))),
            ),
            (
                "tickets.recent with any of several marks, a kind or a target",
                [any_of(), kind(), target()]
                    .into_iter()
                    .all(|filter| refused_unasked(|| Tickets::default().recent(filter, 10))),
            ),
            (
                "tickets.count with any of several marks, a kind or a target",
                [any_of(), kind(), target()]
                    .into_iter()
                    .all(|filter| refused_unasked(|| Tickets::default().count(filter))),
            ),
            (
                "tickets.closed-since with a mark, a kind or a target",
                [one(), any_of(), kind(), target()].into_iter().all(|filter| {
                    refused_unasked(|| Tickets::default().closed_since(filter, 0, 50))
                }),
            ),
            (
                "tickets.history with an `only` of a kind no item type gives, or of no kind",
                [
                    vec![wit_site::HappenedKind::Priority],
                    vec![wit_site::HappenedKind::Unknown],
                    Vec::new(),
                ]
                .into_iter()
                .all(|only| {
                    refused_unasked(|| {
                        Tickets::default().history(
                            wit_site::TicketKey::Number("7".to_string()),
                            wit_site::Window::Whole(100),
                            Some(only),
                        )
                    })
                }),
            ),
            (
                "tickets.history, tickets.blockers, tickets.parts, tickets.several and tickets.several-with-closers by a key that is no number",
                refused_unasked(|| {
                    Tickets::default().history(key(), wit_site::Window::Whole(100), None)
                }) && refused_unasked(|| Tickets::default().blockers(key()))
                    && refused_unasked(|| Tickets::default().parts(key()))
                    && Tickets::default()
                        .several(vec![key()])
                        .iter()
                        .all(|(_, answer)| unsupported(answer))
                    && Tickets::default()
                        .several_with_closers(vec![key()])
                        .iter()
                        .all(|(_, answer)| unsupported(answer)),
            ),
        ];
        // Refused on what a page answers; each held by the law named.
        let on_a_page = [
            // a_filtered_changes_read_refuses_a_page_that_says_more_follow
            "code_host.changes with an author, closing blueprints, a merge time or an update time, on a page that says more follows",
            // the_boards_siblings_and_files_refuse_a_page_they_cannot_read_on
            "board.open-changes with siblings, on a page that says more follows",
            "board.open-changes with files that run to a second page",
            // a_search_hit_with_a_parent_is_refused
            "tickets.recent and tickets.search with a hit that names a parent",
            // comments_of_a_touched_page_are_refused_and_of_a_pull_request_not_found
            // and comments_by_id_holds_each_answer_to_the_comment_asked
            // (tests/reads_issue_laws.rs)
            "blueprints.comments, blueprints.blueprint and blueprints.comments-by-id with a comment edited since it was written",
            // a_change_with_an_edited_conversation_comment_is_refused
            // and a_change_with_files_running_to_a_second_page_is_cut
            // (tests/reads_issue_laws.rs)
            "code_host.change with a conversation comment edited since it was written",
            "code_host.change with files that run to a second page",
        ];
        let rows = super::recorded_transport::refused_ask_rows();
        for (subject, refused) in &before {
            assert!(refused, "{subject}: not refused before any request");
        }
        let subjects: Vec<&str> = before.iter().map(|(s, _)| *s).chain(on_a_page).collect();
        for subject in &subjects {
            let row = rows.iter().find(|(s, _)| s == subject);
            assert_eq!(
                row.map(|(_, issue)| issue.as_str()),
                Some("tehas-app/tehas-plugin-github#57"),
                "{subject}: no row of NOT_SERVED.md"
            );
        }
        let unheld: Vec<_> = rows
            .iter()
            .filter(|(s, _)| !subjects.contains(&s.as_str()))
            .collect();
        assert!(unheld.is_empty(), "rows no refusal holds: {unheld:?}");
    }

    /// Siblings are answered beside every open change alone: any other
    /// filter is refused before any request.
    #[test]
    fn siblings_of_a_narrowed_list_are_refused_before_any_request() {
        let ask = wit_site::ChangeAsk {
            filter: change_filter(world::ChangeStates::All),
            ..changes_ask(None, Some(5))
        };
        let (got, asked) = through(vec![answered(200, &[], b"{}")], || {
            Board::default().open_changes(ask, 50)
        });
        assert!(unsupported(&got), "{got:?}");
        assert!(asked.is_empty());
    }

    /// The recorded change numbered `no` of acme/widget's every change.
    fn widget_change(no: &str) -> wit_site::ChangeDigest {
        crate::reads_graphql::changes(&recording(
            "code-host/widget/changes-OPEN_CLOSED_MERGED.json",
        ))
        .expect("the recorded changes read")
        .into_iter()
        .find(|change| change.no == no)
        .expect("the recorded change")
    }

    /// Numbers are taken by value, as they are asked: a number word with
    /// a leading zero passes the mapping's number rule and is asked as
    /// its value, so "021" takes the change 21 the site answers, never
    /// an empty list for a change that was asked and answered.
    #[test]
    fn a_number_word_takes_the_change_of_its_value() {
        let numbers = |words: &[&str]| wit_site::ChangeFilter {
            numbers: words.iter().map(|w| w.to_string()).collect(),
            ..change_filter(world::ChangeStates::All)
        };
        let change = widget_change("21");
        assert!(matches!(
            CodeHost::default().asked_number("code_host", Some("021")),
            Ok(21)
        ));
        assert!(change_taken(&numbers(&["021"]), None, &change));
        assert!(change_taken(&numbers(&["21"]), None, &change));
        assert!(!change_taken(&numbers(&["22", "0210"]), None, &change));
    }

    /// The operation a request names: the bytes the adapter hands the
    /// `http` import, `{"operation": <name>, "variables": {}}`.
    fn operation_of(request: &Outbound) -> String {
        let body: serde_json::Value =
            serde_json::from_slice(request.body.as_deref().expect("a graphql body"))
                .expect("the adapter's body is JSON");
        assert_eq!(body["variables"], serde_json::json!({}));
        body["operation"]
            .as_str()
            .expect("an operation")
            .to_string()
    }

    /// The node of a numbers recording of acme/widget under its alias
    /// (the recordings name each alias by its number, `n21`).
    fn numbers_node(recorded: &str, alias: &str) -> serde_json::Value {
        let answer: serde_json::Value =
            serde_json::from_slice(&recording(recorded)).expect("the recording is JSON");
        answer["data"]["repository"][alias].clone()
    }

    /// The recorded node of change `no` of acme/widget, 21 or 22.
    fn number_node(no: u64) -> serde_json::Value {
        numbers_node("code-host/widget/numbers-21-22.json", &format!("n{no}"))
    }

    /// An answer of the changes by number in the document's own alias
    /// shape: `viewer` where given, the repository's id and each slot
    /// `sK` given, every other alias left out as the site leaves out an
    /// alias not asked, and `errors` where given.
    fn by_number_answer(
        viewer: Option<serde_json::Value>,
        slots: &[(usize, serde_json::Value)],
        errors: Option<serde_json::Value>,
    ) -> Vec<u8> {
        let mut repository = serde_json::Map::new();
        repository.insert("databaseId".to_string(), 7001.into());
        for (k, node) in slots {
            repository.insert(format!("s{k}"), node.clone());
        }
        let mut data = serde_json::Map::new();
        if let Some(viewer) = viewer {
            data.insert("viewer".to_string(), viewer);
        }
        data.insert("repository".to_string(), repository.into());
        let mut answer = serde_json::json!({ "data": data });
        if let Some(errors) = errors {
            answer["errors"] = errors;
        }
        serde_json::to_vec(&answer).expect("the answer is JSON")
    }

    /// The changes of `numbers` (of the handle's own author where `me`)
    /// answered by `body`: what the handle answered beside the one
    /// operation it asked.
    fn by_number_read(
        numbers: &[&str],
        me: bool,
        body: &[u8],
    ) -> (
        Result<wit_site::WholeChangeDigest, wit_site::Outcome>,
        String,
    ) {
        let filter = wit_site::ChangeFilter {
            numbers: numbers.iter().map(|n| n.to_string()).collect(),
            author: me.then_some(world::Author::Me),
            ..change_filter(world::ChangeStates::All)
        };
        let (got, asked) = through(vec![answered(200, &[], body)], || {
            CodeHost::default().changes(filter, 100)
        });
        assert_eq!(asked.len(), 1, "{numbers:?}");
        (got, operation_of(&asked[0]))
    }

    /// The changes by number read their answer whole, each slot held to
    /// the number asked in it (`PullsByNumber`, `PullsByNumberViewer`).
    /// The request is the host's fill, as the factory's host fills it:
    /// alias k the k-th number beside `usek` true, every alias past them
    /// `0` beside false; the answer, in the document's alias shape, leaves
    /// out each alias not asked. The factory's host checks the request it
    /// sends and never the numbers an answer holds, so this law is the
    /// one check of them: a slot naming another number than the one asked
    /// is `Unread(Inconsistent)`, a slot of a number not asked is
    /// `Unread(Malformed)`, and an author of the handle's own with no
    /// account id answered is `Unread(Malformed)`. A number the site
    /// holds not, a null its NOT_FOUND error scoped to that alias vouches
    /// for, is no change taken; any other error fails the read.
    #[test]
    fn the_changes_by_number_hold_each_slot_to_the_number_asked() {
        let filled = super::recorded_transport::host_body(
            "acme",
            "widget",
            "PullsByNumber",
            &by_number_words(&["21", "22"]),
        );
        let mut want = serde_json::json!({ "owner": "acme", "name": "widget" });
        for k in 0..ALIASES {
            let (n, used) = [(21, true), (22, true)]
                .get(k)
                .copied()
                .unwrap_or((0, false));
            want[format!("n{k}")] = n.into();
            want[format!("use{k}")] = used.into();
        }
        assert_eq!(filled["variables"], want);
        let both = by_number_answer(None, &[(0, number_node(21)), (1, number_node(22))], None);
        let (got, operation) = by_number_read(&["21", "22"], false, &both);
        assert_eq!(operation, "PullsByNumber");
        assert_eq!(numbers_of(&got.expect("the changes")), ["21", "22"]);
        let one = by_number_answer(None, &[(0, number_node(21))], None);
        let (got, _) = by_number_read(&["021"], false, &one);
        assert_eq!(numbers_of(&got.expect("the change")), ["21"]);
        let other = by_number_answer(None, &[(0, number_node(22))], None);
        let (got, _) = by_number_read(&["21"], false, &other);
        let got = got.expect_err("a node of another number");
        assert!(unread_as(&got, Unread::Inconsistent), "{got:?}");
        let (got, _) = by_number_read(&["21"], false, &both);
        let got = got.expect_err("a slot of a number not asked");
        assert!(unread_as(&got, Unread::Malformed), "{got:?}");
        let viewer = |id: serde_json::Value| Some(serde_json::json!({ "databaseId": id }));
        let mine = by_number_answer(
            viewer(900.into()),
            &[(0, number_node(21)), (1, number_node(22))],
            None,
        );
        let (got, operation) = by_number_read(&["21", "22"], true, &mine);
        assert_eq!(operation, "PullsByNumberViewer");
        assert_eq!(numbers_of(&got.expect("the handle's own")), ["21"]);
        for unnamed in [
            by_number_answer(None, &[(0, number_node(21))], None),
            by_number_answer(
                viewer(serde_json::Value::Null),
                &[(0, number_node(21))],
                None,
            ),
        ] {
            let (got, _) = by_number_read(&["21"], true, &unnamed);
            let got = got.expect_err("no account asking");
            assert!(unread_as(&got, Unread::Malformed), "{got:?}");
        }
        let recorded: serde_json::Value =
            serde_json::from_slice(&recording("code-host/widget/numbers-21-99.answer.json"))
                .expect("the recording is JSON");
        let mut vouched = recorded["errors"].clone();
        vouched[0]["path"] = serde_json::json!(["repository", "s1"]);
        assert_eq!(vouched[0]["type"], "NOT_FOUND");
        let gone = [(0, number_node(21)), (1, serde_json::Value::Null)];
        let missing = by_number_answer(None, &gone, Some(vouched.clone()));
        let (got, _) = by_number_read(&["21", "99"], false, &missing);
        assert_eq!(numbers_of(&got.expect("no change for 99")), ["21"]);
        let missing = by_number_answer(viewer(900.into()), &gone, Some(vouched.clone()));
        let (got, _) = by_number_read(&["21", "99"], true, &missing);
        assert_eq!(numbers_of(&got.expect("no change for 99")), ["21"]);
        let mut other = vouched.clone();
        other[0]["type"] = "FORBIDDEN".into();
        let present = [(0, number_node(21)), (1, number_node(22))];
        for unvouched in [
            by_number_answer(None, &gone, Some(other)),
            by_number_answer(None, &present, Some(vouched)),
        ] {
            let (got, _) = by_number_read(&["21", "22"], false, &unvouched);
            let got = got.expect_err("an error no null of its path vouches for");
            assert!(unread_as(&got, Unread::Malformed), "{got:?}");
        }
    }

    /// A recording's answer as JSON, to compose an answer from.
    fn recorded_json(name: &str) -> serde_json::Value {
        serde_json::from_slice(&recording(name)).expect("the recording is JSON")
    }

    /// The board's open changes of three-open with change 21 closed: a
    /// node of another state than the open changes asked.
    fn three_open_one_closed() -> Vec<u8> {
        let mut answer = recorded_json("board/three-open/pulls-first.json");
        let node = &mut answer["data"]["repository"]["pullRequests"]["nodes"][0];
        assert_eq!(node["number"], 21);
        node["state"] = "CLOSED".into();
        node["closedAt"] = "2026-01-10T09:00:00Z".into();
        serde_json::to_vec(&answer).expect("the answer is JSON")
    }

    /// The reads that hand back a list of changes as the site gave it
    /// hold each change to what was asked: GitHub was asked those states
    /// and that head, so an answer naming a change of another state or
    /// another head is `Unread(Inconsistent)`, never a change answered as
    /// one asked. Each path: the changes read the site filters
    /// (`PullsList`), the board's open changes (`BoardPulls`), with their
    /// files (`BoardPullsFiles`) and with their siblings (`BoardPulls`
    /// read whole). Siblings are read beside every open change alone, so
    /// no head is asked there; its case is a change of another state.
    #[test]
    fn a_change_of_another_state_or_head_than_asked_is_inconsistent() {
        let elsewhere = || Some("no-such-branch".to_string());
        let open = || change_filter(world::ChangeStates::Open);
        let closed = || change_filter(world::ChangeStates::Closed);
        let inconsistent =
            |got: Result<Vec<String>, wit_site::Outcome>, asked: usize, what: &str| {
                assert_eq!(asked, 1, "{what}");
                let got = got.expect_err(what);
                assert!(unread_as(&got, Unread::Inconsistent), "{what}: {got:?}");
            };
        let widget = recording("code-host/widget/changes-OPEN.json");
        for (what, filter) in [
            ("changes of another state", closed()),
            (
                "changes of another head",
                wit_site::ChangeFilter {
                    head: elsewhere(),
                    ..open()
                },
            ),
        ] {
            let (got, asked) = through(vec![answered(200, &[], &widget)], || {
                CodeHost::default().changes(filter, 100)
            });
            let got = got.map(|c| numbers_of(&c).iter().map(|n| n.to_string()).collect());
            inconsistent(got, asked.len(), what);
        }
        let three = recording("board/three-open/pulls-first.json");
        for (files, path) in [
            (None, "open changes"),
            (Some(10), "open changes with files"),
        ] {
            for (what, filter) in [
                ("of another state", closed()),
                (
                    "of another head",
                    wit_site::ChangeFilter {
                        head: elsewhere(),
                        ..open()
                    },
                ),
            ] {
                let ask = wit_site::ChangeAsk {
                    filter,
                    ..changes_ask(files, None)
                };
                let (got, asked) = through(vec![answered(200, &[], &three)], || {
                    Board::default().open_changes(ask, 50)
                });
                let got = got.map(|items| items.into_iter().map(|i| i.change.no).collect());
                inconsistent(got, asked.len(), &format!("{path} {what}"));
            }
        }
        let closed_one = three_open_one_closed();
        let (got, asked) = through(vec![answered(200, &[], &closed_one)], || {
            Board::default().open_changes(changes_ask(None, Some(5)), 50)
        });
        let got = got.map(|items| items.into_iter().map(|i| i.change.no).collect());
        inconsistent(
            got,
            asked.len(),
            "open changes with siblings of another state",
        );
    }

    /// A recorded answer with the repository's id taken out, or null.
    fn without_project_id(name: &str, null: bool) -> Vec<u8> {
        let mut answer = recorded_json(name);
        drop_project_id(&mut answer, null);
        serde_json::to_vec(&answer).expect("the answer is JSON")
    }

    /// Takes the repository's id out of an answer, or sets it null.
    fn drop_project_id(answer: &mut serde_json::Value, null: bool) {
        let repository = answer["data"]["repository"]
            .as_object_mut()
            .expect("a repository");
        assert!(repository.contains_key("databaseId"));
        if null {
            repository.insert("databaseId".to_string(), serde_json::Value::Null);
        } else {
            repository.remove("databaseId");
        }
    }

    /// Every document of the changes and the board's open changes selects
    /// the repository's id, and a change reads which project each
    /// blueprint it closes is of by it: an answer without it, or with it
    /// null, cannot say which closing references are of this project, so
    /// it does not parse as its document, `Unread(Malformed)`, never a
    /// list that reads every closing reference as elsewhere. Each path:
    /// the closing blueprints filtered here (`PullsList`), the board's
    /// siblings (`BoardPulls`), the changes by number (`PullsByNumber`),
    /// and the lists the site filters (`PullsList`, `BoardPulls`,
    /// `BoardPullsFiles`).
    #[test]
    fn a_changes_answer_without_its_project_id_is_malformed() {
        let widget = "code-host/widget/changes-OPEN_CLOSED_MERGED.json";
        let three = "board/three-open/pulls-first.json";
        let all = || change_filter(world::ChangeStates::All);
        for null in [false, true] {
            let mut got: Vec<(&str, Result<usize, wit_site::Outcome>, usize)> = Vec::new();
            let closing = wit_site::ChangeFilter {
                closing: vec!["7".to_string()],
                ..all()
            };
            let (read, asked) = through(
                vec![answered(200, &[], &without_project_id(widget, null))],
                || CodeHost::default().changes(closing, 100),
            );
            got.push(("closing", read.map(|c| c.len()), asked.len()));
            let (read, asked) = through(
                vec![answered(200, &[], &without_project_id(widget, null))],
                || CodeHost::default().changes(all(), 100),
            );
            got.push(("changes", read.map(|c| c.len()), asked.len()));
            for (files, siblings, what) in [
                (None, Some(5), "siblings"),
                (Some(10), None, "files"),
                (None, None, "open changes"),
            ] {
                let (read, asked) = through(
                    vec![answered(200, &[], &without_project_id(three, null))],
                    || Board::default().open_changes(changes_ask(files, siblings), 50),
                );
                got.push((what, read.map(|c| c.len()), asked.len()));
            }
            let mut answer: serde_json::Value =
                serde_json::from_slice(&by_number_answer(None, &[(0, number_node(21))], None))
                    .expect("the answer is JSON");
            drop_project_id(&mut answer, null);
            let body = serde_json::to_vec(&answer).expect("the answer is JSON");
            let (read, _) = by_number_read(&["21"], false, &body);
            got.push(("numbers", read.map(|c| c.len()), 1));
            for (what, read, asked) in got {
                assert_eq!(asked, 1, "{what}");
                let read = read.expect_err(what);
                assert!(
                    unread_as(&read, Unread::Malformed),
                    "{what}, null {null}: {read:?}"
                );
            }
        }
    }

    /// A merge or an update time asks the list updated newest first and
    /// is filtered here, so it is answered from a whole page alone: a
    /// page that says more follows is `Refused(Unsupported)`, asked once,
    /// never a part of the list filtered. No recording of acme/twice in
    /// that order exists (tehas-app/tehas-factory#4606), and the refusal
    /// rests on the page's word alone, not on the order of its nodes, so
    /// the law answers the host's body for the read, `PullsList` with
    /// `UPDATED_AT` `DESC` and the states asked, with the recorded first
    /// page of acme/twice.
    #[test]
    fn a_time_filtered_changes_read_refuses_a_page_that_says_more_follow() {
        let first = recording("code-host/twice/changes-OPEN.json");
        let page: serde_json::Value = serde_json::from_slice(&first).expect("the page is JSON");
        assert_eq!(
            page["data"]["repository"]["pullRequests"]["pageInfo"]["hasNextPage"],
            true
        );
        for (states, filter) in [
            (
                world::ChangeStates::All,
                wit_site::ChangeFilter {
                    merged_since: Some(JAN_3),
                    ..change_filter(world::ChangeStates::All)
                },
            ),
            (
                world::ChangeStates::Open,
                wit_site::ChangeFilter {
                    updated_since: Some(JAN_5),
                    ..change_filter(world::ChangeStates::Open)
                },
            ),
        ] {
            let body = super::recorded_transport::host_body(
                "acme",
                "twice",
                "PullsList",
                &pulls_words(states, true),
            );
            let variables = &body["variables"];
            assert_eq!(variables["order"], "UPDATED_AT");
            assert_eq!(variables["direction"], "DESC");
            assert_eq!(variables["states"], pull_states(states));
            let (got, asked) = through(vec![answered(200, &[], &first)], || {
                CodeHost::default().changes(filter, 100)
            });
            assert!(unsupported(&got), "{got:?}");
            assert_eq!(asked.len(), 1);
            assert_eq!(operation_of(&asked[0]), "PullsList");
        }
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
    use tehas_ports::{At, Passing, Sent};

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

    /// What the funnel puts in place of the status table: the table's
    /// own proof (`src/status.rs`) holds its rows, so the funnel's proof
    /// asks only what the funnel itself owes: that it hands the table's
    /// answer over whole. The stand-in is any outcome the table can name:
    /// None for the 2xx that pass to the body arm, which the funnel reads
    /// as the unread answer, and every named outcome the table's rows
    /// carry, `Spent` with the pool the funnel was given.
    fn decodes_any(
        _status: u16,
        _headers: &[(String, String)],
        _body: &[u8],
        pool: Pool,
    ) -> Option<Outcome> {
        match kani::any::<u8>() % 7 {
            0 => None,
            1 => Some(Outcome::SignedOut),
            2 => Some(Outcome::Forbidden),
            3 => Some(Outcome::NotFound),
            4 => Some(Outcome::Spent {
                pool,
                until: At::new(kani::any::<i64>()),
            }),
            5 => Some(Outcome::Unavailable {
                why: Passing::Server,
                sent: Sent::Maybe,
            }),
            _ => Some(Outcome::Unread(Unread::Malformed)),
        }
    }

    /// The outcome the funnel owes for one error of the host: the one
    /// error table's, unchanged. An answer's outcome is the table's, held
    /// by `decodes_any`, so the proof holds the funnel to naming no
    /// outcome of its own: `owed_by_the_answer`.
    fn owed(error: Error) -> world::Outcome {
        crate::bindings::outcome_to_world(failure(error).outcome)
    }

    /// Whether `got` is an outcome the funnel may answer for one reply
    /// of the host: one of the status table's named outcomes, the `Spent`
    /// carrying the pool the funnel was given, or the body arm's unread
    /// answer. Nothing else: no raw status, no invented outcome, never
    /// the world's `Conflict`.
    fn owed_by_the_answer(got: &world::Outcome, pool: world::Pool) -> bool {
        match got {
            world::Outcome::SignedOut
            | world::Outcome::Forbidden
            | world::Outcome::NotFound
            | world::Outcome::Unread(world::Unread::Malformed) => true,
            world::Outcome::Spent(spent) => spent.pool == pool,
            world::Outcome::Unavailable(unavailable) => {
                unavailable.why == world::Passing::Server && unavailable.sent == world::Sent::Maybe
            }
            _ => false,
        }
    }

    /// One request is asked of the host exactly once, as it is, and the
    /// reply reads as owed: an answer through the status table, stood in
    /// for its own proof, and an error through `transport::failure`.
    /// Every reply: any status, any error.
    #[kani::proof]
    #[kani::stub(crate::status::decode, decodes_any)]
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
        let got = crate::bindings::outcome_to_world(send(&mut host, &request, Pool::Unknown));
        assert!(host.asked == 1);
        assert!(host.as_built);
        match reply {
            Ok(_) => assert!(owed_by_the_answer(&got, world::Pool::Unknown)),
            Err(error) => assert!(same(&got, &owed(error))),
        }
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
            methods: Default::default(),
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
    /// that very request, and the reply reads as owed: an answer through
    /// the status table, stood in for its own proof, and an error through
    /// `transport::failure`. Every reply of the host.
    #[kani::proof]
    #[kani::stub(crate::routes::request, builds)]
    #[kani::stub(crate::status::decode, decodes_any)]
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
        match reply {
            Ok(_) => assert!(owed_by_the_answer(&got, world::Pool::Unknown)),
            Err(error) => assert!(same(&got, &owed(error))),
        }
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
