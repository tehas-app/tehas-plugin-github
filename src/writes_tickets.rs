//! The tickets realm's writes (tehas-app/tehas-plugin-github#56): a
//! ticket closed, a note on it, and its title or text edited. Each
//! method is one function here, called by the export with a [`Writer`]
//! that holds the call's words; every write leaves through it.
//!
//! Not yet filled: each function answers the ports'
//! `Refused(Unsupported)` and sends nothing, until this realm's work
//! lands. The signatures are frozen: the export calls them as they are.

use crate::bindings::exports::tehas::adapter::site as wit_site;
use crate::transport::Transport;
use crate::writes_rest::{self, Did, Writer};

/// `ticket_writes.close`: the ticket `key` closed for `reason`.
pub fn close<T: Transport>(
    _w: &mut Writer<'_, T>,
    _key: &wit_site::TicketKey,
    _reason: &wit_site::CloseReason,
) -> Did<()> {
    writes_rest::unsupported()
}

/// `ticket_writes.close-at`: the ticket `key` closed for `reason`, with
/// the time the site gives the close, when it gives one.
pub fn close_at<T: Transport>(
    _w: &mut Writer<'_, T>,
    _key: &wit_site::TicketKey,
    _reason: &wit_site::CloseReason,
) -> Did<Option<wit_site::At>> {
    writes_rest::unsupported()
}

/// `ticket_writes.note`: a note of `body` with `markers` on the ticket
/// `key`.
pub fn note<T: Transport>(
    _w: &mut Writer<'_, T>,
    _key: &wit_site::TicketKey,
    _body: &str,
    _markers: &[wit_site::Marker],
) -> Did<wit_site::PostedCommentId> {
    writes_rest::unsupported()
}

/// `ticket_writes.edit`: the ticket `key`'s title and text edited, its
/// markers set and dropped by `markers`, where it still stands at
/// `since`.
pub fn edit<T: Transport>(
    _w: &mut Writer<'_, T>,
    _key: &wit_site::TicketKey,
    _title: Option<&str>,
    _text: Option<&str>,
    _markers: &wit_site::MarkerEdit,
    _since: &wit_site::Revision,
) -> Did<wit_site::WebLink> {
    writes_rest::unsupported()
}
