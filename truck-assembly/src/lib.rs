//! Represent CAD assemblies as directed acyclic graphs of reusable parts and subassemblies.
//!
//! In `assy::Assembly`, each node stores a shape and its attributes. Each edge
//! places an instance of a part or subassembly with its own transform and attributes.
//!
//! For example, four wheels can share one shape while each wheel has a different
//! placement. Use `Path::matrix` to compose the transforms along a path.

#![cfg_attr(not(debug_assertions), deny(warnings))]
#![deny(clippy::all, rust_2018_idioms)]
#![warn(
    missing_docs,
    missing_debug_implementations,
    trivial_casts,
    trivial_numeric_casts,
    unsafe_code,
    unstable_features,
    unused_import_braces,
    unused_qualifications
)]

/// Assembly structure
pub mod assy;
/// Abstract DAG structure
pub mod dag;
