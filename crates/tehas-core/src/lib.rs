//! The few pure rules of `tehas-core` that this repository's component
//! build needs. Each item is a copy from the factory's `console/core` at
//! the revision `dist/PROVENANCE` names, kept whole; nothing here is written
//! fresh. The factory's crate is a workspace member and no build outside
//! the factory takes it, so these rules are carried here the way
//! `crates/tehas-ports` carries the ports: by copy, with one owner left
//! where it is.

#![forbid(unsafe_code)]

pub mod retry;
pub mod sum;
pub mod text;
