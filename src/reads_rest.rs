//! The typed readers of the two served rest answers (stub).

use crate::bindings::exports::tehas::adapter::site as wit_site;

/// The page of comments, read from the answer's headers and body.
pub fn comments(_headers: &[(String, String)], _body: &[u8]) -> Option<wit_site::TookComment> {
    None
}

/// The list of releases, read from the answer's headers and body.
pub fn releases(_headers: &[(String, String)], _body: &[u8]) -> Option<wit_site::WholeRelease> {
    None
}
