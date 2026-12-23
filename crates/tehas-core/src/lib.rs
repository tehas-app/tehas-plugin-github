//! The sum of `tehas-core`, the one module of it that this repository's
//! component build needs. The file is a copy from the factory's `console/core`
//! at the revision `crates/PROVENANCE` names, kept whole; nothing in it is
//! written fresh. The factory's crate is a workspace member and no build
//! outside the factory takes it, so the module is carried here the way
//! `crates/tehas-ports` carries the ports: by copy, with one owner left
//! where it is.

#![forbid(unsafe_code)]

pub mod sum;
