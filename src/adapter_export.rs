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
//! The site's five pure answers (`names_in`, `project_of`, `page`,
//! `holds_marker`, `commit_email`) build no request either: they answer
//! from the given text, the naming and this copy's own words through
//! [`crate::site_words`], the one holder of the site's text rules, and
//! the naming decides only whose short forms and pages a name can
//! stand on.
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

use crate::answer_size::{held, outgrown, Room, ANSWER_ROOM, CUT_ROOM, LIST_ROOM};
use crate::bindings::exports::tehas::adapter::site as wit_site;
use crate::bindings::tehas::adapter::outcome as world;
use crate::reads_graphql::{Asked, Slot, ALIASES};
use crate::routes::{self, no_words, Call};
use crate::status;
use crate::transport::{self, Outbound, Transport};
use crate::wit_shell::Gate;
use crate::writes_marks::mark_words;
use crate::writes_rest::{Did, Writer};
use crate::{
    change_links, ticket_closers, writes_blueprints, writes_change, writes_marks, writes_tickets,
};

mod blueprint_writes;
mod blueprints;
mod board;
mod code_host;
mod code_host_writes;
mod identity;
mod runs;
mod ticket_writes;
mod tickets;

#[cfg(test)]
mod blueprint_writes_tests;
#[cfg(test)]
mod blueprints_tests;
#[cfg(test)]
mod board_tests;
#[cfg(test)]
mod code_host_tests;
#[cfg(test)]
mod code_host_writes_tests;
#[cfg(test)]
mod guard_tests;
#[cfg(test)]
mod identity_tests;
#[cfg(test)]
mod runs_tests;
#[cfg(test)]
mod ticket_writes_tests;
#[cfg(test)]
mod tickets_tests;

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
    /// The actor the handle was opened as: `me` reads the stored query
    /// under every actor but a person's, whose own account it reads by
    /// the rest row of class person (tehas-app/tehas-plugin-github#296).
    by: Option<wit_site::Actor>,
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
    /// Whom the handle was opened by: what its reads do not tell goes by it.
    by: Option<wit_site::Actor>,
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
    /// Whom the handle was opened by: what its reads do not tell goes by it.
    by: Option<wit_site::Actor>,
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

/// The runs of the code host's automation, read only. The handle opens;
/// each read answers through the funnel ([`crate::reads_runs`]).
#[derive(Default)]
pub struct Runs {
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

#[cfg(test)]
thread_local! {
    /// The method entry of the port call in flight on this thread, as
    /// the port method opened it ([`in_call`]); None outside a call.
    static IN_CALL: std::cell::Cell<Option<&'static str>> = const { std::cell::Cell::new(None) };
}

/// One port call in flight, opened by its entry of the `methods` map in
/// `src/routes.json`. The host holds every request of a port call to
/// the routes that call's entry lists, and refuses any other before it
/// is sent (`Refused(Invalid)` in the ports' words): a method that asks
/// a route its entry does not list works over a fake that answers
/// anything and fails on the host. Every port method that has an entry
/// opens its call first, and the unit laws' host holds each request to
/// the entry in flight as the host does (`tests::faked`). A call
/// opened inside another keeps the outer one, the call the host sees.
/// The component itself holds no copy of the entries: the host reads
/// them from the table.
#[must_use]
struct InCall {
    #[cfg(test)]
    opened: bool,
}

/// Opens the port call of method entry `entry` ([`InCall`]).
fn in_call(entry: &'static str) -> InCall {
    #[cfg(test)]
    {
        let opened = IN_CALL.with(|call| {
            let open = call.get().is_none();
            if open {
                call.set(Some(entry));
            }
            open
        });
        InCall { opened }
    }
    #[cfg(not(test))]
    {
        let _ = entry;
        InCall {}
    }
}

#[cfg(test)]
impl Drop for InCall {
    fn drop(&mut self) {
        if self.opened {
            IN_CALL.with(|call| call.set(None));
        }
    }
}

/// The method entry of the port call in flight on this thread.
#[cfg(test)]
fn call_in_flight() -> Option<&'static str> {
    IN_CALL.with(std::cell::Cell::get)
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
        let answer = {
            #[cfg(test)]
            {
                let _ = self.ask;
                tests::faked(request)
            }
            #[cfg(not(test))]
            {
                (self.ask)(&mut Gate, request)
            }
        };
        // The one measure of the component stands here, behind the
        // host's answer and before any reader opens it: what the table
        // says is read as JSON and estimates past the line is refused
        // as the host itself refuses it, and never reaches a parser.
        if let Ok(answer) = &answer {
            if reads_as_json(request) {
                if let Some((bytes, estimate)) = too_large(&answer.body) {
                    // The refusal says its record once: the bytes, the
                    // estimate, and nothing of the body.
                    crate::wit_shell::tell(&format!(
                        "answer refused before the parse: {bytes} bytes, estimate {estimate} past {LINE}"
                    ));
                    return Err(transport::Error::TooLarge);
                }
            }
        }
        answer
    }
}

/// The guard's line: an answer whose estimate passes it is not opened
/// into JSON by the component. The host's own cap stands above it (an
/// answer past 16 MiB never comes in at all); this line is the
/// component's, drawn under the host's so a refused answer costs the
/// parse nothing and tells its size instead.
pub(crate) const LINE: u64 = 33_554_432;

/// Whether the answer of `request` is read as JSON by this component,
/// by the route row the mapping holds for it: a rest or graphql row
/// goes to a reader that parses it, so the measure guards it; a sink
/// row fetches raw bytes (an asset, an archive, an image) that no
/// reader opens as a tree, and a text of theirs full of braces stands
/// unrefused as itself. A path both kinds of row name is guarded: the
/// host alone sends a sink's request, so one this component sends there
/// is the parsed read (a change's read and its diff share one path). A
/// request whose rows the table names not is
/// refused by the host before any answer and guards as no JSON all the
/// same: the table, never an answer header, decides what opens.
fn reads_as_json(request: &Outbound) -> bool {
    let Some(mapping) = mapping() else {
        return false;
    };
    mapping.routes.iter().any(|route| {
        route.kind != routes::Kind::Sink
            && route.origin == request.origin
            && route.method.as_deref() == Some(request.method.as_str())
            && route.path.as_deref() == Some(request.path.as_str())
    })
}

/// The one measure of an answer's body: one pass over the bytes that
/// knows strings and their escapes counts, outside them, the opening
/// braces apart from the brackets and the commas; the estimate is
/// 3.3 times the bytes, plus 480 times the braces, plus 100 times the
/// rest, held in tenths so nothing rounds under a shape's measured
/// peak. The fit of the three numbers is the measured road of the
/// shapes: never under any shape's peak, at most about half over it.
/// Some gives the bytes and the estimate of an answer whose estimate
/// passes the line; None stands under it and goes to the parser whole.
fn too_large(body: &[u8]) -> Option<(u64, u64)> {
    let mut braces = 0u64;
    let mut rest = 0u64;
    let mut in_string = false;
    let mut escaped = false;
    for &byte in body {
        if in_string {
            if escaped {
                escaped = false;
            } else if byte == b'\\' {
                escaped = true;
            } else if byte == b'"' {
                in_string = false;
            }
            continue;
        }
        match byte {
            b'"' => in_string = true,
            b'{' => braces += 1,
            b'[' | b',' => rest += 1,
            _ => {}
        }
    }
    let bytes = body.len() as u64;
    let tenths = 33 * bytes + 4_800 * braces + 1_000 * rest;
    (tenths > 10 * LINE).then(|| (bytes, tenths.div_ceil(10)))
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
    // The three deltas answer through the cursor and readers of
    // `src/reads_delta.rs`: the tickets on the issues document alone,
    // their notes being the blueprints' comments, the changes on the
    // pull requests document beside the comments list, and the
    // blueprints on both. The paging words of the two documents are
    // the component's own, the `after` of the changes connection
    // naming the document's `$cursor`; the comments list and the
    // probes of the standing reads ask their routes as they stand.
    ServedRead {
        port: "tickets",
        method: "delta",
        operation: "DeltaIssuesCounted",
    },
    ServedRead {
        port: "code_host",
        method: "delta",
        operation: "DeltaPullsOldest",
    },
    ServedRead {
        port: "code_host",
        method: "releases",
        operation: "code_host.releases",
    },
    ServedRead {
        port: "blueprints",
        method: "delta",
        operation: "DeltaIssuesCounted",
    },
    ServedRead {
        port: "identity",
        method: "me",
        operation: "Viewer",
    },
    // The person's own read (tehas-app/tehas-plugin-github#296): the handle
    // opened as a person asks the account of its own token by the rest row
    // of class person, never the stored query; the host sends it under the
    // person's credential alone.
    ServedRead {
        port: "identity",
        method: "me-person",
        operation: "identity.me",
    },
    ServedRead {
        port: "identity",
        method: "standing",
        operation: "identity.user_by_id",
    },
    ServedRead {
        port: "identity",
        method: "standing-permission",
        operation: "identity.standing_permission",
    },
    ServedRead {
        port: "identity",
        method: "account-by-login",
        operation: "identity.user_by_login",
    },
    ServedRead {
        port: "identity",
        method: "assignable",
        operation: "identity.user_by_id",
    },
    ServedRead {
        port: "identity",
        method: "assignable-check",
        operation: "identity.assignee_check",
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
        method: "recent-tags",
        operation: "TagsByTime",
    },
    ServedRead {
        port: "code_host",
        method: "branch-checks",
        operation: "BranchChecks",
    },
    // The check suites past the first hundred, page by page. The name
    // is asked of the runs inside each suite. The suites themselves
    // take no filter by a check's name: asked so, GitHub lists no
    // suite of GitHub Actions.
    ServedRead {
        port: "code_host",
        method: "branch-checks-page",
        operation: "BranchChecksPage",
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
    // The window last of the history: the last document's own
    // cursor and the issue's number are the component's words, the
    // walk giving the number on every page and the mark the page
    // before answered, and no other word of its own.
    ServedRead {
        port: "tickets",
        method: "history-last",
        operation: "IssueEventsLast",
    },
    // The two of a history asked for the unknown kind too: beside the
    // other item types they select a ticket's move into this project.
    ServedRead {
        port: "tickets",
        method: "history-moved",
        operation: "IssueEventsMoved",
    },
    ServedRead {
        port: "tickets",
        method: "history-last-moved",
        operation: "IssueEventsLastMoved",
    },
    ServedRead {
        port: "tickets",
        method: "blockers",
        operation: "IssueBlockersCounted",
    },
    ServedRead {
        port: "tickets",
        method: "parts",
        operation: "IssuePartsCounted",
    },
    ServedRead {
        port: "tickets",
        method: "recent",
        operation: "SearchIssues",
    },
    // The walked pages of the recent read: the hundred a
    // page stands in the document's own text, the cursor and
    // the search string words the component gives itself.
    ServedRead {
        port: "tickets",
        method: "recent-pages",
        operation: "SearchIssuesPage",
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
    // The marked twin of the closed walk: the same page asked
    // under the one label the read's marks name.
    ServedRead {
        port: "tickets",
        method: "closed-since-marked",
        operation: "ClosedSinceMarked",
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
    // The names of the labels: the document of the marks, every name kept.
    ServedRead {
        port: "tickets",
        method: "label-names",
        operation: "LabelsWithIds",
    },
    // Since when each of ten tickets is a part of the parent it has.
    ServedRead {
        port: "tickets",
        method: "parts-since",
        operation: "PartsSince",
    },
    ServedRead {
        port: "tickets",
        method: "list",
        operation: "IssueList",
    },
    // The marked twin of the walked list: the same page asked
    // under the one label the read's marks name.
    ServedRead {
        port: "tickets",
        method: "list-marked",
        operation: "IssueListMarked",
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
    // The links of a change that its list did not give, asked after
    // every other request of a read.
    ServedRead {
        port: "tickets",
        method: "change-links",
        operation: "ChangeCloses",
    },
    // The open changes of the project, each with its origin and its links:
    // for a ticket whose page did not give every change.
    ServedRead {
        port: "tickets",
        method: "open-pulls",
        operation: "OpenPulls",
    },
    // Every change of one ticket, a page after the other, where the open
    // changes of the project do not say which ones the page left out.
    ServedRead {
        port: "tickets",
        method: "ticket-closers",
        operation: "TicketClosers",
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
    // The history of one body, where the histories of several are more
    // than one answer may hold.
    ServedRead {
        port: "blueprints",
        method: "body-edits-alone",
        operation: "BodyHistory",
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
        operation: "OpenWorkCounted",
    },
    ServedRead {
        port: "board",
        method: "open-work-events",
        operation: "OpenWorkEventsCounted",
    },
    ServedRead {
        port: "board",
        method: "open-work-changes",
        operation: "OpenWorkChangesCounted",
    },
    ServedRead {
        port: "board",
        method: "open-work-events-changes",
        operation: "OpenWorkEventsChangesCounted",
    },
    // The events pages of an ask for the unknown kind too.
    ServedRead {
        port: "board",
        method: "open-work-events-moved",
        operation: "OpenWorkEventsMovedCounted",
    },
    ServedRead {
        port: "board",
        method: "open-work-events-changes-moved",
        operation: "OpenWorkEventsChangesMovedCounted",
    },
    // The open changes of the project, each with its origin and its links:
    // for a ticket whose page did not give every change.
    ServedRead {
        port: "board",
        method: "open-pulls",
        operation: "OpenPulls",
    },
    // One change of the repository that the page of its ticket did not give.
    ServedRead {
        port: "board",
        method: "change-alone",
        operation: "PullByNumber",
    },
    // The issues that carry one of the labels asked, as the site narrows them.
    ServedRead {
        port: "board",
        method: "open-work-events-changes-marked",
        operation: "OpenWorkEventsChangesCountedMarked",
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
    // The board realm: the closed queue page and its closers twin,
    // the component naming the stamp and the page cursor, the host
    // filling the repository.
    ServedRead {
        port: "board",
        method: "closed-work",
        operation: "BoardClosedCounted",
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
    // The same two lists, each at the page size the walk names, without the
    // merge state and the counts of files and lines.
    ServedRead {
        port: "code_host",
        method: "changes-page",
        operation: "PullsListPage",
    },
    ServedRead {
        port: "board",
        method: "closed-work-closers",
        operation: "BoardClosedClosersCounted",
    },
    ServedRead {
        port: "code_host",
        method: "changes-viewer",
        operation: "PullsListViewer",
    },
    ServedRead {
        port: "code_host",
        method: "changes-viewer-page",
        operation: "PullsListViewerPage",
    },
    // The board realm: a target's tickets every state and the closers
    // twin, the component naming the page cursor, the host filling
    // the repository and the milestone of the call in flight.
    ServedRead {
        port: "board",
        method: "target-work",
        operation: "BoardTargetCounted",
    },
    ServedRead {
        port: "code_host",
        method: "changes-numbers",
        operation: "PullsByNumber",
    },
    ServedRead {
        port: "board",
        method: "target-work-closers",
        operation: "BoardTargetClosersCounted",
    },
    ServedRead {
        port: "code_host",
        method: "changes-numbers-viewer",
        operation: "PullsByNumberViewer",
    },
    // The window last of the activity: same, the walk of the
    // change's events carrying its own page mark.
    ServedRead {
        port: "code_host",
        method: "activity-last",
        operation: "PullEventsLast",
    },
    // A change's files past the first page, the change's number and
    // the page cursor the component's own words of the walk.
    ServedRead {
        port: "board",
        method: "open-changes-more-files",
        operation: "BoardMoreFiles",
    },
    ServedRead {
        port: "code_host",
        method: "activity",
        operation: "PullEvents",
    },
    // One change by its number, for a named number the open list
    // never showed: the number the component's own word.
    ServedRead {
        port: "board",
        method: "open-changes-one",
        operation: "BoardOnePull",
    },
    // The changes with their bodies, each on the Bodies twin of the
    // document its filter reads on.
    ServedRead {
        port: "code_host",
        method: "changes-bodies",
        operation: "PullsListBodies",
    },
    // The same two lists, each at the page size the walk names.
    ServedRead {
        port: "code_host",
        method: "changes-bodies-page",
        operation: "PullsListBodiesPage",
    },
    // A kept change's events for the whole window, the number the
    // component's own word.
    ServedRead {
        port: "board",
        method: "open-changes-events",
        operation: "PullEvents",
    },
    ServedRead {
        port: "code_host",
        method: "changes-viewer-bodies",
        operation: "PullsListViewerBodies",
    },
    ServedRead {
        port: "code_host",
        method: "changes-viewer-bodies-page",
        operation: "PullsListViewerBodiesPage",
    },
    // A kept change's events for a last window, walked back from the
    // newest, the number and the cursor the component's own words.
    ServedRead {
        port: "board",
        method: "open-changes-events-last",
        operation: "PullEventsLast",
    },
    ServedRead {
        port: "code_host",
        method: "changes-numbers-bodies",
        operation: "PullsByNumberBodies",
    },
    // The blueprint a change closes: the blueprint and its ticket's
    // digest of the one rest read, the number the component's own word.
    ServedRead {
        port: "board",
        method: "open-changes-blueprint",
        operation: "issues.get",
    },
    ServedRead {
        port: "code_host",
        method: "changes-numbers-viewer-bodies",
        operation: "PullsByNumberViewerBodies",
    },
    // One change of several asked by number, where one answer for them all
    // was refused.
    ServedRead {
        port: "code_host",
        method: "changes-number-alone",
        operation: "PullByNumber",
    },
    // The links of a change that its list did not give, asked after
    // every other request of a read.
    ServedRead {
        port: "code_host",
        method: "change-links",
        operation: "ChangeCloses",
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
    // The one read of the repository a closer's 404 takes, to tell
    // the issue's absence from a refused read.
    // (tehas-app/tehas-factory#4083)
    ServedRead {
        port: "board",
        method: "open-changes-seen",
        operation: "repos.get",
    },
    ServedRead {
        port: "code_host",
        method: "remote",
        operation: "repos.get",
    },
    // The links of a change that its list did not give, asked after
    // every other request of a read.
    ServedRead {
        port: "board",
        method: "change-links",
        operation: "ChangeCloses",
    },
    ServedRead {
        port: "blueprints",
        method: "blueprint",
        operation: "issues.get",
    },
    ServedRead {
        port: "blueprints",
        method: "blueprint-edit",
        operation: "IssueText",
    },
    ServedRead {
        port: "blueprints",
        method: "blueprint-notes",
        operation: "tickets.notes",
    },
    ServedRead {
        port: "blueprints",
        method: "blueprint-comment-edits",
        operation: "IssueCommentEdits",
    },
    ServedRead {
        port: "blueprints",
        method: "comments",
        operation: "issues.get",
    },
    ServedRead {
        port: "blueprints",
        method: "comments-edits",
        operation: "IssueCommentEdits",
    },
    ServedRead {
        port: "blueprints",
        method: "comments-edits-page",
        operation: "IssueCommentEditsPage",
    },
    ServedRead {
        port: "tickets",
        method: "ticket",
        operation: "issues.get",
    },
    // The count the window last of the notes starts its walk on:
    // the issue's rest read, whose comment count says the page.
    ServedRead {
        port: "tickets",
        method: "notes-last",
        operation: "issues.get",
    },
    // The comments list of the two deltas that carry comments, and
    // the issue read a comment's item is probed by when the pages
    // this pass read did not carry it: the standing rows of the
    // blueprint read answer the probe itself.
    ServedRead {
        port: "blueprints",
        method: "delta-comments",
        operation: "deltas.comments",
    },
    ServedRead {
        port: "tickets",
        method: "ticket-beside",
        operation: "IssueFirstCounted",
    },
    // The comments list of the changes delta, and the pull request
    // read a comment's item is probed by when the pages this pass
    // read did not carry it: the standing row of the change read
    // answers the probe itself.
    ServedRead {
        port: "code_host",
        method: "delta-comments",
        operation: "deltas.comments",
    },
    // The page of a delta's list that takes its size, asked only
    // where the page of a hundred got no answer.
    ServedRead {
        port: "tickets",
        method: "delta-page",
        operation: "DeltaIssuesPageCounted",
    },
    // The digest's beside with the whole window's one history
    // page, one answer; the pages document's cursor stays the
    // host's null, as the ticket call carries none, and the walk
    // reads on from there on the history's own document.
    ServedRead {
        port: "tickets",
        method: "ticket-pages-whole",
        operation: "IssueFirstWholeCounted",
    },
    ServedRead {
        port: "blueprints",
        method: "delta-page",
        operation: "DeltaIssuesPageCounted",
    },
    ServedRead {
        port: "code_host",
        method: "delta-page",
        operation: "DeltaPullsOldestPage",
    },
    // The digest's beside with the last window's newest page,
    // one answer; the walk of the history carries the mark from
    // there on the walked document.
    ServedRead {
        port: "tickets",
        method: "ticket-pages-last",
        operation: "IssueFirstLastCounted",
    },
    // Each comment by its REST number, the number the comment writes
    // take.
    ServedRead {
        port: "blueprints",
        method: "comments-by-id",
        operation: "comments.get",
    },
    ServedRead {
        port: "blueprints",
        method: "comments-by-id-edits",
        operation: "IssueCommentEdits",
    },
    // The batch of single reads the factory's port makes: one
    // blueprint read a number, in the order asked, each number with
    // its own answer.
    ServedRead {
        port: "blueprints",
        method: "several",
        operation: "issues.get",
    },
    // The one read of the repository a ticket's 404 takes, to tell the
    // issue's absence from a refused read (tehas-app/tehas-factory#4083).
    ServedRead {
        port: "tickets",
        method: "ticket-seen",
        operation: "repos.get",
    },
    // The blueprint read at the depth of no notes; the body's files
    // are read out of it by the site's rule for its links, with no
    // request of their own.
    ServedRead {
        port: "blueprints",
        method: "attachments",
        operation: "issues.get",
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
    // The file of the site's own store: the sink answers the request
    // that fetches the bytes and never holds them, on the factory's
    // credential, for a private project's file answers to it alone.
    ServedRead {
        port: "blueprints",
        method: "fetch-assets",
        operation: "blueprints.user_asset",
    },
    ServedRead {
        port: "blueprints",
        method: "fetch-files",
        operation: "blueprints.user_file",
    },
    ServedRead {
        port: "blueprints",
        method: "fetch-repo-assets",
        operation: "blueprints.repo_asset",
    },
    ServedRead {
        port: "blueprints",
        method: "fetch-repo-files",
        operation: "blueprints.repo_file",
    },
    ServedRead {
        port: "blueprints",
        method: "fetch-images",
        operation: "blueprints.image",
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
        method: "change-comment-edits",
        operation: "IssueCommentEdits",
    },
    ServedRead {
        port: "code_host",
        method: "change-comment-edits-page",
        operation: "IssueCommentEditsPage",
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
    ServedRead {
        port: "code_host",
        method: "conversation-edits",
        operation: "IssueCommentEdits",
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
    // The checks of a commit over the rest API: the runs, the
    // statuses, and the one read of the workflow runs that names
    // the workflow and event of each suite of GitHub Actions.
    ServedRead {
        port: "code_host",
        method: "checks",
        operation: "commits.check_runs",
    },
    ServedRead {
        port: "code_host",
        method: "checks-statuses",
        operation: "commits.statuses",
    },
    ServedRead {
        port: "code_host",
        method: "checks-workflows",
        operation: "actions.workflow_runs",
    },
    // The board's work item of one ticket: the ticket read's own, the
    // board's name for them.
    ServedRead {
        port: "board",
        method: "work-item",
        operation: "issues.get",
    },
    // The contents of one file at one revision over the rest API:
    // the contents read by path with the revision whole under
    // `ref`, and the git blob by the sha the first answer names
    ServedRead {
        port: "code_host",
        method: "file",
        operation: "contents.get",
    },
    ServedRead {
        port: "code_host",
        method: "file-blob",
        operation: "git.blob.get",
    },
    ServedRead {
        port: "board",
        method: "work-item-beside",
        operation: "IssueFirstCounted",
    },
    ServedRead {
        port: "board",
        method: "work-item-edit",
        operation: "IssueText",
    },
    ServedRead {
        port: "board",
        method: "work-item-seen",
        operation: "repos.get",
    },
    // Whether the account may write on the instance's own
    // repository, over the collaborator permission route the
    // identity realm registered: `role_name` answers first, the
    // legacy permission word only where it is absent
    ServedRead {
        port: "code_host",
        method: "may-write",
        operation: "identity.permission",
    },
    // The account read of the filed read: the login under which
    // the list is asked, the stable id having named the account
    // first (tehas-plugin-github#104).
    ServedRead {
        port: "tickets",
        method: "filed-by-account",
        operation: "identity.user_by_id",
    },
    ServedRead {
        port: "board",
        method: "work-item-events",
        operation: "IssueEventsLast",
    },
    ServedRead {
        port: "tickets",
        method: "filed-by",
        operation: "tickets.filed_by",
    },
    ServedRead {
        port: "board",
        method: "work-item-events-moved",
        operation: "IssueEventsLastMoved",
    },
    ServedRead {
        port: "board",
        method: "work-item-closers",
        operation: "IssuesWithClosers",
    },
    ServedRead {
        port: "tickets",
        method: "find-marked",
        operation: "tickets.find_marked",
    },
    ServedRead {
        port: "board",
        method: "work-item-every-closer",
        operation: "OneTicketClosers",
    },
    // Several tickets in one question; what one needs beside it is asked
    // by its own documents, as the work item asks them.
    ServedRead {
        port: "board",
        method: "work-items",
        operation: "WorkItemsCounted",
    },
    // Every change of one ticket, a page after the other, where the open
    // changes of the project do not say which ones the page left out.
    ServedRead {
        port: "board",
        method: "ticket-closers",
        operation: "TicketClosers",
    },
    ServedRead {
        port: "tickets",
        method: "find-marked-issue",
        operation: "tickets.find_marked_issue",
    },
    ServedRead {
        port: "tickets",
        method: "find-marked-comments",
        operation: "tickets.find_marked_comments",
    },
    ServedRead {
        port: "tickets",
        method: "find-marked-edit",
        operation: "IssueText",
    },
    ServedRead {
        port: "tickets",
        method: "note-edits",
        operation: "IssueCommentEdits",
    },
    ServedRead {
        port: "tickets",
        method: "note-edits-page",
        operation: "IssueCommentEditsPage",
    },
    ServedRead {
        port: "tickets",
        method: "find-marked-note-edits",
        operation: "IssueCommentEdits",
    },
    ServedRead {
        port: "tickets",
        method: "note-edits-comment",
        operation: "comments.get",
    },
    ServedRead {
        port: "tickets",
        method: "find-marked-standing",
        operation: "identity.permission",
    },
    // The diff of a change, a sink on the path of the pull request's
    // own read: the row's `accept` is what asks for the diff.
    ServedRead {
        port: "code_host",
        method: "diff",
        operation: "code_host.diff",
    },
    // The ways the project's settings let a change merge, three words
    // of the repository's own read.
    ServedRead {
        port: "code_host",
        method: "merge-ways",
        operation: "repos.get",
    },
    // The runs of GitHub Actions: a list and one run, each beside the
    // refs that tell a branch's run from a tag's.
    ServedRead {
        port: "runs",
        method: "recent",
        operation: "actions.workflow_runs",
    },
    ServedRead {
        port: "runs",
        method: "recent-refs",
        operation: "git.matching_refs",
    },
    ServedRead {
        port: "runs",
        method: "run",
        operation: "actions.run",
    },
    ServedRead {
        port: "runs",
        method: "run-refs",
        operation: "git.matching_refs",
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

/// The caller's words of one page of the notes walk: the number of the
/// ticket, the one template variable the route asks of the caller, and
/// the page number under the route's listed keys, beside the page size
/// that is the route's own fixed word of a hundred. A ticket named by a
/// key and not a number, or by a number that does not keep the
/// mapping's `number` rule, gives no word for `number`: the request
/// cannot be built, the funnel answers the ports' `Refused(Invalid)`
/// and the host is never asked, fail closed (10.2).
fn notes_page_words(key: &wit_site::TicketKey, page: usize) -> Call {
    let arguments = match key {
        wit_site::TicketKey::Number(number) if routes::check_value("number", number).is_ok() => {
            vec![("number".to_string(), number.clone())]
        }
        wit_site::TicketKey::Number(_) | wit_site::TicketKey::Key(_) => Vec::new(),
    };
    Call {
        arguments,
        query: vec![
            ("per_page".to_string(), PAGE_SIZE_MAX.to_string()),
            ("page".to_string(), page.to_string()),
        ],
        variables: Vec::new(),
        body: None,
        trigger: None,
    }
}

/// The caller's words of one page of the releases read: the size of
/// the page and its number, under the route's listed keys; the route
/// holds no template variable of the caller's. The size arrives clamped
/// by the walk, never zero, never past the hundred GitHub answers.
fn releases_words(size: u32, page: usize) -> Call {
    Call {
        arguments: Vec::new(),
        query: vec![
            ("per_page".to_string(), size.to_string()),
            ("page".to_string(), page.to_string()),
        ],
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

/// The caller's word of a diff's limit: a decimal above 0 that the port's
/// 64 bits hold. One past the route's own byte limit is no bad word, as
/// it is for [`sink_limit`]: the port's law asks a whole diff under the
/// largest limit there is, and the host holds the stream to the smaller
/// of the two, so a longer diff is its `Unread(TooLarge)`.
fn diff_limit(limit: &str) -> Result<(), Refusal> {
    let digits = limit.bytes().all(|b| b.is_ascii_digit());
    match limit.parse::<u64>() {
        Ok(asked) if digits && asked > 0 => Ok(()),
        _ => Err(Refusal::Invalid),
    }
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
        self.ask_told(operation, call).0
    }

    fn ask_told(
        &mut self,
        operation: &str,
        call: Call,
    ) -> (Result<crate::reads_rest::issue::Answered, Outcome>, bool) {
        let unserved = || (Err(Outcome::Refused(Refusal::Unsupported)), false);
        let Some(read) = SERVED_READS
            .iter()
            .find(|read| read.port == self.port && read.operation == operation)
        else {
            return unserved();
        };
        match serving(self.port, read.method) {
            Serving::Refused => unserved(),
            Serving::Ask { mapping, operation } => {
                let mut shell = shell(Some(Meter {
                    caller: self.caller.clone().unwrap_or_default(),
                    port: self.port.to_string(),
                    pool: pool_of(mapping, &operation),
                }));
                let (told, smaller) = ask_told(&mut shell, mapping, &operation, &call);
                (told.map(whole), smaller)
            }
        }
    }
}

thread_local! {
    /// The page sizes the deltas of this component learnt.
    static LEARNT: std::cell::Cell<crate::reads_delta::Learnt> = std::cell::Cell::default();
}

/// Reads a delta with the page sizes the ones before it learnt, and keeps
/// what it learns. The host makes one component for a connection and calls
/// it from that connection's one thread.
fn learning<R>(read: impl FnOnce(&mut crate::reads_delta::Learnt) -> R) -> R {
    let mut learnt = LEARNT.get();
    let told = read(&mut learnt);
    LEARNT.set(learnt);
    told
}

/// An asker whose questions are put in the words of their routes before
/// they are asked. The site's word that a smaller question may be answered
/// stays beside the answer.
struct Worded {
    /// The route and the words of a question.
    words: fn(&str, Call) -> (String, Call),
    asker: IssueAsk,
}

impl crate::reads_rest::issue::Ask for Worded {
    fn ask(
        &mut self,
        operation: &str,
        call: Call,
    ) -> Result<crate::reads_rest::issue::Answered, Outcome> {
        self.ask_told(operation, call).0
    }

    fn ask_told(
        &mut self,
        operation: &str,
        call: Call,
    ) -> (Result<crate::reads_rest::issue::Answered, Outcome>, bool) {
        let (route, call) = (self.words)(operation, call);
        self.asker.ask_told(&route, call)
    }
}

/// The request the mapping builds for `operation` from the caller's
/// words, asked of `host` once: a 2xx answer whole, a persisted answer
/// whose body says the budget spent as the priced pool spent, and one whose
/// body is the site's refusal, errors with no data, as that refusal
/// ([`persisted_limit`]), and every other answer as the two tables read
/// it. Words the request cannot be built from answer `Refused(Invalid)`
/// and reach no host. Beside it, whether the site may answer a smaller
/// question: the answer was too large, a 502 or a 504, which GitHub gives
/// where it does not finish a large one, or past the site's resource
/// limits ([`crate::reads_graphql::past_resources`]).
fn ask_told<T: Transport>(
    host: &mut T,
    mapping: &routes::Mapping,
    operation: &str,
    call: &Call,
) -> (Result<transport::Answer, Outcome>, bool) {
    let Ok(request) = routes::request(mapping, operation, call) else {
        return (Err(Outcome::Refused(Refusal::Invalid)), false);
    };
    let answer = match host.request(&request) {
        Ok(answer) => answer,
        Err(error) => {
            let outcome = not_carried(operation, error);
            let large = outcome == Outcome::Unread(Unread::TooLarge);
            return (Err(outcome), large);
        }
    };
    let smaller =
        matches!(answer.status, 502 | 504) || crate::reads_graphql::past_resources(&answer.body);
    let pool = pool_of(mapping, operation);
    let outcome = status::decode(answer.status, &answer.headers, &answer.body, pool)
        .or_else(|| persisted_limit(mapping, operation, &answer));
    (outcome.map_or(Ok(answer), Err), smaller)
}

/// [`ask_told`] for a read of its own reader: the 2xx answer whole, its
/// headers and its body.
fn ask_answered<T: Transport>(
    host: &mut T,
    mapping: &routes::Mapping,
    operation: &str,
    call: &Call,
) -> Result<crate::reads_rest::issue::Answered, Outcome> {
    ask_told(host, mapping, operation, call).0.map(whole)
}

/// The answer as the reads of [`crate::reads_rest::issue`] take it.
fn whole(answer: transport::Answer) -> crate::reads_rest::issue::Answered {
    crate::reads_rest::issue::Answered {
        headers: answer.headers,
        body: answer.body,
    }
}

/// The documents the last release does not hold
/// (`tests/operations/released.json`), which a host whose table lacks them
/// refuses by its rule of routes.
const ADDED: [&str; 39] = [
    "BoardClosedClosersCounted",
    "BoardClosedCounted",
    "BoardTargetClosersCounted",
    "BoardTargetCounted",
    "DeltaIssuesCounted",
    "DeltaIssuesPage",
    "DeltaIssuesPageCounted",
    "DeltaPullsOldestPage",
    "IssueBlockersCounted",
    "IssueEventsLastMoved",
    "IssueEventsMoved",
    "IssueFirstCounted",
    "IssueFirstLastCounted",
    "IssueFirstWholeCounted",
    "IssuePartsCounted",
    "IssueText",
    "OpenPulls",
    "OpenWorkChangesCounted",
    "OpenWorkChangesNotesCounted",
    "OpenWorkCounted",
    "OpenWorkEventsChangesCounted",
    "OpenWorkEventsChangesCountedMarked",
    "OpenWorkEventsChangesMoved",
    "OpenWorkEventsChangesMovedCounted",
    "OpenWorkEventsChangesNotesCounted",
    "OpenWorkEventsChangesNotesCountedMarked",
    "OpenWorkEventsChangesNotesMoved",
    "OpenWorkEventsChangesNotesMovedCounted",
    "OpenWorkEventsCounted",
    "OpenWorkEventsMoved",
    "OpenWorkEventsMovedCounted",
    "OpenWorkEventsNotesCounted",
    "OpenWorkEventsNotesMoved",
    "OpenWorkEventsNotesMovedCounted",
    "OpenWorkNotesCounted",
    "PartsSince",
    "TicketClosers",
    "WorkItems",
    "WorkItemsCounted",
];

/// The outcome of a request the host did not carry
/// ([`transport::failure`]). A document of [`ADDED`] the host has no route
/// for is not served there, `Refused(Unsupported)`.
fn not_carried(operation: &str, error: transport::Error) -> Outcome {
    match error {
        transport::Error::Refused(transport::Rule::Route) if ADDED.contains(&operation) => {
            Outcome::Refused(Refusal::Unsupported)
        }
        error => transport::failure(error).outcome,
    }
}

/// The limit a persisted answer tells in its whole body: on a graphql
/// route, the spent-budget word read by
/// [`crate::reads_graphql::spent_budget`], the priced pool spent until
/// the reset the same answer gave; None on a rest answer, whose
/// limits the status table reads by its headers and its body alone,
/// and on any answer whose errors say no such word. Past that word, a
/// graphql answer of errors with no data is the site's refusal, read
/// by [`crate::reads_graphql::site_refused`]: the world's refusal has
/// no place for GitHub's error type, so the log's line names the
/// operation and the type, and never the error's message.
fn persisted_limit(
    mapping: &routes::Mapping,
    operation: &str,
    answer: &transport::Answer,
) -> Option<Outcome> {
    mapping
        .route(operation)
        .filter(|route| route.kind == routes::Kind::Graphql)
        .and_then(|_| {
            crate::reads_graphql::spent_budget(&answer.headers, &answer.body).or_else(|| {
                let (refusal, kind) = crate::reads_graphql::site_refused(&answer.body)?;
                crate::wit_shell::tell(&format!(
                    "{operation} refused by GitHub: {}",
                    kind.as_deref().unwrap_or("an error of no named type")
                ));
                Some(Outcome::Refused(refusal))
            })
        })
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

/// Where the issue documents (`IssueEvents`, `IssueBlockersCounted`,
/// `IssuePartsCounted`) ask their one ticket.
const ASKED_ISSUE: Asked = Asked::Vouched(&["repository", "issue"]);

/// Where the change's timeline document (`PullEvents`) asks its one
/// change.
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

/// The reader of the branch checks read: one page of the checks of the
/// branch's head and the name of the branch answered, or the honest
/// answer that the site holds no such branch.
fn read_head_page(
    _headers: &[(String, String)],
    body: &[u8],
) -> Got<crate::reads_graphql::HeldRef<crate::reads_graphql::HeadPage>> {
    crate::reads_graphql::head_page(body)
}

/// The reader of the note edits read: one page of the by-number comment
/// edits document, the comments it holds and the marks it carries, or
/// the honest answer that the site holds no issue or change of the
/// number asked.
fn read_note_edits(
    _headers: &[(String, String)],
    body: &[u8],
) -> Got<Option<crate::reads_graphql::EditsPage>> {
    crate::reads_graphql::edits_page(body)
}

/// The reader of the blockers read: what the ticket waits on, whole,
/// beside the number of the issue answered.
fn read_blockers(
    _headers: &[(String, String)],
    body: &[u8],
) -> Got<(u64, Got<wit_site::WholeBlocker>)> {
    crate::reads_graphql::blockers_numbered(body)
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

/// The reader of the kinds read: the types of ticket the site holds.
fn read_kinds(_headers: &[(String, String)], body: &[u8]) -> Got<wit_site::WholeKind> {
    crate::reads_graphql::kinds(body)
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

/// The reader of the changes by number, on a Bodies document.
fn read_pulls_by_number_bodies(
    _headers: &[(String, String)],
    body: &[u8],
) -> Got<(Option<u64>, Vec<Slot<wit_site::ChangeDigest>>)> {
    crate::reads_graphql::pulls_by_number_bodies(body)
}

/// The reader of the changes by number: the account asking where the
/// document asks it, beside each alias's slot.
fn read_pulls_by_number(
    _headers: &[(String, String)],
    body: &[u8],
) -> Got<(Option<u64>, Vec<Slot<wit_site::ChangeDigest>>)> {
    crate::reads_graphql::pulls_by_number(body)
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

/// What the reads of a handle opened by `by` do not tell: nothing for the
/// factory's own account, by its own token or a given one, and for every
/// other, a person among them, all that this world has a word for.
fn untold(by: Option<&wit_site::Actor>) -> Vec<wit_site::Untold> {
    match by {
        Some(wit_site::Actor::Ours(_) | wit_site::Actor::Given(_)) => Vec::new(),
        _ => vec![wit_site::Untold::TextEdits, wit_site::Untold::Closes],
    }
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

/// The one ask of the funnel that answers a value: the 2xx answer of
/// [`ask_told`] read by `read`, its unread word for a body that does not
/// decode. A single keyed read names where it `asked` its one item: a 2xx
/// answer that is the site's word that it holds nothing there
/// ([`crate::reads_graphql::holds_none`]) is the ports' `NotFound`,
/// before the reader reads. Beside it, whether a smaller question may be
/// answered, as [`ask_told`] says it.
fn ask_value<T: Transport, V>(
    host: &mut T,
    mapping: &routes::Mapping,
    operation: &str,
    call: &Call,
    asked: Option<Asked>,
    read: Reader<V>,
) -> (Result<V, Outcome>, bool) {
    let (told, smaller) = ask_told(host, mapping, operation, call);
    let none = |body: &[u8]| asked.is_some_and(|at| crate::reads_graphql::holds_none(body, at));
    let value = told.and_then(|answer| match none(&answer.body) {
        true => Err(Outcome::NotFound),
        false => read(&answer.headers, &answer.body).map_err(Outcome::Unread),
    });
    (value, smaller)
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
/// world name themselves, and each write resource names the port of the
/// realm it writes; no other word is one the host holds as known. The
/// world has no word for the runs: a host reads the unknown word on a
/// runs handle as the runs' own.
fn port_word(port: &str) -> world::PortName {
    match port {
        "tickets" => world::PortName::Tickets,
        "blueprints" => world::PortName::Blueprints,
        "code_host" => world::PortName::CodeHost,
        "identity" => world::PortName::Identity,
        "board" => world::PortName::Board,
        "ticket_writes" => world::PortName::Tickets,
        "blueprint_writes" => world::PortName::Blueprints,
        "code_host_writes" => world::PortName::CodeHost,
        _ => world::PortName::Unknown,
    }
}

/// The number of a key by [`Handle::asked_number`]'s rule, or the refusal
/// of it.
fn number_word(number: Option<&str>) -> Result<u64, Refusal> {
    let word = number.ok_or(Refusal::Unsupported)?;
    match (routes::check_value("number", word), word.parse::<u64>()) {
        (Ok(()), Ok(number)) => Ok(number),
        _ => Err(Refusal::Invalid),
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

    /// The caller's words of the site's search read: the search string
    /// the component composes itself ([`crate::reads_lists::compose_search`])
    /// from the caller's `words`, the place of `within` and the state
    /// of `open`, the repository qualifier of the named instance first
    /// and whole, given under the document's one adapter word `q`; the
    /// host fills the `first` from the call in flight and holds the
    /// answer to it, and no `first` of the component's is ever sent.
    /// While the host names no instance no repository stands in the
    /// string: the ports' `Refused(Unsupported)` before any ask,
    /// recorded; no word of the caller, and a string past the rule for
    /// the word, are the caller's own bad input, `Refused(Invalid)`,
    /// recorded, nothing asked.
    fn search_call(
        &self,
        port: &str,
        words: &str,
        within: wit_site::Within,
        open: Option<bool>,
    ) -> Result<Call, wit_site::Outcome> {
        let refused = |refusal| Err(self.recorded(port, Outcome::Refused(refusal)));
        let Some(project) = tickets::project_word() else {
            return refused(Refusal::Unsupported);
        };
        let Some(q) = crate::reads_lists::compose_search(&project, words, within, open) else {
            return refused(Refusal::Invalid);
        };
        Ok(Call {
            arguments: Vec::new(),
            query: Vec::new(),
            variables: vec![("q".to_string(), q)],
            body: None,
            trigger: None,
        })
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
        number_word(number).map_err(|refusal| self.recorded(port, Outcome::Refused(refusal)))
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
        self.read_met(port, method, call, asked, read)
            .map_err(|outcome| self.recorded(port, outcome))
    }

    /// [`Handle::read_asked`] with nothing written to the tally: for a
    /// read that may ask again on what it met.
    fn read_met<V>(
        &self,
        port: &str,
        method: &str,
        call: Call,
        asked: Option<Asked>,
        read: Reader<V>,
    ) -> Result<V, Outcome> {
        self.read_told(port, method, call, asked, read).0
    }

    /// [`Handle::read_met`] beside the word whether a smaller question may
    /// be answered ([`ask_told`]).
    fn read_told<V>(
        &self,
        port: &str,
        method: &str,
        call: Call,
        asked: Option<Asked>,
        read: Reader<V>,
    ) -> (Result<V, Outcome>, bool) {
        match serving(port, method) {
            Serving::Refused => (Err(Outcome::Refused(Refusal::Unsupported)), false),
            Serving::Ask { mapping, operation } => {
                let mut shell = shell(Some(Meter {
                    caller: self.caller().cloned().unwrap_or_default(),
                    port: port.to_string(),
                    pool: pool_of(mapping, &operation),
                }));
                ask_value(&mut shell, mapping, &operation, &call, asked, read)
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

    /// The numbers of the ten keys at most a call takes, before any
    /// request: more keys, and a word that is no number, are
    /// `Refused(Invalid)`, a key that is no number `Refused(Unsupported)`.
    fn asked_numbers(&self, port: &str, keys: &[wit_site::TicketKey]) -> Answer<Vec<u64>> {
        if keys.len() > ALIASES {
            return Err(self.recorded(port, Outcome::Refused(Refusal::Invalid)));
        }
        keys.iter()
            .map(|key| self.asked_number(port, ticket_number(key)))
            .collect()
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
    /// `NotFound`, as a status 404 or 410 does; a node naming another
    /// number than the key at its alias is `Unread(Inconsistent)` for
    /// that key alone, and the other keys keep their answers. A node
    /// whose number does not parse, an answer that leaves an asked key
    /// out, or one that holds an alias past the keys fails the read,
    /// `Unread(Malformed)`. A failed read,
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
        self.batch_met(port, method, no_words(), keys, number, read)
            .map_err(|outcome| self.recorded(port, outcome))
    }

    /// [`Handle::batch`] with the component's own words of the call and
    /// nothing written to the tally: for a read that may ask again on
    /// what it met.
    fn batch_met<K, V>(
        &self,
        port: &str,
        method: &str,
        call: Call,
        keys: &[K],
        number: impl Fn(&K) -> Option<&str>,
        read: Reader<Vec<Slot<V>>>,
    ) -> Result<Vec<(K, Answer<V>)>, Outcome>
    where
        K: Clone,
    {
        if keys.is_empty() {
            return Ok(Vec::new());
        }
        if keys.len() > ALIASES {
            return Err(Outcome::Refused(Refusal::Invalid));
        }
        let mut numbers = Vec::with_capacity(keys.len());
        for key in keys {
            numbers.push(number_word(number(key)).map_err(Outcome::Refused)?);
        }
        let slots = self.read_met(port, method, call, Some(NO_PROJECT), read)?;
        let malformed = || Err(Outcome::Unread(Unread::Malformed));
        let mut answers = Vec::with_capacity(keys.len());
        for (index, slot) in slots.into_iter().enumerate() {
            match (keys.get(index), slot) {
                (None, Slot::Absent) => {}
                (Some(key), Slot::NotFound) => answers.push((
                    key.clone(),
                    Err(crate::bindings::outcome_to_world(Outcome::NotFound)),
                )),
                (Some(key), Slot::Node(named, value)) => match named.parse::<u64>() {
                    Ok(named) if named == numbers[index] => {
                        answers.push((key.clone(), entry_answer(value)));
                    }
                    Ok(_) => answers.push((
                        key.clone(),
                        Err(crate::bindings::outcome_to_world(Outcome::Unread(
                            Unread::Inconsistent,
                        ))),
                    )),
                    Err(_) => return malformed(),
                },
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
    Runs,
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
    type Runs = Runs;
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
    /// write, and `""` for a project's own, of the three 1.0 forms or
    /// not: the frozen port rule (tehas-factory console/ports/src/
    /// marker.rs at writable, console/ports/src/site.rs at marker_text)
    /// keeps a project's served text the consumer's, its words riding
    /// the comment's raw body. The write road ([`marked_with`],
    /// `markers_edit::render`) is what writes their bytes.
    fn marker_text(marker: wit_site::Marker) -> String {
        match marker {
            wit_site::Marker::Project(_) => String::new(),
            _ => MARKER_RENDER(&marker).unwrap_or_default(),
        }
    }

    /// The items `text` names, in the order they stand: whole pages on
    /// the site's host and the site's short forms, each with the page a
    /// person opens the item at and its byte range in the text. The
    /// site's own project is the named instance: with no naming there
    /// is no own project, so a bare `#7` names nothing while an
    /// `owner/name#7` and a whole page name their own. Nothing is asked
    /// of the site: a text names what it names, and no answer here says
    /// an item stands.
    fn names_in(text: String) -> Vec<wit_site::Named> {
        let own = instance().map_or_else(String::new, |words| {
            let (owner, name) = words.words();
            format!("{owner}/{name}")
        });
        // The whole or nothing: a name whose range no word of the
        // answer can carry leaves the text unnamed, as a name outside
        // the text does.
        crate::site_words::named(&text, &own)
            .into_iter()
            .map(|name| {
                Some(wit_site::Named {
                    project: name.project,
                    here: name.own,
                    item: match name.item {
                        crate::site_words::Item::Ticket(number) => {
                            wit_site::Item::Ticket(wit_site::TicketKey::Number(number.to_string()))
                        }
                        crate::site_words::Item::Change(number) => {
                            wit_site::Item::Change(number.to_string())
                        }
                    },
                    link: name.link,
                    at: u32::try_from(name.at).ok()?,
                    len: u32::try_from(name.len).ok()?,
                })
            })
            .collect::<Option<Vec<_>>>()
            .unwrap_or_default()
    }

    /// The project a git remote names on the site's host: the five
    /// forms the site documents for itself, one trailing `/` and one
    /// `.git` taken off, white space trimmed and the case of the two
    /// words kept. A remote of another host, of a port or a user it
    /// does not document, and of a path that is no `owner/name` names
    /// nothing: what this copy does not read, it never guesses.
    fn project_of(remote: wit_site::GitRemote) -> Option<wit_site::ProjectName> {
        crate::site_words::remote_project(&remote)
    }

    /// The address of a page of the named instance: the project's own
    /// page, and its tickets narrowed as the filter says, the filter
    /// spelled by the one search-word builder the list reads use, so
    /// the page shows what the reads of the same filter answer. None
    /// with no naming, for a page this copy does not know, and for a
    /// filter its page cannot say: the blocker, the parent and the
    /// mention ask items no page qualifier carries, and a mark, kind or
    /// target the table and the mapping cannot spell is no page either.
    fn page(page: wit_site::SitePage) -> Option<wit_site::WebLink> {
        let words = instance()?;
        let (owner, name) = words.words();
        let project = format!("{owner}/{name}");
        match page {
            wit_site::SitePage::Project => {
                crate::site_words::page_link(&project, &crate::site_words::Page::Project)
            }
            wit_site::SitePage::Tickets(filter) => {
                // A target names no page word either: the page spells
                // a milestone by title alone, and this copy holds no
                // host to ask the site for the title.
                if filter.blocker.is_some()
                    || filter.part.is_some()
                    || filter.mention.is_some()
                    || filter.target.is_some()
                {
                    return None;
                }
                let query = crate::reads_lists::search_words(Some(&project), &filter, false, None)?;
                crate::site_words::page_link(&project, &crate::site_words::Page::Tickets(query))
            }
            wit_site::SitePage::Unknown => None,
        }
    }

    /// Whether `text` holds a marker of ours in any form, so it may not
    /// be written out as it stands: the crate's one check, a wrapper of
    /// ours anywhere and anything its reader reports as a marker, bare
    /// and in code too. The safe word holds where the check cannot read
    /// the text clean: a text that cannot be told holds one.
    fn holds_marker(text: String) -> bool {
        crate::site_words::holds_marker(&text)
    }

    /// The address git records for `who`'s commits: the site's noreply
    /// form, the account's stable id and its login joined as the site
    /// spells them. None where the site gives the account no id, as for
    /// a deleted one: no address stands of no id.
    fn commit_email(who: wit_site::Account) -> Option<String> {
        let id = who.id?;
        Some(crate::site_words::commit_address(&id, &who.login))
    }
}

/// Whether the pulls list (`PullsList`) can express a change filter,
/// decided before any request, as [`filter_carried`] decides a ticket
/// filter: `Refused(Invalid)` for a mark of no word, the caller's own
/// bad input. The document carries the states, the head and the marks,
/// any number of them (its labels take a change carrying any of
/// several, where the filter's `carrying` means every one, so more
/// marks than one are filtered here, [`change_taken`] holding each
/// page's changes to every mark asked), and the component filters an
/// author, closing blueprints, a merge or an update time and numbers on
/// the fields its documents select ([`change_taken`]). The board's open
/// changes decide their own carry ([`changes_carried`] in
/// [`crate::adapter_export::board`]).
fn change_filter_carried(filter: &wit_site::ChangeFilter) -> Result<(), Refusal> {
    if filter
        .carrying
        .iter()
        .any(|mark| crate::table::mark_name(mark).is_empty())
    {
        return Err(Refusal::Invalid);
    }
    // The words the component filters by are decided here, before any
    // request: a closing word or an account id that is no number asks a
    // list no answer could come back as, so it is the caller's own bad
    // input, `Refused(Invalid)` with nothing sent.
    for no in &filter.closing {
        if routes::check_value("number", no).is_err() || no.parse::<u64>().is_err() {
            return Err(Refusal::Invalid);
        }
    }
    if let Some(world::Author::Account(id)) = &filter.author {
        if routes::check_value("bigid", id).is_err() || id.parse::<u64>().is_err() {
            return Err(Refusal::Invalid);
        }
    }
    Ok(())
}

/// Whether the component filters a change filter's list itself: an
/// author, closing blueprints, a merge time or an update time, which no
/// pulls document carries as a variable, and more marks than one, whose
/// every-one meaning the site's labels word cannot express (it takes a
/// change carrying any of several). Such a list is answered by the walk
/// of its pages ([`crate::reads_changes::changes`]): the component keeps
/// from every page what [`change_taken`] takes, the site narrowing the
/// pages by what its words can say.
fn filtered_by_the_component(filter: &wit_site::ChangeFilter) -> bool {
    filter.author.is_some()
        || !filter.closing.is_empty()
        || filter.merged_since.is_some()
        || filter.updated_since.is_some()
        || filter.carrying.len() > 1
}

/// Makes `changes` whole where their lists gave not all their links, and
/// tells the log of those that are not ([`change_links::read_links`]). What
/// it gives are the changes not whole that must not be left out.
fn links_settled<A: crate::reads_rest::issue::Ask>(
    host: &mut A,
    changes: Vec<&mut wit_site::ChangeDigest>,
    read: change_links::Read,
) -> Result<change_links::Kept, Outcome> {
    let settled = change_links::read_links(host, changes, read);
    if let Some(line) = &settled.told {
        crate::wit_shell::tell(line);
    }
    settled.failed.map_or(Ok(settled.cut), Err)
}

/// Tells the log of the tickets of `forks`, which have more changes from
/// forks than they give, and of those that `settled` cut.
fn tell_tickets(forks: &BTreeSet<u64>, settled: &ticket_closers::Settled) {
    if let Some(line) = ticket_closers::told(forks, settled) {
        crate::wit_shell::tell(&line);
    }
}

/// [`links_settled`] for a list that has one word for all of its changes: a
/// change that must not be left out cuts it.
fn list_settled<A: crate::reads_rest::issue::Ask>(
    host: &mut A,
    changes: Vec<&mut wit_site::ChangeDigest>,
    read: change_links::Read,
) -> Result<(), Outcome> {
    match links_settled(host, changes, read)?.is_empty() {
        true => Ok(()),
        false => Err(Outcome::Unread(Unread::Cut)),
    }
}

/// The bytes an answer of `items` has room for beside them.
fn room_beside<T: Room>(items: &[T]) -> usize {
    LIST_ROOM.saturating_sub(items.iter().map(held).sum())
}

/// A read of a list, for [`links_settled`]: `before` requests were made and
/// the answer has `room` bytes left.
fn of_list(before: usize, room: usize) -> change_links::Read {
    change_links::Read {
        before,
        named: false,
        each_asked: false,
        room,
        copies: 1,
        asks: change_links::ASKS_MAX,
    }
}

/// Whether a change filter takes `change`, as the factory's GitHub port
/// takes a pull request (its `takes`): its state among the states, its
/// author the one named (the account asking, by `viewer`, for the
/// handle's own) by id ([`same_bigid`]), its head the branch named,
/// every mark of `carrying` held, a blueprint of `closing` of this
/// project among those it closes, compared by value
/// ([`number_named`]), merged at or after `merged_since`, updated at or
/// after `updated_since`, and its number among `numbers` where they are
/// named, compared by value ([`number_named`]). The words themselves are
/// refused before any request ([`change_filter_carried`]). A change whose
/// list did not give all of its links or labels may hold the blueprint or
/// the mark asked, so it is taken by them until it is settled
/// ([`links_settled`]).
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
        Some(Author::Account(id)) => by.is_some_and(|who| same_bigid(id, who)),
    };
    let marks: Vec<String> = change.marks.iter().map(crate::table::mark_name).collect();
    let carrying = change_links::labels_missing(change)
        || filter
            .carrying
            .iter()
            .all(|mark| marks.contains(&crate::table::mark_name(mark)));
    let closing = filter.closing.is_empty()
        || change_links::marked(change)
        || change.closes.iter().any(
            |closes| matches!(closes, RefBlueprintNo::Here(no) if number_named(&filter.closing, no)),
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

/// Whether two words name one account by its stable id, compared by
/// `bigid`: each must be a word the `bigid` check admits, and the same
/// decimal once leading zeros are shed, so an id asked as `0102` is the
/// account the site answers as 102.
fn same_bigid(asked: &str, answered: &str) -> bool {
    fn shed(word: &str) -> &str {
        word.trim_start_matches('0')
    }
    routes::check_value("bigid", asked).is_ok()
        && routes::check_value("bigid", answered).is_ok()
        && shed(asked) == shed(answered)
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

/// A check decided before any request, on a handle: what it refuses is
/// recorded on the handle's tally and answered, and nothing is asked.
fn checked_on<H: Handle>(handle: &H, port: &str, check: Result<(), Refusal>) -> Answer<()> {
    check.map_err(|refusal| handle.recorded(port, Outcome::Refused(refusal)))
}

crate::bindings::export!(Site with_types_in crate::bindings);

/// The recorded transport of `tests/`, which the unit laws below replay
/// the graphql exchanges through: the host of one instance, filling a
/// persisted operation's variables from the port call in flight.
#[cfg(test)]
#[path = "../tests/made/mod.rs"]
mod made;
#[cfg(test)]
#[path = "../tests/recorded_transport/mod.rs"]
mod recorded_transport;

#[cfg(test)]
#[path = "../tests/real_table/mod.rs"]
mod real_table;

#[cfg(test)]
mod tests;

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
