//! The adapter's persisted operations: every GraphQL document it may
//! name, each fixed text with its sha256, as the plugin's own corpus
//! holds them. Nothing the adapter sends is built from a call's input: a
//! number, a label, a node id or a page size stands in a variable in the
//! corpus document, never in the text, and a graphql request names its
//! operation and gives no variable, never the document (the factory's
//! decision 196): the host holds the text, fills every variable of the
//! persisted operation from the instance and the port call in flight,
//! and sends it.
//!
//! [`persisted`] is the list the release carries at `dist/operations.json`
//! in the shape of the factory's `api/adapter-operations.schema.json`,
//! compiled in from `src/operations.json`, the plugin's own corpus on
//! the bytes its source under `tests/operations` records. The
//! list validates at the first read: corpus 2, one query per entry, a
//! name the schema's pattern takes, and a sha256 that recomputes from the
//! text. A list that fails any of this is held as no list at all, and
//! every graphql read then builds nothing, fail closed: a document
//! missing or differing by one byte is refused before any request.

use std::collections::BTreeMap;
use std::sync::OnceLock;

use serde::Deserialize;

/// One operation of the corpus, as the list carries it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Operation {
    pub name: String,
    pub ty: String,
    pub text: String,
    pub sha256: String,
}

/// The persisted list as the release carries it, compiled in: the
/// plugin's own corpus, on the bytes recorded by sha256 under
/// `tests/operations`.
const LIST: &str = include_str!("operations.json");

/// One entry of the list, as its JSON reads.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Entry {
    name: String,
    #[serde(rename = "type")]
    ty: String,
    sha256: String,
    text: String,
}

/// The list of the shape the factory's schema describes.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct File {
    corpus: u8,
    operations: Vec<Entry>,
}

/// `^[A-Za-z][A-Za-z0-9_]*$`: a document's own operation name.
fn named(name: &str) -> bool {
    let mut bytes = name.bytes();
    bytes.next().is_some_and(|b| b.is_ascii_alphabetic())
        && bytes.all(|b| b.is_ascii_alphanumeric() || b == b'_')
}

/// `^[0-9a-f]{64}$`: a sha256 in lowercase hex.
fn hex64(sha: &str) -> bool {
    sha.len() == 64
        && sha
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// The persisted list, validated once: corpus 2, at least one operation,
/// each a query under a name the pattern takes, each sha256 recomputed
/// from its own text, and no name twice. None is the refusal: a list
/// that does not read, or fails any check, serves no document, and every
/// graphql read of the component then answers as unbuildable before any
/// request.
pub fn persisted() -> Option<&'static [Operation]> {
    static LIST_ONCE: OnceLock<Option<Vec<Operation>>> = OnceLock::new();
    LIST_ONCE
        .get_or_init(|| {
            let file: File = serde_json::from_str(LIST).ok()?;
            if file.corpus != 2 || file.operations.is_empty() {
                return None;
            }
            let mut by_name: BTreeMap<String, Operation> = BTreeMap::new();
            for e in file.operations {
                if !named(&e.name) || e.ty != "query" || !hex64(&e.sha256) || e.text.is_empty() {
                    return None;
                }
                if tehas_core::sum::sha256_hex(e.text.as_bytes()) != e.sha256 {
                    return None;
                }
                if by_name.contains_key(e.name.as_str()) {
                    return None;
                }
                let name = e.name;
                let operation = Operation {
                    name: name.clone(),
                    ty: e.ty,
                    text: e.text,
                    sha256: e.sha256,
                };
                by_name.insert(name, operation);
            }
            Some(by_name.into_values().collect())
        })
        .as_deref()
}

/// The persisted operation `name` names, or None: the document a graphql
/// request may name, with the sha256 its text recomputes to.
pub fn document(name: &str) -> Option<&'static Operation> {
    persisted()?.iter().find(|op| op.name == name)
}

/// The name of the one operation `text` holds, which must be a named
/// query. A document of no operation or of two, a mutation, a
/// subscription, a query with no name, a comment, or text that does not
/// close, is refused with the reason. The list is the release's own
/// recorded corpus, so no build of the component reads this; the corpus
/// test of `tests/` holds each entry's text to its own name with it.
pub fn operation(text: &str) -> Result<String, String> {
    let mut brackets: Vec<char> = Vec::new();
    let mut heads: Vec<String> = vec![String::new()];
    let mut chars = text.chars();
    let mut in_string = false;
    while let Some(c) = chars.next() {
        if in_string {
            match c {
                '\\' => {
                    chars.next();
                }
                '"' => in_string = false,
                _ => {}
            }
            continue;
        }
        match c {
            '"' => in_string = true,
            '#' => return Err("a comment".to_string()),
            '{' | '(' => {
                if brackets.is_empty() && c == '{' {
                    heads.push(String::new());
                }
                brackets.push(c);
            }
            '}' | ')' => {
                let expected = if c == '}' { '{' } else { '(' };
                match brackets.pop() {
                    Some(open) if open == expected => {}
                    Some(_) => return Err("a bracket closes another kind".to_string()),
                    None => return Err("a bracket closes that never opened".to_string()),
                }
            }
            _ if brackets.is_empty() => heads.last_mut().map_or((), |h| h.push(c)),
            _ => {}
        }
    }
    if in_string || !brackets.is_empty() {
        return Err("text that does not close".to_string());
    }
    // `heads` holds the words before each selection at the top, and the
    // words after the last: one operation is one selection and nothing
    // after it.
    let [head, after] = heads.as_slice() else {
        return Err(format!("{} operations", heads.len().saturating_sub(1)));
    };
    if !after.trim().is_empty() {
        return Err("words after the operation".to_string());
    }
    let mut words = head.split_whitespace();
    match words.next() {
        Some("query") => {}
        Some(other) => return Err(format!("a {other}, not a query")),
        None => return Err("a query with no name".to_string()),
    }
    let name = words.next().unwrap_or("");
    let good = name.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_')
        && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
    if !good || words.next().is_some() {
        return Err("a query with no name".to_string());
    }
    Ok(name.to_string())
}

/// The corpus of `texts`, as a list of operations: each document once,
/// by its operation name, in the order of the names. A document that is
/// not one named query, or two texts under one name, is the reason it
/// cannot be made. The held tests of this builder and of [`operation`]
/// stay as the law of the shape a corpus entry must have; the component
/// itself reads only [`persisted`].
#[cfg(test)]
fn collect(texts: Vec<String>) -> Result<Vec<Operation>, String> {
    let mut by_name: BTreeMap<String, String> = BTreeMap::new();
    for text in texts {
        let name = operation(&text).map_err(|why| format!("{why}: {text}"))?;
        match by_name.get(&name) {
            Some(held) if *held != text => return Err(format!("two documents named {name}")),
            _ => {
                by_name.insert(name, text);
            }
        }
    }
    Ok(by_name
        .into_iter()
        .map(|(name, text)| Operation {
            sha256: tehas_core::sum::sha256_hex(text.as_bytes()),
            ty: "query".to_string(),
            name,
            text,
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_operation_is_named_by_its_one_query() {
        assert_eq!(
            operation("query Viewer { viewer { login } }"),
            Ok("Viewer".into())
        );
        assert_eq!(
            operation("query Items($n: Int!) { a(b: \"{ ) #\") { c } }"),
            Ok("Items".into())
        );
        assert_eq!(operation("query _a1 { a }"), Ok("_a1".into()));
    }

    #[test]
    fn a_document_that_is_not_one_named_query_is_refused() {
        for bad in [
            "{ viewer { login } }",
            "query { viewer { login } }",
            "query($a: Int) { a }",
            "mutation M { a }",
            "subscription S { a }",
            "query A { a } query B { b }",
            "query A { a } mutation B { b }",
            "query A { a } junk",
            "query A { a ",
            "query A { a } }",
            "query A{)",
            "query A{a)",
            "query A { a # c\n }",
            "query 1A { a }",
            "query A-b { a }",
            "query A B { a }",
            "query A { a(b: \"x) }",
            "",
        ] {
            assert!(operation(bad).is_err(), "{bad}");
        }
    }

    /// Two texts under one name make no corpus; the same text twice is
    /// one operation, and the operations are in the order of their names.
    #[test]
    fn two_texts_under_one_name_make_no_corpus() {
        let texts = |t: &[&str]| t.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert_eq!(
            collect(texts(&["query A { a }", "query A { b }"])),
            Err("two documents named A".to_string())
        );
        let ops = collect(texts(&["query B { b }", "query A { a }", "query B { b }"])).unwrap();
        let names: Vec<&str> = ops.iter().map(|o| o.name.as_str()).collect();
        assert_eq!(names, ["A", "B"]);
        assert!(collect(texts(&["query A { a } junk"])).is_err());
    }

    /// The persisted list reads, and holds every document: it is not
    /// empty, every entry is a query whose name the pattern takes and
    /// whose sha256 recomputes from its text, no name stands twice, and
    /// each named operation names its own text. The law that the list is
    /// the factory's corpus copy, byte for byte and by the recorded
    /// source, is the test under `tests/operations`.
    #[test]
    fn the_persisted_list_reads_and_holds_every_document() {
        let list = persisted().expect("the persisted list validates");
        assert!(!list.is_empty(), "the persisted list holds no document");
        for op in list {
            assert!(named(&op.name), "{}", op.name);
            assert_eq!(op.ty, "query", "{}", op.name);
            assert!(hex64(&op.sha256), "{}", op.name);
            assert_eq!(
                tehas_core::sum::sha256_hex(op.text.as_bytes()),
                op.sha256,
                "{}",
                op.name
            );
            assert_eq!(operation(&op.text).ok().as_deref(), Some(op.name.as_str()));
            assert_eq!(
                document(&op.name).map(|d| d.text.as_str()),
                Some(op.text.as_str())
            );
        }
        let mut names: Vec<&str> = list.iter().map(|op| op.name.as_str()).collect();
        names.dedup();
        assert_eq!(names.len(), list.len(), "a name stands twice");
        assert!(document("NoSuchOperation").is_none());
    }
}
