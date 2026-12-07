//! The recorded transport: a fake of `transport::Transport` that plays the
//! host. It takes the world's `Outbound`, fills the route's template with
//! the call's values and its own configured owner and repo, joins the
//! query, and answers with the recording of that request under
//! `tests/recorded`. A request no recording holds fails the test. It
//! never reaches a network.
//!
//! The exchanges it knows are data, `tests/replay/exchanges.json`. A
//! recording is in one of two forms. `body` is GitHub's answer body as it
//! was taken on success, which is a 200 with no header kept. `http` is the
//! whole answer as it was taken: the status line, the headers and, after
//! the blank line, the body; it is named by the request's path and query
//! (see [`key`]).

use std::collections::BTreeMap;
use std::path::PathBuf;

use github_adapter::routes::Call;
use github_adapter::transport::{Answer, Error, Outbound, Transport};
use serde_json::Value;

/// The form of one recording.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Form {
    /// The body alone, of a 200.
    Body,
    /// The whole answer: status line, headers, blank line, body.
    Http,
}

/// The `Outbound` an exchange must build, field by field.
#[derive(Clone, Debug)]
pub struct Want {
    pub origin: String,
    pub method: String,
    pub path: String,
    pub args: Vec<(String, String)>,
    pub query: Vec<(String, String)>,
}

/// One exchange: the instance it runs in, the operation and the words of
/// its call, the `Outbound` the core must build for it, the request the
/// host sends for that, and the recording that answers it.
#[derive(Clone, Debug)]
pub struct Exchange {
    pub owner: String,
    pub repo: String,
    pub operation: String,
    arguments: Vec<(String, String)>,
    query: Vec<(String, String)>,
    pub outbound: Want,
    pub sent_path: String,
    pub sent_query: String,
    pub recording: String,
    pub form: Form,
}

impl Exchange {
    /// The call the core builds the request from: the caller's words
    /// only, never the host's owner and repo.
    pub fn call(&self) -> Call {
        Call {
            arguments: self.arguments.clone(),
            query: self.query.clone(),
            variables: Vec::new(),
            body: None,
            trigger: None,
        }
    }
}

/// Where the recordings are.
pub fn recorded_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/recorded")
}

/// The text field `name` of `v`.
fn text(v: &Value, name: &str) -> String {
    v[name]
        .as_str()
        .unwrap_or_else(|| panic!("{name}: not text in {v}"))
        .to_string()
}

/// A list of pairs of text, `[["k", "v"], ...]`, in its order.
fn pairs(v: &Value, what: &str) -> Vec<(String, String)> {
    v.as_array()
        .unwrap_or_else(|| panic!("{what}: not a list"))
        .iter()
        .map(|p| match p.as_array().map(Vec::as_slice) {
            Some([k, v]) => match (k.as_str(), v.as_str()) {
                (Some(k), Some(v)) => (k.to_string(), v.to_string()),
                _ => panic!("{what}: {p} is not a pair of text"),
            },
            _ => panic!("{what}: {p} is not a pair"),
        })
        .collect()
}

/// The exchanges of `tests/replay/exchanges.json`, in order.
pub fn exchanges() -> Vec<Exchange> {
    let at = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/replay/exchanges.json");
    let all: Value = serde_json::from_str(
        &std::fs::read_to_string(&at).unwrap_or_else(|e| panic!("{}: {e}", at.display())),
    )
    .unwrap_or_else(|e| panic!("{}: {e}", at.display()));
    all["exchanges"]
        .as_array()
        .expect("an exchanges list")
        .iter()
        .map(|x| {
            let out = &x["outbound"];
            let sent = &x["sent"];
            Exchange {
                owner: text(&x["instance"], "owner"),
                repo: text(&x["instance"], "repo"),
                operation: text(x, "operation"),
                arguments: pairs(&x["arguments"], "arguments"),
                query: pairs(&x["query"], "query"),
                outbound: Want {
                    origin: text(out, "origin"),
                    method: text(out, "method"),
                    path: text(out, "path"),
                    args: pairs(&out["args"], "outbound.args"),
                    query: pairs(&out["query"], "outbound.query"),
                },
                sent_path: text(sent, "path"),
                sent_query: text(sent, "query"),
                recording: text(x, "recording"),
                form: match text(x, "form").as_str() {
                    "body" => Form::Body,
                    "http" => Form::Http,
                    other => panic!("{other}: no such form"),
                },
            }
        })
        .collect()
}

/// The name a whole recording was taken under: the request's path and
/// query, without the leading slash, each byte that is not an ASCII
/// letter or digit an underscore.
pub fn key(path: &str, query: &str) -> String {
    let whole = if query.is_empty() {
        path.trim_start_matches('/').to_string()
    } else {
        format!("{}?{query}", path.trim_start_matches('/'))
    };
    whole
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
        .collect()
}

/// The answer a recording holds, read straight from its file.
pub fn answer_of(recording: &str, form: Form) -> Answer {
    let at = recorded_root().join(recording);
    let bytes = std::fs::read(&at).unwrap_or_else(|e| panic!("{}: {e}", at.display()));
    match form {
        Form::Body => Answer {
            status: 200,
            headers: Vec::new(),
            body: bytes,
        },
        Form::Http => {
            let split = bytes
                .windows(4)
                .position(|w| w == b"\r\n\r\n")
                .unwrap_or_else(|| panic!("{recording}: no blank line after the headers"));
            let head = std::str::from_utf8(&bytes[..split])
                .unwrap_or_else(|e| panic!("{recording}: the head is not text: {e}"));
            let mut lines = head.split("\r\n");
            let status = lines
                .next()
                .and_then(|l| l.split_whitespace().nth(1))
                .and_then(|s| s.parse().ok())
                .unwrap_or_else(|| panic!("{recording}: no status line"));
            let headers = lines
                .map(|l| {
                    let (name, value) = l
                        .split_once(':')
                        .unwrap_or_else(|| panic!("{recording}: {l:?} is not a header"));
                    (name.trim().to_ascii_lowercase(), value.trim().to_string())
                })
                .collect();
            Answer {
                status,
                headers,
                body: bytes[split + 4..].to_vec(),
            }
        }
    }
}

/// A value the fake fills in as it is: the recordings' requests hold no
/// byte that needs encoding, and a value that would is not one of them.
fn plain(value: &str, what: &str) -> String {
    assert!(
        !value.is_empty()
            && value
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"-._~".contains(&b)),
        "{what} = {value:?}: a value the recordings never sent"
    );
    value.to_string()
}

/// What identifies a request to the recordings: the origin id, the
/// method, the filled path, the joined query and the body.
type Asked = (String, String, String, String, Option<Vec<u8>>);

/// The fake host of one instance: its owner and repo, each known request
/// and the recording that answers it, and the recordings asked so far.
pub struct Recorded {
    owner: String,
    repo: String,
    known: BTreeMap<Asked, (String, Form)>,
    asked: Vec<String>,
}

impl Recorded {
    /// The host of `owner`/`repo`, knowing the exchanges of that instance
    /// among `exchanges` and nothing else.
    pub fn new(owner: &str, repo: &str, exchanges: &[Exchange]) -> Recorded {
        let mut known = BTreeMap::new();
        for x in exchanges
            .iter()
            .filter(|x| x.owner == owner && x.repo == repo)
        {
            let ask = (
                x.outbound.origin.clone(),
                x.outbound.method.clone(),
                x.sent_path.clone(),
                x.sent_query.clone(),
                None,
            );
            if let Some((other, _)) = known.insert(ask, (x.recording.clone(), x.form)) {
                panic!("{} and {other} answer the same request", x.recording);
            }
        }
        Recorded {
            owner: owner.to_string(),
            repo: repo.to_string(),
            known,
            asked: Vec::new(),
        }
    }

    /// The owner this host fills in.
    pub fn owner(&self) -> &str {
        &self.owner
    }

    /// The repo this host fills in.
    pub fn repo(&self) -> &str {
        &self.repo
    }

    /// The request the host sends for `request`: the template with each
    /// variable filled, `owner` and `repo` from the instance and the rest
    /// from the call's values, and the query pairs joined in order. A
    /// variable no one fills, or a value the template does not hold,
    /// fails the test.
    pub fn sent(&self, request: &Outbound) -> (String, String) {
        let mut used = 0;
        let path = request
            .path
            .split('/')
            .map(|part| {
                let Some(name) = part.strip_prefix('{').and_then(|p| p.strip_suffix('}')) else {
                    return part.to_string();
                };
                match name {
                    "owner" => self.owner.clone(),
                    "repo" => self.repo.clone(),
                    _ => {
                        let (_, value) = request
                            .args
                            .iter()
                            .find(|(k, _)| k == name)
                            .unwrap_or_else(|| {
                                panic!("{{{name}}} of {} is not filled", request.path)
                            });
                        used += 1;
                        plain(value, name)
                    }
                }
            })
            .collect::<Vec<_>>()
            .join("/");
        assert_eq!(
            used,
            request.args.len(),
            "{}: a value fills no variable of the template",
            request.path
        );
        let query = request
            .query
            .iter()
            .map(|(k, v)| format!("{}={}", plain(k, "a query key"), plain(v, k)))
            .collect::<Vec<_>>()
            .join("&");
        (path, query)
    }

    /// The recordings no request has asked for yet, in order.
    pub fn unasked(&self) -> Vec<String> {
        self.known
            .values()
            .map(|(r, _)| r.clone())
            .filter(|r| !self.asked.contains(r))
            .collect()
    }
}

impl Transport for Recorded {
    /// The recorded answer of `request`; a request no recording holds
    /// fails the test.
    fn request(&mut self, request: &Outbound) -> Result<Answer, Error> {
        let (path, query) = self.sent(request);
        let ask = (
            request.origin.clone(),
            request.method.clone(),
            path,
            query,
            request.body.clone(),
        );
        let Some((recording, form)) = self.known.get(&ask).cloned() else {
            let (origin, method, path, query, _) = ask;
            let query = if query.is_empty() {
                String::new()
            } else {
                format!("?{query}")
            };
            panic!("no recording of {method} {origin} {path}{query}");
        };
        self.asked.push(recording.clone());
        Ok(answer_of(&recording, form))
    }
}
