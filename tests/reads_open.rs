//! The open laws: the five read realms make a handle (10.2); the three
//! write realms' are `tests/writes_open.rs`. A read realm's methods keep
//! answering through the funnel whatever they meet, held by the unit
//! laws of `src/adapter_export.rs`.
//!
//! A handle the guest makes is created through the world's own resource
//! imports: on a native test linkage the bindings ask a resolver
//! registered with `wit_bindgen` for them, the one of `open_handles`.
//! The handles are then forgotten: the law asks only whether the opening
//! opens.

mod open_handles;

use github_adapter::adapter_export::{Blueprints, Board, CodeHost, Identity, Tickets};
use github_adapter::bindings::exports::tehas::adapter::site::{
    Actor, GuestBlueprints, GuestBoard, GuestCodeHost, GuestIdentity, GuestTickets,
};
use open_handles::install_resolver;

/// Each read realm's `open` makes a handle: identity, tickets, the code
/// host, the blueprints and the board. The host holds the instance and
/// the actor; the opening asks nothing of either, so no request stands
/// behind it and none is made.
#[test]
fn each_read_realm_opens() {
    install_resolver();
    let by = || Actor::Given(String::new());
    let identity = <Identity as GuestIdentity>::open(by(), String::new());
    let tickets = <Tickets as GuestTickets>::open(by(), String::new());
    let code_host = <CodeHost as GuestCodeHost>::open(by(), String::new());
    let blueprints = <Blueprints as GuestBlueprints>::open(by(), String::new());
    let board = <Board as GuestBoard>::open(by(), String::new());
    assert!(
        identity.is_ok(),
        "the identity realm did not open: {identity:?}"
    );
    assert!(
        tickets.is_ok(),
        "the tickets realm did not open: {tickets:?}"
    );
    assert!(
        code_host.is_ok(),
        "the code host realm did not open: {code_host:?}"
    );
    assert!(
        blueprints.is_ok(),
        "the blueprints realm did not open: {blueprints:?}"
    );
    assert!(board.is_ok(), "the board realm did not open: {board:?}");
    std::mem::forget(identity);
    std::mem::forget(tickets);
    std::mem::forget(code_host);
    std::mem::forget(blueprints);
    std::mem::forget(board);
}
