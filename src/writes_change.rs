//! The code host realm's change writes (tehas-app/tehas-plugin-github#56):
//! a change opened, and a comment on it. Each method is one function
//! here, called by the export with a [`Writer`] that holds the call's
//! words; every write leaves through it.
//!
//! Not yet filled: each function answers the ports'
//! `Refused(Unsupported)` and sends nothing, until this realm's work
//! lands. The signatures are frozen: the export calls them as they are.

use crate::bindings::exports::tehas::adapter::site as wit_site;
use crate::transport::Transport;
use crate::writes_rest::{self, Did, Writer};

/// `code_host_writes.open-change`: the change `new` opened.
pub fn open_change<T: Transport>(
    _w: &mut Writer<'_, T>,
    _new: &wit_site::NewChange,
) -> Did<wit_site::PostedChangeNo> {
    writes_rest::unsupported()
}

/// `code_host_writes.comment-change`: a comment of `body` with `markers`
/// on the change `no`.
pub fn comment_change<T: Transport>(
    _w: &mut Writer<'_, T>,
    _no: &wit_site::ChangeNo,
    _body: &str,
    _markers: &[wit_site::Marker],
) -> Did<wit_site::PostedCommentId> {
    writes_rest::unsupported()
}
