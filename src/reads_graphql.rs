//! The typed readers of the graphql answers (stub).

use crate::bindings::exports::tehas::adapter::site as wit_site;

/// The viewer's account.
pub fn viewer(_body: &[u8]) -> Option<wit_site::Account> {
    None
}

/// The head of a branch.
pub fn branch(_body: &[u8]) -> Option<Option<wit_site::CommitId>> {
    None
}

/// The commit one tag names.
pub fn one_tag(_body: &[u8]) -> Option<wit_site::CommitId> {
    None
}

/// The whole tag list.
pub fn tags(_body: &[u8]) -> Option<wit_site::WholeTag> {
    None
}

/// One page of tags.
pub fn recent_tags(_body: &[u8]) -> Option<wit_site::TookTag> {
    None
}

/// The checks of a commit.
pub fn checks(_body: &[u8]) -> Option<wit_site::Checks> {
    None
}

/// The checks of a branch, with its head.
pub fn branch_checks(_body: &[u8]) -> Option<Option<(wit_site::CommitId, wit_site::Checks)>> {
    None
}

/// The repository's facts.
pub fn facts(_body: &[u8]) -> Option<wit_site::Facts> {
    None
}
