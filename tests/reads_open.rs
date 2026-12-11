//! The open laws: the five read realms make a handle (10.2); the three
//! write realms' are `tests/writes_open.rs`. A read realm's methods keep
//! answering through the funnel whatever they meet, held by the unit
//! laws of `src/adapter_export.rs`.
//!
//! A handle the guest makes is created through the world's own resource
//! imports: on a native test linkage the bindings ask a resolver
//! registered with `wit_bindgen` for them, which this file supplies
//! with the small table below. The handles are then forgotten: the law
//! asks only whether the opening opens.

use std::ptr::NonNull;
use std::sync::{Mutex, Once};

use github_adapter::adapter_export::{Blueprints, Board, CodeHost, Identity, Tickets};
use github_adapter::bindings::exports::tehas::adapter::site::{
    Actor, GuestBlueprints, GuestBoard, GuestCodeHost, GuestIdentity, GuestTickets,
};

/// The handles the openings made, kept whole for the process: the law
/// reads the opening, not the handle, and a leaked handle of a test is
/// the harmlessness that keeps the table honest.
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
