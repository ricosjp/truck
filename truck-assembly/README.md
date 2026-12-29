# truck-assembly

[![Crates.io](https://img.shields.io/crates/v/truck-assembly.svg)](https://crates.io/crates/truck-assembly) [![Docs.rs](https://docs.rs/truck-assembly/badge.svg)](https://docs.rs/truck-assembly)

`assy::Assembly` represents a CAD assembly as a directed acyclic graph.
Each node stores a shape and its attributes. Each edge places an instance
of a part or subassembly with its own transform and attributes.

For example, four wheels can share one shape while each wheel has a different
placement. Use `Path::matrix` to compose the transforms along a path.
