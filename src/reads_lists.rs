//! The filtered walks of the tickets realm: the narrowed list, the
//! recent search walk, the site's own count, and the closed-since walk.
//! Each asks one of the walked persisted documents page by page under
//! the cursor the last page answered, the cursor, the closed stamp and
//! the search string words being the component's own, named as the
//! mapping declares them; every other word of the documents is the
//! host's, filled from the port call in flight. The widened texts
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

use tehas_ports::{Outcome, Refusal, Unread};

use crate::bindings::exports::tehas::adapter::site as wit_site;
use crate::bindings::tehas::adapter::outcome as wit;
use crate::reads_graphql;
use crate::reads_rest::issue::Ask;
use crate::routes::{self, Call};

/// The narrowed issues list, walked page by page with the component's
/// cursor; the host fills the state, mark and milestone words of the
/// filter from the call in flight.
pub const ISSUE_LIST: &str = "IssueList";

/// The one page of the site's search: the recent read's first page and
/// the search read's whole ask, the host filling the query and the
/// `first` from the call in flight, as today.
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
/// fills the mark and milestone words of the filter from the call.
pub const CLOSED_SINCE: &str = "ClosedSince";

/// The most pages one walk turns, the sources' page cap: the list that
/// still says more after that is cut, never read on.
const PAGES_MAX: u32 = 10;

/// The word each walked document takes the component's page cursor
/// under.
const CURSOR: &str = "cursor";

/// The word the search documents take the component's search string
/// under.
const Q: &str = "q";

/// The word the closed document takes the component's stamp under.
const SINCE: &str = "since";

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

/// The search string of the filter, as the site reads it, for `project`
/// (`owner/name`, the repository words the host's instance gives): the
/// repository qualifier of that project first and whole, the item kind
/// word beside it, the state word where the filter names a state, one
/// mark qualifier word per mark of `carrying` (every mark asked), the
/// marks of `carrying_any` joined with commas inside one qualifier word
/// (any of several asked), the kind word where the filter names a kind,
/// the target word where it names one, and the update sort where
/// `sorted` asks the newest updated first. `None` when the instance
/// names no repository, a mark is of no word or of more than one word,
/// a kind is the unknown or of more than one word, or the whole string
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
        let name = crate::table::mark_name(mark);
        if name.is_empty() || name.contains(' ') {
            return None;
        }
        words.push(format!("label:{name}"));
    }
    if !filter.carrying_any.is_empty() {
        let mut joined = Vec::with_capacity(filter.carrying_any.len());
        for mark in &filter.carrying_any {
            let name = crate::table::mark_name(mark);
            if name.is_empty() || name.contains(' ') {
                return None;
            }
            joined.push(name);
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
        words.push(format!("milestone:{target}"));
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
/// caller after, one word apiece. A word the site could read as
/// syntax — a qualifier, an exclusion, an operator, a group — stands
/// quoted, so it never widens the repository qualifier nor stands in
/// its place; the caller's own quotes are dropped. `None` when no word
/// of the caller stands: nothing is asked of a search that names
/// nothing to look for. The body of the factory's compose search, kept
/// here as one plain function so the factory side ports it by name.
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
    for word in words.split_whitespace() {
        let word = word.replace('"', "");
        if word.is_empty() {
            continue;
        }
        any = true;
        q.push(' ');
        if site_syntax(&word) {
            q.push('"');
            q.push_str(&word);
            q.push('"');
        } else {
            q.push_str(&word);
        }
    }
    any.then_some(q)
}

/// Whether the site could read `word` as more than a word: a qualifier,
/// an exclusion, an operator or a group. Such a word of the caller
/// stands quoted, never widening the repository qualifier.
fn site_syntax(word: &str) -> bool {
    word.contains([':', '(', ')', '\\'])
        || word.starts_with(['-', '+', '@', '#', '>', '<'])
        || ["AND", "OR", "NOT"]
            .iter()
            .any(|op| word.eq_ignore_ascii_case(op))
}

/// The words of one call of the component alone: the arguments, query
/// and body stand empty for a persisted read, as [`Call`] holds them.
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
fn number_of(digest: &wit_site::TicketDigest) -> Option<u64> {
    match &digest.key {
        wit_site::TicketKey::Number(word) => word.parse::<u64>().ok(),
        wit_site::TicketKey::Key(_) => None,
    }
}

/// The narrowed list (`tickets.list`): the issues list document walked
/// page by page under the cursor the last page answered, the host
/// filling the filter's state, mark and milestone words from the call
/// in flight. Every page's count agrees with the walked connection's
/// own count, every number stands once, and of every page the
/// component keeps what the filter takes: a kind or a second mark the
/// connection cannot narrow is kept here, never asked away. Past
/// `bound` kept tickets it is the cut word with no page more asked,
/// as past the ten-page cap; a list that ends short of its own count,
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
    for _ in 1..=PAGES_MAX {
        let mut variables = Vec::new();
        if let Some(word) = &cursor {
            variables.push((CURSOR.to_string(), word.clone()));
        }
        let answer = host.ask(ISSUE_LIST, call(variables))?;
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
pub fn recent_took<A: Ask>(
    host: &mut A,
    project: Option<&str>,
    filter: &wit_site::Filter,
    first: u32,
) -> Result<wit_site::TookTicketDigest, Outcome> {
    let wanted = usize::try_from(first).unwrap_or(usize::MAX);
    let q = search_words(project, filter, true).ok_or(Outcome::Refused(Refusal::Unsupported))?;
    let answer = host.ask(SEARCH_ISSUES, call(Vec::new()))?;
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
            if front_moved(host, filter, &front)? {
                return Err(Outcome::Unread(Unread::Inconsistent));
            }
            kept.truncate(wanted);
            return Ok(wit_site::TookTicketDigest {
                items: kept,
                more: true,
            });
        }
        if !page.page.more {
            if front_moved(host, filter, &front)? {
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
/// it was asked first, its kept front held against the one the walk
/// opened with. True when the front moved, which no answer of a
/// standing list may do between the reads.
fn front_moved<A: Ask>(
    host: &mut A,
    filter: &wit_site::Filter,
    front: &[(String, i64)],
) -> Result<bool, Outcome> {
    let answer = host.ask(SEARCH_ISSUES, call(Vec::new()))?;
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
    // instance is refused before this ask, never asked site-wide.
    let project = project.ok_or(Outcome::Refused(Refusal::Unsupported))?;
    let q =
        search_words(Some(project), filter, false).ok_or(Outcome::Refused(Refusal::Unsupported))?;
    let answer = host.ask(SEARCH_COUNT, call(vec![(Q.to_string(), q)]))?;
    reads_graphql::count(&answer.body).map_err(bad)
}

/// The closed-since read (`tickets.closed-since`): the closed document
/// walked page by page under the cursor the last page answered, the
/// stamp the component's own word written before the first ask and
/// every page after, the mark and milestone words of the filter the
/// host's from the call in flight. The site's since filter takes a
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
    for _ in 1..=PAGES_MAX {
        let mut variables = vec![(SINCE.to_string(), at.clone())];
        if let Some(word) = &cursor {
            variables.push((CURSOR.to_string(), word.clone()));
        }
        let answer = host.ask(CLOSED_SINCE, call(variables))?;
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
