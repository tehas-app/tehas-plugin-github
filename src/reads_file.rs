//! The file read (10.2, the `file` read): the contents of one file at
//! one revision, over GitHub's rest API, as the industry port reads it
//! (`port/code_host.rs`, `file_of`): the contents read by path at the
//! revision, `ref` naming it whole so a branch and a tag of one name
//! are never mistaken for each other; only a file kind answers, a
//! folder's list, a symlink form or a submodule answer `NotFound`; a
//! size past the caller's limit refuses `Unread(TooLarge)` with no
//! second read taken; an inline base64 answer decodes straight, its
//! bytes held to the size the answer gives; otherwise the blob is asked
//! by the sha the first answer named, so both reads are of one moment,
//! and the blob's own sha must equal that sha or the answer is
//! `Unread(Inconsistent)`; a blob that is not base64 or carries no
//! content is `Unread(Malformed)`, as is a body that does not decode —
//! never a value made up here.
//!
//! Before any request: the path of no `..` segment, no leading slash,
//! no query mark and no fragment mark, and of the route's own text
//! bound; the revision a commit of the table's `sha` rule or a branch
//! or a tag whose whole qualified ref keeps the table's `ref` rule; the
//! limit a decimal size. One of them otherwise is the ports'
//! `Refused(Invalid)` with nothing asked, and every input is named by
//! the call that carries it. Like the other readers this module builds
//! no request and makes no effect: each read names its operation and
//! hands its call to an [`Ask`], and the parity reference is the
//! industry's `file_of`, `url_path`, `ref_of` and `decoded`, each cited
//! where its rule is kept.

use serde_json::Value;

use tehas_ports::{Outcome, Refusal, Unread};

use crate::bindings::exports::tehas::adapter::site as wit_site;
use crate::reads_rest::issue::Ask;
use crate::routes::{self, Call};

/// The contents read by path, the `ref` key naming the revision.
pub const CONTENTS: &str = "contents.get";

/// The git blob read by sha, the follow of the pair.
pub const BLOB: &str = "git.blob.get";

/// The ports' `Unread(Malformed)`, spelled once for the arms.
fn malformed() -> Outcome {
    Outcome::Unread(Unread::Malformed)
}

/// The ports' `Refused(Invalid)`, spelled once for the refusals before
/// any request.
fn invalid() -> Outcome {
    Outcome::Refused(Refusal::Invalid)
}

/// What the contents read holds of a file, and what the blob read
/// holds beside it: the kind the contents answer gives, the size the
/// contents answer gives and which holds the bytes of both reads, the
/// sha that names the blob, and the encoding and bytes where the
/// answer carries them inline (GitHub gives none past a megabyte, and
/// a blob of another shape says none). The size reads only where the
/// read holds by it: the blob answer carries one in practice and the
/// blob read gives it no use, so its absence is no refusal there.
struct Found {
    kind: Option<String>,
    size: Option<u64>,
    sha: String,
    encoding: Option<String>,
    content: Option<String>,
}

/// The file read, as the industry reads it (`file_of`): the contents of
/// `path` at `at`, within `limit` bytes. The rules of the port live
/// here at the plugin's seams: only a file kind answers; past the
/// limit is `Unread(TooLarge)` with no second read taken; an inline
/// base64 answer decodes straight, its bytes held to the answer's own
/// size; otherwise the blob is asked by the sha the first answer named
/// and its own sha must equal it, or the answer is
/// `Unread(Inconsistent)`; a blob that is not base64 or carries no
/// content is `Unread(Malformed)`, as is a body that does not decode.
/// Every input is held before any request, the ports'
/// `Refused(Invalid)`.
pub fn file<A: Ask>(
    host: &mut A,
    path: &str,
    at: &wit_site::Rev,
    limit: &str,
) -> Result<Vec<u8>, Outcome> {
    let (rev, size_max) = asked(path, at, limit)?;
    let answer = host.ask(CONTENTS, contents_call(path, &rev))?;
    let file = contents_file(&answer.body)?;
    // The size the contents answer gives holds the bytes of both reads;
    // that read has already refused an answer of none, so the whole of
    // it is here and the blob answer's own size goes unused.
    let size = file.size.ok_or_else(malformed)?;
    if size > size_max {
        return Err(Outcome::Unread(Unread::TooLarge));
    }
    if let (Some("base64"), Some(content)) = (file.encoding.as_deref(), file.content.as_deref()) {
        return decoded(content, size);
    }
    // The sha the second read asks by must be a sha the table can
    // name: an answer naming none is a field that does not read, and
    // no blob of it is asked.
    routes::check_value("sha", &file.sha).map_err(|_| malformed())?;
    let answer = host.ask(BLOB, blob_call(&file.sha))?;
    let blob = blob_of(&answer.body)?;
    if blob.sha != file.sha {
        return Err(Outcome::Unread(Unread::Inconsistent));
    }
    match (blob.encoding.as_deref(), blob.content.as_deref()) {
        (Some("base64"), Some(content)) => decoded(content, size),
        _ => Err(malformed()),
    }
}

/// The inputs, held before any request: the path the manager's law
/// names, the revision whole, and the limit a size. The ref word the
/// contents read carries is given back beside the limit.
fn asked(path: &str, at: &wit_site::Rev, limit: &str) -> Result<(String, u64), Outcome> {
    asked_path(path)?;
    let rev = ref_word(at)?;
    routes::check_value("ref", &rev).map_err(|_| invalid())?;
    Ok((rev, asked_limit(limit)?))
}

/// A path of the product, as the world gives it: relative, of no
/// `..` segment, no leading slash, no query mark and no fragment mark,
/// within the route's own text bound and of no control byte — the
/// manager's law on the unit issue, the ports' `Refused(Invalid)`
/// before any call.
fn asked_path(path: &str) -> Result<(), Outcome> {
    let held = !path.is_empty()
        && routes::check_value("text(1024)", path).is_ok()
        && !path.starts_with('/')
        && !path.contains(['?', '#'])
        && !path.split('/').any(|part| part == "..");
    if held {
        Ok(())
    } else {
        Err(invalid())
    }
}

/// A revision as GitHub's `ref` names it, whole, so a branch and a tag
/// of one name are never mistaken for each other (`ref_of`): a commit
/// its own id, held to the table's `sha` rule; a branch and a tag under
/// their whole prefixes. The word's own shape is held by the caller,
/// against the table's `ref` rule the route lists for the key.
fn ref_word(at: &wit_site::Rev) -> Result<String, Outcome> {
    match at {
        wit_site::Rev::Commit(sha) => {
            routes::check_value("sha", sha).map_err(|_| invalid())?;
            Ok(sha.clone())
        }
        wit_site::Rev::Branch(name) => Ok(format!("{}{name}", crate::reads_graphql::HEADS)),
        wit_site::Rev::Tag(name) => Ok(format!("{}{name}", crate::reads_graphql::TAGS)),
    }
}

/// The caller's limit as a size: a decimal of at most nineteen digits,
/// the bytes the read may answer within.
fn asked_limit(limit: &str) -> Result<u64, Outcome> {
    if limit.is_empty()
        || limit.len() > 19
        || !limit.bytes().all(|b| b.is_ascii_digit())
        || limit.parse::<u64>().is_err()
    {
        return Err(invalid());
    }
    limit.parse::<u64>().map_err(|_| invalid())
}

/// The words of the contents call: the path, the route's one template
/// variable, and the revision under the route's listed `ref` key.
fn contents_call(path: &str, rev: &str) -> Call {
    Call {
        arguments: vec![("path".to_string(), path.to_string())],
        query: vec![("ref".to_string(), rev.to_string())],
        variables: Vec::new(),
        body: None,
        trigger: None,
    }
}

/// The words of the blob call: the sha the contents answer named, the
/// route's one template variable.
fn blob_call(sha: &str) -> Call {
    Call {
        arguments: vec![("sha".to_string(), sha.to_string())],
        query: Vec::new(),
        variables: Vec::new(),
        body: None,
        trigger: None,
    }
}

/// The contents answer of one path, as the industry's untagged
/// `Contents` reads it: a folder's list, a symlink form or a submodule
/// is no file at that path and answers `NotFound`, a file's object
/// reads its kind, size, sha and the inline bytes where the answer
/// carries them, and a body that is no object or array, or an answer
/// of a field the read holds that does not read, is
/// `Unread(Malformed)`.
fn contents_file(body: &[u8]) -> Result<Found, Outcome> {
    let v: Value = serde_json::from_slice(body).map_err(|_| malformed())?;
    match &v {
        Value::Array(_) => return Err(Outcome::NotFound),
        Value::Object(_) => {}
        _ => return Err(malformed()),
    }
    let found = found_of(&v).ok_or_else(malformed)?;
    // The contents read holds its bytes by the size the answer names:
    // a size of none, or of no number, is a field this read holds that
    // does not read. The blob read asks no such field (see `blob_of`).
    found.size.ok_or_else(malformed)?;
    if found.kind.as_deref() != Some("file") {
        // A symlink form or a submodule: the industry's other `File`
        // arm, and the folder's list beside it. No file at that path.
        return Err(Outcome::NotFound);
    }
    Ok(found)
}

/// The blob answer read: its own sha, encoding and bytes, or
/// `Unread(Malformed)` where the body is no object or a field the read
/// holds does not read. The size is no field of this read: the bytes
/// are held to the size the first answer gave (`file_of`).
fn blob_of(body: &[u8]) -> Result<Found, Outcome> {
    let v: Value = serde_json::from_slice(body).map_err(|_| malformed())?;
    if !v.is_object() {
        return Err(malformed());
    }
    found_of(&v).ok_or_else(malformed)
}

/// The object read, None where a field it gives does not read: the
/// kind of the contents answer, the size where the site writes one as
/// a number (the caller that holds by it refuses an answer of none,
/// the blob read gives it no use), the sha, and the encoding and the
/// content where they stand.
fn found_of(v: &Value) -> Option<Found> {
    let kind = match v.get("type") {
        None | Some(Value::Null) => None,
        Some(kind) => Some(kind.as_str()?.to_owned()),
    };
    let size = v.get("size").and_then(Value::as_u64);
    let sha = v.get("sha").and_then(Value::as_str)?.to_owned();
    let encoding = match v.get("encoding") {
        None | Some(Value::Null) => None,
        Some(encoding) => Some(encoding.as_str()?.to_owned()),
    };
    let content = match v.get("content") {
        None | Some(Value::Null) => None,
        Some(content) => Some(content.as_str()?.to_owned()),
    };
    Some(Found {
        kind,
        size,
        sha,
        encoding,
        content,
    })
}

/// The bytes of a file or a blob in base64, held to the size the answer
/// gives (`decoded`): white space between them says nothing, an answer
/// outside the alphabet is `Unread(Malformed)`, and bytes of another
/// length than the size named are no answer either.
fn decoded(content: &str, size: u64) -> Result<Vec<u8>, Outcome> {
    let text: String = content.chars().filter(|c| !c.is_whitespace()).collect();
    let bytes = b64(text.as_bytes()).ok_or_else(malformed)?;
    if bytes.len() as u64 != size {
        return Err(malformed());
    }
    Ok(bytes)
}

/// One standard base64 alphabet byte, None outside it.
fn b64_byte(b: u8) -> Option<u32> {
    match b {
        b'A'..=b'Z' => Some(u32::from(b - b'A')),
        b'a'..=b'z' => Some(u32::from(b - b'a') + 26),
        b'0'..=b'9' => Some(u32::from(b - b'0') + 52),
        b'+' => Some(62),
        b'/' => Some(63),
        _ => None,
    }
}

/// The standard base64 of RFC 4648, padding included, the encoding
/// GitHub writes an inline content in: four characters to a group, the
/// pad alone at the end's two places. The hand-written twin of the
/// encoder of `writes_propose`, which writes the same alphabet.
fn b64(text: &[u8]) -> Option<Vec<u8>> {
    if !text.len().is_multiple_of(4) {
        return None;
    }
    let mut out = Vec::with_capacity(text.len() / 4 * 3);
    for chunk in text.chunks(4) {
        let pads = match (chunk[2] == b'=', chunk[3] == b'=') {
            (true, true) => 2,
            (false, true) => 1,
            (true, false) => return None,
            _ => 0,
        };
        if chunk[..(4 - pads)].contains(&b'=') {
            return None;
        }
        let mut bits: u32 = 0;
        for (index, b) in chunk.iter().enumerate() {
            let value = if index < 4 - pads { b64_byte(*b)? } else { 0 };
            bits = bits << 6 | value;
        }
        out.push((bits >> 16) as u8);
        if pads < 2 {
            out.push((bits >> 8) as u8);
        }
        if pads < 1 {
            out.push(bits as u8);
        }
    }
    Some(out)
}
