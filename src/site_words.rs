//! The site's words, pure text, answered from the text alone: the items
//! a text names, the project a git remote names on the site's host, the
//! address of a page, the check of a text for one of our markers, and
//! the address git records for an account's commits. The rules are the
//! factory's (its `console/ports/src/remote.rs`, `remote_repo` and
//! `item_link`; its `console/src/queue.rs`, the list pages and `uri`;
//! its `console/ops/src/setup.rs`, the commit address) and industry's
//! (its `crates/millwright/src/factory/read.rs`, `references` with
//! `outside_code`, `number_at`, `repo_name` and `name_char`; its
//! `crates/github-client/src/lib.rs`, `remote_repo_path`; its
//! `crates/industry-loop/src/alerts.rs`, the project page), held to the
//! one host: the site is GitHub, and its words and routes are known here
//! and nowhere else in tehas (R2). Where a source reaches for its own
//! handle, table or settings, only its pure text part is kept and the
//! input is named as an argument. No request, no clock, no file and no
//! process: the answers come from the given text alone, and the text
//! alone names what it names, nothing says a named item exists.
//!
//! The value types are the module's own until the ports' shared types
//! join with a later pass. The marker check is the crate's one check,
//! called into `markers_edit` rather than copied (R1). Nothing calls
//! this module yet: it is the realm half of a later method unit.

/// The site's origin: every address these words builds stands on it.
const SITE: &str = "https://github.com/";

/// The remote forms the site documents for itself, each the words
/// before the repository path (industry's `remote_repo_path`,
/// github-client lib.rs:80-87; the two ssh forms of the site's own ssh
/// host are the forms the site documents for ssh over https).
const REMOTE_FORMS: [&str; 5] = [
    "https://github.com/",
    "ssh://git@github.com/",
    "git@github.com:",
    "ssh://git@ssh.github.com:443/",
    "ssh://git@ssh.github.com/",
];

/// One item a text names: the project it stands in, whether that
/// project is the site's own, the item, the address a person opens it
/// at, and where in the text its name stands, at byte `at` for `len`
/// bytes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Named {
    /// The project the item stands in, as the text wrote it.
    pub project: String,
    /// Whether that project is the site's own, compared as the site
    /// compares names: the case does not matter.
    pub own: bool,
    /// The item.
    pub item: Item,
    /// The address a person opens the item at.
    pub link: String,
    /// Where in the text the name stands, in bytes.
    pub at: usize,
    /// How long it is.
    pub len: usize,
}

/// An item of a project. A short form that could be a ticket or a
/// change is a ticket; an address says which one it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Item {
    /// An issue, by its number.
    Ticket(u64),
    /// A pull request, by its number.
    Change(u64),
}

/// The page of a project that is no item's.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Page {
    /// The project's own page.
    Project,
    /// The project's tickets, narrowed by a filter.
    Tickets(String),
    /// A page this copy does not know.
    Unknown,
}

/// The items `text` names, in the order they stand: by address on the
/// site's host, or in the site's short form, a bare `#7` of the project
/// `own` and an `owner/name#7` of another (industry's `references`,
/// millwright read.rs:438-482). The text alone names them, nothing says
/// they exist: a bare number names the site's own project as the caller
/// names it, and a short form that could be a ticket or a change is a
/// ticket. A `#` no word ends before it names nothing, a number inside
/// a code span names nothing, and a project that is no `owner/name`
/// stands on no page and names nothing. Each name's byte range must lie
/// inside the text, on a character's edge, in order and free of its
/// neighbours, else nothing is named: the text is read whole or not at
/// all.
pub fn named(text: &str, own: &str) -> Vec<Named> {
    let mut found: Vec<Named> = Vec::new();
    for (base, run) in outside_code(text) {
        for (left, _) in run.match_indices('#') {
            let at = base + left;
            let Some((number, digits)) = number_at(&text[at + 1..]) else {
                continue;
            };
            let end = at + 1 + digits;
            let before = &run[..left];
            // The character that ends the word may be wider than a
            // byte, as a quote mark in “#12” is (read.rs:446-452).
            let word_at = before
                .char_indices()
                .rfind(|(_, c)| !(name_char(*c) || *c == '/'))
                .map_or(0, |(i, c)| i + c.len_utf8());
            let word = &before[word_at..];
            if word.is_empty() {
                // A `#` after a letter, `/`, `&` or `=` begins no
                // reference: a fragment, an entity or a value
                // (read.rs:453-457).
                let prev = before.chars().next_back();
                if prev.is_none_or(|c| !(c.is_alphanumeric() || matches!(c, '&' | '=' | '/'))) {
                    found.extend(named_of(own, true, Item::Ticket(number), at, end));
                }
            } else if let Some(repo) = repo_name(word) {
                let own_flag = repo.eq_ignore_ascii_case(own);
                found.extend(named_of(
                    repo,
                    own_flag,
                    Item::Ticket(number),
                    base + word_at,
                    end,
                ));
            }
        }
        for (left, _) in run.match_indices("github.com/") {
            if run[..left].ends_with(|c: char| name_char(c) && c != '.') {
                continue;
            }
            // A whole address stands behind its scheme: where the bytes
            // of the run before the host end with `https://`, the name
            // opens at the address's first byte and carries the scheme
            // in its length. The run speaks, not the text, so the code
            // spans keep their offsets.
            let host = base + left;
            let at = if run[..left].ends_with("https://") {
                host - "https://".len()
            } else {
                host
            };
            let rest = &run[left + "github.com/".len()..];
            let mut seg = rest.splitn(4, '/');
            let (Some(owner), Some(name), Some(kind), Some(tail)) =
                (seg.next(), seg.next(), seg.next(), seg.next())
            else {
                continue;
            };
            if !matches!(kind, "issues" | "pull") {
                continue;
            }
            let whole = format!("{owner}/{name}");
            let Some(repo) = repo_name(&whole) else {
                continue;
            };
            let Some((number, digits)) = number_at(tail) else {
                continue;
            };
            let end =
                host + "github.com/".len() + owner.len() + name.len() + kind.len() + 3 + digits;
            let item = match kind {
                "issues" => Item::Ticket(number),
                _ => Item::Change(number),
            };
            let own_flag = repo.eq_ignore_ascii_case(own);
            found.extend(named_of(repo, own_flag, item, at, end));
        }
    }
    found.sort_by_key(|n| n.at);
    // The whole or nothing: a name whose range would not lie in the
    // text, on a character's edge, after the last and free of it,
    // leaves the text unnamed.
    let mut last = 0;
    for n in &found {
        let end = n.at + n.len;
        if n.at < last
            || end > text.len()
            || !text.is_char_boundary(n.at)
            || !text.is_char_boundary(end)
        {
            return Vec::new();
        }
        last = end;
    }
    found
}

/// The whole `address` read back as the one item it names, standing
/// from its first byte to its last (the factory's `item_link`,
/// remote.rs:77-108, held to the site's one host): an issue page names
/// a ticket, a pull request page a change. An address around the page,
/// a trailing slash, a query, an anchor that is no word, another kind
/// of page, another host, and a number that is no number name nothing.
pub fn item_at(address: &str, own: &str) -> Option<Named> {
    let rest = address.strip_prefix(SITE)?;
    let path = match rest.split_once('#') {
        Some((path, anchor)) if anchor_ok(anchor) => path,
        Some(_) => return None,
        None => rest,
    };
    let mut parts = path.split('/');
    let (Some(owner), Some(name), Some(kind), Some(number), None) = (
        parts.next(),
        parts.next(),
        parts.next(),
        parts.next(),
        parts.next(),
    ) else {
        return None;
    };
    let item = match kind {
        "issues" => Item::Ticket(item_number(number)?),
        "pull" => Item::Change(item_number(number)?),
        _ => return None,
    };
    let project = format!("{owner}/{name}");
    let own_flag = project.eq_ignore_ascii_case(own);
    named_of(&project, own_flag, item, 0, address.len())
}

/// The project the git remote `remote` names on the site's host, as the
/// site prints it (the factory's `remote_repo`, remote.rs:40-62, with
/// industry's five forms, `remote_repo_path`): white space around the
/// remote trimmed, one trailing slash and one `.git` taken off, the
/// case of the two words kept. No other remote names a project, nor
/// does a remote whose path is more than `owner/name` or holds words the
/// site's rule refuses.
pub fn remote_project(remote: &str) -> Option<String> {
    let remote = remote.trim();
    let rest = REMOTE_FORMS
        .into_iter()
        .find_map(|form| remote.strip_prefix(form))?;
    let rest = rest.strip_suffix('/').unwrap_or(rest);
    let rest = rest.strip_suffix(".git").unwrap_or(rest);
    repo_name(rest).map(str::to_string)
}

/// The address of the `page` of the project `project`: the project's
/// own page (industry's `Links::page`, alerts.rs:87-92), and its
/// tickets narrowed by a filter (the factory's list pages, queue.rs:433
/// and :495, the filter carried by its percent escapes). None for a
/// page the site has not, for a filter its page cannot say, and for a
/// project that is no `owner/name`.
pub fn page_link(project: &str, page: &Page) -> Option<String> {
    repo_name(project)?;
    match page {
        Page::Project => Some(format!("{SITE}{project}")),
        Page::Tickets(filter) if !filter.is_empty() => {
            Some(format!("{SITE}{project}/issues?q={}", uri(filter)))
        }
        Page::Tickets(_) | Page::Unknown => None,
    }
}

/// Whether `text` holds one of our markers in any form, so it may not
/// be written as it stands: a wrapper of ours, opening or closing,
/// outside code, in a quote too, and anything the crate's one reader
/// reports as a marker, bare too. True where the site cannot tell. A
/// wrapper in code, as the plugin's own cite of a marker quotes it, is
/// the text's words (tehas-app/tehas-plugin-github#339). The
/// crate's one check lives in `markers_edit`, called into and not
/// copied (R1).
pub fn holds_marker(text: &str) -> bool {
    crate::markers_edit::foreign_text(text)
}

/// The address git records for the account's commits, as the factory's
/// setup gives git its identity (setup.rs:1755): the noreply form, the
/// account's id and login as the site gives them, joined as GitHub's
/// noreply addresses stand.
pub fn commit_address(id: &str, login: &str) -> String {
    format!("{id}+{login}@users.noreply.github.com")
}

/// The name a text gave the item `item` of the project `project`, from
/// byte `at` to byte `end`, when the project can be a project at all:
/// one that cannot is no project and stands on no page, so it names
/// nothing rather than build a page of a project that cannot be.
fn named_of(project: &str, own: bool, item: Item, at: usize, end: usize) -> Option<Named> {
    let link = page_of(project, item)?;
    Some(Named {
        project: project.to_string(),
        own,
        item,
        link,
        at,
        len: end - at,
    })
}

/// The address a person opens `item` of `project` at: the issue page
/// for a ticket, the pull request page for a change (industry's
/// `Links::issue`, alerts.rs:94-96). None for a project that is no
/// `owner/name`.
fn page_of(project: &str, item: Item) -> Option<String> {
    repo_name(project)?;
    let (word, number) = match item {
        Item::Ticket(number) => ("issues", number),
        Item::Change(number) => ("pull", number),
    };
    Some(format!("{SITE}{project}/{word}/{number}"))
}

/// The runs of `text` outside its code spans, each with the byte of the
/// text it starts at: GitHub links no reference in code, and a
/// stylesheet or a command quoted there is where a `#` and digits are
/// expected (industry's `outside_code`, millwright read.rs:410-431,
/// kept by position so a name's range can lie in the text itself).
fn outside_code(text: &str) -> Vec<(usize, &str)> {
    let mut runs = Vec::new();
    let mut base = 0;
    while let Some(at) = text[base..].find('`') {
        let at = base + at;
        if at > base {
            runs.push((base, &text[base..at]));
        }
        let ticks = text[at..].bytes().take_while(|b| *b == b'`').count();
        let fence = &text[at..at + ticks];
        let after = at + ticks;
        match text[after..].find(fence) {
            Some(end) => base = after + end + ticks,
            None => {
                runs.push((at, &text[at..]));
                return runs;
            }
        }
    }
    if base < text.len() {
        runs.push((base, &text[base..]));
    }
    runs
}

/// The digits that open `s`, as a number with how many bytes they take,
/// when what follows them ends the word: `#2457c5` is a colour and
/// `#12_x` a name, not a reference (read.rs:398-405).
fn number_at(s: &str) -> Option<(u64, usize)> {
    let len = s.bytes().take_while(u8::is_ascii_digit).count();
    let after = s[len..].chars().next();
    if len == 0 || len > 9 || after.is_some_and(|c| c.is_alphanumeric() || c == '_') {
        return None;
    }
    s[..len]
        .parse::<u64>()
        .ok()
        .filter(|n| *n > 0)
        .map(|n| (n, len))
}

/// A character the site allows in an owner's or a repository's name
/// (read.rs:385-387).
fn name_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.')
}

/// The whole `s` when it is exactly `owner/name`: two words of a name's
/// characters, none empty, none a dot or a parent (read.rs:390-394, the
/// ports' `RepoName` rule alike, ids.rs:495-505).
fn repo_name(s: &str) -> Option<&str> {
    let (owner, name) = s.split_once('/')?;
    let ok = |p: &str| !p.is_empty() && p != "." && p != ".." && p.chars().all(name_char);
    (ok(owner) && ok(name)).then_some(s)
}

/// An anchor a page may carry: not empty, ASCII letters, digits, `_`
/// and `-` (remote.rs:125-130).
fn anchor_ok(anchor: &str) -> bool {
    !anchor.is_empty()
        && anchor
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-'))
}

/// An item's number as a page writes it: ASCII digits, no leading
/// zero, not zero, at most `u64::MAX` (remote.rs:134-139).
fn item_number(word: &str) -> Option<u64> {
    if word.starts_with('0') || !word.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    word.parse::<u64>().ok()
}

/// `text` as one part of a page's query (the factory's `uri`,
/// queue.rs:370-380): every byte outside the unreserved set carried by
/// its percent escape.
fn uri(text: &str) -> String {
    let mut out = String::new();
    for b in text.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}
