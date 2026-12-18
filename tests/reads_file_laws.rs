//! The laws of the file read (`src/reads_file.rs`): the contents of
//! one file at one revision, the contents read by path with the
//! revision whole under `ref`, then the blob by the sha the first
//! answer named. Each law drives the reader over a fake `Ask` keyed by
//! operation name, which answers from its queue of recorded answers
//! and keeps what it was asked; the answers are composed here in
//! GitHub's contents and blob shapes. The world's records answer
//! `Debug` and not `PartialEq`, so the bytes are compared whole and
//! the asks by their operation, arguments and query.

use std::collections::{BTreeMap, VecDeque};

use github_adapter::bindings::exports::tehas::adapter::site as wit;
use github_adapter::reads_file::{self, BLOB, CONTENTS};
use github_adapter::reads_rest::issue::{Answered, Ask};
use github_adapter::routes::{self, Call};
use serde_json::json;
use tehas_ports::{Outcome, Refusal, Unread};

/// The operations asked, with the arguments and query of each call.
type Asked = (String, Vec<(String, String)>, Vec<(String, String)>);

/// The fake transport keyed by operation name: each operation answers
/// from its own queue in turn, the last answer again past it, and an
/// operation with no queue is the host's refusal of a route it does not
/// hold.
#[derive(Default)]
struct Fake {
    answers: BTreeMap<String, VecDeque<Result<Answered, Outcome>>>,
    asked: Vec<Asked>,
}

impl Fake {
    /// The fake with `operation` answering `body`, status 2xx, no header.
    fn with(mut self, operation: &str, body: Vec<u8>) -> Self {
        self.answer(operation, Ok(answered(Vec::new(), body)));
        self
    }

    /// The fake with `operation` answering `answer`.
    fn answer(&mut self, operation: &str, answer: Result<Answered, Outcome>) {
        self.answers
            .entry(operation.to_string())
            .or_default()
            .push_back(answer);
    }

    /// The operations asked, in order.
    fn operations(&self) -> Vec<&str> {
        self.asked.iter().map(|(op, _, _)| op.as_str()).collect()
    }

    /// The arguments of the ask `at`.
    fn arguments(&self, at: usize) -> Vec<(String, String)> {
        self.asked
            .get(at)
            .map(|(_, arguments, _)| arguments.clone())
            .unwrap_or_default()
    }

    /// The query pairs of the ask `at`.
    fn query(&self, at: usize) -> Vec<(String, String)> {
        self.asked
            .get(at)
            .map(|(_, _, query)| query.clone())
            .unwrap_or_default()
    }
}

/// A 2xx answer of these headers and this body.
fn answered(headers: Vec<(String, String)>, body: Vec<u8>) -> Answered {
    Answered { headers, body }
}

/// An answer of the fake: owned, so a queue can give its last again.
fn again(answer: &Result<Answered, Outcome>) -> Result<Answered, Outcome> {
    match answer {
        Ok(a) => Ok(answered(a.headers.clone(), a.body.clone())),
        Err(o) => Err(o.clone()),
    }
}

impl Ask for Fake {
    fn ask(&mut self, operation: &str, call: Call) -> Result<Answered, Outcome> {
        self.asked.push((
            operation.to_string(),
            call.arguments.clone(),
            call.query.clone(),
        ));
        assert!(
            call.variables.is_empty(),
            "{operation}: a variable of the call's own"
        );
        assert!(call.body.is_none(), "{operation}: a read sends no body");
        let Some(queue) = self.answers.get_mut(operation) else {
            return Err(Outcome::Refused(tehas_ports::Refusal::Invalid));
        };
        match queue.len() {
            0 => Err(Outcome::Refused(tehas_ports::Refusal::Invalid)),
            1 => again(&queue[0]),
            _ => queue
                .pop_front()
                .unwrap_or(Err(Outcome::Refused(tehas_ports::Refusal::Invalid))),
        }
    }
}

/// The commit these laws ask at: forty lowercase hex bytes, the shape
/// the table's own `sha` rule names.
const AT: &str = "3f2a9c1e3f2a9c1e3f2a9c1e3f2a9c1e3f2a9c1e";
/// Another whole sha, for the blob that answers of no such moment.
const OTHER: &str = "9e1c2a3f9e1c2a3f9e1c2a3f9e1c2a3f9e1c2a3f";
/// The path the laws ask, and its bytes as the answers carry them.
const PATH: &str = "docs/notes.md";
const BYTES: &[u8] = b"hi";
/// `BYTES` in base64, and the size the answers give for them.
const INLINE: &str = "aGk=";
const SIZE: u64 = 2;
/// The limit every law asks within, save the one that does not.
const LIMIT: &str = "1048576";

/// The revision these laws ask: a branch's head, the whole qualified
/// ref the contents read carries under `ref`.
fn head() -> wit::Rev {
    wit::Rev::Branch("main".to_string())
}

/// The whole qualified ref of the branch `head` names.
fn head_ref() -> String {
    "refs/heads/main".to_string()
}

/// The contents answer of a file: its kind, size, sha and the inline
/// bytes where `inline` names them (`encoding` is then `base64`).
fn contents(kind: &str, size: u64, sha: &str, inline: Option<&str>) -> Vec<u8> {
    let mut v = json!({"type": kind, "size": size, "sha": sha});
    if let Some(content) = inline {
        v["encoding"] = json!("base64");
        v["content"] = json!(content);
    }
    v.to_string().into_bytes()
}

/// The blob answer: its own sha, and the bytes where `inline` names
/// them under the base64 encoding; a named `encoding` alone says the
/// answer is not base64, and no content at all says it carries none.
fn blob(sha: &str, encoding: Option<&str>, content: Option<&str>) -> Vec<u8> {
    let mut v = json!({"sha": sha, "size": SIZE});
    if let Some(encoding) = encoding {
        v["encoding"] = json!(encoding);
    }
    if let Some(content) = content {
        v["content"] = json!(content);
    }
    v.to_string().into_bytes()
}

/// One law's read of `PATH` at the branch's head.
fn read(host: &mut Fake, limit: &str) -> Result<Vec<u8>, Outcome> {
    reads_file::file(host, PATH, &head(), limit)
}

/// A file answers its inline base64 bytes, decoded straight and held to
/// the size the answer gives: the one contents ask, the path its only
/// argument and the revision whole under the route's `ref` key.
#[test]
fn the_file_kind_answers_its_inline_bytes() {
    let mut host = Fake::default().with(CONTENTS, contents("file", SIZE, AT, Some(INLINE)));
    let got = read(&mut host, LIMIT).expect("the inline answer decodes straight");
    assert_eq!(got, BYTES, "the decoded bytes, no more and no less");
    assert_eq!(host.operations(), vec![CONTENTS], "no blob is asked");
    assert_eq!(
        host.arguments(0),
        vec![("path".to_string(), PATH.to_string())]
    );
    assert_eq!(
        host.query(0),
        vec![("ref".to_string(), head_ref())],
        "the revision whole, so a branch and a tag of one name never answer alike"
    );
}

/// A folder's list is no file at that path: `NotFound` from the one
/// contents read, no blob asked of the site's list.
#[test]
fn a_folders_list_is_not_found() {
    let mut host = Fake::default().with(CONTENTS, json!([]).to_string().into_bytes());
    assert_eq!(read(&mut host, LIMIT).err(), Some(Outcome::NotFound));
    assert_eq!(
        host.operations(),
        vec![CONTENTS],
        "one ask when one suffices"
    );
}

/// A symlink form is no file at that path: `NotFound`, one ask.
#[test]
fn a_symlink_form_is_not_found() {
    let mut host = Fake::default().with(CONTENTS, contents("symlink", 0, AT, None));
    assert_eq!(read(&mut host, LIMIT).err(), Some(Outcome::NotFound));
    assert_eq!(host.operations(), vec![CONTENTS]);
}

/// A submodule is no file at that path: `NotFound`, one ask.
#[test]
fn a_submodule_is_not_found() {
    let mut host = Fake::default().with(CONTENTS, contents("submodule", 0, AT, None));
    assert_eq!(read(&mut host, LIMIT).err(), Some(Outcome::NotFound));
    assert_eq!(host.operations(), vec![CONTENTS]);
}

/// Past the caller's limit is `Unread(TooLarge)` with no second read
/// taken: the size the contents answer gives says it alone, and the
/// blob the answer would have sent to is never asked.
#[test]
fn a_file_past_the_limit_is_too_large_with_no_second_read() {
    let mut host = Fake::default()
        .with(CONTENTS, contents("file", 3, AT, None))
        .with(BLOB, blob(AT, Some("base64"), Some("YWJj")));
    assert_eq!(
        read(&mut host, "2").err(),
        Some(Outcome::Unread(Unread::TooLarge)),
        "three bytes within a limit of two"
    );
    assert_eq!(
        host.operations(),
        vec![CONTENTS],
        "the first answer's own size says the limit; no blob is asked"
    );
    let mut held = Fake::default()
        .with(CONTENTS, contents("file", 3, AT, None))
        .with(BLOB, blob(AT, Some("base64"), Some("YWJj")));
    let exact = reads_file::file(&mut held, PATH, &head(), "3")
        .expect("the limit held, for a byte it fits");
    assert_eq!(exact, b"abc", "the same file within its own size");
    assert_eq!(held.operations(), vec![CONTENTS, BLOB]);
}

/// Past what the answer gives inline the blob is asked by the sha the
/// first answer named, so both reads are of one moment: two asks, the
/// contents of the path at the revision and the blob by that sha, the
/// bytes decoded and held to the first answer's size.
#[test]
fn the_blob_follow_reads_by_the_named_sha() {
    let mut host = Fake::default()
        .with(CONTENTS, contents("file", SIZE, AT, None))
        .with(BLOB, blob(AT, Some("base64"), Some(INLINE)));
    let got = read(&mut host, LIMIT).expect("the blob answers the bytes");
    assert_eq!(got, BYTES);
    assert_eq!(host.operations(), vec![CONTENTS, BLOB]);
    assert_eq!(
        host.arguments(1),
        vec![("sha".to_string(), AT.to_string())],
        "the blob is asked by the sha the first answer named"
    );
    assert!(host.query(1).is_empty(), "the blob route lists no key");
}

/// A blob of another sha than the one named answers no file of this
/// moment: `Unread(Inconsistent)`, both reads taken, no bytes.
#[test]
fn a_blob_of_another_sha_is_inconsistent() {
    let mut host = Fake::default()
        .with(CONTENTS, contents("file", SIZE, AT, None))
        .with(BLOB, blob(OTHER, Some("base64"), Some(INLINE)));
    assert_eq!(
        read(&mut host, LIMIT).err(),
        Some(Outcome::Unread(Unread::Inconsistent))
    );
    assert_eq!(host.operations(), vec![CONTENTS, BLOB]);
}

/// A blob that is not base64 is refused malformed: the answer names an
/// encoding of none, and no bytes of it answer.
#[test]
fn a_blob_that_is_not_base64_is_refused_malformed() {
    let mut host = Fake::default()
        .with(CONTENTS, contents("file", SIZE, AT, None))
        .with(BLOB, blob(AT, Some("none"), Some(INLINE)));
    assert_eq!(
        read(&mut host, LIMIT).err(),
        Some(Outcome::Unread(Unread::Malformed))
    );
    assert_eq!(host.operations(), vec![CONTENTS, BLOB]);
}

/// A blob that carries no content is refused malformed: an encoding of
/// base64 with no bytes beside it says no file.
#[test]
fn a_blob_without_content_is_refused_malformed() {
    let mut host = Fake::default()
        .with(CONTENTS, contents("file", SIZE, AT, None))
        .with(BLOB, blob(AT, Some("base64"), None));
    assert_eq!(
        read(&mut host, LIMIT).err(),
        Some(Outcome::Unread(Unread::Malformed))
    );
    assert_eq!(host.operations(), vec![CONTENTS, BLOB]);
}

/// A blob answer of no size field is whole: the blob read holds its
/// bytes to the size the contents answer gave, so its own size names
/// nothing this read reads and its absence is no refusal. Seen red
/// first, where the shared object read refused a size of none for both
/// reads alike.
#[test]
fn the_blob_answer_of_no_size_is_whole() {
    let mut host = Fake::default()
        .with(CONTENTS, contents("file", SIZE, AT, None))
        .with(
            BLOB,
            json!({"sha": AT, "encoding": "base64", "content": INLINE})
                .to_string()
                .into_bytes(),
        );
    let got = read(&mut host, LIMIT).expect("the sizeless blob answers its bytes");
    assert_eq!(got, BYTES, "held to the size the first answer gave");
    assert_eq!(host.operations(), vec![CONTENTS, BLOB]);
}

/// A size the blob answer gives is read as the shape it is and used
/// for nothing: neither a word of a number nor a number of another
/// count turns the answer away, for the bytes are held to the size the
/// contents answer gave alone.
#[test]
fn the_size_a_blob_answers_with_is_used_for_nothing() {
    for size in [json!(SIZE + 40), json!("two")] {
        let mut host = Fake::default()
            .with(CONTENTS, contents("file", SIZE, AT, None))
            .with(
                BLOB,
                json!({"sha": AT, "size": size, "encoding": "base64", "content": INLINE})
                    .to_string()
                    .into_bytes(),
            );
        let got = read(&mut host, LIMIT)
            .unwrap_or_else(|outcome| panic!("{size}: the blob answer reads, {outcome:?}"));
        assert_eq!(got, BYTES, "{size}: the first answer's size holds");
    }
}

/// A contents answer of no size is refused malformed: that read holds
/// its bytes by the size it names, so an answer of none is a field it
/// holds that does not read, and no blob is asked in its place.
#[test]
fn the_contents_answer_of_no_size_is_refused_malformed() {
    let mut host = Fake::default().with(
        CONTENTS,
        json!({"type": "file", "sha": AT}).to_string().into_bytes(),
    );
    assert_eq!(
        read(&mut host, LIMIT).err(),
        Some(Outcome::Unread(Unread::Malformed))
    );
    assert_eq!(
        host.operations(),
        vec![CONTENTS],
        "no blob is asked of an answer that does not read"
    );
}

/// A percent sign in the path crosses to the request exactly as the
/// caller gave it, and the refusal of it is the host's alone. The
/// reader holds the path of its own words (no `..` segment, no leading
/// slash, no query mark, no fragment mark) and a percent is none of
/// them, so the encoded dot dot segment travels whole to the request.
/// The factory's own host refuses it there, in `segment_of` of
/// `console/adapter-api/src/http/rules.rs`: a value that holds a slash
/// or a percent, as `.`, `..` and a control character. A file path goes
/// through the same rule part by part, so an encoded dot dot never
/// stands on the wire. For a person it follows that a file whose name
/// holds a percent sign cannot be read through the host today. This
/// law pins our half, the untouched crossing: a core that decoded the
/// value itself would hand the host a plain dot dot.
#[test]
fn a_percent_sign_crosses_untouched_for_the_host_to_refuse() {
    const TRICKY: &str = "docs/%2e%2e/secrets.md";
    let mut host = Fake::default().with(CONTENTS, contents("file", SIZE, AT, Some(INLINE)));
    let got = reads_file::file(&mut host, TRICKY, &head(), LIMIT)
        .expect("the reader holds the path, and a percent is none of its refusals");
    assert_eq!(got, BYTES);
    assert_eq!(host.operations(), vec![CONTENTS]);
    assert_eq!(
        host.arguments(0),
        vec![("path".to_string(), TRICKY.to_string())],
        "the path crosses as the caller gave it, percents and all"
    );

    let mapping = routes::load(include_str!("../src/routes.json")).expect("the committed mapping");
    let outbound = routes::request(
        &mapping,
        CONTENTS,
        &Call {
            arguments: vec![("path".to_string(), TRICKY.to_string())],
            query: vec![("ref".to_string(), head_ref())],
            variables: Vec::new(),
            body: None,
            trigger: None,
        },
    )
    .expect("the contents call builds its request");
    assert_eq!(
        outbound.args,
        vec![("path".to_string(), TRICKY.to_string())],
        "the request carries the value as it came, for the host to refuse"
    );
    assert!(
        !outbound.args.iter().any(|(_, v)| v.contains("%25")),
        "the core escaped the percent, and the host would take it"
    );
}

/// Bytes outside the alphabet are no answer: `Unread(Malformed)` from
/// the one contents read, no blob asked in their place.
#[test]
fn undecodable_inline_bytes_are_refused_malformed() {
    let mut host = Fake::default().with(CONTENTS, contents("file", SIZE, AT, Some("aGk!")));
    assert_eq!(
        read(&mut host, LIMIT).err(),
        Some(Outcome::Unread(Unread::Malformed))
    );
    assert_eq!(host.operations(), vec![CONTENTS]);
}

/// Bytes of another length than the size the answer gives are no
/// answer either: the size is held, the ports' `Unread(Malformed)`.
#[test]
fn inline_bytes_of_another_size_are_refused_malformed() {
    let mut host = Fake::default().with(CONTENTS, contents("file", 3, AT, Some(INLINE)));
    assert_eq!(
        read(&mut host, LIMIT).err(),
        Some(Outcome::Unread(Unread::Malformed))
    );
    assert_eq!(host.operations(), vec![CONTENTS]);
}

/// A contents body that is no answer — no JSON at all — is
/// `Unread(Malformed)`, never a value made up here.
#[test]
fn a_body_that_does_not_decode_is_refused_malformed() {
    let mut host = Fake::default().with(CONTENTS, b"not json".to_vec());
    assert_eq!(
        read(&mut host, LIMIT).err(),
        Some(Outcome::Unread(Unread::Malformed))
    );
    assert_eq!(host.operations(), vec![CONTENTS]);
}

/// A sha the table cannot name is no blob to ask: the read refuses it
/// malformed before the second read, and no blob is asked of it.
#[test]
fn a_sha_the_table_cannot_name_asks_no_blob() {
    let mut host = Fake::default().with(CONTENTS, contents("file", SIZE, "nope", None));
    host.answer(
        BLOB,
        Ok(answered(
            Vec::new(),
            blob("nope", Some("base64"), Some(INLINE)),
        )),
    );
    assert_eq!(
        read(&mut host, LIMIT).err(),
        Some(Outcome::Unread(Unread::Malformed))
    );
    assert_eq!(
        host.operations(),
        vec![CONTENTS],
        "the named sha is held to the table's rule before the second read"
    );
}

/// A path the manager's law names is refused before any call: no `..`
/// segment, no leading slash, no query mark and no fragment mark, and
/// none of them reaches the site.
#[test]
fn a_path_of_the_managers_law_is_refused_before_any_call() {
    for path in [
        "",
        "../secrets",
        "docs/../secrets",
        "/etc/passwd",
        "docs/notes.md?ref=other",
        "docs/notes.md#head",
    ] {
        let mut host = Fake::default().with(CONTENTS, contents("file", SIZE, AT, Some(INLINE)));
        assert_eq!(
            reads_file::file(&mut host, path, &head(), LIMIT).err(),
            Some(Outcome::Refused(Refusal::Invalid)),
            "{path:?}"
        );
        assert!(host.asked.is_empty(), "{path:?}: a request was made");
    }
}

/// A revision the table cannot name is refused before any call: a
/// commit of no sha shape, and a branch name no ref word of the table's
/// rules gives.
#[test]
fn a_revision_the_table_cannot_name_is_refused_before_any_call() {
    let commits = ["", "abc", "3F2A9C1E3F2A9C1E3F2A9C1E3F2A9C1E3F2A9C1E"];
    for commit in commits {
        let mut host = Fake::default().with(CONTENTS, contents("file", SIZE, AT, Some(INLINE)));
        assert_eq!(
            reads_file::file(
                &mut host,
                PATH,
                &wit::Rev::Commit(commit.to_string()),
                LIMIT
            )
            .err(),
            Some(Outcome::Refused(Refusal::Invalid)),
            "commit {commit:?}"
        );
        assert!(
            host.asked.is_empty(),
            "commit {commit:?}: a request was made"
        );
    }
    for name in ["bad~name", "bad name", ""] {
        let mut host = Fake::default().with(CONTENTS, contents("file", SIZE, AT, Some(INLINE)));
        assert_eq!(
            reads_file::file(&mut host, PATH, &wit::Rev::Branch(name.to_string()), LIMIT).err(),
            Some(Outcome::Refused(Refusal::Invalid)),
            "branch {name:?}"
        );
        assert!(host.asked.is_empty(), "branch {name:?}: a request was made");
    }
    let mut host = Fake::default().with(CONTENTS, contents("file", SIZE, AT, Some(INLINE)));
    assert_eq!(
        reads_file::file(
            &mut host,
            PATH,
            &wit::Rev::Tag("bad~tag".to_string()),
            LIMIT
        )
        .err(),
        Some(Outcome::Refused(Refusal::Invalid)),
        "the tag's whole ref is held too"
    );
    assert!(host.asked.is_empty());
}

/// A limit that is no size is refused before any call: no decimal, too
/// many digits, or none at all.
#[test]
fn a_limit_that_is_no_size_is_refused_before_any_call() {
    for limit in ["", "abc", "10 24", "12345678901234567890"] {
        let mut host = Fake::default().with(CONTENTS, contents("file", SIZE, AT, Some(INLINE)));
        assert_eq!(
            reads_file::file(&mut host, PATH, &head(), limit).err(),
            Some(Outcome::Refused(Refusal::Invalid)),
            "{limit:?}"
        );
        assert!(host.asked.is_empty(), "{limit:?}: a request was made");
    }
}

/// A commit answers whole: its id alone under `ref`, no prefix and no
/// question beside it, and the bytes of that one moment.
#[test]
fn a_commit_answers_at_its_own_id() {
    let mut host = Fake::default().with(CONTENTS, contents("file", SIZE, AT, Some(INLINE)));
    let got = reads_file::file(&mut host, PATH, &wit::Rev::Commit(AT.to_string()), LIMIT)
        .expect("the file at the commit");
    assert_eq!(got, BYTES);
    assert_eq!(host.operations(), vec![CONTENTS]);
    assert_eq!(
        host.query(0),
        vec![("ref".to_string(), AT.to_string())],
        "the whole id, as the table's sha rule names it"
    );
}

/// A tag answers whole under its own prefix, beside the branch's.
#[test]
fn a_tag_answers_under_its_whole_prefix() {
    let mut host = Fake::default().with(CONTENTS, contents("file", SIZE, AT, Some(INLINE)));
    let got = reads_file::file(&mut host, PATH, &wit::Rev::Tag("v2.0.0".to_string()), LIMIT)
        .expect("the file at the tag");
    assert_eq!(got, BYTES);
    assert_eq!(
        host.query(0),
        vec![("ref".to_string(), "refs/tags/v2.0.0".to_string())],
        "a branch and a tag of one name never answer alike"
    );
}

/// White space between the inline bytes says nothing: the answer GitHub
/// wraps at its own width still decodes, and the bytes keep their own
/// spaces.
#[test]
fn white_space_between_the_inline_bytes_says_nothing() {
    let wrapped = format!("{} {}", INLINE[..2].to_string() + "k", &INLINE[3..]);
    let mut host = Fake::default().with(CONTENTS, contents("file", SIZE, AT, Some(&wrapped)));
    let got = read(&mut host, LIMIT).expect("the wrapped answer decodes");
    assert_eq!(got, BYTES);
}

/// The read takes the answer of the site's own words: a contents answer
/// with a field of a kind it does not give says none, and the file
/// still answers where the rest reads whole.
#[test]
fn a_missing_kind_is_no_file() {
    let body = json!({"size": SIZE, "sha": AT}).to_string().into_bytes();
    let mut host = Fake::default().with(CONTENTS, body);
    assert_eq!(read(&mut host, LIMIT).err(), Some(Outcome::NotFound));
    assert_eq!(host.operations(), vec![CONTENTS]);
}
