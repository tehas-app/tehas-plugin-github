//! The web words of the site, built from the instance words the host
//! names: the text a cite names an item by in a body, the page a person
//! opens an item on, the page that files a ticket with its title and
//! text filled in, and the files a text links to on the site's own
//! store. The rules are the in-tree adapter's (the factory's
//! `console/github/src/port/mod.rs`, `cite` and `link`;
//! `console/github/src/port/tickets.rs`, `new_ticket_link`;
//! `console/github/src/attachments.rs`, `read` and `name_of`), held to
//! the ports' web link rule and to the manifest's grant: this copy
//! names the files of the two stores the manifest grants an origin
//! for, the site and the store of pasted images from the older site,
//! each held to the shapes its rows answer, as the in-tree adapter
//! named them.
//!
//! Pure: no request and no clock. Nothing here answers on its own: the
//! export reads the instance words here and answers only once the host
//! has named them, so a build that heard no naming keeps answering as
//! unwired and no page here is ever built from a guessed project.

use tehas_ports::{RepoName, WebLink};

use crate::bindings::exports::tehas::adapter::site as wit_site;
use crate::bindings::tehas::adapter::outcome as world;
use crate::table;

/// The one project the host named: its two words held as the host
/// gives them, with nothing read into either.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Instance {
    /// The owner's login.
    owner: String,
    /// The repository's name.
    name: String,
}

impl Instance {
    /// The host's words held, when the pair is the words of one
    /// repository by the ports' own rule; `None` for a pair that is no
    /// repository, which the export keeps answering as unwired rather
    /// than build a page of a project that cannot be.
    pub fn held(words: &wit_site::InstanceWords) -> Option<Self> {
        RepoName::new(format!("{}/{}", words.owner, words.name))
            .ok()
            .map(|_| Self {
                owner: words.owner.clone(),
                name: words.name.clone(),
            })
    }

    /// The two words as the host gave them: the owner's login and the
    /// repository's name. The comment address of the deltas' comments
    /// list is held to this pair, and a comment of another project is
    /// known by its failure.
    pub fn words(&self) -> (&str, &str) {
        (self.owner.as_str(), self.name.as_str())
    }

    /// The page of the project, at the path the word builds.
    fn page(&self, tail: &str) -> String {
        format!("https://github.com/{}/{}/{tail}", self.owner, self.name)
    }
}

/// The text that names `what` in a body written to this project: the
/// number held by a sharp sign for an item of this project, the project
/// before the sharp sign for an item of another, the at sign before an
/// account, and the word of the table quoted as the site shows code for
/// a marker or a mark. A marker the table cannot write, and a mark that
/// is no word, name nothing.
pub fn cite(what: &wit_site::Cite, marker: impl Fn(&wit_site::Marker) -> Option<String>) -> String {
    match what {
        wit_site::Cite::Ticket(world::RefTicketKey::Here(key)) => match key {
            world::TicketKey::Number(word) | world::TicketKey::Key(word) => format!("#{word}"),
        },
        wit_site::Cite::Ticket(world::RefTicketKey::Elsewhere(whereabouts)) => {
            format!("{}#{}", whereabouts.project, whereabouts.item)
        }
        wit_site::Cite::Blueprint(world::RefBlueprintNo::Here(number)) => {
            format!("#{number}")
        }
        wit_site::Cite::Blueprint(world::RefBlueprintNo::Elsewhere(whereabouts)) => {
            format!("{}#{}", whereabouts.project, whereabouts.item)
        }
        wit_site::Cite::Change(world::RefChangeNo::Here(number)) => format!("#{number}"),
        wit_site::Cite::Change(world::RefChangeNo::Elsewhere(whereabouts)) => {
            format!("{}#{}", whereabouts.project, whereabouts.item)
        }
        wit_site::Cite::Account(login) => format!("@{login}"),
        wit_site::Cite::Marker(marker_word) => marker(marker_word)
            .map(|words| format!("`{words}`"))
            .unwrap_or_default(),
        wit_site::Cite::Mark(mark) => {
            let word = table::mark_name(mark);
            if word.is_empty() {
                word
            } else {
                format!("`{word}`")
            }
        }
    }
}

/// The page GitHub shows the cited item on, of this project alone: the
/// issue page for a ticket or a blueprint, the pull request page for a
/// change, each built as the item's own read gives its page. A ticket
/// named by no number, an item of another project, an account, a
/// marker and a mark link nothing: the first has no page of its own,
/// the next could be answered another project's page, a login does not
/// say whether the page is a person's or an App's, and the last two
/// stand on no page.
pub fn link(instance: &Instance, what: &wit_site::Cite) -> Option<wit_site::WebLink> {
    let tail = match what {
        wit_site::Cite::Ticket(world::RefTicketKey::Here(world::TicketKey::Number(no)))
            if digits(no) =>
        {
            format!("issues/{no}")
        }
        wit_site::Cite::Blueprint(world::RefBlueprintNo::Here(no)) if digits(no) => {
            format!("issues/{no}")
        }
        wit_site::Cite::Change(world::RefChangeNo::Here(no)) if digits(no) => {
            format!("pull/{no}")
        }
        _ => return None,
    };
    WebLink::new(instance.page(&tail))
        .ok()
        .map(|link| link.as_str().to_string())
}

/// The page that files a ticket on this project with the title and the
/// text filled in. A link too long for a `WebLink` leaves the text out,
/// then the title, and is the page alone at the last.
pub fn new_ticket_link(instance: &Instance, title: &str, text: &str) -> wit_site::WebLink {
    let page = instance.page("issues/new");
    let full = format!("{page}?title={}&body={}", uri(title), uri(text));
    let titled = format!("{page}?title={}", uri(title));
    WebLink::new(&full)
        .or_else(|_| WebLink::new(&titled))
        .unwrap_or_else(|_| WebLink::new(&page).expect("the page of a held project is a web link"))
        .as_str()
        .to_string()
}

/// The host of the site's own file store, the one an upload's link
/// stands on: the site, an origin the manifest grants.
const STORE: &str = "https://github.com/";

/// The host of images pasted before the attachment folders, the other
/// origin the manifest grants for a file's bytes. Its links name a
/// file too, held to the one shape its row answers: a number and a
/// name.
const IMAGES: &str = "https://user-images.githubusercontent.com/";

/// The files `text` links to on the site's own store, in the order the
/// text links them, each once: the id is the link as it stands in the
/// text, and the name is the file name the link's last part spells,
/// percent-escapes kept, where the store gives one. An asset link
/// carries no name. A link of no store shape, of a store the manifest
/// grants no origin, or one too long for a `WebLink`, is no file.
pub fn attachments_in(text: &str) -> Vec<wit_site::Attachment> {
    let mut found: Vec<wit_site::Attachment> = Vec::new();
    for run in text.split(|c: char| c.is_whitespace() || "()<>[]{}\"'`,;|".contains(c)) {
        let (rest, image) = match run.strip_prefix(STORE) {
            Some(rest) => (rest, false),
            None => match run.strip_prefix(IMAGES) {
                Some(rest) => (rest, true),
                None => continue,
            },
        };
        let held = if image {
            image_shape(rest)
        } else {
            shape(rest)
        };
        let Some(name) = held else {
            continue;
        };
        if WebLink::new(run).is_err() || found.iter().any(|a| a.id == run) {
            continue;
        }
        found.push(wit_site::Attachment {
            id: run.to_string(),
            link: run.to_string(),
            name,
            size: None,
        });
    }
    found
}

/// What the store of pasted images makes of a link's path: the name of
/// the file its one shape spells, a number and a name, the shape the
/// manifest's row of the store answers and the fetch's walk holds; any
/// other path of that host is no file.
fn image_shape(rest: &str) -> Option<Option<String>> {
    let parts: Vec<&str> = rest.split('/').collect();
    match parts.as_slice() {
        [user, name] if digits(user) && user.len() < 10 => file(name).map(Some),
        _ => None,
    }
}

/// What the store makes of a link's path: None for a link of no store
/// shape, the name of a file the store holds, or None where the store
/// holds the file as an image alone.
fn shape(rest: &str) -> Option<Option<String>> {
    let parts: Vec<&str> = rest.split('/').collect();
    match parts.as_slice() {
        ["user-attachments", "assets", id] if !id.is_empty() => Some(None),
        ["user-attachments", "files", at, name] if digits(at) => file(name).map(Some),
        [owner, _, "assets", at, id]
            if *owner != "user-attachments" && digits(at) && !id.is_empty() =>
        {
            Some(None)
        }
        [owner, _, "files", at, name] if *owner != "user-attachments" && digits(at) => {
            file(name).map(Some)
        }
        _ => None,
    }
}

/// The name a file link carries: its last part, with no query, never a
/// dot, a parent, a slash or an escaped slash.
fn file(part: &str) -> Option<String> {
    let name = part.split('?').next().unwrap_or_default();
    (!name.is_empty()
        && name != "."
        && name != ".."
        && !name.to_ascii_lowercase().contains("%2f")
        && !name.contains('/'))
    .then(|| name.to_string())
}

/// A run of digits with at least one: an upload's number, and an item's
/// number, which the pages below name.
fn digits(word: &str) -> bool {
    !word.is_empty() && word.bytes().all(|b| b.is_ascii_digit())
}

/// The word of a query value: every byte outside the unreserved set
/// carried by its percent escape.
fn uri(word: &str) -> String {
    let mut out = String::with_capacity(word.len());
    for byte in word.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' => {
                out.push(char::from(byte));
            }
            _ => out.push_str(&format!("%{byte:02X}")),
        }
    }
    out
}
