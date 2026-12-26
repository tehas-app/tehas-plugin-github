//! The filtered walks of the tickets realm: the narrowed list, the
//! recent search walk, the site's own count, the closed-since walk,
//! its marked twin, and the walked marks. Each asks one of the walked
//! persisted documents page by page under the cursor the last page
//! answered, the cursor, the closed stamp, the one mark's label and the
//! search string words being the component's own, named as the mapping
//! declares them; every other word of the documents is the host's,
//! filled from the port call in flight. The widened texts
//! carry the walked connection's own count: the count of every page
//! must agree with the count of the connection the walk reads, and the
//! read that cannot stand by one count across its pages is the ports'
//! `Unread(Inconsistent)`, the same word for a number answered twice.
//!
//! The parity reference is the factory's GitHub port,
//! `crates/github-client/src/ports/tickets.rs`: the list walked to its
//! end, ordered created then number, past the bound the cut word with
//! no page more asked; the recent pages read until one more than the
//! wanted are kept or the pages end, `more` told from that overshoot
//! and never from a page word alone, the first page re-read after more
//! than one page so a front that moved is no answer; the count the
//! site's own number for a filter the search words express whole; the
//! closed list kept to the tickets closed at or after the asked time,
//! the bound held last. A kind no connection document can ask is
//! answered the way the sources answer it: the component keeps what
//! the filter takes from every page it read. On the search reads the
//! kind rides the one component-named word of the search string,
//! beside the state word and the mark words: every mark repeats the
//! mark's qualifier word, one per mark; any of several joins its
//! values with commas inside one qualifier word. No boolean word is
//! ever asked. A hit of the walked search whose own repository words
//! name another project than the instance's is
//! `Unread(Inconsistent)`; a hit that names a parent answers with it,
//! held to the hit's own repository.
//!
//! Past the ten-page cap the list and the closed read are
//! `Unread(Cut)`, never a short list; the recent walk that runs past
//! the cap without one more kept than the wanted cannot tell whether
//! more stands, and reads `Unread(Inconsistent)`. A page that says
//! more follows and gives no cursor to continue from is no whole
//! answer either: `Unread(Cut)` for the lists, whose standing reads
//! answer that page so, and `Unread(Inconsistent)` for the walked
//! search, whose document always names its mark. A page cursor that
//! breaks the mapping's rule for the word is `Refused(Invalid)`
//! before the ask that would carry it, with no further request.

use std::collections::BTreeSet;

use tehas_ports::{Outcome, Refusal, Unread, ALL_MAX};

use crate::reads_graphql::Got;

use crate::bindings::exports::tehas::adapter::site as wit_site;
use crate::bindings::tehas::adapter::outcome as wit;
use crate::reads_graphql;
use crate::reads_rest::issue::Ask;
use crate::routes::{self, Call};

/// The narrowed issues list, walked page by page with the component's
/// cursor; the host fills the state and milestone words of the filter
/// from the call in flight, and knows no label word of its own. The
/// read asks it when its marks give no one name to walk under.
pub const ISSUE_LIST: &str = "IssueList";

/// The marked twin of the narrowed issues list: the same page asked
/// under the one label its `$label` names, the word the component gives
/// itself beside the cursor; the host fills the state and milestone
/// words of the filter from the call in flight. The read asks it when
/// its marks give one name to walk under, so no list of labels ever
/// stands anywhere.
pub const ISSUE_LIST_MARKED: &str = "IssueListMarked";

/// The one page of the site's search: the recent read's first page and
/// the search read's whole ask. The search string is the component's
/// own word there as on the walked pages and the count; the host fills
/// the `first` from the call in flight and holds the answer to it.
pub const SEARCH_ISSUES: &str = "SearchIssues";

/// The walked page of the site's search: the recent read's pages of a
/// hundred, the hundred standing in the document's own text, the
/// cursor and the search string words the component gives itself.
pub const SEARCH_ISSUES_PAGE: &str = "SearchIssuesPage";

/// The site's own number of a search: one ask of the count document,
/// its search string the component's word.
pub const SEARCH_COUNT: &str = "SearchCount";

/// The issues closed at or after an asked time, walked page by page
/// under the component's cursor and the component's stamp; the host
/// fills the milestone word of the filter from the call, and knows no
/// label word of its own. The read asks it when its marks give no one
/// name to walk under.
pub const CLOSED_SINCE: &str = "ClosedSince";

/// The marks the project holds (`LabelsWithIds`), walked page by page
/// under the component's cursor; the host fills the project's words
/// from the instance alone.
pub const LABELS_WITH_IDS: &str = "LabelsWithIds";

/// The marked twin of the closed walk: the same page asked under the
/// one label its `$label` names, the word the component gives itself
/// beside the cursor and the stamp; the host fills the milestone word of
/// the filter from the call. The read asks it when its marks give one
/// name to walk under, so no list of labels ever stands anywhere.
pub const CLOSED_SINCE_MARKED: &str = "ClosedSinceMarked";

/// The rest list of the project's milestones (`tickets.targets`),
/// walked page by page under the page number the component asks as a
/// key the route lists, the twin of the releases read.
pub const TARGETS: &str = "tickets.targets";

/// The largest page the site answers a rest list with.
const REST_PAGE: u32 = 100;

/// The parts document (`IssuePartsCounted`), walked page by page under the
/// mark the last page answered.
pub const PARTS: &str = "IssuePartsCounted";

/// The most pages one walk of the targets list turns, a named cap
/// beside the cap the walked documents stand under: the list that still
/// says more after that is cut, never read on.
const TARGETS_PAGES: u32 = 10;

/// The most pages one walk of a ticket's walked connection turns, the
/// parts today and any other connection the walk would take alike, the
/// one walker's own cap: the list that still says more after that is
/// cut, never read on.
const LIST_PAGES: usize = 50;

/// The most pages one walk turns, the sources' page cap: the list that
/// still says more after that is cut, never read on.
const PAGES_MAX: u32 = 10;

/// The most pages the walk of the narrowed list turns. The site narrows
/// that list by one mark at most, so a filter of any of several marks
/// reads every ticket of its state to keep a few: five thousand of them,
/// in half of the requests one call may make.
const NARROWED_PAGES: usize = 50;

/// The word each walked document takes the component's page cursor
/// under.
pub(crate) const CURSOR: &str = "cursor";

/// The word the search documents take the component's search string
/// under.
const Q: &str = "q";

/// The word the closed document takes the component's stamp under.
const SINCE: &str = "since";

/// The word the marked twins take the component's one label under.
const LABEL: &str = "label";

/// The one name the walked reads ask their marked twin under: the label
/// of the first mark of `carrying`, or of the one mark of
/// `carrying_any` where it names exactly one, spelled by
/// [`crate::table::mark_name`] as the reads spell marks when they match
/// them, and held to the table's rule for a label word. A filter of no
/// marks, an any of several, and a mark the table gives no word for each
/// give no name at all: the read then asks the plain twin, so never an
/// empty word and never a second name.
fn one_mark_name(filter: &wit_site::Filter) -> Option<String> {
    let mark = match (filter.carrying.first(), filter.carrying_any.len()) {
        (Some(first), _) => first,
        (None, 1) => filter.carrying_any.first()?,
        (None, _) => return None,
    };
    let name = crate::table::mark_name(mark);
    routes::check_value("label", &name).ok()?;
    Some(name)
}

/// Whether a digested ticket is an item of the filter asked: open or
/// closed as asked, carrying every mark of `carrying`, at least one of
/// the marks of `carrying_any` where it names any, of the kind asked,
/// and aimed at the target asked. The walks keep these alone of every
/// page they read: what no connection document can narrow, the
/// component itself keeps.
pub fn takes(filter: &wit_site::Filter, digest: &wit_site::TicketDigest) -> bool {
    filter
        .open
        .is_none_or(|open| open == matches!(digest.state, wit::TicketState::Open))
        && filter
            .carrying
            .iter()
            .all(|mark| digest.marks.iter().any(|held| same_mark(held, mark)))
        && (filter.carrying_any.is_empty()
            || filter
                .carrying_any
                .iter()
                .any(|mark| digest.marks.iter().any(|held| same_mark(held, mark))))
        && filter.kind.as_ref().is_none_or(|kind| {
            digest
                .kind
                .as_ref()
                .is_some_and(|held| same_kind(held, kind))
        })
        && filter.target.as_ref().is_none_or(|target| {
            digest
                .target
                .as_ref()
                .is_some_and(|held| held.id == *target)
        })
}

/// Whether a digested mark is the mark asked: the table's label word
/// is the site's label identity, and a mark of no word matches none.
fn same_mark(asked: &wit_site::Mark, held: &wit_site::Mark) -> bool {
    let word = crate::table::mark_name(asked);
    !word.is_empty() && word == crate::table::mark_name(held)
}

/// Whether a digested kind is the kind asked: the four the site spells
/// itself, a project's own type by its name, and the unknown alone.
fn same_kind(asked: &wit_site::Kind, held: &wit_site::Kind) -> bool {
    match (asked, held) {
        (wit_site::Kind::Feature, wit_site::Kind::Feature)
        | (wit_site::Kind::Bug, wit_site::Kind::Bug)
        | (wit_site::Kind::Task, wit_site::Kind::Task)
        | (wit_site::Kind::Epic, wit_site::Kind::Epic)
        | (wit_site::Kind::Unknown, wit_site::Kind::Unknown) => true,
        (wit_site::Kind::Other(left), wit_site::Kind::Other(right)) => left == right,
        _ => false,
    }
}

/// The ports' word for a part of the answer that is no value.
fn bad(why: Unread) -> Outcome {
    Outcome::Unread(why)
}

/// The kind's word as the site spells its issue type: the four it
/// spells itself and a project's own type by its name. The unknown
/// kind has no word the search could carry, and `None` says so.
pub fn kind_word(kind: &wit_site::Kind) -> Option<&str> {
    match kind {
        wit_site::Kind::Feature => Some("Feature"),
        wit_site::Kind::Bug => Some("Bug"),
        wit_site::Kind::Task => Some("Task"),
        wit_site::Kind::Epic => Some("Epic"),
        wit_site::Kind::Other(name) => Some(name.as_str()),
        wit_site::Kind::Unknown => None,
    }
}

/// The mark's name as one label value of the string: a name of no word
/// or of a double quote is `None`, such a name must not break out of
/// the word that carries it, so the ask gets no answer before any
/// request and no q stands whose quote the site could close early. The
/// host's own reader of a search string (tehas-ports' reach search
/// rule) takes a label value as one plain item only where every
/// character is an ASCII letter, a digit, an underscore, a dot or a
/// dash: such a name goes out plain. A name of other characters goes
/// out wrapped in double quotes, which the same reader reads as a
/// phrase and may hold any text, so the colon never splits the word,
/// and a name of a slash or a space asks whole instead of refusing the
/// string or falling away.
fn label_word(name: &str) -> Option<String> {
    if name.is_empty() || name.contains('"') {
        return None;
    }
    if name
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'.' | b'-'))
    {
        return Some(name.to_string());
    }
    Some(format!("\"{name}\""))
}

/// The search string of the filter, as the site reads it, for `project`
/// (`owner/name`, the repository words the host's instance gives): the
/// repository qualifier of that project first and whole, the item kind
/// word beside it, the state word where the filter names a state, one
/// mark qualifier word per mark of `carrying` (every mark asked), the
/// marks of `carrying_any` joined with commas inside one qualifier word
/// (any of several asked), the kind word where the filter names a kind,
/// the target word where it names one, and the update sort where
/// `sorted` asks the newest updated first. The target word asks the
/// milestone by its title, the site's own word for it (`target_title`
/// resolves the filter's number); `None` when the filter names a
/// target and no title stands beside it. A mark name holding a colon
/// stands quoted (see [`label_word`]); a name holding a double quote is
/// no string at all. `None` when the instance
/// names no repository, a mark is of no word, of more than one word or
/// of a quote, a kind is the unknown or of more than one word, or the
/// whole string
/// breaks the mapping's rule for the search word: what even the search
/// words cannot say is refused before any request, never filtered away
/// afterwards. No mark, kind or target word can widen the repository
/// qualifier or stand in its place: each word of the string stands as
/// one word. A string of no named repository names no repository, and
/// none is sent: the count and the walked pages answer the unsupported
/// word before any request while the host names no instance.
pub fn search_words(
    project: Option<&str>,
    filter: &wit_site::Filter,
    sorted: bool,
    target_title: Option<&str>,
) -> Option<String> {
    let mut words: Vec<String> = Vec::new();
    if let Some(project) = project {
        words.push(format!("repo:{project}"));
    }
    words.push("is:issue".to_string());
    match filter.open {
        Some(true) => words.push("is:open".to_string()),
        Some(false) => words.push("is:closed".to_string()),
        None => {}
    }
    for mark in &filter.carrying {
        let word = label_word(&crate::table::mark_name(mark))?;
        words.push(format!("label:{word}"));
    }
    if !filter.carrying_any.is_empty() {
        let mut joined = Vec::with_capacity(filter.carrying_any.len());
        for mark in &filter.carrying_any {
            joined.push(label_word(&crate::table::mark_name(mark))?);
        }
        words.push(format!("label:{}", joined.join(",")));
    }
    if let Some(kind) = &filter.kind {
        let word = kind_word(kind)?;
        if word.is_empty() || word.contains(' ') {
            return None;
        }
        words.push(format!("type:{word}"));
    }
    if let Some(target) = &filter.target {
        routes::check_value("number", target).ok()?;
        // The site's search takes a milestone by its title, never by
        // its number: the caller has resolved the filter's number
        // against the site's own targets walk ([`target_title`]), and
        // a target no walk has answered spells no string. The title
        // goes out as a label word goes out: plain when its characters
        // all stand plain, quoted when it holds another's.
        let title = target_title?;
        words.push(format!("milestone:{}", label_word(title)?));
    }
    if sorted {
        words.push("sort:updated".to_string());
    }
    let q = words.join(" ");
    routes::check_value("text(255)", &q).ok()?;
    Some(q)
}

/// The whole search string of the search read for `project`
/// (`owner/name`, the repository words the host's instance gives), the
/// caller's `words`, the place of `within` and the state of `open`:
/// the repository qualifier first and whole, the item kind word beside
/// it, the place and state words where named, and each word of the
/// caller after, one word apiece. Every word but one of plain ASCII
/// letters and digits stands quoted: the site cannot read it as syntax,
/// so it never widens the repository qualifier nor stands in its place,
/// and the host's gate, which takes neither an accented letter nor an
/// apostrophe outside quotes, lets it through. The caller's own quotes
/// are dropped, and so is a word no quotes can carry ([`sendable`]). The
/// string is cut at whole words to the mapping's rule for the search
/// word. Each word left out only widens the search, so a caller that
/// looks for one title compares the hits with it. `None` when no word
/// of the caller stands: nothing is asked of a search that names
/// nothing to look for. The body of the factory's compose search,
/// kept here as one plain function so the factory side ports it by name.
pub fn compose_search(
    project: &str,
    words: &str,
    within: wit_site::Within,
    open: Option<bool>,
) -> Option<String> {
    let mut q = format!("repo:{project} is:issue");
    q.push_str(match within {
        wit_site::Within::Titles => " in:title",
        wit_site::Within::Everything => " in:title,body",
    });
    match open {
        Some(true) => q.push_str(" is:open"),
        Some(false) => q.push_str(" is:closed"),
        None => {}
    }
    let mut any = false;
    for word in words.split(|c: char| c.is_whitespace() || parts_words(c)) {
        let word = word.replace('"', "");
        if !word.contains(char::is_alphanumeric) || !word.chars().all(sendable) {
            continue;
        }
        let longer = if plain_word(&word) {
            format!("{q} {word}")
        } else {
            format!("{q} \"{word}\"")
        };
        if routes::check_value("text(255)", &longer).is_ok() {
            q = longer;
            any = true;
        } else if any {
            break;
        }
    }
    any.then_some(q)
}

/// Whether a word may stand unquoted: plain ASCII letters and digits, and
/// none of the site's three operators.
fn plain_word(word: &str) -> bool {
    word.bytes().all(|b| b.is_ascii_alphanumeric())
        && !["AND", "OR", "NOT"]
            .iter()
            .any(|op| word.eq_ignore_ascii_case(op))
}

/// Whether `c` ends a word though it is no space: the backslash, the
/// dashes, the ellipsis and the double quotation marks. The gate takes
/// none of them, and what stands on either side is a word of its own.
fn parts_words(c: char) -> bool {
    matches!(
        c,
        '\\' | '\u{2010}'..='\u{2015}' | '\u{2026}' | '\u{201c}'..='\u{201f}' | '\u{ab}' | '\u{bb}'
    )
}

/// Whether the gate takes `c` between quotes: printable ASCII, and any
/// other letter or digit but the few that show as nothing.
fn sendable(c: char) -> bool {
    matches!(c, ' '..='~')
        || (!c.is_ascii()
            && c.is_alphanumeric()
            && !matches!(
                c,
                '\u{115f}' | '\u{1160}' | '\u{17b4}' | '\u{17b5}' | '\u{3164}' | '\u{ffa0}'
            ))
}

/// The words of one call of the component alone: the arguments, query
/// and body stand empty for a persisted read, as [`Call`] holds them.
pub(crate) fn call(variables: Vec<(String, String)>) -> Call {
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
pub(crate) fn held_cursor(word: &str) -> Result<(), Outcome> {
    routes::check_value(CURSOR, word).map_err(|_| Outcome::Refused(Refusal::Invalid))
}

/// The count of every page agreeing with the walked connection's own
/// count: the first page the walk read sets the count, and a page that
/// stands by another is no answer of one connection.
fn same_count(seen: &mut Option<u64>, given: Option<u64>) -> Result<(), Outcome> {
    match (*seen, given) {
        (None, count) => {
            *seen = count;
            Ok(())
        }
        (Some(want), Some(count)) if want == count => Ok(()),
        (Some(_), Some(_)) | (Some(_), None) => Err(Outcome::Unread(Unread::Inconsistent)),
    }
}

/// The number of a digested ticket, for the set that holds each number
/// to once: a digest keys itself by its number.
pub(crate) fn number_of(digest: &wit_site::TicketDigest) -> Option<u64> {
    match &digest.key {
        wit_site::TicketKey::Number(word) => word.parse::<u64>().ok(),
        wit_site::TicketKey::Key(_) => None,
    }
}

/// The narrowed list (`tickets.list`): the issues list document walked
/// page by page under the cursor the last page answered, its marked twin
/// asked when the one-mark choice gives a name (the word the name alone)
/// and the plain one when it gives none, the host filling the filter's
/// state and milestone words from the call in flight. Every page's
/// count agrees with the walked connection's
/// own count, every number stands once, and of every page the
/// component keeps what the filter takes: a kind or a second mark the
/// connection cannot narrow is kept here, never asked away. Past
/// `bound` kept tickets it is the cut word with no page more asked,
/// as past [`NARROWED_PAGES`]; a list that ends short of its own count,
/// and a number answered twice, are the inconsistent word; the whole
/// answers ordered created, then number.
pub fn narrowed_list<A: Ask>(
    host: &mut A,
    filter: &wit_site::Filter,
    bound: usize,
) -> Result<wit_site::WholeTicketDigest, Outcome> {
    let mut all: Vec<wit_site::TicketDigest> = Vec::new();
    let mut seen: BTreeSet<u64> = BTreeSet::new();
    let mut read: u64 = 0;
    let mut total: Option<u64> = None;
    let mut cursor: Option<String> = None;
    let (operation, name) = match one_mark_name(filter) {
        Some(name) => (ISSUE_LIST_MARKED, Some(name)),
        None => (ISSUE_LIST, None),
    };
    for _ in 1..=NARROWED_PAGES {
        let mut variables = Vec::new();
        if let Some(word) = &name {
            variables.push((LABEL.to_string(), word.clone()));
        }
        if let Some(word) = &cursor {
            variables.push((CURSOR.to_string(), word.clone()));
        }
        let answer = host.ask(operation, call(variables))?;
        let page = reads_graphql::issue_page(&answer.body).map_err(bad)?;
        same_count(&mut total, page.page.total)?;
        for digest in page.nodes {
            let digest = digest.map_err(bad)?;
            let number = number_of(&digest).ok_or(Outcome::Unread(Unread::Malformed))?;
            if !seen.insert(number) {
                return Err(Outcome::Unread(Unread::Inconsistent));
            }
            read += 1;
            if takes(filter, &digest) {
                all.push(digest);
                if all.len() > bound {
                    return Err(Outcome::Unread(Unread::Cut));
                }
            }
        }
        if !page.page.more {
            if total.is_some_and(|want| want != read) {
                return Err(Outcome::Unread(Unread::Inconsistent));
            }
            all.sort_by(|a, b| {
                a.created.cmp(&b.created).then_with(|| {
                    number_of(a)
                        .unwrap_or_default()
                        .cmp(&number_of(b).unwrap_or_default())
                })
            });
            return Ok(all);
        }
        let Some(next) = page.page.cursor else {
            return Err(Outcome::Unread(Unread::Cut));
        };
        held_cursor(&next)?;
        cursor = Some(next);
    }
    Err(Outcome::Unread(Unread::Cut))
}

/// The recent read (`tickets.recent`): the first page the one-page
/// search document gives as today, held to the `first` the host filled
/// it with; and, when that page says more, the walked page document,
/// its hundreds standing in its own text, its cursor and search string
/// words the component gives itself. Pages are read until one more
/// than `first` are kept or the pages end: `more` is told from that
/// overshoot alone, and the answer is truncated to the wanted. After
/// more than one page the first page is read again, and a front that
/// moved between the reads is the inconsistent word. The hit of
/// another project than `project` is the inconsistent word; a hit's
/// parent is answered held to the hit's own repository. Past the
/// ten-page cap without one more kept than the wanted the walk cannot
/// tell whether more stands, and reads the inconsistent word.
///
/// A filter of any of many marks whose string is too long for the site is
/// asked in several searches ([`recent_searches`]). The newest of all its
/// tickets are among the newest of each search, so the answers joined,
/// each ticket once and the newest updated first, are the answer of the
/// one string.
pub fn recent_took<A: Ask>(
    host: &mut A,
    project: Option<&str>,
    filter: &wit_site::Filter,
    first: u32,
) -> Result<wit_site::TookTicketDigest, Outcome> {
    // The search asks a milestone by its title: the number the filter
    // names is resolved against the site's own targets walk first, once
    // for every search the filter is asked in, and a target the site
    // does not hold is the port's word for absence, never a quiet empty
    // list.
    let title = match &filter.target {
        Some(number) => Some(target_title(host, number)?.ok_or(Outcome::NotFound)?),
        None => None,
    };
    let title = title.as_deref();
    if let Some(q) = search_words(project, filter, true, title) {
        return recent_of(host, project, filter, first, q);
    }
    let searches =
        recent_searches(project, filter, title).ok_or(Outcome::Refused(Refusal::Unsupported))?;
    let wanted = usize::try_from(first).unwrap_or(usize::MAX);
    let mut seen: BTreeSet<Option<u64>> = BTreeSet::new();
    let mut items: Vec<wit_site::TicketDigest> = Vec::new();
    let mut more = false;
    for (filter, q) in searches {
        let took = recent_of(host, project, &filter, first, q)?;
        more |= took.more;
        for digest in took.items {
            if seen.insert(number_of(&digest)) {
                items.push(digest);
            }
        }
    }
    items.sort_by_key(|digest| std::cmp::Reverse(digest.updated));
    more |= items.len() > wanted;
    items.truncate(wanted);
    Ok(wit_site::TookTicketDigest { items, more })
}

/// The searches that find what the filter takes, each with the filter it
/// answers: one where its string fits, else the marks of `carrying_any`
/// halved until each half's string does. None where a filter of one mark
/// has no string. `title` is the target's title, as `search_words` takes it.
fn recent_searches(
    project: Option<&str>,
    filter: &wit_site::Filter,
    title: Option<&str>,
) -> Option<Vec<(wit_site::Filter, String)>> {
    if let Some(q) = search_words(project, filter, true, title) {
        return Some(vec![(filter.clone(), q)]);
    }
    let marks = &filter.carrying_any;
    if marks.len() < 2 {
        return None;
    }
    let mut searches = Vec::new();
    for half in marks.chunks(marks.len().div_ceil(2)) {
        let half = wit_site::Filter {
            carrying_any: half.to_vec(),
            ..filter.clone()
        };
        searches.extend(recent_searches(project, &half, title)?);
    }
    Some(searches)
}

/// The recent read of one search string `q`, the one of `filter`.
fn recent_of<A: Ask>(
    host: &mut A,
    project: Option<&str>,
    filter: &wit_site::Filter,
    first: u32,
    q: String,
) -> Result<wit_site::TookTicketDigest, Outcome> {
    let wanted = usize::try_from(first).unwrap_or(usize::MAX);
    // The one-page document takes the search string as the component's
    // own word too: the read composes it once and carries it on the
    // first page, the walked pages and the re-read alike, never a
    // `first` of its own: the host fills that and holds the answer to
    // it.
    let answer = host.ask(SEARCH_ISSUES, call(vec![(Q.to_string(), q.clone())]))?;
    let (took, given) = reads_graphql::recent_given(&answer.body).map_err(bad)?;
    if given > wanted {
        return Err(Outcome::Unread(Unread::Malformed));
    }
    let mut overlap: BTreeSet<u64> = BTreeSet::new();
    let mut seen: BTreeSet<u64> = BTreeSet::new();
    let mut kept: Vec<wit_site::TicketDigest> = Vec::new();
    for digest in took.items {
        if let Some(number) = number_of(&digest) {
            overlap.insert(number);
        }
        if takes(filter, &digest) {
            kept.push(digest);
        }
    }
    let front = front_of(&kept);
    if kept.len() > wanted {
        kept.truncate(wanted);
        return Ok(wit_site::TookTicketDigest {
            items: kept,
            more: true,
        });
    }
    if !took.more {
        return Ok(wit_site::TookTicketDigest {
            items: kept,
            more: false,
        });
    }
    // The walked pages carry the component's own string, and no string
    // of no named repository names a repository: the walk refuses
    // before the ask that would send one.
    if project.is_none() {
        return Err(Outcome::Refused(Refusal::Unsupported));
    }
    let mut total: Option<u64> = None;
    let mut cursor: Option<String> = None;
    for _ in 1..=PAGES_MAX {
        let mut variables = vec![(Q.to_string(), q.clone())];
        if let Some(word) = &cursor {
            variables.push((CURSOR.to_string(), word.clone()));
        }
        let answer = host.ask(SEARCH_ISSUES_PAGE, call(variables))?;
        let page = reads_graphql::search_page(&answer.body).map_err(bad)?;
        same_count(&mut total, page.page.total)?;
        for hit in page.hits {
            if project.is_some_and(|want| hit.project.1 != want) {
                return Err(Outcome::Unread(Unread::Inconsistent));
            }
            let number = match hit.number.parse::<u64>() {
                Ok(number) => number,
                Err(_) => return Err(Outcome::Unread(Unread::Malformed)),
            };
            // The walked string asks the same query as the first page,
            // so the first page's tickets may stand in the walked
            // pages too: they are held once, never counted twice, and
            // never told as a repeat. A number twice within the walked
            // pages themselves is the inconsistent word.
            if overlap.contains(&number) {
                continue;
            }
            if !seen.insert(number) {
                return Err(Outcome::Unread(Unread::Inconsistent));
            }
            let digest = hit.digest.map_err(bad)?;
            if takes(filter, &digest) {
                kept.push(digest);
            }
        }
        if kept.len() > wanted {
            if front_moved(host, filter, &front, &q)? {
                return Err(Outcome::Unread(Unread::Inconsistent));
            }
            kept.truncate(wanted);
            return Ok(wit_site::TookTicketDigest {
                items: kept,
                more: true,
            });
        }
        if !page.page.more {
            if front_moved(host, filter, &front, &q)? {
                return Err(Outcome::Unread(Unread::Inconsistent));
            }
            return Ok(wit_site::TookTicketDigest {
                items: kept,
                more: false,
            });
        }
        let Some(next) = page.page.cursor else {
            return Err(Outcome::Unread(Unread::Inconsistent));
        };
        held_cursor(&next)?;
        cursor = Some(next);
    }
    Err(Outcome::Unread(Unread::Inconsistent))
}

/// The front of the first page: the numbers and last updates of the
/// tickets the read opened with, the shape the walk compares when it
/// reads the first page again after more than one page.
fn front_of(kept: &[wit_site::TicketDigest]) -> Vec<(String, i64)> {
    kept.iter()
        .map(|digest| {
            (
                match &digest.key {
                    wit_site::TicketKey::Number(word) => word.clone(),
                    wit_site::TicketKey::Key(word) => word.clone(),
                },
                digest.updated,
            )
        })
        .collect()
}

/// The first page read again: the one-page document asked once more as
/// it was asked first, under the very string the read opened with, its
/// kept front held against the one the walk
/// opened with. True when the front moved, which no answer of a
/// standing list may do between the reads.
fn front_moved<A: Ask>(
    host: &mut A,
    filter: &wit_site::Filter,
    front: &[(String, i64)],
    q: &str,
) -> Result<bool, Outcome> {
    let answer = host.ask(SEARCH_ISSUES, call(vec![(Q.to_string(), q.to_string())]))?;
    let (took, _) = reads_graphql::recent_given(&answer.body).map_err(bad)?;
    let kept: Vec<wit_site::TicketDigest> = took
        .items
        .into_iter()
        .filter(|digest| takes(filter, digest))
        .collect();
    Ok(front_of(&kept) != front)
}

/// The count (`tickets.count`): the site's own number, the count
/// document asked with the search string that expresses the whole
/// filter; what the search words cannot say is refused before this
/// read is asked at all (the arms hold that gate).
pub fn site_count<A: Ask>(
    host: &mut A,
    project: Option<&str>,
    filter: &wit_site::Filter,
) -> Result<String, Outcome> {
    // The count asks with the component's own string alone, so the
    // repository qualifier must stand in it: a read of no named
    // instance is refused before this ask, never asked site-wide. A
    // target is resolved to its title by the targets walk, and one the
    // site holds not is absence, never a quiet zero.
    let project = project.ok_or(Outcome::Refused(Refusal::Unsupported))?;
    let title = match &filter.target {
        Some(number) => Some(target_title(host, number)?.ok_or(Outcome::NotFound)?),
        None => None,
    };
    let q = search_words(Some(project), filter, false, title.as_deref())
        .ok_or(Outcome::Refused(Refusal::Unsupported))?;
    let answer = host.ask(SEARCH_COUNT, call(vec![(Q.to_string(), q)]))?;
    reads_graphql::count(&answer.body).map_err(bad)
}

/// The closed-since read (`tickets.closed-since`): the closed document
/// walked page by page under the cursor the last page answered and the
/// stamp the component's own word written before the first ask and
/// every page after, its marked twin asked when the one-mark choice
/// gives a name (the word the name alone) and the plain one when it
/// gives none, the milestone word of the filter the host's from the call
/// in flight. The site's since filter takes a
/// ticket touched since the time, not one closed then: the read keeps
/// the tickets whose own closing time stands at or after it alone, and
/// keeps what the filter takes of every page, the kind last. Past
/// `bound` kept tickets it is the cut word with no page more asked, as
/// past the ten-page cap; a count that disagrees page to page, a
/// number answered twice, and a list short of its own count are the
/// inconsistent word.
pub fn closed_since<A: Ask>(
    host: &mut A,
    filter: &wit_site::Filter,
    since: wit_site::At,
    bound: usize,
) -> Result<wit_site::WholeClosedTicket, Outcome> {
    let at = stamp(since).ok_or(Outcome::Refused(Refusal::Invalid))?;
    let mut all: Vec<wit_site::ClosedTicket> = Vec::new();
    let mut seen: BTreeSet<u64> = BTreeSet::new();
    let mut read: u64 = 0;
    let mut total: Option<u64> = None;
    let mut cursor: Option<String> = None;
    let (operation, name) = match one_mark_name(filter) {
        Some(name) => (CLOSED_SINCE_MARKED, Some(name)),
        None => (CLOSED_SINCE, None),
    };
    for _ in 1..=PAGES_MAX {
        let mut variables = vec![(SINCE.to_string(), at.clone())];
        if let Some(word) = &name {
            variables.push((LABEL.to_string(), word.clone()));
        }
        if let Some(word) = &cursor {
            variables.push((CURSOR.to_string(), word.clone()));
        }
        let answer = host.ask(operation, call(variables))?;
        let page = reads_graphql::closed_page(&answer.body).map_err(bad)?;
        same_count(&mut total, page.page.total)?;
        for ticket in page.tickets {
            let ticket = ticket.map_err(bad)?;
            let number = number_of(&ticket.digest).ok_or(Outcome::Unread(Unread::Malformed))?;
            if !seen.insert(number) {
                return Err(Outcome::Unread(Unread::Inconsistent));
            }
            read += 1;
            if ticket.closed >= since && takes(filter, &ticket.digest) {
                all.push(ticket);
                if all.len() > bound {
                    return Err(Outcome::Unread(Unread::Cut));
                }
            }
        }
        if !page.page.more {
            if total.is_some_and(|want| want != read) {
                return Err(Outcome::Unread(Unread::Inconsistent));
            }
            return Ok(all);
        }
        let Some(next) = page.page.cursor else {
            return Err(Outcome::Unread(Unread::Cut));
        };
        held_cursor(&next)?;
        cursor = Some(next);
    }
    Err(Outcome::Unread(Unread::Cut))
}

/// The targets read (`tickets.targets`): the milestones list walked
/// page by page, the first page asked as the one-page read asked it
/// (the size of the list clamped to the page the site answers, every
/// state alike) and every page after it named by the component itself
/// under the page key the route lists. Every milestone of every page is
/// kept once, in the site's order: a milestone answered on two pages is
/// the inconsistent word. The walk ends on a page that names no next
/// page; more milestones than the caller's bound, and a walk still
/// running at the page cap, are the cut word, never a short list. The
/// page number rides the query beside the size and the state words,
/// the twin of the releases read; the route holds no variable of the
/// component's.
pub fn targets<A: Ask>(host: &mut A, bound: usize) -> Result<wit_site::WholeTarget, Outcome> {
    let size = (bound as u32).clamp(1, REST_PAGE).to_string();
    let mut kept: wit_site::WholeTarget = Vec::new();
    let mut seen: BTreeSet<String> = BTreeSet::new();
    for page in 1..=TARGETS_PAGES {
        let answer = host.ask(
            TARGETS,
            Call {
                arguments: Vec::new(),
                query: vec![
                    ("per_page".to_string(), size.clone()),
                    ("state".to_string(), "all".to_string()),
                    ("page".to_string(), page.to_string()),
                ],
                variables: Vec::new(),
                body: None,
                trigger: None,
            },
        )?;
        let (items, more) =
            crate::reads_rest::milestones(&answer.headers, &answer.body).map_err(bad)?;
        for item in items {
            if !seen.insert(item.id.clone()) {
                return Err(Outcome::Unread(Unread::Inconsistent));
            }
            kept.push(item);
            if kept.len() > bound {
                return Err(Outcome::Unread(Unread::Cut));
            }
        }
        if !more {
            return Ok(kept);
        }
    }
    Err(Outcome::Unread(Unread::Cut))
}

/// The title the site answers for the milestone the filter names by
/// its `number`: the targets walk asked whole (to its own cap, never
/// cut short before it) and the milestone of that number sought in it.
/// None where the walk has answered and holds no such milestone; the
/// walk's own outcome, `Cut` among them, where the walk cannot answer.
pub fn target_title<A: Ask>(host: &mut A, number: &str) -> Result<Option<String>, Outcome> {
    let held = targets(host, (REST_PAGE as usize) * (TARGETS_PAGES as usize) + 1)?;
    Ok(held
        .into_iter()
        .find(|item| item.id == number)
        .map(|item| item.title))
}

/// One pass of a ticket's walked connection, the parts today, and the
/// walk would take any other connection of a ticket that speaks the
/// same page words: the document asked by the number the call carries
/// (the host's word, named by no page), every page after the first
/// under the mark the last page answered, held to the mapping's rule
/// for the word before any ask carries it. The first page pins the
/// count and every page stands by it; the answer must be the issue
/// asked, a null issue the site's own word for none; every item and
/// every mark stands once. A page that says more and names no mark is
/// malformed; more items than the bound, and a walk still running at
/// the cap, are the cut, never a short list; a list that ends short of
/// its own count is the inconsistent word. A count that disagrees page
/// to page is the inconsistent word too, the walk's own word that the
/// item changed under it. Beside the items stands how many open ones the
/// last page's summary counts of the whole list.
fn walked_pages<A: Ask, V>(
    host: &mut A,
    operation: &str,
    number: u64,
    bound: usize,
    read: fn(&[u8]) -> Got<reads_graphql::TicketPage<V>>,
    drift: &mut bool,
) -> Result<(Vec<V>, u64), Outcome> {
    let mut kept: Vec<V> = Vec::new();
    let mut seen: BTreeSet<String> = BTreeSet::new();
    let mut cursors: BTreeSet<String> = BTreeSet::new();
    let mut total: Option<u64> = None;
    let mut cursor: Option<String> = None;
    for _ in 1..=LIST_PAGES {
        let mut variables = Vec::new();
        if let Some(mark) = &cursor {
            variables.push((CURSOR.to_string(), mark.clone()));
        }
        let answer = host.ask(operation, call(variables))?;
        if reads_graphql::holds_none(&answer.body, reads_graphql::ASKED_ISSUE) {
            return Err(Outcome::NotFound);
        }
        let page = read(&answer.body).map_err(bad)?;
        if page.number != number {
            return Err(Outcome::Unread(Unread::Inconsistent));
        }
        let given = page.page.total.ok_or(Outcome::Unread(Unread::Malformed))?;
        match total {
            None => total = Some(given),
            Some(pin) if pin != given => {
                *drift = true;
                return Err(Outcome::Unread(Unread::Inconsistent));
            }
            Some(_) => {}
        }
        for (word, item) in page.items {
            let item = item.map_err(bad)?;
            if !seen.insert(word) {
                return Err(Outcome::Unread(Unread::Inconsistent));
            }
            kept.push(item);
            if kept.len() > bound {
                return Err(Outcome::Unread(Unread::Cut));
            }
        }
        if !page.page.more {
            let read = u64::try_from(kept.len()).unwrap_or(u64::MAX);
            if total.is_some_and(|want| want != read) {
                return Err(Outcome::Unread(Unread::Inconsistent));
            }
            return Ok((kept, page.open));
        }
        let Some(next) = page.page.cursor else {
            return Err(Outcome::Unread(Unread::Malformed));
        };
        held_cursor(&next)?;
        if !cursors.insert(next.clone()) {
            return Err(Outcome::Unread(Unread::Inconsistent));
        }
        cursor = Some(next);
    }
    Err(Outcome::Unread(Unread::Cut))
}

/// The walked connection of one ticket, whole: the walk of
/// [`walked_pages`], made once more when a count disagrees page to
/// page, the second answer standing whole, of any word. Beside it stands
/// how many open ones the site counts of it, for the caller to hold against
/// the whole list, once.
pub fn ticket_walk<A: Ask, V>(
    host: &mut A,
    operation: &str,
    number: u64,
    bound: usize,
    read: fn(&[u8]) -> Got<reads_graphql::TicketPage<V>>,
) -> Result<(Vec<V>, u64), Outcome> {
    let mut drift = false;
    let got = walked_pages(host, operation, number, bound, read, &mut drift);
    if got.is_err() && drift {
        let mut moved = false;
        return walked_pages(host, operation, number, bound, read, &mut moved);
    }
    got
}

/// The parts read (`tickets.parts`): the parts document walked page by
/// page to the ports' whole, under the ports' own whole bound, the
/// number of the issue filled by the host from the call in flight. After
/// them stand the open parts no page names, counted once over the whole
/// list ([`reads_graphql::with_unseen_parts`]).
pub fn parts<A: Ask>(host: &mut A, number: u64) -> Result<wit_site::WholePart, Outcome> {
    let bound = ALL_MAX.get() as usize;
    let (parts, open) = ticket_walk(host, PARTS, number, bound, reads_graphql::parts_page)?;
    let parts = reads_graphql::with_unseen_parts(parts, open).map_err(bad)?;
    if parts.len() > bound {
        return Err(Outcome::Unread(Unread::Cut));
    }
    Ok(parts)
}

/// The way one turn of the marks walk ends: the marks whole, the word
/// that the whole count moved under it between two pages, or the
/// failure and its word.
enum MarksWalk {
    /// The marks whole, in the site's order.
    Whole(wit_site::WholeMarkHeld),
    /// The whole count the site stands by moved between two pages: the
    /// walk may be started once more.
    Moved,
    /// The walk failed, and the ports' word for it.
    Failed(Outcome),
}

/// The marks the project holds (`tickets.marks`): the labels walked
/// page by page under the cursor the last page answered, the cursor
/// the component's own word, named as the mapping declares it, and
/// every other word of the document the host's, filled from the
/// instance alone. The pages stand by one count, the first page's: a
/// count that moves between two pages starts the walk once more, and a
/// walk whose count moves a second time is the inconsistent word, as
/// is a mark or an id answered twice, across the pages or within one,
/// and a whole list whose nodes do not number the count its pages
/// stood by. Past `bound` held marks it is the cut word with no page
/// more asked, as past the ten-page cap; a page that says more follows
/// and names no mark to continue from is the cut word, and a mark this
/// component never wrote is the ports' `Refused(Invalid)` before the
/// ask that would carry it, with no further request.
pub fn marks_held<A: Ask>(host: &mut A, bound: usize) -> Result<wit_site::WholeMarkHeld, Outcome> {
    let mut asked_once_more = false;
    loop {
        match marks_walk(host, bound) {
            MarksWalk::Whole(marks) => return Ok(marks),
            MarksWalk::Moved => {
                if asked_once_more {
                    return Err(Outcome::Unread(Unread::Inconsistent));
                }
                asked_once_more = true;
            }
            MarksWalk::Failed(outcome) => return Err(outcome),
        }
    }
}

/// One turn of the marks walk, to its end, its cap or its failure: the
/// pages of `LabelsWithIds` turned under the marks the pages themselves
/// answered, their nodes counted whole (a name no mark can have holds
/// none of ours and still stands in the connection's count), the held
/// marks kept to the caller's bound.
fn marks_walk<A: Ask>(host: &mut A, bound: usize) -> MarksWalk {
    let mut all: Vec<wit_site::MarkHeld> = Vec::new();
    let mut ids: BTreeSet<String> = BTreeSet::new();
    let mut names: BTreeSet<String> = BTreeSet::new();
    let mut cursors: BTreeSet<String> = BTreeSet::new();
    let mut total: Option<u64> = None;
    let mut read: u64 = 0;
    let mut cursor: Option<String> = None;
    for _ in 1..=PAGES_MAX {
        let mut variables = Vec::new();
        if let Some(word) = &cursor {
            variables.push((CURSOR.to_string(), word.clone()));
        }
        let answer = match host.ask(LABELS_WITH_IDS, call(variables)) {
            Ok(answer) => answer,
            Err(outcome) => return MarksWalk::Failed(outcome),
        };
        let page = match reads_graphql::marks_page(&answer.body) {
            Ok(page) => page,
            Err(word) => return MarksWalk::Failed(bad(word)),
        };
        // The whole count the site stands by is the first page's: a
        // page that stands by another moved under the walk.
        if same_count(&mut total, page.page.total).is_err() {
            return MarksWalk::Moved;
        }
        read += page.nodes.len() as u64;
        for mark in page.nodes.into_iter().flatten() {
            if !ids.insert(mark.id.clone()) || !names.insert(crate::table::mark_name(&mark.mark)) {
                return MarksWalk::Failed(Outcome::Unread(Unread::Inconsistent));
            }
            all.push(mark);
            if all.len() > bound {
                return MarksWalk::Failed(Outcome::Unread(Unread::Cut));
            }
        }
        if !page.page.more {
            if total.is_some_and(|want| want != read) {
                return MarksWalk::Failed(Outcome::Unread(Unread::Inconsistent));
            }
            return MarksWalk::Whole(all);
        }
        let Some(next) = page.page.cursor else {
            return MarksWalk::Failed(Outcome::Unread(Unread::Cut));
        };
        if let Err(outcome) = held_cursor(&next) {
            return MarksWalk::Failed(outcome);
        }
        if !cursors.insert(next.clone()) {
            return MarksWalk::Failed(Outcome::Unread(Unread::Inconsistent));
        }
        cursor = Some(next);
    }
    MarksWalk::Failed(Outcome::Unread(Unread::Cut))
}

/// The asked second as the site writes it, held to the mapping's own
/// rule for a datetime word: None is a time that stands no second the
/// site reads, which no read may ask with.
fn stamp(secs: wit_site::At) -> Option<String> {
    let days = secs.div_euclid(86_400);
    let rest = secs.rem_euclid(86_400);
    let (y, m, d) = civil_from_days(days);
    let word = format!(
        "{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z",
        rest / 3_600,
        (rest / 60) % 60,
        rest % 60,
    );
    routes::check_value("datetime", &word).ok()?;
    Some(word)
}

/// The civil date of a day count, Hinnant's algorithm as the inverse
/// of the `reads_graphql` reading of the same shape.
fn civil_from_days(z: i64) -> (i64, i64, i64) {
    let z = z + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (if m <= 2 { y + 1 } else { y }, m, d)
}
