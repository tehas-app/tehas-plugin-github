//! The write open laws: the three write realms make a handle, the
//! tickets writes, the blueprint writes and the code host writes, bound
//! to the host's instance and actor; the opening asks nothing of the
//! site. Every method on an opened handle answers through its realm
//! module, and each one whose realm has not landed answers the ports'
//! `Refused(Unsupported)` with no request: the unit laws of
//! `src/adapter_export.rs` hold that.
//!
//! A handle the guest makes is created through the world's own resource
//! imports: on a native test linkage the bindings ask a resolver
//! registered with `wit_bindgen` for them, the one of `open_handles`,
//! as `tests/reads_open.rs` does. The handles are then forgotten: the
//! law asks only whether the opening opens.

mod open_handles;

use github_adapter::adapter_export::{BlueprintWrites, CodeHostWrites, TicketWrites};
use github_adapter::bindings::exports::tehas::adapter::site::{
    Actor, GuestBlueprintWrites, GuestCodeHostWrites, GuestTicketWrites,
};
use open_handles::install_resolver;

/// Each write realm's `open` makes a handle, for every actor the host
/// may name: the opening asks nothing of the site, so no request stands
/// behind it and none is made.
#[test]
fn each_write_realm_opens() {
    install_resolver();
    let actors = || {
        vec![
            Actor::Given(String::new()),
            Actor::Given("someone".to_string()),
            Actor::Operator,
        ]
    };
    for by in actors() {
        let tickets = <TicketWrites as GuestTicketWrites>::open(by.clone(), String::new());
        assert!(
            tickets.is_ok(),
            "the tickets writes did not open for {by:?}: {tickets:?}"
        );
        std::mem::forget(tickets);
        let blueprints = <BlueprintWrites as GuestBlueprintWrites>::open(by.clone(), String::new());
        assert!(
            blueprints.is_ok(),
            "the blueprint writes did not open for {by:?}: {blueprints:?}"
        );
        std::mem::forget(blueprints);
        let code_host = <CodeHostWrites as GuestCodeHostWrites>::open(by.clone(), String::new());
        assert!(
            code_host.is_ok(),
            "the code host writes did not open for {by:?}: {code_host:?}"
        );
        std::mem::forget(code_host);
    }
}
