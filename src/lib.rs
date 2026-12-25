//! The GitHub adapter: tehas's terms answered from GitHub, as the adapter
//! plugin the host vets and runs.
//!
//! The crate has one shape, the component: the pure decision core
//! (`routes` and `corpus`), `transport` as the typed seam to the host's
//! one way out, `bindings` as the world's types and the outcome in the
//! world's words, `wit_shell` as the one module that calls the world's
//! `http.request`, and `adapter_export` as the export of the
//! `tehas:adapter` world. The core and the seam take the world from
//! `bindings`, never from the shell (R8). The recipe is `BUILD.md`; the rules of the world
//! are spec 10.2 and 10.3.
//!
//! The served reads registered with the caller work (tehas-factory#3325)
//! send their `http.request`s through the shell; the readers of their
//! answers, and the rest of the port's answers, join the same way.
//!
//! The writes (tehas-app/tehas-plugin-github#56) leave through one
//! module, `writes_rest`, which sends each write once and builds its
//! body only from the call's words; the export calls one function of a
//! realm module for each write method (`writes_marks`, `writes_tickets`,
//! `writes_blueprints`, `writes_change`). The one marker render the
//! tickets and blueprints realms write by is `markers_edit`.
//!
//! No library crate depends on this one: a program's wiring does.

// No crate-wide prohibition of unsafe code: the two wit-bindgen macro
// calls write extern "C" ABI functions and handles into the bindings and the
// export, under that attribute by construction, so no guest of a world
// could be built under it. No line of this crate's own source carries the
// attribute: the gate of `architecture.toml` measures the text of `src/`
// and holds the count.

// The unit laws replay the recorded exchanges through the transport the
// integration tests share, which names this crate by its own name.
#[cfg(test)]
extern crate self as github_adapter;

pub mod adapter_export;
pub mod answer_size;
pub mod bindings;
pub mod change_links;
pub mod closing;
pub mod corpus;
pub mod credential;
pub mod markers_edit;
pub mod reads_aliases;
pub mod reads_board_lists;
pub mod reads_changes;
pub mod reads_checks;
pub mod reads_delta;
pub mod reads_fetch;
pub mod reads_file;
pub mod reads_filed_by;
pub mod reads_graphql;
pub mod reads_identity;
pub mod reads_label_names;
pub mod reads_lists;
pub mod reads_open_work;
pub mod reads_parts_since;
pub mod reads_rest;
pub mod reads_runs;
pub mod reads_windows;
pub mod reads_work_items;
pub mod routes;
pub mod site_words;
pub mod status;
pub mod table;
pub mod ticket_closers;
pub mod transport;
pub mod web_words;
pub mod wit_shell;
pub mod writes_blueprints;
pub mod writes_change;
pub mod writes_marks;
pub mod writes_propose;
pub mod writes_rest;
pub mod writes_tickets;
