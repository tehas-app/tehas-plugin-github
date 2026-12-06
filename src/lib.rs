//! The GitHub adapter: tehas's terms answered from GitHub through `gh`.
//!
//! It holds the GitHub side of the forge, the `GitHub` type with the forge's
//! terms over an issue's labels and their events, and answers the tickets
//! port, `Tickets` and `TicketWrites` of `tehas-ports`, over the same reads.
//! [`GitHubSite`] is its `Site`, the factory of those handles.
//! [`Curl`] is its one way to GitHub with no credential, for
//! `Actor::Anonymous`'s reads of a public project: the API host alone, and
//! for a release file's download exactly the [`DOWNLOAD_HOSTS`].
//! [`tehas_core::forge::GhRunner`] and [`tehas_core::forge::Bounded`] stay
//! in core while other crates call them. [`host_gh`] names the host's own
//! gh once: a program's wiring builds its runners and reads from it and
//! spells the word nowhere else.
//!
//! No library crate depends on this one: a program's wiring does, the one
//! place `architecture.toml`'s `adapter-wiring` check allows.
//!
//! # The move: this copy is frozen (#3326, Q1)
//!
//! The GitHub adapter is built as a WebAssembly component against
//! `tehas:adapter`, and its home from the move is the plugin repo,
//! `tehas-app/tehas-plugin-github`: one owner there, and the plugin repo's
//! docs say so. This copy stays only until #3327 deletes it. It is the thin
//! caller and the source of the two facts the factory keeps checking — the
//! port mapping `xtask routes` renders, whose bytes the plugin's
//! `dist/routes.json` must be, and the request the adapter's one
//! `http.request` carries — and nothing is added here that does not serve
//! those. A fix the component needs is filed and landed in the plugin repo
//! first and copied here after, never the other way round; a new read,
//! write or origin is the plugin repo's to open.

#![forbid(unsafe_code)]

mod access;
mod attachments;
pub mod corpus;
mod curl;
mod forge;
#[cfg(feature = "fuzzing")]
#[doc(hidden)]
pub mod fuzz_hooks;
#[cfg(feature = "fuzzing")]
#[doc(hidden)]
pub mod fuzz_targets;
pub mod gh;
pub mod gh_shim;
pub mod gh_writes;
mod graphql;
mod items;
pub mod markers;
mod port;
mod rate;
pub mod routes;
mod shell;
pub mod table;
mod ticket;
mod tickets;
pub mod transport;
mod vocabulary;

pub use access::Access;
pub use curl::{
    Authorised as AuthorisedCurl, Curl, DOWNLOAD_LIMIT, ENV as CURL_ENV, HOSTS as DOWNLOAD_HOSTS,
};
pub use forge::{read_events, Approval, ForgeError, GitHub, LabelEvent};
pub use gh::host_gh;
pub use port::{
    project_of, GitHubSite, MakeRunner, PeopleClient, Person, Trade, WORKFLOW_RUNS_FORBIDDEN,
};
