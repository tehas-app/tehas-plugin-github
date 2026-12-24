//! Since when a ticket is a part of the parent it has now (`PartsSince`
//! of the corpus): for each of ten tickets its parent, the newest event
//! that made or took off a link to a parent, and its newest move into the
//! project.

use serde_json::Value;
use tehas_ports::Unread;

use crate::bindings::exports::tehas::adapter::site as wit_site;
use crate::reads_aliases::{aliases, Alias};
use crate::reads_graphql::{actor_of, from_iso, ref_ticket_of, Got};

/// The `PartsSince` answer, each ticket its own.
pub fn parts_since(body: &[u8]) -> Got<Vec<Alias<wit_site::PartSince>>> {
    aliases(body, |node, here| {
        since_of(node, here).unwrap_or(Err(Unread::Malformed))
    })
}

/// One ticket's answer, None where it does not parse. A ticket of no
/// parent answers nothing else. The time stands where the newest event is
/// the link to the present parent: a removal, a link to another parent and
/// no event at all give none. A move no older than that link gives its own
/// time and actor.
fn since_of(node: &Value, here: Option<u64>) -> Option<Got<wit_site::PartSince>> {
    let mut answer = wit_site::PartSince {
        parent: None,
        since: None,
        by: None,
    };
    let parent = node.get("parent")?;
    if parent.is_null() {
        return Some(Ok(answer));
    }
    answer.parent = Some(ref_ticket_of(parent, here)?);
    let linked = match newest(node, "events")? {
        Err(word) => return Some(Err(word)),
        Ok(None) => return Some(Ok(answer)),
        Ok(Some(event)) => event,
    };
    match linked.get("__typename").and_then(Value::as_str)? {
        "ParentIssueAddedEvent" if same(linked.get("parent")?, parent)? => {}
        "ParentIssueAddedEvent" | "ParentIssueRemovedEvent" => return Some(Ok(answer)),
        _ => return None,
    }
    let Some(at) = time_of(linked)? else {
        return Some(Ok(answer));
    };
    let mut from = (at, linked);
    match newest(node, "timelineItems")? {
        Err(word) => return Some(Err(word)),
        Ok(None) => {}
        Ok(Some(moved)) => {
            if moved.get("__typename").and_then(Value::as_str)? != "TransferredEvent" {
                return None;
            }
            // A move the site gives no time may be the later one: then no
            // time proves the link an old one.
            let Some(at) = time_of(moved)? else {
                return Some(Ok(answer));
            };
            if at >= from.0 {
                from = (at, moved);
            }
        }
    }
    answer.since = Some(from.0);
    answer.by = actor_of(from.1);
    Some(Ok(answer))
}

/// The newest event of a list, None where the site counts none. The list
/// asks for the last one alone, so a count above the one shown is no gap.
/// A count with no event shown is `Cut`: an older one would be told in
/// its place. So is a count that is missing or no number, never zero.
fn newest<'a>(node: &'a Value, key: &str) -> Option<Got<Option<&'a Value>>> {
    let list = node.get(key)?;
    let nodes = list.get("nodes").and_then(Value::as_array)?;
    if nodes.len() > 1 || nodes.iter().any(|n| !n.is_null() && !n.is_object()) {
        return None;
    }
    let shown = nodes.first().filter(|event| !event.is_null());
    match (list.get("totalCount").and_then(Value::as_u64), shown) {
        (Some(0), None) if nodes.is_empty() => Some(Ok(None)),
        // An event of a list that counts none is no answer.
        (Some(0), Some(_)) => None,
        (Some(_), Some(event)) => Some(Ok(Some(event))),
        (None, _) | (_, None) => Some(Err(Unread::Cut)),
    }
}

/// When an event was made, None where the site gives it no time.
fn time_of(event: &Value) -> Option<Option<i64>> {
    match event.get("createdAt")? {
        Value::Null => Some(None),
        at => Some(Some(from_iso(at.as_str()?)?)),
    }
}

/// Whether an event's parent is the ticket's present one, by the project's
/// id and the number. An event whose parent the site does not show is of
/// none the read can name.
fn same(told: &Value, parent: &Value) -> Option<bool> {
    if told.is_null() {
        return Some(false);
    }
    let of = |node: &Value| {
        Some((
            node.get("repository")?.get("databaseId")?.as_u64()?,
            node.get("number")?.as_u64()?,
        ))
    };
    Some(of(told)? == of(parent)?)
}
