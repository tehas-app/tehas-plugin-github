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
use tehas_ports::Unread;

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

/// The releases read: GitHub's list of the project's releases, as the
/// port's whole release. A body that is not a list of releases, or a
/// release of a field that does not read, is `Unread(Malformed)`; a page
/// whose Link header names a next page is `Unread(Cut)`, for one page of
/// a longer list is never the whole list.
pub fn releases(
    headers: &[(String, String)],
    body: &[u8],
) -> Result<wit_site::WholeRelease, Unread> {
    let root = array(body).ok_or(Unread::Malformed)?;
    let items = root.as_array().ok_or(Unread::Malformed)?;
    let mut taken = Vec::with_capacity(items.len());
    for item in items {
        taken.push(release(item).ok_or(Unread::Malformed)?);
    }
    if has_next(headers) {
        return Err(Unread::Cut);
    }
    Ok(taken)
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
fn has_next(headers: &[(String, String)]) -> bool {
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
/// does not read. The id is the comment's node id, or its number as
/// text when the answer carries none. The author is None where the site
/// names nobody: a deleted account's user is null. The revision is the
/// comment's updated_at text. The body goes through the marker reading:
/// `raw` holds it whole, `body` holds it without our markers, and
/// `markers` holds what the reading found.
fn comment(v: &Value) -> Option<wit_site::Comment> {
    let id = text(v.get("node_id"))
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
        .or_else(|| v.get("id").and_then(Value::as_u64).map(|i| i.to_string()))?;
    let author = account(v.get("user"));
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

/// The account of an issue's or a comment's `user`, None where it names
/// nobody. The login is ASCII case folded, the realm is the tickets',
/// and the kind is the user's type: a Bot is another program's account,
/// a User a person, and everything the reading does not know, a
/// Mannequin or an Organization among them, is the site not saying.
fn account(user: Option<&Value>) -> Option<wit_site::Account> {
    let u = user?.as_object()?;
    let login = u.get("login").and_then(Value::as_str)?;
    if login.is_empty() {
        return None;
    }
    let kind = match u.get("type").and_then(Value::as_str) {
        Some("Bot") => wit_out::AccountKind::Bot,
        Some("User") => wit_out::AccountKind::Person,
        _ => wit_out::AccountKind::Unknown,
    };
    Some(wit_site::Account {
        realm: wit_site::Realm::Tickets,
        login: login.to_ascii_lowercase(),
        id: u.get("node_id").and_then(Value::as_str).map(str::to_owned),
        kind,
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
fn epoch(text: &str) -> Option<i64> {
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
    let lines = lines(body);
    let dead = dead(body, &lines);
    let mut found = wrapped(body, &lines, &dead);
    found.extend(bare(body, &lines, &dead, &found));
    found.sort_by_key(|f| f.at);
    let spans: Vec<(usize, usize)> = found.iter().filter_map(|f| f.span).collect();
    let mut markers: Vec<wit_site::Marker> = found.into_iter().filter_map(|f| f.marker).collect();
    twice(&mut markers);
    (without(body, &lines, &spans), markers)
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

/// What holds no marker: every line inside a block quote, its own `>`
/// lines and the lines that lazily continue it, every line of fenced or
/// indented code with its fences, and what may sit inside a code span of
/// a paragraph. The safe reading, as the factory has it: a marker that
/// may be code is no marker.
fn dead(body: &str, lines: &[Line]) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    let mut fence: Option<(u8, usize)> = None;
    let mut quote = false;
    let mut code_may_open = true;
    let mut para: Option<(usize, usize)> = None;
    for l in lines {
        let raw = &body[l.start..l.end];
        if let Some((c, n)) = fence {
            out.push((l.start, l.next));
            let t = raw.trim_start_matches(' ');
            let ind = raw.len() - t.len();
            let run = t.bytes().take_while(|b| *b == c).count();
            if ind <= 3 && run >= n && t[run..].bytes().all(|b| b == b' ' || b == b'\t') {
                fence = None;
            }
            continue;
        }
        let ind = raw.len() - raw.trim_start_matches([' ', '\t']).len();
        let t = &raw[ind.min(raw.len())..];
        if blank(raw) {
            if let Some((s, e)) = para.take() {
                spans(body, s, e, &mut out);
            }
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
            if let Some((s, e)) = para.take() {
                spans(body, s, e, &mut out);
            }
            fence = fence_of(t);
            out.push((l.start, l.next));
            continue;
        }
        if ind >= 4 && code_may_open {
            out.push((l.start, l.next));
            continue;
        }
        if ind <= 3 && t.starts_with('>') {
            if let Some((s, e)) = para.take() {
                spans(body, s, e, &mut out);
            }
            quote = true;
            code_may_open = false;
            out.push((l.start, l.next));
            continue;
        }
        code_may_open = false;
        let s = para.map_or(l.start + ind.min(l.end - l.start), |(s, _)| s);
        para = Some((s, l.end));
    }
    if let Some((s, e)) = para.take() {
        spans(body, s, e, &mut out);
    }
    out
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
            entry.1 = end;
            entry.3 += 1;
            return;
        }
    }
    runs.push((len, start, end, 1));
}

/// Whether the reading finds any byte at `at` inside one of `ranges`.
fn within(ranges: &[(usize, usize)], at: usize) -> bool {
    ranges.iter().any(|(s, e)| (*s..*e).contains(&at))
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
fn wrapped(body: &str, lines: &[Line], dead: &[(usize, usize)]) -> Vec<Found> {
    let mut out: Vec<Found> = Vec::new();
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
        let word = &rest[OURS.len()..];
        let word = &word[..word.find(char::is_whitespace).unwrap_or(word.len())];
        let word = word.split("-->").next().unwrap_or_default();
        let line = lines
            .iter()
            .copied()
            .find(|l| (l.start..l.next).contains(&at))
            .unwrap_or(Line {
                start: at,
                end: body.len(),
                next: body.len(),
            });
        let close = after.find("-->").map(|i| at + open.len() + i + 3);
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
        let marker = match row_of(word) {
            None => unread(word),
            Some(row) => {
                let values = fields_of(row, whole);
                let block = row.close.and_then(|close| {
                    let alone = &body[line.start..line.end] == whole;
                    let shut = lines
                        .iter()
                        .find(|l| l.start >= line.next && &body[l.start..l.end] == close)?;
                    alone.then_some(*shut)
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
                read.map(outer)
                    .unwrap_or(wit_site::Marker::Unreadable(wit_out::MarkerUnreadable {
                        kind: wit_kind(row.kind),
                    }))
            }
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
    let mut tokens = match inner {
        "" => Vec::new(),
        _ => inner.strip_prefix(' ')?.split(' ').collect(),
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
fn bare(body: &str, lines: &[Line], dead: &[(usize, usize)], wrapped: &[Found]) -> Vec<Found> {
    let shadows: Vec<(usize, usize)> = wrapped.iter().map(|f| f.shadow).collect();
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
    for l in lines {
        let cut: Vec<&(usize, usize)> = spans
            .iter()
            .filter(|(s, e)| *s < l.next && *e > l.start)
            .collect();
        if cut.is_empty() {
            out.push_str(&body[l.start..l.next]);
            continue;
        }
        let mut kept = String::new();
        let mut from = l.start;
        for (s, e) in cut {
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
