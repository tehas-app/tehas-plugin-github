//! The filed read: the tickets an account filed since a time, so a
//! press whose answer was lost finds the issue it made. The issues an
//! account opened at or after `since`, read from the rest list of the
//! repository's issues with the account's word as its `creator`, every
//! state, sorted newest created first and read page by page until one
//! older than the time. The account's word crosses as the world gives
//! it: `account-id` is the site's stable id of the account. The read
//! first reads the account by that id, because GitHub's `creator`
//! filter takes a login, never the id, and asks the list under the
//! login the account read gave, holding every item of the answer to
//! the id, GitHub's own filter trusted no further than its answer. An
//! account GitHub does not have refuses, never an empty answer: it is
//! the ports' `Refused(Invalid)`, the refusal of a word GitHub never
//! gives, asked no list. A pull request, which GitHub answers in the
//! issues list too, is no ticket and is left out. The answer is oldest
//! first, as `list` is.
//!
//! Past `bound` it is `Unread(Cut)`, never a short list, and so is a
//! list longer than `PAGES` pages. An issue the list gives of another
//! account is `Unread(Inconsistent)`: GitHub's own filter did not hold.
//! A body that does not decode, or an item of a field every issue has
//! that does not read, is `Unread(Malformed)`, never a value made up
//! here.

use serde_json::Value;

use tehas_ports::{Outcome, Refusal, Unread};

use crate::bindings::exports::tehas::adapter::site as wit_site;
use crate::reads_identity::ACCOUNT_BY_ID;
use crate::reads_rest;
use crate::reads_rest::issue::Ask;
use crate::routes::{self, Call};

/// The rest list the read asks: the repository's issues, the creator's
/// word, every state, newest created first, under the route's keys.
pub const FILED_BY: &str = "tickets.filed_by";

/// The most pages read before the list is said to be cut.
const PAGES: u32 = 10;

/// The largest page GitHub answers for a rest list.
const PER_PAGE: usize = 100;

/// One issue of the list, as far as the read holds it: the number and
/// the opener that hold the item to the ticket and the account asked,
/// the title and the first line of the text read from, the page a
/// person opens it on, the time it was opened, and whether it is a pull
/// request, which no ticket is.
struct Listed {
    number: u64,
    title: String,
    body: String,
    link: String,
    created: i64,
    opened_by: u64,
    pull_request: bool,
}

/// The issues the account `by` opened at or after `since`, oldest
/// first, or the ports' outcome for why there is none: an account word
/// GitHub never gives, and an account GitHub does not have, is
/// `Refused(Invalid)` before the list is asked, more items than
/// `bound` and more than [`PAGES`] pages are `Unread(Cut)`, an item of
/// another account is `Unread(Inconsistent)`, and a page or an account
/// answer that does not read is `Unread(Malformed)`.
pub fn filed_by<A: Ask>(
    host: &mut A,
    by: &wit_site::AccountId,
    since: wit_site::At,
    bound: wit_site::Bound,
) -> Result<wit_site::WholeFiled, Outcome> {
    let opened_by = asked_account(by)?;
    // GitHub's `creator` filter takes a login: the account is read by
    // its stable id first, and the list asked under the login it has
    // now. The items are still held to the id, which a rename does
    // not change.
    let login = account_login(host, opened_by)?;
    let want = bound as usize;
    let mut found: Vec<wit_site::Filed> = Vec::new();
    for page in 1..=PAGES {
        let answer = host.ask(FILED_BY, list_call(&login, page))?;
        let listed = listed_page(&answer.body)?;
        if listed.len() > PER_PAGE {
            return Err(Outcome::Unread(Unread::Inconsistent));
        }
        let short = listed.len() < PER_PAGE;
        let mut older = false;
        for item in listed {
            if item.created < since {
                older = true;
                break;
            }
            if item.pull_request {
                continue;
            }
            if item.opened_by != opened_by {
                return Err(Outcome::Unread(Unread::Inconsistent));
            }
            found.push(filed(&item));
            if found.len() > want {
                return Err(Outcome::Unread(Unread::Cut));
            }
        }
        if older || short {
            found.reverse();
            return Ok(found);
        }
    }
    Err(Outcome::Unread(Unread::Cut))
}

/// The account word a read may ask with, checked before any request:
/// a whole number above 0 of the mapping's `number` rule, or the
/// ports' `Refused(Invalid)`. It is the word the account is read by
/// and the item is held to: the site's stable id of the account,
/// which a rename does not change.
fn asked_account(word: &str) -> Result<u64, Outcome> {
    match (routes::check_value("number", word), word.parse::<u64>()) {
        (Ok(()), Ok(id)) if id > 0 => Ok(id),
        _ => Err(Outcome::Refused(Refusal::Invalid)),
    }
}

/// The login of the account `id`, read once before the list: the
/// account read of the id, its answer read by [`login_answered`]. An
/// account GitHub does not have answers `NotFound` there, which is the
/// ports' `Refused(Invalid)`, the refusal of a word GitHub never
/// gives: a gone account refuses, never an empty answer.
fn account_login<A: Ask>(host: &mut A, id: u64) -> Result<String, Outcome> {
    let answer = match host.ask(ACCOUNT_BY_ID, account_call(id)) {
        Ok(answer) => answer,
        Err(Outcome::NotFound) => return Err(Outcome::Refused(Refusal::Invalid)),
        Err(other) => return Err(other),
    };
    login_answered(&answer.body, id)
}

/// The call of the account read: the id under the route's one word,
/// the host filling the credential.
fn account_call(id: u64) -> Call {
    Call {
        arguments: vec![("id".to_string(), id.to_string())],
        query: Vec::new(),
        variables: Vec::new(),
        body: None,
        trigger: None,
    }
}

/// The login of the account `id` as its answer gives it: the answer
/// must name the id asked, else `Unread(Inconsistent)`, the rest held
/// to what the component can carry: a non-empty login word of the
/// mapping and one of the three types GitHub gives an account, else
/// `Unread(Malformed)`. A bot files tickets too: its whole
/// `<slug>[bot]` login stands here, where the identity realm's reader
/// of a login ([`crate::reads_identity::read_user`]) drops it, no
/// bot being a holder or an assignee.
fn login_answered(body: &[u8], id: u64) -> Result<String, Outcome> {
    let v: Value = serde_json::from_slice(body).map_err(|_| malformed())?;
    let said = v.get("id").and_then(Value::as_u64).ok_or_else(malformed)?;
    if said != id {
        return Err(Outcome::Unread(Unread::Inconsistent));
    }
    let login = v
        .get("login")
        .and_then(Value::as_str)
        .filter(|l| !l.is_empty())
        .filter(|l| routes::check_value("login", l).is_ok())
        .ok_or_else(malformed)?;
    match v.get("type").and_then(Value::as_str) {
        Some("User") | Some("Organization") | Some("Bot") => Ok(login.to_string()),
        _ => Err(malformed()),
    }
}

/// The words of one page of the issues `login` opened: the account's
/// login under `creator`, which is the word GitHub's filter takes, the
/// state word that takes open and closed tickets alike, the newest
/// created first, and the size of the page and its number under the
/// route's listed keys; the route holds no template variable of the
/// caller's.
fn list_call(login: &str, page: u32) -> Call {
    Call {
        arguments: Vec::new(),
        query: vec![
            ("creator".to_string(), login.to_string()),
            ("state".to_string(), "all".to_string()),
            ("sort".to_string(), "created".to_string()),
            ("direction".to_string(), "desc".to_string()),
            ("per_page".to_string(), PER_PAGE.to_string()),
            ("page".to_string(), page.to_string()),
        ],
        variables: Vec::new(),
        body: None,
        trigger: None,
    }
}

/// One page of the list: its items read in the site's order, or
/// `Unread(Malformed)` where the body is no list or an item does not
/// read.
fn listed_page(body: &[u8]) -> Result<Vec<Listed>, Outcome> {
    let root: Value = serde_json::from_slice(body).map_err(|_| malformed())?;
    let items = root.as_array().ok_or_else(malformed)?;
    items.iter().map(listed).collect()
}

/// The ports' `Unread(Malformed)`, spelled once for the page arm.
fn malformed() -> Outcome {
    Outcome::Unread(Unread::Malformed)
}

/// One issue of the list, None where a field every issue has does not
/// read. The `pull_request` field GitHub gives a pull request among the
/// issues reads as a flag, not as its value.
fn listed(v: &Value) -> Result<Listed, Outcome> {
    listed_of(v).ok_or_else(malformed)
}

/// The issue of the list read, None where a field does not read.
fn listed_of(v: &Value) -> Option<Listed> {
    let number = v.get("number").and_then(Value::as_u64).filter(|n| *n > 0)?;
    let title = v.get("title").and_then(Value::as_str)?.to_string();
    let body = match v.get("body") {
        None | Some(Value::Null) => String::new(),
        Some(body) => body.as_str()?.to_string(),
    };
    let link = v
        .get("html_url")
        .and_then(Value::as_str)
        .filter(|u| reads_rest::web_link(u))?
        .to_owned();
    let created = reads_rest::epoch(v.get("created_at").and_then(Value::as_str)?)?;
    let opened_by = v
        .get("user")
        .and_then(|user| user.get("id"))
        .and_then(Value::as_u64)?;
    let pull_request = v.get("pull_request").is_some_and(|p| !p.is_null());
    Some(Listed {
        number,
        title,
        body,
        link,
        created,
        opened_by,
        pull_request,
    })
}

/// The filed ticket of an issue read: its key its number, its title the
/// site's, its first line the first line of the text as the marker
/// reading gives it, of that issue, and its link the page the answer
/// names.
fn filed(item: &Listed) -> wit_site::Filed {
    let (text, _) = reads_rest::read_markers_of(&item.body, Some(item.number));
    wit_site::Filed {
        key: wit_site::TicketKey::Number(item.number.to_string()),
        title: item.title.clone(),
        first_line: text.lines().next().unwrap_or_default().to_owned(),
        link: item.link.clone(),
    }
}
