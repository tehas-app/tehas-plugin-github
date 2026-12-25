//! The walk of the changes realm: the pulls list of the named project,
//! followed page by page under the cursor the last page answered. The
//! count every page stands by is the count of the one connection the
//! walk reads, a page standing by another count is the ports'
//! `Unread(Inconsistent)`, as a change number answered twice; the walk
//! ends where its count is met, and a list that never meets it is
//! `Unread(Inconsistent)` too. Between the pages of a list's twin, which
//! are more and take longer, a count may move: a change opened or closed
//! moves it, and the cursor of a list in the order of its making still
//! stands, so each change that is open all the while is read once. A
//! merge or an update time asks the list newest-edits first and stops at
//! the first change older than its stamp: the pages past it hold nothing
//! the filter can take. A list that still says more once the walk has
//! asked for [`LIST_MAX`] changes is `Unread(Cut)`, never a part of the
//! list handed over, as the list that outgrows the caller's bound is cut
//! mid-walk. A page the site gives no answer to, or one too large, is
//! asked again from the same cursor on the list's twin, which takes the
//! page size ([`twin_of`]). A page that says more follows and names no
//! cursor to continue from is no answer the document gives,
//! `Unread(Malformed)`, as a page that says more with nothing to say, as a
//! page giving more nodes than its `first`, as a node that reads whole as
//! no change. The cursor a page names is held
//! to the mapping's rule for the word before the ask that would carry
//! it: a text this component never wrote is the ports'
//! `Refused(Invalid)`, with no further request, and a cursor a page
//! names twice walks the same page again, `Unread(Inconsistent)`.
//!
//! The pure half (R13): every question goes through the `Ask` seam of
//! the issue reads, as the other realm halves ask theirs, the `after`
//! word being the component's own; the answer is read by the readers
//! here, on the same functions every graphql answer is read by. What the
//! walk keeps of each page the caller decides: the export keeps what its
//! `change_taken` takes from a list the component filters itself, and
//! keeps every change of a list the site filtered, which it then holds
//! whole to the ask. The keeps come back in the order of their numbers.

use std::collections::BTreeSet;

use tehas_ports::{Outcome, Refusal, Unread};

use crate::answer_size::{held, LIST_ROOM};
use crate::bindings::exports::tehas::adapter::site as wit_site;
use crate::change_links::left_out;
use crate::reads_graphql;
use crate::reads_graphql::Got;
use crate::reads_rest::issue::{Answered, Ask};
use crate::routes::{self, Call};
use serde_json::Value;

/// The project's pull requests, every page on the component's cursor;
/// the host fills the states, head, mark and order words of the filter
/// from the port call in flight.
pub const PULLS_LIST: &str = "PullsList";

/// The same list beside the account asking: its document names the
/// viewer, so the walk can hold the handle's own author to that id.
pub const PULLS_LIST_VIEWER: &str = "PullsListViewer";

/// The list of a read that takes bodies, on the Bodies twin of the
/// document.
pub const PULLS_LIST_BODIES: &str = "PullsListBodies";

/// The Bodies list beside the account asking.
pub const PULLS_LIST_VIEWER_BODIES: &str = "PullsListViewerBodies";

/// [`PULLS_LIST_BODIES`] with the page size a word of the walk.
pub const PULLS_LIST_BODIES_PAGE: &str = "PullsListBodiesPage";

/// [`PULLS_LIST_VIEWER_BODIES`] with the page size a word of the walk.
pub const PULLS_LIST_VIEWER_BODIES_PAGE: &str = "PullsListViewerBodiesPage";

/// [`PULLS_LIST`] with the page size a word of the walk, and without the
/// merge state and the counts of files and lines, which GitHub works out
/// for each change as it is asked: a change of it reads as one whose merge
/// state is not known and whose size is not given.
pub const PULLS_LIST_PAGE: &str = "PullsListPage";

/// [`PULLS_LIST_VIEWER`], as [`PULLS_LIST_PAGE`].
pub const PULLS_LIST_VIEWER_PAGE: &str = "PullsListViewerPage";

/// The changes one walk asks for at most, whatever its page size: the
/// list that still says more after them is cut, never read on. The cap
/// of the pages follows from it: ten of a hundred, twenty of fifty, forty
/// of 25, and 84 of twelve, which leave the call's hundred requests room.
const LIST_MAX: usize = 1000;

/// The `first` the pulls documents ask a page of: more nodes than that
/// is no answer the document can give.
const ONE_PAGE: usize = 100;

/// The page sizes the twin of a list with bodies is asked at, in order.
const SIZES_WITH_BODIES: &[usize] = &[25, 12];

/// The page sizes the twin of a list without bodies is asked at, in order.
const SIZES_WITHOUT: &[usize] = &[100, 50, 25];

/// The word the walked document takes the component's page cursor under.
const AFTER: &str = "after";

/// The word the twins of the lists take the page size under.
const FIRST: &str = "first";

/// One page of the walked pulls list: the project the answer answers by
/// its stable id, the account asking where the document names the
/// viewer, the count the connection stands by, the page's words, and the
/// page's changes, each read whole.
pub struct ChangesPage {
    /// The project the answer answers, by its stable id.
    pub here: u64,
    /// The database id of the account asking, where the document asks
    /// the viewer.
    pub viewer: Option<u64>,
    /// The count the connection stands by, the same on every page.
    pub total: u64,
    /// Whether the page says more follows.
    pub more: bool,
    /// The cursor the page names to continue from, where it names one.
    pub cursor: Option<String>,
    /// The changes of the page, each read whole.
    pub changes: Vec<wit_site::ChangeDigest>,
}

/// The reader of one walked page, the twin of the export's `Reader` for
/// a page of the walked list.
pub type PageReader = fn(&[u8]) -> Got<ChangesPage>;

/// The reader of a walked page of `PullsList` and `PullsListViewer`.
pub fn page(body: &[u8]) -> Got<ChangesPage> {
    page_answer(body, crate::reads_graphql::pull_of)
}

/// The reader of a walked page of the Bodies twins: each change with
/// its body, a node without one no answer the document gives.
pub fn page_bodies(body: &[u8]) -> Got<ChangesPage> {
    page_answer(body, crate::reads_graphql::pull_with_body)
}

/// The reader of one node of the walked page, as the graphql readers
/// read a change: whole, with its body where the document selects one.
type PullReader = fn(&Value, Option<u64>) -> Option<Got<wit_site::ChangeDigest>>;

/// The reader of one page, `pull` the change reader of its nodes. The
/// count, the page info and the nodes are the words the walked document
/// selects; an answer missing one is no answer the document gives,
/// `Unread(Malformed)`, as a node that is no object, as more nodes than
/// the document's `first`.
fn page_answer(body: &[u8], pull: PullReader) -> Got<ChangesPage> {
    let answer = reads_graphql::data(body).ok_or(Unread::Malformed)?;
    let viewer = match answer.get("viewer") {
        None | Some(Value::Null) => None,
        Some(viewer) => Some(
            viewer
                .get("databaseId")
                .and_then(Value::as_u64)
                .ok_or(Unread::Malformed)?,
        ),
    };
    let repository = answer
        .get("repository")
        .filter(|repository| repository.is_object())
        .ok_or(Unread::Malformed)?;
    // The document selects the project's id: an answer without it is no answer.
    let here = repository
        .get("databaseId")
        .and_then(Value::as_u64)
        .ok_or(Unread::Malformed)?;
    let pulls = repository
        .get("pullRequests")
        .filter(|pulls| !pulls.is_null())
        .ok_or(Unread::Malformed)?;
    let total = pulls
        .get("totalCount")
        .and_then(Value::as_u64)
        .ok_or(Unread::Malformed)?;
    let page = pulls
        .get("pageInfo")
        .filter(|page| !page.is_null())
        .ok_or(Unread::Malformed)?;
    let more = page
        .get("hasNextPage")
        .and_then(Value::as_bool)
        .ok_or(Unread::Malformed)?;
    let cursor = match page.get("endCursor") {
        None | Some(Value::Null) => None,
        Some(word) => Some(word.as_str().ok_or(Unread::Malformed)?.to_string()),
    };
    let nodes = pulls
        .get("nodes")
        .and_then(Value::as_array)
        .ok_or(Unread::Malformed)?;
    if nodes.len() > ONE_PAGE || nodes.iter().any(|node| !node.is_object()) {
        return Err(Unread::Malformed);
    }
    let mut changes = Vec::with_capacity(nodes.len());
    for node in nodes {
        changes.push(pull(node, Some(here)).ok_or(Unread::Malformed)??);
    }
    Ok(ChangesPage {
        here,
        viewer,
        total,
        more,
        cursor,
        changes,
    })
}

/// The changes of the project, walked page by page on `operation` until
/// the count is met or a time filter's stamp is passed: the keeps, in
/// the order of their numbers. `me` says the document names the viewer
/// and the handle's own author is asked, so every page must name the
/// account asking, one that names none `Unread(Malformed)`. `bound` is
/// the caller's: the keeps outgrowing it mid-walk is `Unread(Cut)`, as
/// keeps the answer has no room for ([`LIST_ROOM`]) are. A keep that would
/// be left out as it stands ([`left_out`]) does not count for the bound, so
/// the caller holds what it gives to the bound once more.
/// `takes` decides what a page leaves behind, beside the number every
/// change stands to once; the walk ends where `takes` has been asked of
/// every node, so a page read whole hands the caller the whole say of
/// the list it filtered.
pub fn changes<A: Ask>(
    host: &mut A,
    operation: &str,
    filter: &wit_site::ChangeFilter,
    me: bool,
    bound: u32,
    read: PageReader,
    takes: &mut dyn FnMut(Option<&str>, &wit_site::ChangeDigest) -> bool,
) -> Result<Vec<wit_site::ChangeDigest>, Outcome> {
    let since = filter.merged_since.max(filter.updated_since);
    let mut taken: Vec<wit_site::ChangeDigest> = Vec::new();
    let mut numbers: BTreeSet<u64> = BTreeSet::new();
    let mut cursors: BTreeSet<String> = BTreeSet::new();
    let mut total: Option<u64> = None;
    let mut here: Option<u64> = None;
    let mut viewer: Option<String> = None;
    let mut after: Option<String> = None;
    let mut rung = 0usize;
    let mut listed = 0usize;
    let mut moved = false;
    let mut room = 0usize;
    let mut placed = 0usize;
    loop {
        let (answer, size) = ask_page(host, operation, after.as_deref(), &mut rung)?;
        listed += size;
        let page = read(&answer.body).map_err(Outcome::Unread)?;
        if page.changes.len() > size {
            return Err(Outcome::Unread(Unread::Malformed));
        }
        if here.is_some_and(|want| want != page.here) {
            return Err(Outcome::Unread(Unread::Inconsistent));
        }
        here = Some(page.here);
        if total.is_some_and(|want| want != page.total) {
            // The list by its last update has no place that stands.
            if rung == 0 || since.is_some() {
                return Err(Outcome::Unread(Unread::Inconsistent));
            }
            moved = true;
        }
        total = Some(page.total);
        if me {
            let asking = page
                .viewer
                .map(|id| id.to_string())
                .ok_or(Outcome::Unread(Unread::Malformed))?;
            viewer.get_or_insert(asking);
        }
        let asking = viewer.as_deref();
        if page.more && page.changes.is_empty() {
            return Err(Outcome::Unread(Unread::Inconsistent));
        }
        let mut older = false;
        for change in page.changes {
            let number = change
                .no
                .parse::<u64>()
                .map_err(|_| Outcome::Unread(Unread::Malformed))?;
            if !numbers.insert(number) {
                return Err(Outcome::Unread(Unread::Inconsistent));
            }
            if since.is_some_and(|stamp| change.updated < stamp) {
                older = true;
                break;
            }
            if takes(asking, &change) {
                room += held(&change);
                placed += usize::from(!left_out(&change));
                taken.push(change);
                if placed > bound as usize || room > LIST_ROOM {
                    return Err(Outcome::Unread(Unread::Cut));
                }
            }
        }
        if older {
            break;
        }
        if !page.more {
            if !moved && total.is_some_and(|want| want != numbers.len() as u64) {
                return Err(Outcome::Unread(Unread::Inconsistent));
            }
            break;
        }
        let Some(next) = page.cursor else {
            return Err(Outcome::Unread(Unread::Malformed));
        };
        if !cursors.insert(next.clone()) {
            return Err(Outcome::Unread(Unread::Inconsistent));
        }
        held_cursor(&next)?;
        if listed >= LIST_MAX {
            return Err(Outcome::Unread(Unread::Cut));
        }
        after = Some(next);
    }
    taken.sort_by_key(|change| change.no.parse::<u64>().unwrap_or(u64::MAX));
    Ok(taken)
}

/// The twin of a list that takes the page size as a word, with the sizes
/// it is asked at once the list's own page of a hundred was refused. The
/// size that answered holds for the rest of the walk. The site's cursor
/// names a place in the ordered list and not a page of some size, as the
/// open work's walk rests on too, and the two documents list the same
/// changes in the same order; the numbers that stand once hold the walk to
/// it.
fn twin_of(operation: &str) -> (&str, &'static [usize]) {
    match operation {
        PULLS_LIST => (PULLS_LIST_PAGE, SIZES_WITHOUT),
        PULLS_LIST_VIEWER => (PULLS_LIST_VIEWER_PAGE, SIZES_WITHOUT),
        PULLS_LIST_BODIES => (PULLS_LIST_BODIES_PAGE, SIZES_WITH_BODIES),
        PULLS_LIST_VIEWER_BODIES => (PULLS_LIST_VIEWER_BODIES_PAGE, SIZES_WITH_BODIES),
        _ => (operation, &[]),
    }
}

/// One page of the walked list after the cursor, with the size it was
/// asked at: the document itself at its own hundred, and past a refusal a
/// smaller question may cure ([`Ask::ask_told`]) its twin at the next of
/// its sizes ([`twin_of`]). `rung` is how many refusals the walk has met.
/// Such a refusal at the smallest size is the answer, as every other
/// failure is at any size.
fn ask_page<A: Ask>(
    host: &mut A,
    operation: &str,
    after: Option<&str>,
    rung: &mut usize,
) -> Result<(Answered, usize), Outcome> {
    let (twin, sizes) = twin_of(operation);
    loop {
        let mut variables = Vec::new();
        if let Some(word) = after {
            variables.push((AFTER.to_string(), word.to_string()));
        }
        let (document, size) = match rung.checked_sub(1).and_then(|at| sizes.get(at)) {
            None => (operation, ONE_PAGE),
            Some(size) => {
                variables.push((FIRST.to_string(), size.to_string()));
                (twin, *size)
            }
        };
        let (told, smaller) = host.ask_told(document, call(variables));
        if smaller && *rung < sizes.len() {
            *rung += 1;
            continue;
        }
        return told.map(|answer| (answer, size));
    }
}

/// The words of one call of the component alone: the arguments, query
/// and body stand empty for a persisted read, as [`Call`] holds them;
/// the words a page carries are the cursor before it read and, on a
/// twin, the page size.
fn call(variables: Vec<(String, String)>) -> Call {
    Call {
        arguments: Vec::new(),
        query: Vec::new(),
        variables,
        body: None,
        trigger: None,
    }
}

/// The cursor the page before answered, held to the mapping's rule for
/// the word before any ask carries it: a text this component never
/// wrote is the ports' `Refused(Invalid)` with no further request.
fn held_cursor(word: &str) -> Result<(), Outcome> {
    routes::check_value("cursor", word).map_err(|_| Outcome::Refused(Refusal::Invalid))
}
