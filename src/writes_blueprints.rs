//! The blueprints realm's writes (tehas-app/tehas-plugin-github#56): a
//! blueprint opened, a comment on it, and the blueprint or a comment
//! edited. Each method is one function here, called by the export with
//! a [`Writer`] that holds the call's words and the actor the handle
//! was opened by; every write leaves through it.
//!
//! Not yet filled: each function answers the ports'
//! `Refused(Unsupported)` and sends nothing, until this realm's work
//! lands. The signatures are frozen: the export calls them as they are.

use crate::bindings::exports::tehas::adapter::site as wit_site;
use crate::transport::Transport;
use crate::writes_rest::{self, Did, Writer};

/// `blueprint_writes.open-blueprint`: the blueprint `new` opened.
pub fn open_blueprint<T: Transport>(
    _w: &mut Writer<'_, T>,
    _new: &wit_site::NewBlueprint,
) -> Did<wit_site::PostedBlueprintNo> {
    writes_rest::unsupported()
}

/// `blueprint_writes.comment`: a comment of `body` with `markers` on the
/// blueprint `no`.
pub fn comment<T: Transport>(
    _w: &mut Writer<'_, T>,
    _no: &wit_site::BlueprintNo,
    _body: &str,
    _markers: &[wit_site::Marker],
) -> Did<wit_site::PostedCommentId> {
    writes_rest::unsupported()
}

/// `blueprint_writes.edit`: the blueprint `no`'s title and body edited,
/// its markers set and dropped by `markers`, where it still stands at
/// `since`.
pub fn edit<T: Transport>(
    _w: &mut Writer<'_, T>,
    _no: &wit_site::BlueprintNo,
    _title: Option<&str>,
    _body: Option<&str>,
    _markers: &wit_site::MarkerEdit,
    _since: &wit_site::Revision,
) -> Did<wit_site::WebLink> {
    writes_rest::unsupported()
}

/// `blueprint_writes.edit-comment`: the comment `id`'s body edited, its
/// markers set and dropped by `markers`, where it still stands at
/// `since`.
pub fn edit_comment<T: Transport>(
    _w: &mut Writer<'_, T>,
    _id: &wit_site::CommentId,
    _body: &str,
    _markers: &wit_site::MarkerEdit,
    _since: &wit_site::Revision,
) -> Did<wit_site::WebLink> {
    writes_rest::unsupported()
}
