//! The marks realm's writes (tehas-app/tehas-plugin-github#56): a mark
//! put on a ticket or taken off it, a mark made or brought to its spec,
//! and the marks of a change. Each method is one function here, called
//! by the export with a [`Writer`] that holds the call's words; every
//! write leaves through it.
//!
//! Not yet filled: each function answers the ports'
//! `Refused(Unsupported)` and sends nothing, until this realm's work
//! lands. The signatures are frozen: the export calls them as they are.

use crate::bindings::exports::tehas::adapter::site as wit_site;
use crate::transport::Transport;
use crate::writes_rest::{self, Did, Writer};

/// `ticket_writes.mark`: `mark` put on the ticket `key`.
pub fn mark<T: Transport>(
    _w: &mut Writer<'_, T>,
    _key: &wit_site::TicketKey,
    _mark: &wit_site::Mark,
) -> Did<()> {
    writes_rest::unsupported()
}

/// `ticket_writes.unmark`: `mark` taken off the ticket `key`.
pub fn unmark<T: Transport>(
    _w: &mut Writer<'_, T>,
    _key: &wit_site::TicketKey,
    _mark: &wit_site::Mark,
) -> Did<()> {
    writes_rest::unsupported()
}

/// `ticket_writes.ensure-mark`: the mark `spec` names made, or brought to
/// its colour and text.
pub fn ensure_mark<T: Transport>(_w: &mut Writer<'_, T>, _spec: &wit_site::MarkSpec) -> Did<()> {
    writes_rest::unsupported()
}

/// `ticket_writes.prepare`: every mark of the factory made, or brought
/// to its colour and text. The error names the mark it stopped at, by
/// its name, when it stopped at one, with the outcome it met.
pub fn prepare<T: Transport>(
    _w: &mut Writer<'_, T>,
) -> Result<(), (Option<String>, tehas_ports::Outcome)> {
    writes_rest::unsupported().map_err(|outcome| (None, outcome))
}

/// `ticket_writes.prepare-one`: the one mark `mark` made, or brought to
/// its colour and text.
pub fn prepare_one<T: Transport>(_w: &mut Writer<'_, T>, _mark: &wit_site::Mark) -> Did<()> {
    writes_rest::unsupported()
}

/// `code_host_writes.mark-change`: `mark` put on the change `no`.
pub fn mark_change<T: Transport>(
    _w: &mut Writer<'_, T>,
    _no: &wit_site::ChangeNo,
    _mark: &wit_site::Mark,
) -> Did<()> {
    writes_rest::unsupported()
}

/// `code_host_writes.unmark-change`: `mark` taken off the change `no`.
pub fn unmark_change<T: Transport>(
    _w: &mut Writer<'_, T>,
    _no: &wit_site::ChangeNo,
    _mark: &wit_site::Mark,
) -> Did<()> {
    writes_rest::unsupported()
}
