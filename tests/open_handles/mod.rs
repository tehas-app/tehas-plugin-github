//! The world's resource imports on a native test linkage: a small table
//! that holds the handles the openings make, for the open laws of
//! `tests/reads_open.rs` and `tests/writes_open.rs`.

use std::ptr::NonNull;
use std::sync::{Mutex, Once};

/// The handles the openings made, kept whole for the process: a law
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
pub fn install_resolver() {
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
