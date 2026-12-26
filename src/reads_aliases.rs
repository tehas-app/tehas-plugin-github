//! The aliased questions whose tickets fail each alone: `PartsSince` and
//! `WorkItemsCounted` of the corpus, up to ten aliases of one project each. An error
//! the site gives under one alias is that ticket's own word and the
//! others stand; what is wrong with the whole answer is the whole read's
//! word, which the caller answers for every key.
//!
//! Each alias names the project its ticket stands in. A ticket the site
//! answers from another project moved there, and is `Conflict(Elsewhere)`;
//! one the site answers with nothing and a NOT_FOUND is `NotFound`, moved
//! or never there. Which of the two GitHub gives for a moved ticket is
//! not recorded, and either ends as the world says.

use serde_json::Value;
use tehas_ports::{Lost, Outcome, Unread};

use crate::reads_graphql::{Got, ALIASES};

/// What one alias of the answer holds.
#[derive(Debug)]
pub enum Alias<V> {
    /// The answer has no such alias: no key was asked at it.
    Absent,
    /// The number the site names, and the value read under it.
    Node(u64, V),
    /// This ticket's own failure.
    Failed(Outcome),
}

/// The aliases of an answer in the order asked, each read by `read` from
/// its node and the project's id. An error lying under an alias fails that
/// alias alone: FORBIDDEN is `Forbidden`, NOT_FOUND of the alias itself is
/// `NotFound`, any other `Unread(Inconsistent)`. An answer that does not
/// parse, names no project, or carries an error that lies under no alias
/// is no answer to any of them, `Malformed`.
pub(crate) fn aliases<V>(
    body: &[u8],
    read: impl Fn(&Value, Option<u64>) -> Got<V>,
) -> Got<Vec<Alias<V>>> {
    let answer: Value = serde_json::from_slice(body).map_err(|_| Unread::Malformed)?;
    placed(&answer, read).ok_or(Unread::Malformed)
}

/// [`aliases`], None where the answer is none.
fn placed<V>(
    answer: &Value,
    read: impl Fn(&Value, Option<u64>) -> Got<V>,
) -> Option<Vec<Alias<V>>> {
    let repository = answer
        .get("data")?
        .get("repository")
        .filter(|r| r.is_object())?;
    let here = repository.get("databaseId").and_then(Value::as_u64)?;
    let mut failed: Vec<Option<Outcome>> = vec![None; ALIASES];
    if let Some(errors) = answer.get("errors").filter(|e| !e.is_null()) {
        for error in errors.as_array()? {
            let path = error.get("path").and_then(Value::as_array)?;
            let [root, alias, under @ ..] = path.as_slice() else {
                return None;
            };
            if root != "repository" {
                return None;
            }
            let index = (0..ALIASES).find(|at| *alias == format!("s{at}"))?;
            let gone = under.is_empty() && repository.get(alias.as_str()?)?.is_null();
            let word = match error.get("type").and_then(Value::as_str) {
                Some("FORBIDDEN") => Outcome::Forbidden,
                Some("NOT_FOUND") if gone => Outcome::NotFound,
                _ => Outcome::Unread(Unread::Inconsistent),
            };
            // The first error of an alias is its word, a denial before all.
            if failed[index].is_none() || word == Outcome::Forbidden {
                failed[index] = Some(word);
            }
        }
    }
    Some(
        failed
            .into_iter()
            .enumerate()
            .map(
                |(at, failed)| match (repository.get(format!("s{at}")), failed) {
                    (None, None) => Alias::Absent,
                    (_, Some(word)) => Alias::Failed(word),
                    (Some(node), None) => match of_node(node, here, &read) {
                        Ok((number, value)) => Alias::Node(number, value),
                        Err(outcome) => Alias::Failed(outcome),
                    },
                },
            )
            .collect(),
    )
}

/// One alias's ticket: of this project, else moved. A null the site does
/// not say is not found, and a node that names no project, are no answer.
fn of_node<V>(
    node: &Value,
    here: u64,
    read: &impl Fn(&Value, Option<u64>) -> Got<V>,
) -> Result<(u64, V), Outcome> {
    if node.is_null() {
        return Err(Outcome::Unread(Unread::Inconsistent));
    }
    let malformed = Outcome::Unread(Unread::Malformed);
    let stands = node
        .get("repository")
        .and_then(|r| r.get("databaseId"))
        .and_then(Value::as_u64)
        .ok_or(malformed.clone())?;
    if stands != here {
        return Err(Outcome::Conflict(Lost::Elsewhere));
    }
    let number = node
        .get("number")
        .and_then(Value::as_u64)
        .filter(|n| *n > 0)
        .ok_or(malformed)?;
    Ok((number, read(node, Some(here)).map_err(Outcome::Unread)?))
}

/// The aliases held to the numbers asked, one answer for each in the order
/// asked. A ticket of this project under another number than its alias was
/// asked is `Unread(Inconsistent)`, alone. An alias the answer leaves out,
/// or one it holds that no number was asked at, makes it no answer to the
/// question, `Malformed`.
pub fn held<V>(aliases: Vec<Alias<V>>, asked: &[u64]) -> Got<Vec<Result<V, Outcome>>> {
    let mut out = Vec::with_capacity(asked.len());
    for (at, alias) in aliases.into_iter().enumerate() {
        match (asked.get(at), alias) {
            (None, Alias::Absent) => {}
            (Some(number), Alias::Node(named, value)) if named == *number => out.push(Ok(value)),
            (Some(_), Alias::Node(..)) => out.push(Err(Outcome::Unread(Unread::Inconsistent))),
            (Some(_), Alias::Failed(outcome)) => out.push(Err(outcome)),
            (Some(_), Alias::Absent) | (None, _) => return Err(Unread::Malformed),
        }
    }
    if out.len() != asked.len() {
        return Err(Unread::Malformed);
    }
    Ok(out)
}
