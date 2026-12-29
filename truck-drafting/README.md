# truck-drafting

[![Crates.io](https://img.shields.io/crates/v/truck-drafting.svg)](https://crates.io/crates/truck-drafting) [![Docs.rs](https://docs.rs/truck-drafting/badge.svg)](https://docs.rs/truck-drafting)

Build 2D CAD profiles from lines, circular arcs, and Bézier curves with the
`draw` module. Use `corner::fillet` to round a corner or `corner::chamfer`
to bevel it. To treat every corner of a wire, use `corner::fillet_all` or
`corner::chamfer_all`.
