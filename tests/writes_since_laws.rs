//! What `since` holds on GitHub (tehas-app/tehas-plugin-github#377), of the
//! three edits that take one: a ticket's (`src/writes_tickets.rs`), a
//! blueprint's and a comment's (`src/writes_blueprints.rs`). The component
//! reads the item and compares, then sends its `PATCH`; GitHub has no
//! conditional write of either. [`GitHub`] is built here and recorded from
//! nowhere: it keeps the text it holds, and lets another account change it
//! at a chosen moment.

use github_adapter::bindings::exports::tehas::adapter::site as wit;
use github_adapter::bindings::tehas::adapter::outcome as world;
use github_adapter::routes::{self, Mapping};
use github_adapter::transport::{Answer, Error, Outbound, Transport};
use github_adapter::writes_rest::Writer;
use github_adapter::{writes_blueprints, writes_tickets};
use serde_json::Value;
use tehas_core::sum::sha256_hex;
use tehas_ports::{Lost, Outcome};

const BEFORE: &str = "The text the caller read.";
const THEIRS: &str = "What another account wrote.";
const OURS: &str = "What the caller writes.";
/// The factory's account, which wrote the comment.
const BOT: u64 = 100_001;

/// When the other account changes the text.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Other {
    Never,
    /// Before the component reads.
    Before,
    /// After the component's read and before its write.
    Between,
}

/// The one issue or comment GitHub holds, and what it was asked.
struct GitHub {
    item: Value,
    other: Other,
    asked: Vec<Outbound>,
}

impl GitHub {
    fn new(item: &str, other: Other) -> Self {
        let mut item: Value = serde_json::from_str(item).expect("JSON");
        item["body"] = if other == Other::Before {
            THEIRS
        } else {
            BEFORE
        }
        .into();
        Self {
            item,
            other,
            asked: Vec::new(),
        }
    }

    fn text(&self) -> &str {
        self.item["body"].as_str().expect("a body")
    }
}

impl Transport for GitHub {
    fn request(&mut self, request: &Outbound) -> Result<Answer, Error> {
        self.asked.push(request.clone());
        if request.method == "PATCH" {
            let sent: Value =
                serde_json::from_slice(request.body.as_deref().expect("a body")).expect("JSON");
            for (key, value) in sent.as_object().expect("an object") {
                self.item[key] = value.clone();
            }
        }
        let answer = Answer {
            status: 200,
            headers: Vec::new(),
            body: self.item.to_string().into_bytes(),
        };
        if self.other == Other::Between && self.asked.len() == 1 {
            self.item["body"] = THEIRS.into();
        }
        Ok(answer)
    }
}

/// One edit of the item from [`BEFORE`] to [`OURS`], held to the revision
/// of [`BEFORE`].
type Edit = fn(&Mapping, &mut GitHub) -> Result<wit::WebLink, Outcome>;

fn none() -> wit::MarkerEdit {
    wit::MarkerEdit {
        set: Vec::new(),
        drop: Vec::new(),
    }
}

/// The revision of an issue of `title` whose text is [`BEFORE`].
fn revision(title: &str) -> String {
    format!("{}:{}", sha256_hex(title.as_bytes()), read())
}

/// The revision of a comment whose text is [`BEFORE`].
fn read() -> String {
    sha256_hex(BEFORE.as_bytes())
}

fn title(site: &GitHub) -> String {
    site.item["title"].as_str().expect("a title").to_string()
}

const EDITS: [(&str, &str, Edit); 3] = [
    (
        "a ticket's edit",
        include_str!("recorded/writes_tickets/issue-7.json"),
        |m, site| {
            let since = revision(&title(site));
            let given = vec!["7".to_string(), OURS.to_string()];
            let mut w = Writer::new(site, Some(m), None, given);
            let key = wit::TicketKey::Number("7".to_string());
            writes_tickets::edit(&mut w, &key, None, Some(OURS), &none(), &since)
        },
    ),
    (
        "a blueprint's edit",
        include_str!("recorded/writes_blueprints/issue-7.json"),
        |m, site| {
            let since = revision(&title(site));
            let given = vec!["7".to_string(), OURS.to_string()];
            let mut w = Writer::new(site, Some(m), None, given);
            writes_blueprints::edit(&mut w, &"7".into(), None, Some(OURS), &none(), &since)
        },
    ),
    (
        "a comment's edit",
        include_str!("recorded/writes_blueprints/comment-7-question.json"),
        |m, site| {
            let id = site.item["id"].to_string();
            let by = wit::Actor::Ours(world::Scope::Full);
            let given = vec![id.clone(), OURS.to_string()];
            let mut w = Writer::new(site, Some(m), Some(&by), given);
            writes_blueprints::edit_comment_as(&mut w, Some(BOT), &id, OURS, &none(), &read())
        },
    ),
];

/// A change made before the component's read is `Conflict(Changed)`: one
/// read, nothing sent, and the other account's text stands. One made
/// between that read and the `PATCH` is not seen: the `PATCH` carries no
/// condition, replaces the other account's text, and the answer is the
/// edit made, as when nobody changed anything.
#[test]
fn since_holds_until_the_read_and_not_past_it() {
    let m = routes::load(include_str!("../src/routes.json")).expect("the committed mapping");
    for (what, item, edit) in EDITS {
        let mut site = GitHub::new(item, Other::Before);
        let got = edit(&m, &mut site);
        assert_eq!(got, Err(Outcome::Conflict(Lost::Changed)), "{what}");
        assert_eq!(site.asked.len(), 1, "{what}");
        assert_eq!(site.asked[0].method, "GET", "{what}");
        assert_eq!(site.text(), THEIRS, "{what}");

        for other in [Other::Never, Other::Between] {
            let mut site = GitHub::new(item, other);
            let link = site.item["html_url"].as_str().map(str::to_string);
            let got = edit(&m, &mut site);
            assert_eq!(got.ok(), link, "{what}, {other:?}");
            let methods: Vec<_> = site.asked.iter().map(|r| r.method.as_str()).collect();
            assert_eq!(methods, ["GET", "PATCH"], "{what}, {other:?}");
            let conditions = site.asked[1].headers.iter();
            let conditions =
                conditions.filter(|(name, _)| name.to_ascii_lowercase().starts_with("if-"));
            assert_eq!(conditions.count(), 0, "{what}: GitHub takes none");
            assert_eq!(site.text(), OURS, "{what}, {other:?}");
        }
    }
}
