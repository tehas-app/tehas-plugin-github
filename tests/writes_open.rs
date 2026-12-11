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
//! registered with `wit_bindgen` for them, which this file supplies
//! with the small table below, as `tests/reads_open.rs` does. The
//! handles are then forgotten: the law asks only whether the opening
//! opens.

use std::ptr::NonNull;
use std::sync::{Mutex, Once};

use github_adapter::adapter_export::{BlueprintWrites, CodeHostWrites, TicketWrites};
use github_adapter::bindings::exports::tehas::adapter::site::{
    Actor, GuestBlueprintWrites, GuestCodeHostWrites, GuestTicketWrites,
};

/// The handles the openings made, kept whole for the process.
static TABLE: Mutex<Vec<usize>> = Mutex::new(Vec::new());

/// The world's own resource answers for a native linkage: the new keeps
/// the representation and names it by its place, the rep reads the
/// place back, and the drop leaves the law's handles (forgotten) alone.
unsafe extern "C" fn resource_new(val: *mut u8) -> i32 {
    let mut table = TABLE.lock().unwrap_or_else(|p| p.into_inner());
    table.push(val as usize);
    // The canonical ABI reserves 0 and the top handle; the table names
    // its places from one up.
    table.len() as i32
}

unsafe extern "C" fn resource_rep(handle: i32) -> *mut u8 {
    let table = TABLE.lock().unwrap_or_else(|p| p.into_inner());
    table[handle as usize - 1] as *mut u8
}

unsafe extern "C" fn resource_drop(_handle: i32) {}

/// The resolver, installed once for the test binary.
fn install_resolver() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        // SAFETY: the three functions below answer exactly the three
        // canonical resource intrinsics the bindings ask for a guest
        // handle, with the shapes the shim declares, and the table
        // lives as long as the process.
        unsafe {
            wit_bindgen::rt::register_import_resolver(|module, name| {
                if !module.starts_with("[export]") {
                    return None;
                }
                let f: unsafe extern "C" fn(*mut u8) -> i32 = resource_new;
                let r: unsafe extern "C" fn(i32) -> *mut u8 = resource_rep;
                let d: unsafe extern "C" fn(i32) = resource_drop;
                match name {
                    n if n.starts_with("[resource-new]") => NonNull::new(f as *mut ()),
                    n if n.starts_with("[resource-rep]") => NonNull::new(r as *mut ()),
                    n if n.starts_with("[resource-drop]") => NonNull::new(d as *mut ()),
                    _ => None,
                }
            });
        }
    });
}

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
