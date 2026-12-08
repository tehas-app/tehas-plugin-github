//! The adapter's GraphQL corpus: every document it may send, each fixed
//! text with its variables, listed by the module that sends it. Nothing
//! the adapter sends is built from a call's input: a number, a label, a
//! node id or a page size goes in a variable, never in the text. A read of
//! several numbers fills the [`SLOTS`] of a fixed document, each slot
//! asked only when its `$use<k>` says so; more numbers than the slots are
//! more requests.
//!
//! [`operations`] is what the extractor (`xtask query-corpus`) writes:
//! each document's operation name, its exact text and its sha256, the
//! corpus a vetted entry names.

use std::collections::BTreeMap;

/// One operation of the corpus, as the extractor writes it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Operation {
    pub name: String,
    pub text: String,
    pub sha256: String,
}

/// Every document of the adapter, as each module lists the ones it sends.
///
/// The component build holds none: the modules that send graphql call the
/// host's `http.request` through the shell with the caller work
/// (tehas-factory#3325), and until then they are not part of the
/// component, so they contribute no document to check. The mapping's
/// bytes do not depend on this: they are the factory's generated ones,
/// pinned by the manifest test.
fn documents() -> Vec<String> {
    Vec::new()
}

/// The name of the one operation `text` holds, which must be a named
/// query. A document of no operation or of two, a mutation, a
/// subscription, a query with no name, a comment, or text that does not
/// close, is refused with the reason.
pub fn operation(text: &str) -> Result<String, String> {
    let mut depth: i64 = 0;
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
                if depth == 0 && c == '{' {
                    heads.push(String::new());
                }
                depth += 1;
            }
            '}' | ')' => {
                depth -= 1;
                if depth < 0 {
                    return Err("a bracket closes that never opened".to_string());
                }
            }
            _ if depth == 0 => heads.last_mut().map_or((), |h| h.push(c)),
            _ => {}
        }
    }
    if in_string || depth != 0 {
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

/// The corpus: each document once, by its operation name, in the order of
/// the names. A document that is not one named query, or two texts under
/// one name, is the reason it cannot be made.
pub fn operations() -> Result<Vec<Operation>, String> {
    collect(documents())
}

/// The corpus of `texts`, as [`operations`] makes it.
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
            name,
            text,
        })
        .collect())
}

/// The corpus file the extractor writes: one JSON object, each operation
/// with its name, type, sha256 and exact text.
pub fn render() -> Result<String, String> {
    let ops: Vec<serde_json::Value> = operations()?
        .into_iter()
        .map(|op| {
            serde_json::json!({
                "name": op.name,
                "type": "query",
                "sha256": op.sha256,
                "text": op.text,
            })
        })
        .collect();
    let file = serde_json::json!({ "corpus": 1, "operations": ops });
    serde_json::to_string_pretty(&file)
        .map(|s| s + "\n")
        .map_err(|e| e.to_string())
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
}

/// Kani proofs of the corpus (#6).
#[cfg(kani)]
mod proofs {
    use super::*;

    /// The corpus is empty today: `operations` answers with no document,
    /// so every graphql route of the mapping names a document the
    /// component does not hold, and the builder refuses it.
    #[kani::proof]
    #[kani::unwind(4)]
    fn the_corpus_is_empty() {
        assert!(operations() == Ok(Vec::new()));
    }
}
