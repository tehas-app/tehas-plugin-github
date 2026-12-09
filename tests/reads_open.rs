//! The open laws: the five read realms make a handle and the three
//! write realms still refuse, the ports' `Refused(Unsupported)`, never
//! with a made-up handle (10.2). A read realm's methods keep answering
//! through the funnel whatever they meet, and the write realms' methods
//! refuse, both held by the unit laws of `src/adapter_export.rs`.
//!
//! A handle the guest makes is created through the world's own resource
//! imports: on a native test linkage the bindings ask a resolver
//! registered with `wit_bindgen` for them, which this file supplies
//! with the small table below. The handles are then forgotten: the law
//! asks only whether the opening opens.

use std::ptr::NonNull;
use std::sync::{Mutex, Once};

use github_adapter::adapter_export::{
    BlueprintWrites, Blueprints, Board, CodeHost, CodeHostWrites, Identity, TicketWrites, Tickets,
};
use github_adapter::bindings::exports::tehas::adapter::site::{
    Actor, GuestBlueprintWrites, GuestBlueprints, GuestBoard, GuestCodeHost, GuestCodeHostWrites,
    GuestIdentity, GuestTicketWrites, GuestTickets, Outcome,
};
use github_adapter::bindings::tehas::adapter::outcome::Refusal;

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
    assert!(identity.is_ok(), "the identity realm did not open: {identity:?}");
    assert!(tickets.is_ok(), "the tickets realm did not open: {tickets:?}");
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

/// Each write realm's `open` still refuses: the tickets writes, the
/// blueprint writes and the code host writes answer the ports'
/// `Refused(Unsupported)`, so a write never reads as begun (10.2).
#[test]
fn each_write_realm_still_refuses() {
    install_resolver();
    let by = || Actor::Given(String::new());
    let opened = |name: &str, outcome: OutcomeWord| {
        match outcome {
            Err(o) => assert!(
                matches!(o, Outcome::Refused(Refusal::Unsupported)),
                "{name}: {o:?}"
            ),
            Ok(()) => panic!("{name} opened while it must refuse"),
        }
    };
    opened(
        "the tickets writes",
        <TicketWrites as GuestTicketWrites>::open(by(), String::new())
            .map(|h| {
                std::mem::forget(h);
            })
            ,
    );
    opened(
        "the blueprint writes",
        <BlueprintWrites as GuestBlueprintWrites>::open(by(), String::new())
            .map(|h| {
                std::mem::forget(h);
            })
            ,
    );
    opened(
        "the code host writes",
        <CodeHostWrites as GuestCodeHostWrites>::open(by(), String::new())
            .map(|h| {
                std::mem::forget(h);
            })
            ,
    );
}

/// The refused outcome of an opening, whatever handle it refused to
/// make: the word is the world's own, shared through the outcome
/// interface.
type OutcomeWord = Result<(), Outcome>;
