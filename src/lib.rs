//! The GitHub adapter: tehas's terms answered from GitHub, in one crate
//! with two shapes.
//!
//! Under `component`, the default, it is the adapter plugin the host vets
//! and runs: the pure decision core, `transport` as the typed seam to the
//! host's one way out, `wit_shell` as the one module that calls the
//! world's `http.request`, and `adapter_export` as the export of the
//! `tehas:adapter` world. The recipe is `BUILD.md`; the rules of the world
//! are spec 10.2 and 10.3.
//!
//! Under `native` it is the built-in adapter's source: the same core, and
//! beside it the `gh` and `curl` effect paths, the shim and the runners.
//! The factory's frozen copy (`tehas-factory` `console/github`, deleted by
//! tehas-factory#3327) is what builds that shape today; the feature is the
//! split stated in code, so the modules are one switch apart and not one
//! edit apart when the built-in path retires. The two features are never
//! on together; the build of the plugin is the `component` shape, and the
//! `native` modules take their crates from the factory's workspace.
//!
//! The forge's `GitHub` type answers the terms over an issue's labels and
//! their events, and answers the tickets port over the same reads: its
//! reads run under `native`, and the port's own answers join the component
//! with the caller work (tehas-factory#3325), which is what will start
//! sending real `http.request`s through the shell.
//!
//! No library crate depends on this one: a program's wiring does.

// The prohibition stands for every shape but the component's. The
// component shape carries the wit-bindgen glue that the two macro calls
// write into the shell and the export: extern "C" ABI functions and
// handles, which the macros emit under that attribute by construction,
// so no guest of a world could be built under a whole crate-wide
// prohibition. No line of this crate's own source carries the attribute
// under `component` either: the gate of `architecture.toml` measures the
// text of `src/` and holds the count, and the native shape, where no
// glue is compiled at all, keeps the prohibition whole.
#![cfg_attr(not(feature = "component"), forbid(unsafe_code))]

// The two shapes are alternatives, and the crate refuses the build that
// would mix them: the native effect paths beside the component would
// make the one shell no longer the only way out.
#[cfg(all(feature = "component", feature = "native"))]
compile_error!("component and native are alternatives: no build asks for both shapes at once");

#[cfg(feature = "native")]
mod access;
#[cfg(feature = "component")]
pub mod adapter_export;
#[cfg(feature = "native")]
mod attachments;
#[cfg(any(feature = "component", feature = "native"))]
pub mod corpus;
#[cfg(feature = "native")]
mod curl;
#[cfg(feature = "native")]
mod forge;
#[cfg(feature = "native")]
pub mod gh;
#[cfg(feature = "native")]
pub mod gh_shim;
#[cfg(feature = "native")]
pub mod gh_writes;
#[cfg(feature = "native")]
mod graphql;
#[cfg(feature = "native")]
mod items;
#[cfg(feature = "native")]
pub mod markers;
#[cfg(feature = "native")]
mod port;
#[cfg(feature = "native")]
mod rate;
#[cfg(any(feature = "component", feature = "native"))]
pub mod routes;
#[cfg(feature = "native")]
mod shell;
#[cfg(feature = "native")]
pub mod table;
#[cfg(feature = "native")]
mod ticket;
#[cfg(feature = "native")]
mod tickets;
#[cfg(any(feature = "component", feature = "native"))]
pub mod transport;
#[cfg(feature = "native")]
mod vocabulary;
#[cfg(feature = "component")]
pub mod wit_shell;

#[cfg(feature = "native")]
pub use access::Access;
#[cfg(feature = "native")]
pub use curl::{
    Authorised as AuthorisedCurl, Curl, DOWNLOAD_LIMIT, ENV as CURL_ENV, HOSTS as DOWNLOAD_HOSTS,
};
#[cfg(feature = "native")]
pub use forge::{read_events, Approval, ForgeError, GitHub, LabelEvent};
#[cfg(feature = "native")]
pub use gh::host_gh;
#[cfg(feature = "native")]
pub use port::{
    project_of, GitHubSite, MakeRunner, PeopleClient, Person, Trade, WORKFLOW_RUNS_FORBIDDEN,
};
