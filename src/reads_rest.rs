//! The typed readers of the served rest reads (10.2): each decodes a
//! 2xx answer of GitHub's rest API into the ports' value, or the ports'
//! unread word for why it is no value: `Unread(Malformed)` for a body
//! that does not decode, never a value made up here. The words
//! of the values (the markers in a body, the folded logins, the times)
//! are the factory's, held in its GitHub port; this module reads them
//! the same way, for GitHub's fields are known here and nowhere else
//! (R1).

use crate::bindings::exports::tehas::adapter::site as wit_site;
use crate::bindings::tehas::adapter::outcome as wit_out;
use serde_json::Value;
use tehas_ports::{Outcome, Unread};

/// The reads of one repository and one issue (`src/reads_issue.rs`):
/// declared here, beside the rest readers they read with, so the crate
/// root keeps its own list.
#[path = "reads_issue.rs"]
pub mod issue;

/// The notes read: GitHub's list of a ticket's comments, as the port's
/// took of comments. `more` reads true when the answer's Link header
/// names a next page. A body that is not a list of comments, or a
/// comment of a field that does not read, is `Unread(Malformed)`.
pub fn comments(
    headers: &[(String, String)],
    body: &[u8],
) -> Result<wit_site::TookComment, Unread> {
    let root = array(body).ok_or(Unread::Malformed)?;
    let items = root.as_array().ok_or(Unread::Malformed)?;
    let mut taken = Vec::with_capacity(items.len());
    for item in items {
        taken.push(comment(item).ok_or(Unread::Malformed)?);
    }
    Ok(wit_site::TookComment {
        items: taken,
        more: has_next(headers),
    })
}

/// The release of the rest read of the one release of a tag, or of the
/// rest read of the site's latest: the release whole as [`release`]
/// reads it, or `Unread(Malformed)` where the answer is no object or a
/// field the world's record needs does not read. The tag of the answer
/// is held to the tag asked by the caller, which knows what it asked and
/// is not carried in this answer's words.
pub fn release_one(
    _headers: &[(String, String)],
    body: &[u8],
) -> Result<wit_site::Release, Unread> {
    let v: Value = serde_json::from_slice(body).map_err(|_| Unread::Malformed)?;
    if !v.is_object() {
        return Err(Unread::Malformed);
    }
    release(&v).ok_or(Unread::Malformed)
}

/// One page of the releases list read as the port's took of releases:
/// the releases of the page whole, and `more` exactly where the Link
/// header names a next page. A page that says more follow is an answer
/// and not a cut: the port's took carries `more`, and the caller holds the page to the `first` it asked. A body that
/// is not a list of releases, or a release of a field that does not
/// read, is `Unread(Malformed)`.
pub fn recent_releases(
    headers: &[(String, String)],
    body: &[u8],
) -> Result<wit_site::TookRelease, Unread> {
    let root = array(body).ok_or(Unread::Malformed)?;
    let items = root.as_array().ok_or(Unread::Malformed)?;
    let mut taken = Vec::with_capacity(items.len());
    for item in items {
        taken.push(release(item).ok_or(Unread::Malformed)?);
    }
    Ok(wit_site::TookRelease {
        items: taken,
        more: has_next(headers),
    })
}

/// One file of a release, as far as the download read holds it: its
/// rest number, the `bigid` the asset's rest read takes, and its name.
pub struct ReleaseAsset {
    /// The asset's REST number.
    pub id: String,
    /// Its name, as the release lists it.
    pub name: String,
}

/// The tag and the files of the release a rest read answered, for
/// `code_host.download`: the release whole as [`release`] reads it and
/// its assets each held to its own words. Each asset gives a number of
/// its own, a `bigid` the asset's rest read takes and never 0, a name,
/// and the API link of that same asset on the repository the answer
/// came from, `https://api.github.com/repos/{owner}/{repo}/releases/assets/{id}`,
/// the `{id}` its own number: a release or an asset of a field that
/// does not read is `Unread(Malformed)`, an asset whose link is no
/// such link, or names another number than its own, is
/// `Unread(Inconsistent)` — a word of another asset never answers for
/// the one asked. The names must not repeat: GitHub gives the files of
/// a release one name each, and an answer that names one file twice
/// answers no fetch of that name.
pub fn release_assets(
    _headers: &[(String, String)],
    body: &[u8],
) -> Result<(String, Vec<ReleaseAsset>), Unread> {
    let v: Value = serde_json::from_slice(body).map_err(|_| Unread::Malformed)?;
    if !v.is_object() {
        return Err(Unread::Malformed);
    }
    let rel = release(&v).ok_or(Unread::Malformed)?;
    // The repository the answer itself came from, read from the release's
    // own page on github.com: an asset's API link names it too, and the
    // two must name the same one.
    let site = match rel
        .link
        .strip_prefix("https://github.com/")
        .map(|p| p.split('/').take(2).collect::<Vec<_>>())
        .as_deref()
    {
        Some([owner, repo]) if segment(owner) && segment(repo) => (*owner, *repo),
        _ => return Err(Unread::Inconsistent),
    };
    let assets = v
        .get("assets")
        .and_then(Value::as_array)
        .ok_or(Unread::Malformed)?;
    let mut read = Vec::with_capacity(assets.len());
    for a in assets {
        let id = a
            .get("id")
            .and_then(Value::as_u64)
            .filter(|i| *i > 0)
            .ok_or(Unread::Malformed)?;
        let name = text(a.get("name"))
            .filter(|n| !n.is_empty())
            .ok_or(Unread::Malformed)?;
        let link = text(a.get("url")).ok_or(Unread::Malformed)?;
        let own = link
            .strip_prefix("https://api.github.com/repos/")
            .and_then(|rest| rest.strip_suffix(&format!("/releases/assets/{id}")))
            .and_then(|names| names.split_once('/'))
            .filter(|(owner, repo)| *owner == site.0 && *repo == site.1);
        if own.is_none() {
            return Err(Unread::Inconsistent);
        }
        read.push(ReleaseAsset {
            id: id.to_string(),
            name: name.to_owned(),
        });
    }
    if read
        .iter()
        .enumerate()
        .any(|(i, a)| read[i + 1..].iter().any(|b| b.name == a.name))
    {
        return Err(Unread::Inconsistent);
    }
    Ok((rel.tag, read))
}

/// One page of a blueprint's comments, read as the factory's blueprint
/// port reads it (`port/blueprints.rs`, `read_comments`): each comment's
/// id its REST number, its text read through the marker reading as a text
/// of the blueprint, its revision the sum of its raw text, markers in, and
/// its link the comment's own on that issue. Beside them, whether a
/// comment of the page was touched (its `updated_at` moved from its
/// `created_at`, or its text holds our marker syntax or may name an
/// approval, which an edit in the second it was written leaves
/// unmoved, [`may_be_edited`]): who edited such a comment is no
/// word of this answer, so none is told here, and the caller decides
/// what a touched page answers. `next` reads true when the Link header
/// names a next page.
pub struct IssueComments {
    /// The comments of the page, in the site's order, each unedited as
    /// far as this answer tells; the touched ones get their editor and
    /// their edit stamp from the by-number walk that answers them
    /// (`reads_issue::comment_edits_fill`).
    pub comments: Vec<wit_site::Comment>,
    /// A comment of the page was touched.
    pub touched: bool,
    /// Each touched comment: its REST number and the `updated_at` stamp
    /// the page gives it, the stamp the walk's last edit may not pass
    /// (tehas-app/tehas-plugin-github#133).
    pub touched_items: Vec<(u64, i64)>,
    /// The Link header names a next page.
    pub next: bool,
}

/// The comments page of blueprint `no` (`tickets.notes`), as
/// [`IssueComments`] says. A body that is not a list of comments, or a
/// comment of a field that does not read, is `Unread(Malformed)`; a
/// comment whose link is not one on issue `no`, or whose number or time
/// does not rise from the one before it, is `Unread(Inconsistent)`.
pub fn issue_comments(
    no: u64,
    headers: &[(String, String)],
    body: &[u8],
) -> Result<IssueComments, Unread> {
    let root = array(body).ok_or(Unread::Malformed)?;
    let items = root.as_array().ok_or(Unread::Malformed)?;
    let mut read = Vec::with_capacity(items.len());
    for item in items {
        read.push(issue_comment(no, item).ok_or(Unread::Malformed)?);
    }
    let mut before: Option<(u64, i64)> = None;
    let mut comments = Vec::with_capacity(read.len());
    let mut touched_items = Vec::new();
    for (number, on_issue, touched_item, _moved, updated, comment) in read {
        if !on_issue || before.is_some_and(|(n, at)| number <= n || comment.created < at) {
            return Err(Unread::Inconsistent);
        }
        before = Some((number, comment.created));
        if touched_item {
            touched_items.push((number, updated));
        }
        comments.push(comment);
    }
    let touched = !touched_items.is_empty();
    Ok(IssueComments {
        comments,
        touched,
        touched_items,
        next: has_next(headers),
    })
}

/// One comment of a blueprint's page: its REST number, whether its link
/// is its own on issue `no`, whether it was touched, whether its
/// `updated_at` moved from its `created_at` (an answer that only may
/// name an approval is untouched by this second word), and the comment;
/// None when a field every comment has does not read.
fn issue_comment(no: u64, v: &Value) -> Option<(u64, bool, bool, bool, i64, wit_site::Comment)> {
    let number = v.get("id").and_then(Value::as_u64).filter(|i| *i > 0)?;
    let link = text(v.get("html_url"))?;
    let on_issue = link.starts_with("https://github.com/")
        && link.ends_with(&format!("/issues/{no}#issuecomment-{number}"));
    let link = Some(link).filter(|u| web_link(u))?;
    let author = match v.get("user") {
        None | Some(Value::Null) => None,
        Some(user) => rest_account(user)?,
    };
    let created = epoch(text(v.get("created_at"))?)?;
    let updated = epoch(text(v.get("updated_at"))?)?;
    let raw = match v.get("body") {
        None | Some(Value::Null) => "",
        Some(body) => body.as_str()?,
    };
    let moved = updated != created;
    let touched = may_be_edited(created, updated, raw) || may_name_approval(raw, no);
    let (body, markers) = read_markers_of(raw, Some(no));
    Some((
        number,
        on_issue,
        touched,
        moved,
        updated,
        wit_site::Comment {
            id: number.to_string(),
            author,
            editor: None,
            created,
            edited: None,
            body,
            markers,
            revision: text_sum(raw),
            raw: Some(raw.to_owned()),
            link: link.to_owned(),
        },
    ))
}

/// The comment `n` of a `comments.get` answer, held to it by every word
/// the answer carries: the by-id comment reads and the note edits read
/// share. Beside the comment: the number of the issue its page link
/// stands on (the last segment of it), whether the answer says the
/// comment was touched, whether its `updated_at` moved from its
/// `created_at`, and the `updated_at` stamp itself — the stamp the
/// by-number walk's last edit may not pass. The touched refusal is no
/// word of this read: the reads that ride it lift the touched comment
/// where the by-number question has answered it, and refuse it where
/// the walk holds it not (tehas-app/tehas-plugin-github#133).
pub(crate) fn comment_answer(
    n: u64,
    body: &[u8],
) -> Result<(u64, bool, bool, i64, wit_site::Comment), Outcome> {
    let malformed = Outcome::Unread(Unread::Malformed);
    let inconsistent = Outcome::Unread(Unread::Inconsistent);
    let v: Value = serde_json::from_slice(body).map_err(|_| malformed.clone())?;
    if !v.is_object() {
        return Err(malformed);
    }
    match v.get("id").map(Value::as_u64) {
        Some(Some(id)) if id == n => {}
        Some(Some(_)) => return Err(inconsistent),
        _ => return Err(malformed),
    }
    let api = text(v.get("url"))
        .and_then(|u| u.strip_prefix("https://api.github.com/repos/"))
        .and_then(|u| u.strip_suffix(&format!("/issues/comments/{n}")))
        .and_then(|r| r.split_once('/'))
        .filter(|(o, r)| segment(o) && segment(r))
        .ok_or_else(|| inconsistent.clone())?;
    let (owner, repo) = api;
    let html = text(v.get("html_url")).ok_or_else(|| malformed.clone())?;
    let page = html
        .strip_suffix(&format!("#issuecomment-{n}"))
        .and_then(|p| p.strip_prefix(&format!("https://github.com/{owner}/{repo}/")))
        .ok_or_else(|| inconsistent.clone())?;
    let (kind, no) = page.split_once('/').ok_or_else(|| inconsistent.clone())?;
    let no = no
        .parse::<u64>()
        .ok()
        .filter(|x| *x > 0 && x.to_string() == no)
        .ok_or_else(|| inconsistent.clone())?;
    match kind {
        "issues" => {}
        "pull" => return Err(Outcome::NotFound),
        _ => return Err(inconsistent),
    }
    let issue = format!("https://api.github.com/repos/{owner}/{repo}/issues/{no}");
    if text(v.get("issue_url")) != Some(issue.as_str()) {
        return Err(inconsistent);
    }
    let (answered, on_issue, touched, moved, updated, comment) =
        issue_comment(no, &v).ok_or(malformed)?;
    if !on_issue || answered != n {
        return Err(inconsistent);
    }
    Ok((no, touched, moved, updated, comment))
}

/// The single comment read the note edits read rides: the one
/// `comments.get` the by-id reads ride, its adapter word the comment's
/// own REST number, and the answer held to the comment asked
/// ([`comment_answer`]). The issue number its page link's last segment
/// gives is the number the by-number document is asked with; the second
/// word says whether the comment was touched, the refusal the by-number
/// answer lifts and the unanswered read keeps.
pub fn note_edits_comment<A: issue::Ask>(host: &mut A, id: u64) -> Result<(u64, bool), Outcome> {
    let answer = host.ask(
        issue::COMMENT_GET,
        crate::routes::Call {
            arguments: vec![("id".to_string(), id.to_string())],
            query: Vec::new(),
            variables: Vec::new(),
            body: None,
            trigger: None,
        },
    )?;
    let (no, touched, _, _, _) = comment_answer(id, &answer.body)?;
    Ok((no, touched))
}

/// An owner or a repository's name as GitHub's links carry it: no
/// slash, no dot segment, nothing empty. The one check of the crate;
/// the blueprints realm takes it too.
pub(crate) fn segment(v: &str) -> bool {
    !v.is_empty()
        && v != "."
        && v != ".."
        && v.bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.'))
}

/// The sum of a text as the factory sums a comment's or a body's raw
/// text: the sha256 of it with carriage returns dropped
/// (`approval::body_sum`).
pub(crate) fn text_sum(raw: &str) -> String {
    tehas_core::sum::sha256_hex(raw.replace('\r', "").as_bytes())
}

/// Whether a comment's edit must be asked of the by-number walk: its
/// `updated_at` moved from its `created_at`, or its text holds our
/// marker syntax ([`crate::markers_edit::foreign_text`]). GitHub gives
/// both stamps to the second, so an edit in the second the comment was
/// made leaves them equal; equal stamps prove no text a program trusts
/// unedited, and the walk's last edit and versions answer it
/// (tehas-app/tehas-plugin-github#320).
fn may_be_edited(created: i64, updated: i64, raw: &str) -> bool {
    updated != created || crate::markers_edit::foreign_text(raw)
}

/// Whether a comment could name the approval of issue `no`, for any sum,
/// as the factory asks it (`port/blueprints.rs`, `may_name_approval`, over
/// `approval::names_approval`): its whole text the one line
/// `Start #<no> on <word>`, a period after it or none, the two words in
/// any case, at most three spaces before it and only spaces or tabs
/// between the words.
fn may_name_approval(raw: &str, no: u64) -> bool {
    let body = raw.replace("\r\n", "\n").replace('\r', "\n");
    let mut lines = body
        .split('\n')
        .map(|l| l.trim_end_matches([' ', '\t', '\r']))
        .filter(|l| !l.is_empty());
    let (Some(line), None) = (lines.next(), lines.next()) else {
        return false;
    };
    let text = line.trim_start_matches(' ');
    if line.len() - text.len() > 3 || text.starts_with(char::is_whitespace) {
        return false;
    }
    let words: Vec<&str> = text.split([' ', '\t']).filter(|w| !w.is_empty()).collect();
    let tag = format!("#{no}");
    matches!(
        words.as_slice(),
        [start, t, on, _] if start.eq_ignore_ascii_case("start")
            && *t == tag
            && on.eq_ignore_ascii_case("on")
    )
}

/// The login GitHub shows for every account that is gone. A number beside it
/// would be one for all of them, so none is told. It is held by the name,
/// since no recording shows such a user of a REST answer.
const GONE: &str = "ghost";

/// The account of a REST `user`, as the factory reads one
/// (`tickets.rs`, `account`): the code host's, its login folded, its id
/// the user's number and its kind the user's type, a Bot another
/// program's, a User a person, anything else the site not saying.
/// `Some(None)` where it names nobody (an empty or absent login); None
/// where a field it gives does not read. An account that is gone has no
/// number ([`GONE`]).
pub(crate) fn rest_account(user: &Value) -> Option<Option<wit_site::Account>> {
    let u = user.as_object()?;
    let login = match u.get("login") {
        None | Some(Value::Null) => return Some(None),
        Some(login) => login.as_str()?,
    };
    if login.is_empty() {
        return Some(None);
    }
    let kind = match u.get("type").and_then(Value::as_str) {
        Some("Bot") => wit_out::AccountKind::Bot,
        Some("User") => wit_out::AccountKind::Person,
        _ => wit_out::AccountKind::Unknown,
    };
    let login = crate::reads_graphql::folded(login);
    let id = match u.get("id") {
        None | Some(Value::Null) => None,
        Some(id) => Some(id.as_u64()?.to_string()),
    };
    Some(Some(wit_site::Account {
        realm: wit_site::Realm::CodeHost,
        id: id.filter(|_| login != GONE),
        login,
        kind,
    }))
}

/// The body as GitHub's list, None when it is not JSON or not an array.
fn array(body: &[u8]) -> Option<Value> {
    let root = serde_json::from_slice::<Value>(body).ok()?;
    if root.is_array() {
        Some(root)
    } else {
        None
    }
}

/// Whether the Link header names a next page.
pub(crate) fn has_next(headers: &[(String, String)]) -> bool {
    headers.iter().any(|(name, value)| {
        name.eq_ignore_ascii_case("link")
            && value.split(',').any(|part| {
                part.split(';').any(|param| {
                    let param = param.trim();
                    param.eq_ignore_ascii_case("rel=\"next\"")
                        || param.eq_ignore_ascii_case("rel=next")
                })
            })
    })
}

/// The text of a field, None when it is absent, null or not a string.
fn text(v: Option<&Value>) -> Option<&str> {
    v.and_then(Value::as_str)
}

/// Whether a link the site gave keeps the world's web link rule, which
/// the ports own (`tehas_ports::WebLink`): `https`, no user or password
/// part, no space or control character, at most 8,192 characters. Every
/// link a reader hands on is held to it, for a hostile answer could send
/// any text in a link's place; one that fails is no value of its item.
pub(crate) fn web_link(link: &str) -> bool {
    tehas_ports::WebLink::new(link).is_ok()
}

/// One comment of the page, None when a field the port's value needs
/// does not read. The id is the comment's REST number, the `bigid`
/// comments.get and comments.update take, as in-tree gave it; a comment
/// with no number, or a number of 0, does not read. The author is the
/// tickets' account of the `user` ([`rest_account`]), None where the site
/// names nobody. The revision is the
/// comment's updated_at text. The body goes through the marker reading:
/// `raw` holds it whole, `body` holds it without our markers, and
/// `markers` holds what the reading found.
fn comment(v: &Value) -> Option<wit_site::Comment> {
    let id = v
        .get("id")
        .and_then(Value::as_u64)
        .filter(|i| *i > 0)?
        .to_string();
    let author = match v.get("user") {
        None | Some(Value::Null) => None,
        Some(user) => rest_account(user)?.map(|account| wit_site::Account {
            realm: wit_site::Realm::Tickets,
            ..account
        }),
    };
    let created = epoch(text(v.get("created_at"))?)?;
    let updated = text(v.get("updated_at"));
    let edited = match updated {
        Some(t) => Some(epoch(t)?),
        None => None,
    };
    let raw = text(v.get("body")).unwrap_or_default();
    let read = read_markers(raw);
    Some(wit_site::Comment {
        id,
        author,
        editor: None,
        created,
        edited,
        body: read.0,
        markers: read.1,
        revision: updated.unwrap_or_default().to_owned(),
        raw: Some(raw.to_owned()),
        link: text(v.get("html_url")).filter(|u| web_link(u))?.to_owned(),
    })
}

/// One release of the list, None when a field the port's value needs
/// does not read. The notes go through the marker reading and are kept
/// without our markers, empty when the release carries none; the world's
/// release record holds no marker list, so the reading's markers are
/// dropped here. A draft has no published time and a published release
/// is no draft, as the factory holds it: an answer that breaks that is
/// no answer.
fn release(v: &Value) -> Option<wit_site::Release> {
    let id = v.get("id").and_then(Value::as_u64).filter(|i| *i > 0)?;
    let published = match text(v.get("published_at")) {
        Some(t) => Some(epoch(t)?),
        None => None,
    };
    let draft = v.get("draft").and_then(Value::as_bool)?;
    if draft != published.is_none() {
        return None;
    }
    let files = v
        .get("assets")?
        .as_array()?
        .iter()
        .map(|a| {
            Some(wit_out::ReleaseFile {
                name: text(a.get("name"))?.to_owned(),
                size: a.get("size").and_then(Value::as_u64)?.to_string(),
            })
        })
        .collect::<Option<Vec<_>>>()?;
    Some(wit_site::Release {
        id: id.to_string(),
        tag: text(v.get("tag_name"))?.to_owned(),
        title: text(v.get("name")).unwrap_or_default().to_owned(),
        draft,
        prerelease: v.get("prerelease").and_then(Value::as_bool)?,
        published,
        notes: read_markers(text(v.get("body")).unwrap_or_default()).0,
        files,
        link: text(v.get("html_url")).filter(|u| web_link(u))?.to_owned(),
    })
}

/// A time of GitHub's as the strict shape "YYYY-MM-DDTHH:MM:SSZ", each
/// digit held, to seconds since the epoch. Anything else, a day the
/// month does not hold among it, does not read.
pub(crate) fn epoch(text: &str) -> Option<i64> {
    let b = text.as_bytes();
    if b.len() != 20
        || b[4] != b'-'
        || b[7] != b'-'
        || b[10] != b'T'
        || b[13] != b':'
        || b[16] != b':'
        || b[19] != b'Z'
    {
        return None;
    }
    let digits = |from: usize, to: usize| -> Option<i64> {
        let mut n: i64 = 0;
        for c in &b[from..to] {
            if !c.is_ascii_digit() {
                return None;
            }
            n = n * 10 + i64::from(c - b'0');
        }
        Some(n)
    };
    let year = digits(0, 4)?;
    let month = digits(5, 7)?;
    let day = digits(8, 10)?;
    let hour = digits(11, 13)?;
    let minute = digits(14, 16)?;
    let second = digits(17, 19)?;
    if !(1..=12).contains(&month) || hour > 23 || minute > 59 || second > 60 {
        return None;
    }
    if day < 1 || day > days_in_month(year, month) {
        return None;
    }
    Some(days_from_civil(year, month, day) * 86400 + hour * 3600 + minute * 60 + second)
}

/// How many days the month of the year has.
fn days_in_month(year: i64, month: i64) -> i64 {
    const MONTHS: [i64; 12] = [31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
    let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    if month == 2 && leap {
        29
    } else {
        MONTHS[(month - 1) as usize]
    }
}

/// The days from 1970-01-01 to the civil date, as Howard Hinnant's
/// algorithm gives them.
fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let year = if month <= 2 { year - 1 } else { year };
    let era = if year >= 0 { year } else { year - 399 } / 400;
    let year_of_era = year - era * 400;
    let shifted = (month + 9) % 12;
    let day_of_year = (153 * shifted + 2) / 5 + day - 1;
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    era * 146097 + day_of_era - 719468
}

// The marker reading, the factory's held to what a comment body and a
// release's notes carry: the wrapper grammar of `host/markers.tsv`, read
// outside a quote and outside code. The parts the served reads never
// meet, a link's destination, an escaped wrapper, a block's foreign
// item, stay where the factory holds them.

/// What stands between a marker's `<!--` and its kind's word.
const OURS: &str = "tehas:";

/// A marker's wrapper as the table writes it, up to the kind's word.
const WRAP: &str = "<!-- tehas:";

/// The comment's opening, as the rows write it, up to the kind's word.
const OPEN: &str = "<!-- ";

/// The byte order mark an editor may put before a text: no part of the
/// first line's words, as CommonMark skips it.
const BOM: char = '\u{feff}';

/// The name of industry's hold marker, a project marker on a comment:
/// its fields name who held it and, when it waited on tickets, the
/// numbers with commas between (tehas-industry v2.1.3
/// crates/queue/src/ticket.rs:327).
pub const HOLD: &str = "industry:hold";

/// The name of the millwright's own question, a project marker: 1.0
/// wrote it as the millwright's marker with `asked=` alone, which the
/// reader reads as this name, its key and the question's key
/// (v2.1.3 crates/queue/src/ticket.rs:334).
pub const ASKED: &str = "industry:asked";

/// The name of om's marker on an issue it filed, a project marker: 1.0
/// wrote it as `OM_WORD` with `OM_FINGERPRINT`, which the reader reads
/// as this name, found by that field (v2.1.3
/// crates/queue/src/ticket.rs:338).
pub const OM: &str = "industry:om";

/// om's word in the text 1.0 wrote, before its fingerprint.
pub const OM_WORD: &str = "tehas-om";

/// The field of om's marker, and of its key, that holds the fingerprint.
pub const OM_FINGERPRINT: &str = "fingerprint";

/// The field of the millwright's question in the text 1.0 wrote, and of
/// its key.
pub const ASKED_FIELD: &str = "asked";

/// The 1.x word of a millwright's marker: it reads as an unreadable one.
const OLD_MILLWRIGHT: &str = "fixer";

/// What a field of a marker's row takes.
#[derive(PartialEq, Eq)]
enum Rule {
    /// The number of a blueprint: at most 9 digits, no leading zero, never 0.
    Blueprint,
    /// A decimal number of at most this many digits, no leading zero.
    Number(usize),
    /// `min` to `max` numbers of at most `digits` digits, commas between.
    Numbers {
        min: usize,
        max: usize,
        digits: usize,
    },
    /// One of these words.
    Words(&'static [&'static str]),
    /// At most this many of `a-z`, `0-9` and `-`, maybe none.
    Word(usize),
    /// Exactly this many lower-case hex digits.
    Hex(usize),
    /// 1 to this many characters of a ticket's key.
    Key(usize),
    /// A block's enclosed text, never a `name=value` of the row.
    Text,
}

/// One field of a marker's row.
struct Field {
    name: &'static str,
    optional: bool,
    rule: Rule,
}

/// The marker kinds of the table, for the reading's own comparisons.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Question,
    Blocked,
    HoldCleared,
    Park,
    Finish,
    LastAttempt,
    Millwright,
    TicketOf,
    Link,
    Declined,
}

/// A kind of the table, in the world's shape.
fn wit_kind(kind: Kind) -> wit_out::MarkerKind {
    match kind {
        Kind::Question => wit_out::MarkerKind::Question,
        Kind::Blocked => wit_out::MarkerKind::Blocked,
        Kind::HoldCleared => wit_out::MarkerKind::HoldCleared,
        Kind::Park => wit_out::MarkerKind::Park,
        Kind::Finish => wit_out::MarkerKind::Finish,
        Kind::LastAttempt => wit_out::MarkerKind::LastAttempt,
        Kind::Millwright => wit_out::MarkerKind::Millwright,
        Kind::TicketOf => wit_out::MarkerKind::TicketOf,
        Kind::Link => wit_out::MarkerKind::Link,
        Kind::Declined => wit_out::MarkerKind::Declined,
    }
}

/// A kind of the world, back to the table's, None for one the table has
/// no row for.
fn of_wit_kind(kind: &wit_out::MarkerKind) -> Option<Kind> {
    Some(match kind {
        wit_out::MarkerKind::Question => Kind::Question,
        wit_out::MarkerKind::Blocked => Kind::Blocked,
        wit_out::MarkerKind::HoldCleared => Kind::HoldCleared,
        wit_out::MarkerKind::Park => Kind::Park,
        wit_out::MarkerKind::Finish => Kind::Finish,
        wit_out::MarkerKind::LastAttempt => Kind::LastAttempt,
        wit_out::MarkerKind::Millwright => Kind::Millwright,
        wit_out::MarkerKind::TicketOf => Kind::TicketOf,
        wit_out::MarkerKind::Link => Kind::Link,
        wit_out::MarkerKind::Declined => Kind::Declined,
        wit_out::MarkerKind::Project(_) | wit_out::MarkerKind::Unknown => return None,
    })
}

/// One row of `host/markers.tsv`: a kind, its word after `OURS`, the
/// close line of a block, and its fields in the order they are written.
struct Row {
    kind: Kind,
    word: &'static str,
    close: Option<&'static str>,
    fields: &'static [Field],
}

/// The rows, in the table's order.
const ROWS: &[Row] = &[
    Row {
        kind: Kind::Question,
        word: "question",
        close: None,
        fields: &[
            Field {
                name: "kind",
                optional: false,
                rule: Rule::Words(&["plan", "park"]),
            },
            Field {
                name: "issue",
                optional: false,
                rule: Rule::Blueprint,
            },
            Field {
                name: "turn",
                optional: false,
                rule: Rule::Number(9),
            },
        ],
    },
    Row {
        kind: Kind::Blocked,
        word: "blocked",
        close: None,
        fields: &[Field {
            name: "by",
            optional: false,
            rule: Rule::Numbers {
                min: 1,
                max: 20,
                digits: 9,
            },
        }],
    },
    Row {
        kind: Kind::HoldCleared,
        word: "hold-cleared",
        close: None,
        fields: &[],
    },
    Row {
        kind: Kind::Park,
        word: "park",
        close: None,
        fields: &[
            Field {
                name: "issue",
                optional: false,
                rule: Rule::Blueprint,
            },
            Field {
                name: "step",
                optional: false,
                rule: Rule::Word(40),
            },
            Field {
                name: "kind",
                optional: false,
                rule: Rule::Word(40),
            },
            Field {
                name: "provider",
                optional: false,
                rule: Rule::Words(&["0", "1"]),
            },
            Field {
                name: "sig",
                optional: false,
                rule: Rule::Hex(64),
            },
        ],
    },
    Row {
        kind: Kind::Finish,
        word: "finish",
        close: None,
        fields: &[
            Field {
                name: "issue",
                optional: false,
                rule: Rule::Blueprint,
            },
            Field {
                name: "result",
                optional: false,
                rule: Rule::Words(&["opened", "refused", "stopped"]),
            },
            Field {
                name: "by",
                optional: true,
                rule: Rule::Words(&["poll"]),
            },
        ],
    },
    Row {
        kind: Kind::LastAttempt,
        word: "last-attempt",
        close: Some("<!-- /tehas:last-attempt -->"),
        fields: &[
            Field {
                name: "base",
                optional: false,
                rule: Rule::Hex(64),
            },
            Field {
                name: "note",
                optional: false,
                rule: Rule::Text,
            },
        ],
    },
    Row {
        kind: Kind::Millwright,
        word: "millwright",
        close: None,
        fields: &[
            Field {
                name: "issue",
                optional: false,
                rule: Rule::Blueprint,
            },
            Field {
                name: "action",
                optional: false,
                rule: Rule::Words(&["retry", "change", "answer", "finish", "person", "ask"]),
            },
        ],
    },
    Row {
        kind: Kind::TicketOf,
        word: "ticket-of",
        close: None,
        fields: &[Field {
            name: "ticket",
            optional: false,
            rule: Rule::Key(128),
        }],
    },
    Row {
        kind: Kind::Link,
        word: "link",
        close: None,
        fields: &[
            Field {
                name: "blueprint",
                optional: false,
                rule: Rule::Number(9),
            },
            Field {
                name: "remove",
                optional: true,
                rule: Rule::Words(&["1"]),
            },
        ],
    },
    Row {
        kind: Kind::Declined,
        word: "declined",
        close: None,
        fields: &[Field {
            name: "question",
            optional: false,
            rule: Rule::Number(19),
        }],
    },
];

/// The markers of `body` and the text without them, as the factory's
/// reading gives them: the markers in the order they stand, the text
/// without the wrapped ones. Shared with the graphql readers, which
/// read a comment edit's diff with the same one rule (R1).
pub(crate) fn read_markers(body: &str) -> (String, Vec<wit_site::Marker>) {
    read_markers_of(body, None)
}

/// The markers of `body` read as a text of the item numbered `item`, as
/// the factory's `markers::read(body, Some(item))` reads them: another
/// item's marker, one whose blueprint field names a blueprint other than
/// `item`, is no marker of this text, read or unreadable, and its words
/// stay in the text. With no item, every marker is the text's own, as
/// [`read_markers`] reads them.
pub fn read_markers_of(body: &str, item: Option<u64>) -> (String, Vec<wit_site::Marker>) {
    let lines = lines(body);
    let (spans, markers) = found_of(body, &lines, item);
    (without(body, &lines, &spans), markers)
}

/// Where each marker [`read_markers_of`] takes out of the text of
/// `body` stands, in order: the one reading, so an edit that keeps the
/// markers where they stood takes the same bytes out as the read did.
pub(crate) fn spans_of(body: &str, item: Option<u64>) -> Vec<(usize, usize)> {
    found_of(body, &lines(body), item).0
}

/// The spans [`read_markers_of`] takes out of the text and the markers
/// it reads, both in the order they stand.
fn found_of(
    body: &str,
    lines: &[Line],
    item: Option<u64>,
) -> (Vec<(usize, usize)>, Vec<wit_site::Marker>) {
    let dead = dead(body, lines);
    let mut found = wrapped(body, lines, &dead, item);
    found.extend(bare(body, lines, &dead, &found, item));
    // Industry's own markers, read beside the factory's rows and ordered
    // with them by position (v2.1.3 marker_text.rs, `placed`).
    found.extend(hold(body, lines));
    found.extend(fingerprints(body, lines, &dead));
    found.sort_by_key(|f| f.at);
    let spans: Vec<(usize, usize)> = found.iter().filter_map(|f| f.span).collect();
    let mut markers: Vec<wit_site::Marker> = found.into_iter().filter_map(|f| f.marker).collect();
    twice(&mut markers);
    (spans, markers)
}

/// Where each other item's marker stands in `body` read as a text of
/// the item `item`: the wrappers [`read_markers_of`] keeps in the text
/// because their blueprint field names a blueprint other than `item`,
/// each from its `<!--` to the end of the words it keeps, outside a
/// quote and code. The edit of a blueprint's body reads them with this
/// one rule, so it takes back the text the read gave.
pub fn others_of(body: &str, item: u64) -> Vec<(usize, usize)> {
    let lines = lines(body);
    let dead = dead(body, &lines);
    wrapped(body, &lines, &dead, Some(item))
        .into_iter()
        .filter(|f| f.marker.is_none() && f.span.is_none())
        .map(|f| f.shadow)
        .collect()
}

/// `body` with every character GitHub may not read as said blanked to a
/// space, line ends kept: the one `live_text` of the crate (the factory's
/// `markers::live_text`, console/github/src/markers.rs:533-569), which a
/// change's closing lines are read through (src/writes_change.rs,
/// `with_closes`). It is built on this reader's own reading of dead text,
/// [`dead`]: every line of a block quote and the lines that lazily
/// continue it, fenced and indented code with its fences, and what may
/// sit inside a code span. The reader does not read HTML blocks, HTML
/// comments, or a quote or a fence a list item holds, which the
/// factory's block parser blanks too; for those the sign rule
/// ([`signed`]) blanks at least what the factory's reading blanks.
/// Blanking more only adds a closing line, which is harmless
/// (open.rs:139-144); blanking less could drop one.
pub fn live_text(body: &str) -> String {
    let mut gone = dead(body, &lines(body));
    gone.extend(signed(body));
    let gone = merged(gone);
    body.char_indices()
        .map(|(at, c)| {
            if c != '\n' && within(&gone, at) {
                ' '
            } else {
                c
            }
        })
        .collect()
}

/// What of `body` the sign rule blanks, beside the reader's dead text
/// (the factory's older line rules and its block parser,
/// markers.rs:571-620; the reference of
/// console/github/tests/live_text_union.rs:12-83). Each construct the
/// factory blanks needs, in the line's own paragraph or before it, one
/// of the characters this rule takes as a sign, so a line is left only
/// where none can reach it. A line is blanked when:
///
/// - its indent holds a tab or is four spaces or more (indented code,
///   or a list item's code);
/// - its paragraph, the run of lines that are not blank about it, holds
///   any of `` ` ``, `~`, `<`, `>`, `|`, `[`, `\`, a tab or a carriage
///   return (a code span, a fence, HTML, a quote, a table, a link or an
///   escape may hold it);
/// - a paragraph before it holds any of `` ` ``, `~`, `<` or `>` (a
///   fence, an HTML block or a nested quote may run on past a blank
///   line).
///
/// A blank line says nothing, and its white space goes too.
fn signed(body: &str) -> Vec<(usize, usize)> {
    let lines = lf_lines(body);
    let blank = |l: &(usize, usize, usize)| body[l.0..l.1].trim().is_empty();
    let mut gone: Vec<(usize, usize)> = Vec::new();
    let mut carried = false;
    let mut i = 0;
    while i < lines.len() {
        if blank(&lines[i]) {
            // A blank line says nothing: its white space goes too.
            gone.push((lines[i].0, lines[i].2));
            i += 1;
            continue;
        }
        let mut j = i;
        while j < lines.len() && !blank(&lines[j]) {
            j += 1;
        }
        let para = &body[lines[i].0..lines[j - 1].2];
        let signed = para.contains(['`', '~', '<', '>', '|', '[', '\\', '\t', '\r']);
        for l in &lines[i..j] {
            let raw = &body[l.0..l.1];
            let lead = &raw[..raw.len() - raw.trim_start().len()];
            if carried || signed || lead.contains('\t') || lead.len() >= 4 {
                gone.push((l.0, l.2));
            }
        }
        carried = carried || para.contains(['`', '~', '<', '>']);
        i = j;
    }
    gone
}

/// The lines of `body` split at LF alone: where each starts, where its
/// text ends without the LF and a CR before it, and where the next
/// starts (markers.rs:621-640).
pub(crate) fn lf_lines(body: &str) -> Vec<(usize, usize, usize)> {
    let mut out = Vec::new();
    let mut start = 0;
    while start < body.len() {
        let next = body[start..]
            .find('\n')
            .map_or(body.len(), |i| start + i + 1);
        let text = body[start..next].trim_end_matches('\n');
        let text = text.strip_suffix('\r').unwrap_or(text);
        out.push((start, start + text.len(), next));
        start = next;
    }
    out
}

/// One line: where it starts, where its text ends, and where the next
/// line starts. A line ends at a LF, a CRLF or a lone CR.
#[derive(Clone, Copy)]
struct Line {
    start: usize,
    end: usize,
    next: usize,
}

fn lines(body: &str) -> Vec<Line> {
    let mut out = Vec::new();
    let mut start = 0;
    while start < body.len() {
        let (end, next) = match body[start..].find(['\n', '\r']) {
            None => (body.len(), body.len()),
            Some(i) if body[start + i..].starts_with("\r\n") => (start + i, start + i + 2),
            Some(i) => (start + i, start + i + 1),
        };
        out.push(Line { start, end, next });
        start = next;
    }
    out
}

/// A line of spaces and tabs alone.
fn blank(t: &str) -> bool {
    t.bytes().all(|b| b == b' ' || b == b'\t')
}

/// The leading white space of a line as GitHub columns it, as the
/// factory's `Cursor` has it: a tab advances to the next fourth
/// column. The columns decide, the bytes cut: the pair is the column
/// of the first word and its byte index.
fn indent(raw: &str) -> (usize, usize) {
    let mut col = 0;
    let mut at = 0;
    while at < raw.len() {
        match raw.as_bytes()[at] {
            b' ' => col += 1,
            b'\t' => col += 4 - col % 4,
            _ => break,
        }
        at += 1;
    }
    (col, at)
}

/// What holds no marker: every line inside a block quote, its own `>`
/// lines and the lines that lazily continue it, every line of fenced or
/// indented code with its fences, and what may sit inside a code span of
/// a paragraph. The safe reading, as the factory has it: a marker that
/// may be code is no marker.
fn dead(body: &str, lines: &[Line]) -> Vec<(usize, usize)> {
    merged(shade(body, lines).0)
}

/// Where `body` holds code for sure, as a writer may take it
/// (tehas-app/tehas-plugin-github#339): every line of fenced or indented
/// code with its fences, outside a quote, and each code span of a
/// paragraph that GitHub pairs for sure on one line ([`pairs`]). Each
/// lies within what the reader reads as no marker ([`dead`]), so what
/// stands here is no marker to the reader either; what may be code but
/// is not code for sure is not here, the safe way for a writer.
pub(crate) fn code_of(body: &str) -> Vec<(usize, usize)> {
    shade(body, &lines(body)).1
}

/// Ranges of a body's bytes, each from where it starts to where it ends.
type Ranges = Vec<(usize, usize)>;

/// [`dead`] and [`code_of`] in one walk of the lines.
fn shade(body: &str, lines: &[Line]) -> (Ranges, Ranges) {
    let mut out = Vec::new();
    let mut code = Vec::new();
    let mut fence: Option<(u8, usize)> = None;
    let mut quote = false;
    let mut code_may_open = true;
    let mut para: Option<(usize, usize)> = None;
    let ended = |para: &mut Option<(usize, usize)>,
                 out: &mut Vec<(usize, usize)>,
                 code: &mut Vec<(usize, usize)>| {
        if let Some((s, e)) = para.take() {
            spans(body, s, e, out);
            pairs(body, s, e, code);
        }
    };
    for l in lines {
        let raw = &body[l.start..l.end];
        if let Some((c, n)) = fence {
            out.push((l.start, l.next));
            code.push((l.start, l.next));
            let (ind, cut) = indent(raw);
            let t = &raw[cut..];
            let run = t.bytes().take_while(|b| *b == c).count();
            if ind <= 3 && run >= n && t[run..].bytes().all(|b| b == b' ' || b == b'\t') {
                fence = None;
            }
            continue;
        }
        let (ind, cut) = indent(raw);
        let t = &raw[cut..];
        if blank(raw) {
            ended(&mut para, &mut out, &mut code);
            quote = false;
            code_may_open = true;
            continue;
        }
        if quote {
            // The line lazily continues the quote's paragraph.
            out.push((l.start, l.next));
            continue;
        }
        if ind <= 3 && opens_fence(t) {
            ended(&mut para, &mut out, &mut code);
            fence = fence_of(t);
            out.push((l.start, l.next));
            code.push((l.start, l.next));
            continue;
        }
        if ind >= 4 && code_may_open {
            out.push((l.start, l.next));
            code.push((l.start, l.next));
            continue;
        }
        if ind <= 3 && t.starts_with('>') {
            ended(&mut para, &mut out, &mut code);
            quote = true;
            code_may_open = false;
            out.push((l.start, l.next));
            continue;
        }
        code_may_open = false;
        let s = para.map_or(l.start + cut, |(s, _)| s);
        para = Some((s, l.end));
    }
    ended(&mut para, &mut out, &mut code);
    (out, code)
}

/// Whether the line's text opens a fence: three or more backticks or
/// tildes, and a backtick fence's words after them hold no backtick.
fn opens_fence(t: &str) -> bool {
    fence_of(t).is_some()
}

fn fence_of(t: &str) -> Option<(u8, usize)> {
    let c = *t
        .as_bytes()
        .first()
        .filter(|c| **c == b'`' || **c == b'~')?;
    let n = t.bytes().take_while(|b| *b == c).count();
    (n >= 3 && (c == b'~' || !t[n..].contains('`'))).then_some((c, n))
}

/// What of a paragraph may sit inside a code span: for each length of
/// backtick run, from the first run of it to the last, across line ends
/// too. Runs are not paired, as the factory has it: what GitHub reads
/// first may hold a backtick that pairs nothing, so every marker
/// between two runs of one length is no marker, the safe way.
fn spans(body: &str, from: usize, to: usize, out: &mut Vec<(usize, usize)>) {
    let bytes = &body.as_bytes()[from..to];
    // For each run length: where its first run starts, where its last
    // ends, and how many runs it has.
    let mut first: Vec<(usize, usize, usize, usize)> = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] != b'`' {
            i += 1;
            continue;
        }
        let n = bytes[i..].iter().take_while(|b| **b == b'`').count();
        let slashes = bytes[..i].iter().rev().take_while(|b| **b == b'\\').count();
        note_run(&mut first, n, from + i, from + i + n);
        if slashes % 2 == 1 {
            note_run(&mut first, n - 1, from + i + 1, from + i + n);
        }
        i += n;
    }
    for (len, s, e, runs) in first {
        if len > 0 && runs > 1 {
            out.push((s, e));
        }
    }
}

/// Note one backtick run of `len` for the paragraph's spans.
fn note_run(runs: &mut Vec<(usize, usize, usize, usize)>, len: usize, start: usize, end: usize) {
    if len == 0 {
        return;
    }
    for entry in runs.iter_mut() {
        if entry.0 == len {
            entry.2 = end;
            entry.3 += 1;
            return;
        }
    }
    runs.push((len, start, end, 1));
}

/// The code spans of a paragraph GitHub pairs for sure: a run of
/// backticks opens one and the next run of the same length closes it; a
/// run with no such close is a backtick of the text. Only a span on one
/// line is taken: a line in between could open an HTML block, which
/// ends the paragraph first. A paragraph with a backslash before a
/// backtick takes none, since an escape changes what pairs. What is
/// taken lies within [`spans`]' reading of the same paragraph.
fn pairs(body: &str, from: usize, to: usize, out: &mut Vec<(usize, usize)>) {
    let bytes = &body.as_bytes()[from..to];
    let mut runs: Vec<(usize, usize)> = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] != b'`' {
            i += 1;
            continue;
        }
        if i > 0 && bytes[i - 1] == b'\\' {
            return;
        }
        let n = bytes[i..].iter().take_while(|b| **b == b'`').count();
        runs.push((i, n));
        i += n;
    }
    let mut k = 0;
    while k < runs.len() {
        let (open, n) = runs[k];
        match runs[k + 1..].iter().position(|r| r.1 == n) {
            Some(j) => {
                let (close, _) = runs[k + 1 + j];
                let span = &bytes[open..close + n];
                if !span.contains(&b'\n') && !span.contains(&b'\r') {
                    out.push((from + open, from + close + n));
                }
                k += j + 2;
            }
            None => k += 1,
        }
    }
}

/// The same places as `ranges` in ranges that stand in order and apart, as
/// [`within`] asks them.
fn merged(mut ranges: Ranges) -> Ranges {
    ranges.retain(|(s, e)| s < e);
    ranges.sort_unstable();
    let mut out: Ranges = Vec::with_capacity(ranges.len());
    for (s, e) in ranges {
        match out.last_mut() {
            Some((_, end)) if s <= *end => *end = e.max(*end),
            _ => out.push((s, e)),
        }
    }
    out
}

/// Whether `at` stands inside one of `ranges`, which stand in order and
/// apart ([`merged`]).
fn within(ranges: &[(usize, usize)], at: usize) -> bool {
    let next = ranges.partition_point(|(_, e)| *e <= at);
    ranges.get(next).is_some_and(|(s, _)| *s <= at)
}

/// The line that `at` stands in, its line end with it.
fn line_at(lines: &[Line], at: usize) -> Option<Line> {
    let next = lines.partition_point(|l| l.next <= at);
    lines.get(next).copied().filter(|l| l.start <= at)
}

/// The lines of a text that close a block, in order, by the row's close.
fn shuts(body: &str, lines: &[Line]) -> Vec<(&'static str, Vec<Line>)> {
    let of = |close: &'static str| {
        let is_close = |l: &&Line| &body[l.start..l.end] == close;
        (close, lines.iter().filter(is_close).copied().collect())
    };
    ROWS.iter().filter_map(|row| row.close).map(of).collect()
}

/// Where each `-->` of a text stands, in order.
fn closes(body: &str) -> Vec<usize> {
    body.match_indices("-->").map(|(at, _)| at).collect()
}

/// The first of `closes`, places in order, at `from` or behind it.
fn close_from(closes: &[usize], from: usize) -> Option<usize> {
    closes.get(closes.partition_point(|at| *at < from)).copied()
}

/// One marker found: where it stands, what to take out of the text, the
/// part of the text no bare marker is looked for in, and the marker.
struct Found {
    at: usize,
    span: Option<(usize, usize)>,
    shadow: (usize, usize),
    marker: Option<wit_site::Marker>,
}

/// Every wrapper of ours outside a quote and code, each read by its
/// row: badly wrapped is `Unreadable` of the kind and never dropped.
fn wrapped(body: &str, lines: &[Line], dead: &[(usize, usize)], item: Option<u64>) -> Vec<Found> {
    let mut out: Vec<Found> = Vec::new();
    let closes = closes(body);
    let shuts = shuts(body, lines);
    let feeds: Vec<usize> = body.match_indices('\n').map(|(at, _)| at).collect();
    let mut told = None;
    let mut covered = 0;
    for (at, open) in body.match_indices("<!--") {
        if at < covered || within(dead, at) {
            continue;
        }
        let after = &body[at + open.len()..];
        let rest = after.trim_start_matches(char::is_whitespace);
        if !rest
            .get(..OURS.len())
            .is_some_and(|w| w.eq_ignore_ascii_case(OURS))
        {
            continue;
        }
        let line = line_at(lines, at).unwrap_or(Line {
            start: at,
            end: body.len(),
            next: body.len(),
        });
        let close = close_from(&closes, at + open.len()).map(|i| i + 3);
        let word = body.len() - rest.len() + OURS.len();
        // No further than the close: what stands behind it is another's.
        let word = &body[word..close.map_or(body.len(), |end| end - 3)];
        let word = &word[..word.find(char::is_whitespace).unwrap_or(word.len())];
        let from = body.len() - rest.len() + OURS.len() + word.len();
        let to = match close {
            Some(end) => end - 3,
            None => close_from(&feeds, from).unwrap_or(body.len()),
        };
        if foreign_at(body, (from, to), word, item, &mut told) {
            // Another item's marker: no marker of this text, its words
            // kept, and no bare marker looked for inside it.
            covered = close.unwrap_or(line.end.max(at + open.len()));
            out.push(Found {
                at,
                span: None,
                shadow: (at, covered),
                marker: None,
            });
            continue;
        }
        let Some(end) = close else {
            // No close: the wrapper is reported, and its words stay.
            covered = line.end.max(at + open.len());
            out.push(Found {
                at,
                span: None,
                shadow: (at, covered),
                marker: Some(unread(word)),
            });
            continue;
        };
        let whole = &body[at..end];
        let mut span = (at, end);
        // The millwright's own question, the inner between its word and
        // the close holding `asked=<key>` alone, reads as the project's
        // name found by its key (v2.1.3 marker_text.rs:1552-1564);
        // anything else keeps today's read by the millwright's row.
        let question = row_of(word)
            .filter(|r| r.kind == Kind::Millwright)
            .and_then(|row| {
                whole
                    .strip_prefix(WRAP)?
                    .strip_prefix(row.word)?
                    .strip_suffix("-->")?
                    .strip_suffix(' ')?
                    .strip_prefix(' ')
                    .and_then(asked)
            });
        let marker = match question {
            Some(m) => m,
            None => match row_of(word) {
                None => unread(word),
                Some(row) => {
                    let values = fields_of(row, whole);
                    let block = row.close.and_then(|close| {
                        let alone = &body[line.start..line.end] == whole;
                        let (_, shuts) = shuts.iter().find(|(word, _)| *word == close)?;
                        let next = shuts.partition_point(|l| l.start < line.next);
                        shuts.get(next).copied().filter(|_| alone)
                    });
                    let note = block.map(|shut| {
                        let held = &body[line.next..shut.start];
                        let held = held.strip_suffix('\n').unwrap_or(held);
                        held.strip_suffix('\r').unwrap_or(held)
                    });
                    let read = match (row.close, block) {
                        (Some(_), None) => None,
                        _ => values.and_then(|v| build(row.kind, &v, note)),
                    };
                    // A block runs to its close line whether or not it reads.
                    if let Some(shut) = block {
                        span = (line.start, shut.next);
                    }
                    read.map(outer).unwrap_or(wit_site::Marker::Unreadable(
                        wit_out::MarkerUnreadable {
                            kind: wit_kind(row.kind),
                        },
                    ))
                }
            },
        };
        covered = span.1;
        out.push(Found {
            at,
            span: Some(span),
            shadow: span,
            marker: Some(marker),
        });
    }
    out
}

/// What a wrapper with this word and nothing readable in it is.
fn unread(word: &str) -> wit_site::Marker {
    match row_of(word) {
        Some(row) => wit_site::Marker::Unreadable(wit_out::MarkerUnreadable {
            kind: wit_kind(row.kind),
        }),
        None if word.eq_ignore_ascii_case(OLD_MILLWRIGHT) => {
            wit_site::Marker::Unreadable(wit_out::MarkerUnreadable {
                kind: wit_kind(Kind::Millwright),
            })
        }
        None => wit_site::Marker::Unknown,
    }
}

fn row_of(word: &str) -> Option<&'static Row> {
    ROWS.iter().find(|r| r.word.eq_ignore_ascii_case(word))
}

/// A project marker of `name` that opens `text`, and the text after its
/// line, by industry 1.0's rule for a hold (v2.1.3 marker_text.rs:340-382).
/// It is one when the first line that is not blank, with any quote marks
/// (`>`) and spaces before it taken off, begins the comment's opening
/// and `name`: such a comment was meant as one, so it is `Unreadable` of
/// its kind unless that line is the first, ends in the comment's close
/// and holds only `field=value` words. A quoted hold is unreadable, not
/// text, as 1.0 read it. GitHub keeps a comment typed in its web editor
/// with CRLF endings; this line is taken with `lines()`, which drops the
/// `\r`. A byte order mark before the text is skipped, as CommonMark
/// skips it: 1.0 read no hold behind one, and a hold missed is a
/// restraint missed.
pub fn project_line<'t>(text: &'t str, name: &str) -> Option<(wit_site::Marker, &'t str)> {
    let text = text.strip_prefix(BOM).unwrap_or(text);
    let open = format!("{OPEN}{name}");
    let meant = text
        .lines()
        .map(|l| l.trim_start_matches(|c: char| c == '>' || c.is_whitespace()))
        .find(|l| !l.is_empty())
        .is_some_and(|l| l.starts_with(&open));
    if !meant {
        return None;
    }
    let (first, rest) = text.split_once('\n').unwrap_or((text, ""));
    let first = first.strip_suffix('\r').unwrap_or(first);
    let fields = first
        .strip_prefix(&open)
        .and_then(|l| l.strip_suffix("-->"))
        .and_then(|words| {
            words
                .split_whitespace()
                .map(|w| w.split_once('=').map(|(k, v)| (k.to_owned(), v.to_owned())))
                .collect::<Option<Vec<_>>>()
        });
    let marker = match fields {
        Some(fields) => wit_site::Marker::Project(wit_out::MarkerProject {
            name: name.to_owned(),
            key: None,
            fields,
        }),
        None => wit_site::Marker::Unreadable(wit_out::MarkerUnreadable {
            kind: wit_out::MarkerKind::Project(name.to_owned()),
        }),
    };
    Some((marker, rest))
}

/// The hold of a text, by 1.0's rule (`project_line`, v2.1.3
/// marker_text.rs:384-409). Its line is taken out of the text when it is
/// the first; a hold meant on a later line, as a quoted one, is
/// unreadable and its words stay.
fn hold(body: &str, lines: &[Line]) -> Option<Found> {
    let (marker, _) = project_line(body, HOLD)?;
    let first = lines.first()?;
    let bom = if body[first.start..].starts_with(BOM) {
        BOM.len_utf8()
    } else {
        0
    };
    // The mark goes out of the text with the hold's line.
    let start = first.start;
    let on_first = body[start + bom..first.end].starts_with(OPEN);
    let span = on_first.then_some((start, first.end));
    // A hold meant on a later line covers the first line that is not blank.
    let meant = lines
        .iter()
        .find(|l| !body[l.start..l.end].trim().is_empty())
        .map_or((0, 0), |l| (l.start, l.end));
    Some(Found {
        at: if on_first { start } else { 0 },
        span,
        shadow: span.unwrap_or(meant),
        marker: Some(marker),
    })
}

/// The unreadable form of a project marker of `name`.
fn unreadable_project(name: &str) -> wit_site::Marker {
    wit_site::Marker::Unreadable(wit_out::MarkerUnreadable {
        kind: wit_out::MarkerKind::Project(name.to_owned()),
    })
}

/// om's fingerprint markers outside a quote and code (v2.1.3
/// marker_text.rs:417-465): exactly the comment with `fingerprint=` and
/// 16 lower-case hex digits, else `Unreadable` of om's kind. Each is
/// taken out of the text.
fn fingerprints(body: &str, lines: &[Line], dead: &[(usize, usize)]) -> Vec<Found> {
    let open = format!("{OPEN}{OM_WORD} ");
    let closes = closes(body);
    let mut out = Vec::new();
    for (at, _) in body.match_indices(&open) {
        if within(dead, at) {
            continue;
        }
        let Some(line) = line_at(lines, at).filter(|l| at < l.end) else {
            continue;
        };
        let from = at + open.len();
        let Some(close) = close_from(&closes, from).filter(|c| c + 3 <= line.end) else {
            out.push(Found {
                at,
                span: None,
                shadow: (at, line.end),
                marker: Some(unreadable_project(OM)),
            });
            continue;
        };
        let end = close + "-->".len();
        let inner = &body[from..close];
        let print = inner
            .strip_prefix(OM_FINGERPRINT)
            .and_then(|r| r.strip_prefix('='))
            .and_then(|r| {
                // Its sixteen signs, and nothing but white space behind them.
                let (print, rest) = r.split_at_checked(16)?;
                let is_hex = |b: u8| b.is_ascii_digit() || (b'a'..=b'f').contains(&b);
                (print.bytes().all(is_hex) && rest.trim_start().is_empty()).then_some(print)
            });
        let marker = match print {
            Some(v) if inner.ends_with(' ') => {
                let word = format!("{OM_FINGERPRINT}={v}");
                crate::markers_edit::key_ok(&word).then(|| {
                    wit_site::Marker::Project(wit_out::MarkerProject {
                        name: OM.to_owned(),
                        key: Some(word),
                        fields: vec![(OM_FINGERPRINT.to_owned(), v.to_owned())],
                    })
                })
            }
            _ => None,
        };
        out.push(Found {
            at,
            span: Some((at, end)),
            shadow: (at, end),
            marker: Some(marker.unwrap_or_else(|| unreadable_project(OM))),
        });
    }
    out
}

/// The millwright's question of `inner`, the text between its word and
/// the comment's close (v2.1.3 marker_text.rs:315-331): `asked=<key>`
/// alone, the key's whole field a marker key (letters, digits, `-`, `=`
/// and `.`, at most 128) and the key not starting with `=`. None for
/// anything else, which then reads by the millwright's row, as
/// `Unreadable` of Millwright: no second kind of unreadable is made for
/// it. 1.0 wrote fixed keys alone, as `no-park`.
fn asked(inner: &str) -> Option<wit_site::Marker> {
    let (name, key) = inner.split_once('=')?;
    if name != ASKED_FIELD || key.is_empty() || key.starts_with('=') {
        return None;
    }
    let word = format!("{ASKED_FIELD}={key}");
    if !crate::markers_edit::key_ok(&word) {
        return None;
    }
    Some(wit_site::Marker::Project(wit_out::MarkerProject {
        name: ASKED.to_owned(),
        key: Some(word),
        fields: vec![(ASKED_FIELD.to_owned(), key.to_owned())],
    }))
}

/// Whether the fields after a kind's word name another blueprint than
/// `item`: a `name=value` of the row's blueprint field among the leading
/// `name=value` words, the value a blueprint number. The 1.x word of the
/// millwright goes by the millwright's row. The factory's `foreign`.
fn foreign(word: &str, fields: &str, item: Option<u64>) -> bool {
    foreign_at(fields, (0, fields.len()), word, item, &mut None)
}

/// What the last look at the words behind a marker said, and the place in
/// the text where it stopped.
struct Told {
    field: &'static str,
    until: usize,
    is_foreign: bool,
}

/// `foreign` for the fields that stand in `body` between `from` and `to`.
/// Open wrappers can share the end of their fields: one that begins before
/// the place where the last look stopped gets the answer of that look.
fn foreign_at(
    body: &str,
    (from, to): (usize, usize),
    word: &str,
    item: Option<u64>,
    told: &mut Option<Told>,
) -> bool {
    let row = row_of(word).or_else(|| {
        word.eq_ignore_ascii_case(OLD_MILLWRIGHT)
            .then(|| ROWS.iter().find(|r| r.kind == Kind::Millwright))
            .flatten()
    });
    let field = row.and_then(|r| r.fields.iter().find(|f| f.rule == Rule::Blueprint));
    let (Some(item), Some(field)) = (item, field) else {
        return false;
    };
    let field = field.name;
    if let Some(told) = told.as_ref().filter(|t| t.field == field && from < t.until) {
        return told.is_foreign;
    }
    let is_another = |word: &str| {
        word.strip_prefix(field)
            .and_then(|v| v.strip_prefix('='))
            .is_some_and(|v| fits(&Rule::Blueprint, v) && v.parse::<u64>().is_ok_and(|n| n != item))
    };
    let mut until = from;
    let is_foreign = loop {
        let rest = body[until..to].trim_start();
        until = to - rest.len();
        let word = &rest[..rest.find(char::is_whitespace).unwrap_or(rest.len())];
        if !word.contains('=') {
            break false;
        }
        if is_another(word) {
            break true;
        }
        until += word.len();
    };
    *told = Some(Told {
        field,
        until,
        is_foreign,
    });
    is_foreign
}

/// The values of a wrapped marker that is exactly its row's form, None
/// for any other text.
fn fields_of<'a>(row: &Row, whole: &'a str) -> Option<Vec<(&'a str, &'a str)>> {
    let inner = whole
        .strip_prefix(WRAP)?
        .strip_prefix(row.word)?
        .strip_suffix(" -->")?;
    values(row, inner)
}

/// The fields after a kind's word, each one space and `name=value`, in
/// the row's order, an optional one left out or in its place.
fn values<'a>(row: &Row, inner: &'a str) -> Option<Vec<(&'a str, &'a str)>> {
    // One word more than the row has fields is one too many, and says so
    // without the rest of the line.
    let mut tokens = match inner {
        "" => Vec::new(),
        _ => (inner.strip_prefix(' ')?.split(' '))
            .take(row.fields.len() + 1)
            .collect(),
    }
    .into_iter()
    .peekable();
    let mut out = Vec::new();
    for f in row.fields.iter().filter(|f| f.rule != Rule::Text) {
        let here = tokens
            .peek()
            .and_then(|t| t.split_once('='))
            .filter(|(name, _)| *name == f.name);
        match here {
            Some((name, value)) => {
                if !fits(&f.rule, value) {
                    return None;
                }
                out.push((name, value));
                tokens.next();
            }
            None if f.optional => {}
            None => return None,
        }
    }
    tokens.next().is_none().then_some(out)
}

/// A decimal number with no leading zero, of at most `digits` digits.
fn number(v: &str, digits: usize) -> bool {
    !v.is_empty()
        && v.len() <= digits
        && v.bytes().all(|b| b.is_ascii_digit())
        && (v == "0" || !v.starts_with('0'))
}

fn fits(rule: &Rule, v: &str) -> bool {
    match rule {
        Rule::Blueprint => number(v, 9) && v != "0",
        Rule::Number(digits) => number(v, *digits),
        Rule::Numbers { min, max, digits } => {
            let all: Vec<&str> = v.split(',').collect();
            (*min..=*max).contains(&all.len()) && all.iter().all(|n| number(n, *digits))
        }
        Rule::Words(words) => words.contains(&v),
        Rule::Word(max) => {
            v.len() <= *max
                && v.bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
        }
        Rule::Hex(len) => {
            v.len() == *len
                && v.bytes()
                    .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
        }
        Rule::Key(max) => {
            !v.is_empty()
                && v.len() <= *max
                && v.bytes().all(|b| {
                    b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b':' | b'/' | b'-')
                })
        }
        Rule::Text => false,
    }
}

/// The marker of a row's values, each already held to its rule, None for
/// any value the ports' types do not take.
fn build(kind: Kind, values: &[(&str, &str)], note: Option<&str>) -> Option<wit_out::MarkerInner> {
    let get = |name: &str| values.iter().find(|(n, _)| *n == name).map(|(_, v)| *v);
    let inner = match kind {
        Kind::Question => wit_out::MarkerInner::Question(wit_out::MarkerQuestion {
            kind: match get("kind")? {
                "plan" => wit_out::QuestionKind::Plan,
                "park" => wit_out::QuestionKind::Park,
                _ => return None,
            },
            blueprint: get("issue")?.to_owned(),
            turn: get("turn")?.parse::<u32>().ok().filter(|t| *t > 0)?,
        }),
        Kind::Blocked => {
            let by = get("by")?
                .split(',')
                .map(|n| {
                    if n.parse::<u64>().ok()?.eq(&0) {
                        return None;
                    }
                    Some(wit_out::RefTicketKey::Here(wit_out::TicketKey::Number(
                        n.to_owned(),
                    )))
                })
                .collect::<Option<Vec<_>>>()?;
            wit_out::MarkerInner::Blocked(wit_out::MarkerBlocked { by })
        }
        Kind::HoldCleared => wit_out::MarkerInner::HoldCleared,
        Kind::Park => wit_out::MarkerInner::Park(wit_out::ParkMarker {
            blueprint: get("issue")?.to_owned(),
            step: get("step")?.to_owned(),
            kind: get("kind")?.to_owned(),
            provider: get("provider")? == "1",
            sig: get("sig")?.to_owned(),
        }),
        Kind::Finish => wit_out::MarkerInner::Finish(wit_out::FinishMarker {
            blueprint: get("issue")?.to_owned(),
            result: match get("result")? {
                "opened" => wit_out::FinishResult::Opened,
                "refused" => wit_out::FinishResult::Refused,
                "stopped" => wit_out::FinishResult::Stopped,
                _ => return None,
            },
            by_poll: get("by").is_some(),
        }),
        Kind::LastAttempt => wit_out::MarkerInner::LastAttempt(wit_out::LastAttemptMarker {
            base: get("base")?.to_owned(),
            note: note?.to_owned(),
        }),
        Kind::Millwright => wit_out::MarkerInner::Millwright(wit_out::MillwrightMarker {
            blueprint: get("issue")?.to_owned(),
            action: match get("action")? {
                "retry" => wit_out::MillwrightAction::Retry,
                "change" => wit_out::MillwrightAction::Change,
                "answer" => wit_out::MillwrightAction::Answer,
                "finish" => wit_out::MillwrightAction::Finish,
                "person" => wit_out::MillwrightAction::Person,
                "ask" => wit_out::MillwrightAction::Ask,
                _ => return None,
            },
        }),
        Kind::TicketOf => {
            let key = get("ticket")?;
            if number(key, 19) && key.parse::<u64>().ok()?.eq(&0) {
                return None;
            }
            let key = if number(key, 19) {
                wit_out::TicketKey::Number(key.to_owned())
            } else {
                wit_out::TicketKey::Key(key.to_owned())
            };
            wit_out::MarkerInner::TicketOf(wit_out::RefTicketKey::Here(key))
        }
        Kind::Link => wit_out::MarkerInner::Link(wit_out::MarkerLink {
            blueprint: get("blueprint")?.to_owned(),
            remove: get("remove").is_some(),
        }),
        Kind::Declined => wit_out::MarkerInner::Declined(wit_out::MarkerDeclined {
            question: get("question")?.to_owned(),
        }),
    };
    Some(inner)
}

/// The outer marker of an inner one.
fn outer(inner: wit_out::MarkerInner) -> wit_site::Marker {
    match inner {
        wit_out::MarkerInner::Question(m) => wit_site::Marker::Question(m),
        wit_out::MarkerInner::Blocked(m) => wit_site::Marker::Blocked(m),
        wit_out::MarkerInner::HoldCleared => wit_site::Marker::HoldCleared,
        wit_out::MarkerInner::Park(m) => wit_site::Marker::Park(m),
        wit_out::MarkerInner::Finish(m) => wit_site::Marker::Finish(m),
        wit_out::MarkerInner::LastAttempt(m) => wit_site::Marker::LastAttempt(m),
        wit_out::MarkerInner::Millwright(m) => wit_site::Marker::Millwright(m),
        wit_out::MarkerInner::TicketOf(m) => wit_site::Marker::TicketOf(m),
        wit_out::MarkerInner::Link(m) => wit_site::Marker::Link(m),
        wit_out::MarkerInner::Declined(m) => wit_site::Marker::Declined(m),
        wit_out::MarkerInner::Project(m) => wit_site::Marker::Project(m),
        wit_out::MarkerInner::Unreadable(m) => wit_site::Marker::Unreadable(m),
        wit_out::MarkerInner::Unknown => wit_site::Marker::Unknown,
    }
}

/// Every bare marker: our word and a kind's, at the start of a line or
/// after white space, one space, the row's first field and `=`, outside
/// a quote, code and every wrapper. Its words stay in the text.
fn bare(
    body: &str,
    lines: &[Line],
    dead: &[(usize, usize)],
    wrapped: &[Found],
    item: Option<u64>,
) -> Vec<Found> {
    let shadows = merged(wrapped.iter().map(|f| f.shadow).collect());
    let mut out = Vec::new();
    for l in lines {
        let text = &body[l.start..l.end];
        let low = text.to_ascii_lowercase();
        for (i, ours) in low.match_indices(OURS) {
            let at = l.start + i;
            let led = text[..i]
                .chars()
                .next_back()
                .is_none_or(char::is_whitespace);
            if !led || within(dead, at) || within(&shadows, at) {
                continue;
            }
            let after = &text[i + ours.len()..];
            let named = rows_with_first_field().find_map(|row| {
                let first = row.fields.first()?;
                let word = after.get(..row.word.len())?;
                let rest = &after[row.word.len()..];
                let field = rest.strip_prefix(' ')?.strip_prefix(first.name)?;
                (word.eq_ignore_ascii_case(row.word) && field.starts_with('='))
                    .then_some((row, rest))
            });
            let Some((row, rest)) = named else {
                continue;
            };
            if foreign(row.word, rest, item) {
                continue;
            }
            let read = match row.close {
                Some(_) => None,
                None => values(row, rest).and_then(|v| build(row.kind, &v, None)),
            };
            out.push(Found {
                at,
                span: None,
                shadow: (at, l.end),
                marker: Some(wit_site::Marker::Bare(wit_out::MarkerBare {
                    kind: wit_kind(row.kind),
                    read,
                })),
            });
        }
    }
    out
}

/// The rows a bare marker can name: those with a first field.
fn rows_with_first_field() -> impl Iterator<Item = &'static Row> {
    ROWS.iter().filter(|r| !r.fields.is_empty())
}

/// Two blocks of one kind in one text are each unreadable.
fn twice(markers: &mut [wit_site::Marker]) {
    for row in ROWS.iter().filter(|r| r.close.is_some()) {
        let reads = |m: &wit_site::Marker| {
            marker_kind(m) == Some(row.kind)
                && !matches!(
                    m,
                    wit_site::Marker::Unreadable(_) | wit_site::Marker::Bare(_)
                )
        };
        if markers.iter().filter(|m| reads(m)).count() > 1 {
            for m in markers.iter_mut().filter(|m| reads(m)) {
                *m = wit_site::Marker::Unreadable(wit_out::MarkerUnreadable {
                    kind: wit_kind(row.kind),
                });
            }
        }
    }
}

/// The kind a marker is of, None for the unknown one.
fn marker_kind(m: &wit_site::Marker) -> Option<Kind> {
    Some(match m {
        wit_site::Marker::Question(_) => Kind::Question,
        wit_site::Marker::Blocked(_) => Kind::Blocked,
        wit_site::Marker::HoldCleared => Kind::HoldCleared,
        wit_site::Marker::Park(_) => Kind::Park,
        wit_site::Marker::Finish(_) => Kind::Finish,
        wit_site::Marker::LastAttempt(_) => Kind::LastAttempt,
        wit_site::Marker::Millwright(_) => Kind::Millwright,
        wit_site::Marker::TicketOf(_) => Kind::TicketOf,
        wit_site::Marker::Link(_) => Kind::Link,
        wit_site::Marker::Declined(_) => Kind::Declined,
        wit_site::Marker::Unreadable(m) => of_wit_kind(&m.kind)?,
        wit_site::Marker::Bare(m) => of_wit_kind(&m.kind)?,
        wit_site::Marker::Project(_) | wit_site::Marker::Unknown => return None,
    })
}

/// The text without `spans`: where a marker was taken out, a line left
/// with nothing but white space goes with it, and so do the blank lines
/// at the text's start and the white space at its end.
fn without(body: &str, lines: &[Line], spans: &[(usize, usize)]) -> String {
    if spans.is_empty() {
        return body.to_string();
    }
    let mut out = String::with_capacity(body.len());
    let mut next = 0;
    let mut cut: Vec<(usize, usize)> = Vec::new();
    for l in lines {
        // The spans begin in order, and one can end behind one that began
        // later: those that reach into this line, in their order.
        cut.retain(|(_, e)| *e > l.start);
        while let Some(span) = spans.get(next).filter(|(s, _)| *s < l.next) {
            next += 1;
            cut.extend(Some(*span).filter(|(_, e)| *e > l.start));
        }
        if cut.is_empty() {
            out.push_str(&body[l.start..l.next]);
            continue;
        }
        let mut kept = String::new();
        let mut from = l.start;
        for (s, e) in &cut {
            let stop = (*s).min(l.end);
            if stop > from {
                kept.push_str(&body[from..stop]);
            }
            from = from.max(*e);
        }
        if from < l.end {
            kept.push_str(&body[from..l.end]);
        }
        if !kept.trim().is_empty() {
            out.push_str(&kept);
            out.push_str(&body[l.end.max(from.min(l.next))..l.next]);
        }
    }
    let text = out.trim_end();
    let blank = text
        .split_inclusive('\n')
        .take_while(|l| l.trim().is_empty())
        .map(str::len)
        .sum::<usize>();
    text[blank..].to_string()
}

// The targets read, and the reads one change is made of.

/// One page of the targets list: GitHub's list of the project's
/// milestones, as the port's whole target: its id the milestone's
/// number, its title the milestone's, its due time the milestone's date
/// where it has one, its counts the milestone's own open and closed
/// issues, and its open word the milestone's state; and `more`, true
/// exactly where the Link header names a next page, the word the walk
/// turns by. Unlike the whole read of one page, a page that says more
/// follows is an answer and not a cut. A body that is not a list of
/// milestones, or a milestone of a field that does not read, is
/// `Unread(Malformed)`.
pub fn milestones(
    headers: &[(String, String)],
    body: &[u8],
) -> Result<(wit_site::WholeTarget, bool), Unread> {
    let root = array(body).ok_or(Unread::Malformed)?;
    let items = root.as_array().ok_or(Unread::Malformed)?;
    let mut taken = Vec::with_capacity(items.len());
    for item in items {
        taken.push(milestone(item).ok_or(Unread::Malformed)?);
    }
    Ok((taken, has_next(headers)))
}

/// One milestone of the list, None when a field the port's value needs
/// does not read. Its id is the milestone's number, its open word the
/// state (`open` or `closed`), its counts the site's own, and its due
/// time where the milestone has a date (`null` reads as none).
fn milestone(v: &Value) -> Option<wit_site::Target> {
    let number = v.get("number").and_then(Value::as_u64).filter(|n| *n > 0)?;
    let title = text(v.get("title"))?.to_owned();
    let due = match text(v.get("due_on")) {
        None | Some("") => None,
        Some(at) => Some(epoch(at)?),
    };
    let created = epoch(text(v.get("created_at"))?)?;
    let open = match text(v.get("state"))? {
        "open" => true,
        "closed" => false,
        _ => return None,
    };
    let count = |k: &str| {
        v.get(k)
            .and_then(Value::as_u64)
            .and_then(|n| u32::try_from(n).ok())
    };
    Some(wit_site::Target {
        id: number.to_string(),
        title,
        due,
        created,
        open,
        open_count: count("open_issues")?,
        closed_count: count("closed_issues")?,
    })
}

/// What one pull request's rest read says of the lists a change read
/// makes, and the moment its answer was taken: a comment, a review
/// comment or a push moves one of these (`port/code_host/change.rs`,
/// `Stamp`). Compared after a read of more than one page.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stamp {
    /// The site's count of the conversation comments.
    pub comments: usize,
    /// The site's count of the review comments.
    pub notes: usize,
    /// The site's count of the files.
    pub files: usize,
    /// When the site last saw the pull request change.
    pub updated: i64,
    /// The commit at its head.
    pub head: String,
}

/// The pull request of its rest read: its digest with no marks and
/// none of what only the question gives, its label names, and its body
/// as GitHub keeps it, our markers in.
pub struct Pull {
    /// What [`Pull::digest`] gives, but for whether the head is in another
    /// project: the rest read has no word of that, and what stands there is
    /// none.
    unplaced: wit_site::ChangeDigest,
    /// Its label names, as the site spells them.
    pub labels: Vec<String>,
    /// The body as GitHub keeps it.
    pub raw: String,
}

impl Pull {
    /// The digest, whole but for the marks, the blueprints it says it closes,
    /// and what the question beside the read gives. `from_fork` is that
    /// question's word on whether the head is in another project: no digest
    /// is had without it.
    pub fn digest(self, from_fork: bool) -> wit_site::ChangeDigest {
        wit_site::ChangeDigest {
            from_fork,
            ..self.unplaced
        }
    }
}

/// The pull request `no` of its rest read (`pulls.get`), as the factory
/// reads it (`port/code_host/change.rs`, `read_pull`): an answer of
/// another number, or whose page is not the pull's own on github.com
/// beside its api link of the same repository, is `Unread(Inconsistent)`;
/// a field every pull request has that does not read is
/// `Unread(Malformed)`. A merged pull answers its merge time, its merger
/// and its merge commit; a closed one its close time.
pub fn pull_read(no: u64, body: &[u8]) -> Result<(Pull, Stamp), Outcome> {
    let malformed = Outcome::Unread(Unread::Malformed);
    let inconsistent = Outcome::Unread(Unread::Inconsistent);
    let v: Value = serde_json::from_slice(body).map_err(|_| malformed.clone())?;
    if !v.is_object() {
        return Err(malformed);
    }
    if v.get("number").and_then(Value::as_u64) != Some(no) {
        return Err(inconsistent);
    }
    let api = text(v.get("url"))
        .and_then(|u| u.strip_prefix("https://api.github.com/repos/"))
        .and_then(|u| u.strip_suffix(&format!("/pulls/{no}")))
        .and_then(|r| r.split_once('/'))
        .filter(|(o, r)| segment(o) && segment(r))
        .ok_or_else(|| inconsistent.clone())?;
    let (owner, repo) = api;
    let page = format!("https://github.com/{owner}/{repo}/pull/{no}");
    let link = text(v.get("html_url")).ok_or_else(|| malformed.clone())?;
    if !link.eq_ignore_ascii_case(&page) || !web_link(link) {
        return Err(inconsistent);
    }
    let (pull, stamp) = pull_of(no, &v, link).ok_or(malformed)?;
    Ok((pull, stamp))
}

/// The pull request of its own answer, once the answer has been held to
/// the number asked and its page held to its api link's repository;
/// None where a field every pull request has does not read.
fn pull_of(no: u64, v: &Value, link: &str) -> Option<(Pull, Stamp)> {
    let side = |k: &str| -> Option<(String, String)> {
        let side = v.get(k)?.as_object()?;
        let branch = text(side.get("ref"))?.to_owned();
        let commit = text(side.get("sha"))?.to_owned();
        if crate::routes::check_value("ref", &branch).is_err()
            || crate::routes::check_value("sha", &commit).is_err()
        {
            return None;
        }
        Some((branch, commit))
    };
    let (head, head_commit) = side("head")?;
    let (base, base_commit) = side("base")?;
    let state = match (
        text(v.get("state"))?,
        v.get("merged").and_then(Value::as_bool),
    ) {
        ("open", _) => wit_out::ChangeState::Open,
        ("closed", Some(true)) => {
            let merged_by = match v.get("merged_by") {
                None | Some(Value::Null) => None,
                Some(user) => rest_account(user)?,
            };
            let commit = match v.get("merge_commit_sha") {
                None | Some(Value::Null) => None,
                Some(sha) => Some(
                    sha.as_str()
                        .filter(|s| crate::routes::check_value("sha", s).is_ok())?
                        .to_owned(),
                ),
            };
            wit_out::ChangeState::Merged(wit_out::ChangeStateMerged {
                at: epoch(text(v.get("merged_at"))?)?,
                by: merged_by,
                commit,
            })
        }
        ("closed", Some(false)) => wit_out::ChangeState::Closed(wit_out::ChangeStateClosed {
            at: epoch(text(v.get("closed_at"))?)?,
        }),
        _ => return None,
    };
    let author = match v.get("user") {
        None | Some(Value::Null) => None,
        Some(user) => rest_account(user)?,
    };
    let author_relation = text(v.get("author_association")).map(crate::reads_graphql::relation_of);
    let draft = v.get("draft").and_then(Value::as_bool)?;
    let size = match (
        v.get("changed_files").and_then(Value::as_u64),
        v.get("additions").and_then(Value::as_u64),
        v.get("deletions").and_then(Value::as_u64),
    ) {
        (Some(files), Some(added), Some(deleted)) => Some(wit_out::Size {
            files: u32::try_from(files).ok()?,
            added: u32::try_from(added).ok()?,
            deleted: u32::try_from(deleted).ok()?,
        }),
        _ => None,
    };
    let labels = v
        .get("labels")?
        .as_array()?
        .iter()
        .map(|label| Some(text(label.get("name"))?.to_owned()))
        .collect::<Option<Vec<_>>>()?;
    let count = |k: &str| {
        v.get(k)
            .and_then(Value::as_u64)
            .and_then(|n| usize::try_from(n).ok())
    };
    let stamp = Stamp {
        comments: count("comments")?,
        notes: count("review_comments")?,
        files: count("changed_files")?,
        updated: epoch(text(v.get("updated_at"))?)?,
        head: head_commit.clone(),
    };
    let digest = wit_site::ChangeDigest {
        no: no.to_string(),
        title: text(v.get("title"))?.to_owned(),
        state,
        head,
        head_commit,
        base,
        base_commit,
        author,
        author_relation,
        from_fork: false,
        draft,
        merge_state: wit_out::Mergeable::Unknown,
        marks: Vec::new(),
        closes: Vec::new(),
        says_closes: Vec::new(),
        size,
        body: None,
        created: epoch(text(v.get("created_at"))?)?,
        updated: stamp.updated,
        edited: None,
        editor: None,
        link: link.to_owned(),
    };
    Some((
        Pull {
            unplaced: digest,
            labels,
            raw: text(v.get("body")).unwrap_or_default().to_owned(),
        },
        stamp,
    ))
}

/// One page of a pull request's conversation comments, read as the
/// change read reads them (`port/code_host/change.rs`,
/// `read_comments`): each comment's id its REST number, its text read
/// through the marker reading as a text of the change, its revision the
/// sum of its raw text, markers in, and its link its own on that pull
/// request's page. Beside them, whether a comment of the page was
/// touched (its `updated_at` moved from its `created_at`): who edited
/// such a comment is no word of this answer, and the question that asks
/// it takes the comments' node ids, which no word of the port call in
/// flight carries for the host to fill, so the caller decides what a
/// touched page answers.
pub struct ChangeComments {
    /// The comments of the page, in the site's order.
    pub comments: Vec<wit_site::Comment>,
    /// A comment of the page was touched.
    pub touched: bool,
    /// Each touched comment: its REST number and the `updated_at` stamp
    /// the page gives it, the stamp the walk's last edit may not pass
    /// (tehas-app/tehas-plugin-github#133).
    pub touched_items: Vec<(u64, i64)>,
}

/// The conversation page of pull request `no` (`tickets.notes`), as
/// [`ChangeComments`] says. A body that is not a list of comments, or a
/// comment of a field that does not read, is `Unread(Malformed)`; a
/// comment whose link is not one on pull request `no` is
/// `Unread(Inconsistent)`.
pub fn change_comments_page(no: u64, body: &[u8]) -> Result<ChangeComments, Unread> {
    let root = array(body).ok_or(Unread::Malformed)?;
    let items = root.as_array().ok_or(Unread::Malformed)?;
    let mut comments = Vec::with_capacity(items.len());
    let mut touched = false;
    let mut touched_items = Vec::new();
    for item in items {
        let number = item
            .get("id")
            .and_then(Value::as_u64)
            .filter(|i| *i > 0)
            .ok_or(Unread::Malformed)?;
        let link = text(item.get("html_url")).ok_or(Unread::Malformed)?;
        if !page_link(link, &format!("/pull/{no}#issuecomment-{number}")) {
            return Err(Unread::Inconsistent);
        }
        let created = epoch(text(item.get("created_at")).ok_or(Unread::Malformed)?)
            .ok_or(Unread::Malformed)?;
        let updated = epoch(text(item.get("updated_at")).ok_or(Unread::Malformed)?)
            .ok_or(Unread::Malformed)?;
        let raw = text(item.get("body")).unwrap_or_default();
        let author = match item.get("user") {
            None | Some(Value::Null) => None,
            Some(user) => rest_account(user).ok_or(Unread::Malformed)?,
        };
        let (body_text, markers) = read_markers_of(raw, Some(no));
        if may_be_edited(created, updated, raw) {
            touched = true;
            touched_items.push((number, updated));
        }
        comments.push(wit_site::Comment {
            id: number.to_string(),
            author,
            editor: None,
            created,
            edited: None,
            body: body_text,
            markers,
            revision: text_sum(raw),
            raw: Some(raw.to_owned()),
            link: link.to_owned(),
        });
    }
    Ok(ChangeComments {
        comments,
        touched,
        touched_items,
    })
}

/// One review of a page, as both review reads want it: its id for the
/// order and for the notes' question, its submitter, its time, its
/// verdict, its body and its link.
pub struct ReviewRow {
    /// The review's REST number.
    pub id: u64,
    /// Who submitted it; None where the site names nobody.
    pub by: Option<wit_site::Account>,
    /// When it was submitted.
    pub at: i64,
    /// What it says.
    pub verdict: wit_out::Verdict,
    /// Its text: as the site wrote it, or with our markers read out
    /// where the caller asked for the reading.
    pub body: String,
    /// Where a person opens it.
    pub link: String,
}

/// A page of pull request `no`'s reviews (`pulls.reviews`), as the
/// factory reads them (`port/code_host/reviews.rs`, `reviews_of`, and
/// `port/code_host/change.rs`, `reviews`): a review still pending, and
/// one with no submitted time, is no review given and is left out; each
/// of the rest has a positive id, a link that is its own on that pull
/// request's page beside the api link of the same repository's pull,
/// and a body; `stripped` says the body goes through the marker reading
/// as a text of the change. A field a given review has that does not
/// read is `Unread(Malformed)`; a link that names another pull request
/// than `no` of its own repository, `Unread(Inconsistent)`.
pub fn reviews_page(
    no: u64,
    stripped: bool,
    first: usize,
    body: &[u8],
) -> Result<(Vec<ReviewRow>, bool), Unread> {
    let root = array(body).ok_or(Unread::Malformed)?;
    let items = root.as_array().ok_or(Unread::Malformed)?;
    let full = items.len() >= first;
    let mut rows = Vec::with_capacity(items.len());
    for item in items {
        let submitted = text(item.get("submitted_at")).unwrap_or_default();
        if submitted.is_empty() || text(item.get("state")) == Some("PENDING") {
            continue;
        }
        let id = item
            .get("id")
            .and_then(Value::as_u64)
            .filter(|i| *i > 0)
            .ok_or(Unread::Malformed)?;
        let url = text(item.get("pull_request_url")).ok_or(Unread::Malformed)?;
        let html = text(item.get("html_url")).ok_or(Unread::Malformed)?;
        let tail = format!("#pullrequestreview-{id}");
        if !pull_pair(url, html, no, &tail) {
            return Err(Unread::Inconsistent);
        }
        let at = epoch(submitted).ok_or(Unread::Malformed)?;
        let by = match item.get("user") {
            None | Some(Value::Null) => None,
            Some(user) => rest_account(user).ok_or(Unread::Malformed)?,
        };
        let raw = text(item.get("body")).unwrap_or_default();
        let body_text = match stripped {
            true => read_markers_of(raw, Some(no)).0,
            false => raw.to_owned(),
        };
        let verdict = match text(item.get("state")) {
            Some("APPROVED") => wit_out::Verdict::Approved,
            Some("CHANGES_REQUESTED") => wit_out::Verdict::ChangesAsked,
            Some("COMMENTED") => wit_out::Verdict::Commented,
            _ => wit_out::Verdict::Unknown,
        };
        rows.push(ReviewRow {
            id,
            by,
            at,
            verdict,
            body: body_text,
            link: html.to_owned(),
        });
    }
    Ok((rows, full))
}

/// One review comment of a page, as both note reads want it: its id for
/// the order, the review it belongs to where the site names one, its
/// writer, its times, its text, the file and line it names, and its
/// link.
pub struct NoteRow {
    /// The comment's REST number.
    pub id: u64,
    /// The review it is a note of, where the site says one.
    pub review: Option<u64>,
    /// Who wrote it; None where the site names nobody.
    pub by: Option<wit_site::Account>,
    /// When it was written.
    pub at: i64,
    /// When it was last edited; None when unedited.
    pub edited: Option<i64>,
    /// Its text: as the site wrote it, or with our markers read out
    /// where the caller asked for the reading.
    pub body: String,
    /// The file it is on, where the site says one.
    pub path: Option<String>,
    /// The line it names: where the file moved since, the line the
    /// comment stood on when it was written.
    pub line: Option<u32>,
    /// Where a person opens it.
    pub link: String,
}

/// A page of pull request `no`'s review comments (`pulls.review_comments`),
/// as the factory reads them (`port/code_host/reviews.rs`,
/// `review_notes_of`, and `port/code_host/change.rs`, `notes`): each has
/// a positive id, a link that is its own on that pull request's page
/// beside the api link of the same repository's pull; its line is the
/// line it names, or the one it stood on when it was written where the
/// file moved since; `stripped` says the body goes through the marker
/// reading as a text of the change. A field a comment has that does not
/// read is `Unread(Malformed)`; a link that names another pull request
/// than `no` of its own repository, `Unread(Inconsistent)`.
pub fn notes_page(
    no: u64,
    stripped: bool,
    first: usize,
    body: &[u8],
) -> Result<(Vec<NoteRow>, bool), Unread> {
    let root = array(body).ok_or(Unread::Malformed)?;
    let items = root.as_array().ok_or(Unread::Malformed)?;
    let full = items.len() >= first;
    let mut rows = Vec::with_capacity(items.len());
    for item in items {
        let id = item
            .get("id")
            .and_then(Value::as_u64)
            .filter(|i| *i > 0)
            .ok_or(Unread::Malformed)?;
        let url = text(item.get("pull_request_url")).ok_or(Unread::Malformed)?;
        let html = text(item.get("html_url")).ok_or(Unread::Malformed)?;
        let tail = format!("#discussion_r{id}");
        if !pull_pair(url, html, no, &tail) {
            return Err(Unread::Inconsistent);
        }
        let at = epoch(text(item.get("created_at")).ok_or(Unread::Malformed)?)
            .ok_or(Unread::Malformed)?;
        let updated = epoch(text(item.get("updated_at")).ok_or(Unread::Malformed)?)
            .ok_or(Unread::Malformed)?;
        let by = match item.get("user") {
            None | Some(Value::Null) => None,
            Some(user) => rest_account(user).ok_or(Unread::Malformed)?,
        };
        let raw = text(item.get("body")).unwrap_or_default();
        let body_text = match stripped {
            true => read_markers_of(raw, Some(no)).0,
            false => raw.to_owned(),
        };
        let path = match item.get("path") {
            None | Some(Value::Null) => None,
            Some(p) => Some(
                p.as_str()
                    .filter(|p| !p.is_empty())
                    .ok_or(Unread::Malformed)?
                    .to_owned(),
            ),
        };
        let line = item
            .get("line")
            .and_then(Value::as_u64)
            .or_else(|| item.get("original_line").and_then(Value::as_u64))
            .and_then(|l| u32::try_from(l).ok());
        let review = item.get("pull_request_review_id").and_then(Value::as_u64);
        rows.push(NoteRow {
            id,
            review,
            by,
            at,
            edited: (updated != at).then_some(updated),
            body: body_text,
            path,
            line,
            link: html.to_owned(),
        });
    }
    Ok((rows, full))
}

/// A page of the conversation of pull request `no` (`tickets.notes`),
/// as the factory reads it (`port/code_host/reviews.rs`,
/// `conversation_of`): GitHub's issue-comment list of the same number,
/// each comment's id its REST number, its text read through the marker
/// reading and its markers beside it, its revision the sum of its raw
/// text, its edited time where its `updated_at` moved or its text holds
/// our marker syntax ([`may_be_edited`]), its raw text,
/// and its link its own on that pull request's page. No edit history is
/// asked: no reader of these judges an edit, and who edited a comment
/// is no word the conversation tells. A body that is not a list of
/// comments, or a comment of a field that does not read, is
/// `Unread(Malformed)`; a comment whose link is neither its own on the
/// issue nor its own on the pull request page of number `no`,
/// `Unread(Inconsistent)`.
pub fn conversation_page(
    no: u64,
    first: usize,
    body: &[u8],
) -> Result<(Vec<wit_site::Comment>, bool), Unread> {
    let root = array(body).ok_or(Unread::Malformed)?;
    let items = root.as_array().ok_or(Unread::Malformed)?;
    let full = items.len() >= first;
    let mut comments = Vec::with_capacity(items.len());
    for item in items {
        let number = item
            .get("id")
            .and_then(Value::as_u64)
            .filter(|i| *i > 0)
            .ok_or(Unread::Malformed)?;
        let link = text(item.get("html_url")).ok_or(Unread::Malformed)?;
        let on_issue = page_link(link, &format!("/issues/{no}#issuecomment-{number}"));
        let on_pull_page = page_link(link, &format!("/pull/{no}#issuecomment-{number}"));
        if !(on_issue || on_pull_page) {
            return Err(Unread::Inconsistent);
        }
        let created = epoch(text(item.get("created_at")).ok_or(Unread::Malformed)?)
            .ok_or(Unread::Malformed)?;
        let updated = epoch(text(item.get("updated_at")).ok_or(Unread::Malformed)?)
            .ok_or(Unread::Malformed)?;
        let author = match item.get("user") {
            None | Some(Value::Null) => None,
            Some(user) => rest_account(user).ok_or(Unread::Malformed)?,
        };
        let raw = text(item.get("body")).unwrap_or_default();
        let (body_text, markers) = read_markers_of(raw, None);
        comments.push(wit_site::Comment {
            id: number.to_string(),
            author,
            editor: None,
            created,
            edited: may_be_edited(created, updated, raw).then_some(updated),
            body: body_text,
            markers,
            revision: text_sum(raw),
            raw: Some(raw.to_owned()),
            link: link.to_owned(),
        });
    }
    Ok((comments, full))
}

/// Whether a link is a page of the site's own project: it rides
/// `https://github.com/{owner}/{repo}/` with segment-true names, and it
/// ends with the given tail, compared with the ASCII case folded.
fn page_link(link: &str, tail: &str) -> bool {
    let low = link.to_ascii_lowercase();
    if !low.starts_with("https://github.com/") || !low.ends_with(tail) || !web_link(link) {
        return false;
    }
    let rest = &link["https://github.com/".len()..link.len() - tail.len()];
    match rest.split_once('/') {
        Some((owner, name)) => segment(owner) && segment(name),
        None => false,
    }
}

/// Whether a review's or a review comment's pair of links names one
/// repository and the pull request `no` of it: its api link that
/// repository's pull of `no` and its page that repository's pull page of
/// `no` with the tail the item's kind gives. A hostile or shifted answer
/// that names another pull request is no item of this read.
fn pull_pair(url: &str, html: &str, no: u64, tail: &str) -> bool {
    let Some(repo) = url
        .strip_prefix("https://api.github.com/repos/")
        .and_then(|u| u.strip_suffix(&format!("/pulls/{no}")))
    else {
        return false;
    };
    let Some((owner, name)) = repo.split_once('/') else {
        return false;
    };
    if !segment(owner) || !segment(name) {
        return false;
    }
    let page = format!("https://github.com/{owner}/{name}/pull/{no}{tail}");
    html.eq_ignore_ascii_case(&page) && web_link(html)
}

#[cfg(test)]
mod place_tests {
    use super::*;

    /// What is asked of a sorted list by halves is what a look at each of
    /// its members says, at every place of texts put together at random.
    #[test]
    fn a_place_is_found_by_halves_as_by_a_look_at_each() {
        let mut state = 0x9e37_79b9_7f4a_7c15_u64;
        let mut next = |most: usize| {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            usize::try_from(state >> 33).unwrap() % most
        };
        let shut = "<!-- /tehas:last-attempt -->";
        let pieces = [
            "\n", "\r\n", "\r", "a", "-->", "--->", "<!--", "é", shut, "\n",
        ];
        for _ in 0..3_000 {
            let body: String = (0..next(20)).map(|_| pieces[next(pieces.len())]).collect();
            let ranges: Ranges = (0..next(8))
                .map(|_| (next(body.len() + 1), next(body.len() + 1)))
                .collect();
            let (lines, closes) = (lines(&body), closes(&body));
            let (sorted, shuts) = (merged(ranges.clone()), shuts(&body, &lines));
            for at in 0..=body.len() {
                let each = ranges.iter().any(|(s, e)| (*s..*e).contains(&at));
                assert_eq!(within(&sorted, at), each, "{ranges:?} at {at}");
                let line = lines.iter().find(|l| (l.start..l.next).contains(&at));
                let found = line_at(&lines, at).map(|l| l.start);
                assert_eq!(found, line.map(|l| l.start), "{body:?} at {at}");
                let close = body.get(at..).and_then(|rest| rest.find("-->"));
                if body.is_char_boundary(at) {
                    let found = close_from(&closes, at);
                    assert_eq!(found, close.map(|i| at + i), "{body:?} at {at}");
                }
            }
            let each: Vec<usize> = (lines.iter())
                .filter(|l| &body[l.start..l.end] == shut)
                .map(|l| l.start)
                .collect();
            let found: Vec<usize> = shuts[0].1.iter().map(|l| l.start).collect();
            assert_eq!((shuts[0].0, found), (shut, each), "{body:?}");
        }
    }

    /// The answer that is kept from the last look is the one that a new
    /// look gives, at every place where the fields of a marker can begin.
    #[test]
    fn a_look_that_is_kept_says_what_a_new_one_says() {
        let mut state = 0x2545_f491_4f6c_dd1d_u64;
        let mut next = |most: usize| {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            usize::try_from(state >> 33).unwrap() % most
        };
        let pieces = [
            " ",
            "\r",
            "\n",
            " issue=7",
            " issue=8",
            " issue=08",
            " a=b",
            " =",
            " a",
            "é=",
            "issue=9",
        ];
        let mut said = [0, 0];
        for _ in 0..20_000 {
            let body: String = (0..next(14)).map(|_| pieces[next(pieces.len())]).collect();
            let mut told = None;
            for (from, _) in body.match_indices(char::is_whitespace) {
                let to = body[from..].find('\n').map_or(body.len(), |i| from + i);
                let word = ["park", "PARK", "blocked", "none"][next(4)];
                let is_ours = word.eq_ignore_ascii_case("park");
                let each = (body[from..to].split_whitespace())
                    .take_while(|w| w.contains('='))
                    .any(|w| matches!(w.strip_prefix("issue="), Some("8" | "9")));
                let found = foreign_at(&body, (from, to), word, Some(7), &mut told);
                assert_eq!(found, is_ours && each, "{word} in {body:?} at {from}");
                said[usize::from(found)] += 1;
            }
        }
        assert!(said.iter().all(|n| *n > 1_000), "{said:?}");
    }

    /// A marker with one word more than its row has fields is none that
    /// reads, wrapped or bare.
    #[test]
    fn a_word_too_many_is_no_marker_that_reads() {
        let read = |text: &str| format!("{:?}", read_markers_of(text, Some(7)).1);
        for (front, end) in [("<!-- ", " -->"), ("", "")] {
            let good = read(&format!("{front}tehas:blocked by=3{end}"));
            let long = read(&format!("{front}tehas:blocked by=3 x{end}"));
            assert_ne!(good, long, "{front}");
            let is_none = long.contains("Unreadable") || long.contains("read: None");
            assert!(is_none && !good.contains("read: None"), "{good} {long}");
        }
    }

    /// A block goes out of the text with every line of it, one with a
    /// marker of another kind inside too.
    #[test]
    fn a_block_goes_with_each_of_its_lines() {
        let block = |inner: &str| {
            format!("before\n<!-- tehas:last-attempt issue=7 -->\none\n{inner}\ntwo\n<!-- /tehas:last-attempt -->\nafter")
        };
        for inner in ["", "x", "<!-- tehas-om x -->", "a <!-- tehas-om x --> b"] {
            let (text, _) = read_markers_of(&block(inner), Some(7));
            assert_eq!(text, "before\nafter", "{inner}");
        }
    }
}
