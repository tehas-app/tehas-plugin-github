//! The names of the project's labels, for display alone: the pages of
//! `LabelsWithIds`, the document of the marks, with every name kept. A
//! name that breaks the rule of a label's name is left out and counted by
//! its reason, never cut or mended.

use std::collections::BTreeSet;

use serde_json::Value;
use tehas_ports::{LabelName, LabelUnfit, Outcome, Unread};

use crate::bindings::exports::tehas::adapter::site as wit_site;
use crate::bindings::tehas::adapter::outcome as wit;
use crate::reads_graphql::{self, Got, PageWord};
use crate::reads_lists::{call, held_cursor, CURSOR, LABELS_WITH_IDS};
use crate::reads_rest::issue::Ask;

/// The pages the walk turns at most, a hundred labels each. A project with
/// more labels is `Unread(Cut)`.
const PAGES_MAX: u32 = 50;

/// One page of the walk: each label by its id and its name.
fn page_of(body: &[u8]) -> Got<(PageWord, Vec<(String, String)>)> {
    let read = || {
        let answer = reads_graphql::data(body)?;
        let labels = answer
            .get("repository")?
            .get("labels")
            .filter(|l| l.is_object())?;
        let page = reads_graphql::page_words(labels)?;
        let word = |node: &Value, key: &str| node.get(key)?.as_str().map(str::to_string);
        let nodes = reads_graphql::nodes_of(labels, reads_graphql::ONE_PAGE)?
            .iter()
            .map(|node| Some((word(node, "id")?, word(node, "name")?)))
            .collect::<Option<Vec<_>>>()?;
        Some((page, nodes))
    };
    read().ok_or(Unread::Malformed)
}

/// Every label of the project, named or counted, the site's order kept.
/// More than `bound`, those left out counted too, are `Unread(Cut)`. A
/// list that changes while it is read is read once more, whole, and is
/// `Unread(Inconsistent)` where it changes again.
pub fn label_names<A: Ask>(host: &mut A, bound: u32) -> Result<wit_site::LabelNames, Outcome> {
    match walked(host, bound) {
        Err(Outcome::Unread(Unread::Inconsistent)) => walked(host, bound),
        other => other,
    }
}

/// One walk of the pages, to the end or its failure.
fn walked<A: Ask>(host: &mut A, bound: u32) -> Result<wit_site::LabelNames, Outcome> {
    let changed = || Outcome::Unread(Unread::Inconsistent);
    let mut names: Vec<String> = Vec::new();
    let mut left = [
        (LabelUnfit::Empty, wit::LabelUnfit::Empty, 0u32),
        (LabelUnfit::TooLong, wit::LabelUnfit::TooLong, 0),
        (LabelUnfit::Control, wit::LabelUnfit::Control, 0),
    ];
    let mut unknown = 0u32;
    let mut ids: BTreeSet<String> = BTreeSet::new();
    let mut cursors: BTreeSet<String> = BTreeSet::new();
    let mut total: Option<u64> = None;
    let mut cursor: Option<String> = None;
    for _ in 0..PAGES_MAX {
        let words = cursor.iter().map(|c| (CURSOR.to_string(), c.clone()));
        let answer = host.ask(LABELS_WITH_IDS, call(words.collect()))?;
        let (page, labels) = page_of(&answer.body).map_err(Outcome::Unread)?;
        let count = page.total.ok_or(Outcome::Unread(Unread::Malformed))?;
        if *total.get_or_insert(count) != count {
            return Err(changed());
        }
        if count > u64::from(bound) {
            return Err(Outcome::Unread(Unread::Cut));
        }
        for (id, name) in labels {
            if !ids.insert(id) {
                return Err(changed());
            }
            if ids.len() > bound as usize {
                return Err(Outcome::Unread(Unread::Cut));
            }
            match LabelName::unfit(&name) {
                None => names.push(name),
                Some(why) => match left.iter_mut().find(|(unfit, _, _)| *unfit == why) {
                    Some((_, _, count)) => *count += 1,
                    None => unknown += 1,
                },
            }
        }
        if !page.more {
            // Two labels of one name are no list a site can hold.
            let once: BTreeSet<&String> = names.iter().collect();
            if once.len() != names.len() || ids.len() as u64 != count {
                return Err(changed());
            }
            let left_out = left
                .into_iter()
                .map(|(_, why, count)| (why, count))
                .chain([(wit::LabelUnfit::Unknown, unknown)])
                .filter(|(_, count)| *count > 0)
                .map(|(why, count)| wit::LabelLeftOut { why, count })
                .collect();
            return Ok(wit_site::LabelNames { names, left_out });
        }
        let next = page.cursor.ok_or(Outcome::Unread(Unread::Malformed))?;
        held_cursor(&next)?;
        if !cursors.insert(next.clone()) {
            return Err(changed());
        }
        cursor = Some(next);
    }
    Err(Outcome::Unread(Unread::Cut))
}
