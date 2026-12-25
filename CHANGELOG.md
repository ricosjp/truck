# Change Log

The version is of the bottom crate `truck-rendimpl`.

## Unreleased

- Fix `parameter_division` of circles and spheres panicking for a tolerance far smaller than the radius, and of a sphere smaller than the tolerance ([#149](https://github.com/ricosjp/truck/issues/149)).
- Return a STEP conversion error when a shell requires a missing or unsupported entity, and assign indices only to converted vertices and edges ([#133](https://github.com/ricosjp/truck/issues/133)).
- Add opt-in STEP placement and cone angle healing.
- **Breaking** `truck_shapeops::and` and `truck_shapeops::or` now return `Option<Vec<Solid>>` instead of `Option<Solid>`. The JavaScript bindings now return `Solid[] | undefined`.
  - Each connected component is a separate solid. Cavities stay with the solid that encloses them.
  - An empty result is `Some(vec![])` (`[]` in JavaScript). Failure returns `None` (`undefined` in JavaScript).
- Improve unions of solids that share part of a planar face ([#57](https://github.com/ricosjp/truck/issues/57), [PR #110](https://github.com/ricosjp/truck/pull/110)). Some coplanar configurations still return `None`.
- Fix a panic on empty inputs and incorrect results for disjoint solids and inverted shells.
- Preserve small intersections when removing degenerate loops during face division.
- Fix cuts through cavities by assigning each hole to its innermost enclosing boundary.
- Upgrade `cargo-doc`.
- Fix some bugs reported on GitHub.
- Remove `compression` feature from `vtkio`.
- Improve `BSplineXXX::least_square`.
- Add `BSplineXXX::least_square`.
- Fix `corner_ops_all`.
- Add `EdgeBlendSurface`.
- Using `hint` of `UnitCircle::search_{nearest}_parameter`.
- Add multi edge connectors in `truck-drafting::draw`.
- Add a space after "solid" in STL ASCII format.
- Fix `truck_geotrait::algo::surface::parameter_division`.
- Make `MAX_DER_ORDER = 10`.
- Fix `NormalField::subs, uder, vder`.
- Update the deterministic hash function.
- Implement `Offset` geometry.
- Remove render object by `RenderID`.
- Fix example pages for working on Mac.
- Make all `proptest!` `#[property_test]`.
- Fix and renewal tests in `truck-geotrait`.
- Fix fillet's newton function.
- Use `search_nearest_parameter` for fillet of degenerate sharp corner.
- Fix bugs and add test for `draw::circle_arc`.
- Implement `ToSameGeometry` for STEP 2D geometries.
- Create 2D-handling crate `truck-drafting`.
- Fix implementation of `ToSameGeometry<Surface>` for `RevolutedCurve<Curve3D>`. 
- Add tangent-based constraint support to circular arc construction in `truck-modeling`
- Add `BasisWindow` to simplify and centralize basis-function range handling.
- Fix non intersect bboxes has invalid intersects.
- Fix syntax error when reading binary STL > 8192b.
- Fillet for a single edge.
- Write assembly to step file.
- In the README, we clarified that the subtitle is the origin of the name “truck,” and changed all instances of the term in the main text to `truck`.
- Get more precise part attributions from `Product` and `NextAssemblyUsageOccurrence`.
- Add the variable `division` to `truck_modeling::builder::rsweep`.
- Renew DAG structure.
- Fix spell and replace `Fn` to `FnMut`.
- Read assembly from step file.
- Implement assembly structure handler `truck-assembly`.
- Downgrade `cargo` for `cargo doc`. cf: https://github.com/rust-lang/rust/issues/148431
- Update docker container and `Makefile.toml` for `gpu-test`.
- Update docker container `gpu-test`
- Fix step output of `CylindricalSurface`.
- Remove `Arc` from the members of `DeviceHandler`.
- Implement `border_wires` for `Face`.
- Implement `From` and `ToSameGeometry` from `ExtrudeCurve<Line<Point3>, Vector3>` to `Plane`.
- Fix comparative phrasing.
- Fix `SceneInfo` in `polygon.wgsl`.
- Upgrade wgpu v26.
- Approximation of `RbfSurface` by `ApproxFilletSurface`.
- Align mesh aspects of general surfaces tessellation.
- Refactoring: `intersection_curve` and `Homogeneous`.
- Implement `CurveDers` and `SurfaceDers`.
- Loosened `cut_random_test` requirements.
- Higher order derivations.
- Renew `Camera`.
- Constant allocation for faster B-spline basis function.
- New implementation for `search_parameter`.
- Add `RbfSurface`.
- Add `prop_assert_near` for `proptest` integration.
- Primitives: rect, circle, and cuboid.
- The zoom of the parallel camera has been made to work.
- Minor change.
- Fix some typos.
- Saving memory of `put_together_same_attrs`.
- Closed mesh with `robust_triangluation`.
- Implement `Transformed<Matrix4>` for `PolygonMesh`.
- Fix some step output.
- `cargo upgrade -i`
- Create `CYLINDRICAL_SURFACE` by `builder::rsweep`.
- Step output for specified revoluted surface.
- Remove `println` for debugging.
- Generalize `truck_modeling::builder` for apply step parsed geometries.
- Review of the specifications for `IntersectionCurve`.
- Fix STEP header description.
- Fix some typos.
- Implement `BSplineCurve::interpole`.
- Implement `search_intersection_parameter` between surface and curve.
- Add macros: `wire` and `shell`.
- Strict derivation and `search_parameter` of `IntersectionCurve`.
- Prototyping for fillet surface with NURBS geometry.
- Implement abstract newton method.
- Minor correction of `double_projection`.
- Update algorithm of `double_projection`.
- More improve of `truck_geotrait::algo::surface::search_parameter`.
- Simplify `truck_geotrait::algo::surface::search_parameter`.
- Add the macro `truck_topology::prelude!`.

### Latest `cargo upgrade`

2026-12-21

## v0.6

### Additional APIs

- `truck_stepio::in` has been released!
  - Parse some geometries: B-spline, NURBS, elementary geometries, and so on.
  - Parse topologies: shell and solid.
  - JS wrappers.
- Implement `robust_triangulation`, trimming meshes by `SearchNearestParameter`.
- Output meshes by vtk formats.
- Split closed edges and faces, loaded from STEP (generated by other CAD systems).
- Calculate volume and center of the gravity of `PolygonMesh`.
- Derive macros for implementing `StepLength` and `DisplayByStep`.
- `area` and `include` function for a domain with several polyline boundaries.

### Updated APIs

- Add "periodic" identifier to `ParametricCurve` and `ParametricSurface`.
- Remove the `Invertible` constraint from tessellating traits.
- Features has been set up to use each module in `truck-meshalgo` separately.
- Non-bounded parameter ranges has been supported. Updates `ParametricXXX` and `BoundedXXX`.
- Derive macros in `truck-derivers` are supported for cases with generics.
- Implement `SearchNearestParameter` for `Processor`.
- Expanded coverage of tessellation API.
  - Enabled meshing when the boundary is not closed in the parameter space.
  - Add tessellate test with ABC Dataset.
- Improve `put_together_each_attrs`.
  - Add an argument to `put_together_each_attrs` to specify the tolerance.
  - Transitive clustering instead of spatial partitioning by rounding
- Improve `Shell::face_adjacency`: Common edges are now also retrieved.

### Bug fix

- Change the precision of floating point numbers when outputting STEP files.
- Updates `SearchNearestParameter` for `RevolutedCurve`.
- Fix a bug on partial `rsweep` with a negative angle.
- Add a private function `spade_round` for fixing insert error.

### Internal Improvements

- Replace `Mutex` and `Arc` more faster and compact mem.
- Refactor and renew test for `truck_modeling::geom_impl` by `proptest`.
- Add tests for traits in `truck_modeling::topo_traits`.
- Implementation for closed surface tessellation.
- Implelment `AsRef`, `Borrow`, and `Extend` for `Wire` and `Shell`.

### Misc

- Changed some naming conventions to Rust standards.
  - Make some struct naming canonical. ex: NURBSCurve -> NurbsCurve.
  - Remove `get_` prefix from `Vertex::get_point`, `Edge::get_curve`, and `Face::get_surface`.
- Put `truck_geometry::prelude` for resolve multiple re-export.
- Tutorial for v0.6 series has been released.

## v0.5

### Additional APIs

- derive macros for geometric traits [`truck-geoderive`](truck-geoderive)
- step output of open shell, worlds including several models, and `IntersectionCurve`
- parallel iterators for topological structures
- direct tessellation of `CompressedShell` and `CompressedSolid`
- direct serialization for topological data structures.
- cubic B-spline approximation
- `builder::try_wire_homotopy`
- `Solid::cut_face_by_edge`
- `Face::edge_iter` and `Face::vertex_iter`
- `IntersectionCurve` between `Plane`s can now be converted to `Line`.
- `Camera::ray`
- `EntryMap`

### Updated APIs

- `MeshableShape::triangulation`
- the Euler operations
- `Face::cut_by_edge`
- Refactoring `Search(Nearest)Parameter`.

### Bug fix

- The orientation of the normal of `builder::try_attach_plane`.
- `Shell::singular_vertices`
- binary STL output of `PolygonMesh`

### Internal Improvements

- Data integrity check during deserialization of `KnotVec`, `BSplineCurve`, and all structs constructed by `try_new`.
- Improve meshing algorithm by parallelization.
- Intersection curve with B-spline leader.
- Implement some geometric traits for `TrimmedCurve`, `UnitHyperbola` and `UnitParabola`.
- Use Line in modeling and simplify output shape of tsweep.

### Misc

- Make `TextureFormat` of surfaces `BrgaU8norm`.
- Add an example with several boundaries.
- Updates `wgpu` to `v0.14`
- Updates `spade` to `v2`.
- Change the profile of `truck-js` and remove dependencies to `wee_alloc`.

## v0.4

- The first version of `truck-stepio` has been released! One can output shapes modeled by `truck-modeling`.
- WGSL utility `math.wgsl` has been released! One can calculate invert matrices and rotation matrices.
- The processing related to linear algebra has been isolated from `truck-base` to [`matext4cgmath`](https://crates.io/crates/matext4cgmath).
- New mesh filter `Subdivision::loop_subdivision` was implemented in `truck-meshalgo`!
- In `truck-geotrait`, the trait `ParametricCurve` is decomposed into `ParametricCurve` and `BoundedCurve`.
- The method `swap_vertex` has been added to `WireFrameInstance`.
- Geometric traits has been derived to `Box`.
- Some specified geometries has been added for STEP I/O
- Comparing `BoundingBox` by inclusion relationship.
- In order to make meshing reproducible, we decided to implement random perturbations by means of a deterministic hash function.
- Some lints has been added.

## v0.3

- Specified surface for STEP I/O and modeling revolved sphere and cone.
  - In `truck-base`, the trait `Surface` is decomposed into `ParametricSurface`, `BoundedSurface`, `IncludeCurve` and `Invertible`.
  - In `truck-geometry`, specified surface, `Plane` and `Sphere`, and some decorators are prepared.
- STL handling module `stl` in `truck-polymesh`.
- In `truck-rendimpl`, wireframe for polygon.
  - Abort traits `Shape` and `Polygon`, and add new traits `IntoInstance` and `TryIntoInstance`.
- Applied wgpu v0.11 and made all shaders WGSL, including shaders for test. Now, all dependence on cmake has been removed!
  - The sample code `glsl-sandbox` becomes `wgsl-sandbox`. You can easily experience WGSL shading.
- Split `truck-base::geom_trait` into `truck-geotrait` and added some algorithms `algo`. Some methods in curves and surfaces were standardized.
- Added a new crate `truck-meshalgo`. Moved the polygon processing algorithm from polymesh to meshalgo.
- Added a new CAD meshing algorithm. Meshing trimmed surfaces. The same edge is made into the same polyline. A solid is made into a closed polygon.
- Added some meshing algorithms, including mesh collision.
- `ShapeInstance` has been removed. Tessellation should be done in advance by `truck-meshalgo` when drawing the modeled shape.
- `BSplineCurve<Point3>` was made to be `ParametricCurve3D`. Conflicts related to methods `subs` have been resolved.
- Added a new crate `truck-shapeops`, which provides solid boolean operator functions: `and` and `or`.
- Added a new crate `truck-js`, which provides wasm bindings of CAD APIs. (not released to crates.io)

## v0.2

### v0.2.1

- a small behavior change: [`NormalFilters::add_smooth_normals`](https://docs.rs/truck-polymesh/0.2.1/truck_polymesh/prelude/trait.NormalFilters.html#tymethod.add_smooth_normals).
- fix a bug: [`Splitting::into_components`](https://docs.rs/truck-polymesh/0.2.1/truck_polymesh/prelude/trait.Splitting.html#tymethod.into_components).
- an internal change: [`RenderID::gen`](https://docs.rs/truck-platform/0.2.1/truck_platform/struct.RenderID.html#method.gen).

### v0.2.0

- made `truck-polymesh` stable (well-tested and safety)
  - The member variables of [`PolygonMesh`](https://docs.rs/truck-polymesh/0.2.0/truck_polymesh/struct.PolygonMesh.html) becomes private.  
    - Destructive changes to the mesh are provided by [`PolygonMeshEditor`](https://docs.rs/truck-polymesh/0.2.0/truck_polymesh/polygon_mesh/struct.PolygonMeshEditor.html), which checks the regularity of the mesh at dropped time.
  - Mesh handling algorithms are now a public API.
    - The hidden structure `MeshHandler` was abolished and algorithms are managed as traits.
    - You can use them by importing [`truck_polymesh::prelude::*`](https://docs.rs/truck-polymesh/0.2.0/truck_polymesh/prelude/index.html).
- improved `truck-rendimpl` for higher performance and better usability
  - Wire frame rendering for shapes are now available.
    - One can create [`WireFrameInstance`](https://docs.rs/truck-rendimpl/0.2.0/truck_rendimpl/struct.WireFrameInstance.html) by [`InstanceCreator::create_wire_frame_instance`](https://docs.rs/truck-rendimpl/0.2.0/truck_rendimpl/struct.InstanceCreator.html#method.create_wire_frame_instance).
    - Try to run `cargo run --example wireframe`.
  - [`InstanceDescriptor`](https://docs.rs/truck-rendimpl/0.1.5/truck_rendimpl/struct.InstanceDescriptor.html) is separated into [`PolygonInstanceDescriptor`](https://docs.rs/truck-rendimpl/0.2.0/truck_rendimpl/struct.PolygonInstanceDescriptor.html) and [`ShapeInstanceDescriptor`](https://docs.rs/truck-rendimpl/0.2.0/truck_rendimpl/struct.ShapeInstanceDescriptor.html).
    - One can specify the precision of meshing faces by `ShapeInstanceDescriptor::mesh_precision`.
    - The old `InstanceDescriptor` is renamed to [`InstanceState`](https://docs.rs/truck-rendimpl/0.2.0/truck_rendimpl/struct.InstanceState.html).
    - The descriptor for wire frames is [`WireFrameInstanceDescriptor`](https://docs.rs/truck-rendimpl/0.2.0/truck_rendimpl/struct.WireFrameInstanceDescriptor.html).
  - added [`InstanceCreator`](https://docs.rs/truck-rendimpl/0.2.0/truck_rendimpl/struct.InstanceCreator.html) for generating instances.
    - `InstanceCreator` has pre-compiled shader modules as member variables.
    - [`CreateInstance`](https://docs.rs/truck-rendimpl/0.1.5/truck_rendimpl/trait.CreateInstance.html) for `Scene` is abolished.
    - `InstanceCreator` is created by [`Scene::instance_creator`](https://docs.rs/truck-rendimpl/0.2.0/truck_rendimpl/trait.CreatorCreator.html#tymethod.instance_creator).
  - Face-wise rendering of shape is abolished.
    - Now, `ShapeInstance` is one `Rendered` struct.
    - [`RenderFace`](https://docs.rs/truck-rendimpl/0.1.5/truck_rendimpl/struct.RenderFace.html) was abolished.
  - abolished implementations `Clone` for `*Instance`. Use `*Instance::clone_instance`.
  - The texture of `InstanceState` was changed `wgpu::Texture` from `image::DynamicImage`.  
  One can generate `Texture` from `DynamicImage` by [`InstanceCreator::create_texture`](https://docs.rs/truck-rendimpl/0.2.0/truck_rendimpl/struct.InstanceCreator.html#method.create_texture).
- added inherit methods of `truck_geometry::NURBSSurface` from `BSplineSurface`.
- added a feature `serde` to `cgmath` at `truck-base`.
  - remove the explicit dependency to `cgmath` from `truck-polymesh`.
  - plans to add `nalgebra` as an alternative backend (unreleased in this version).
- abolished [`truck_platform::RenderID::default`](https://docs.rs/truck-platform/0.1.0/truck_platform/struct.RenderID.html#impl-Default) and added [`RenderID::gen`](https://docs.rs/truck-platform/0.2.0/truck_platform/struct.RenderID.html#method.gen).
- added [`Error`](https://docs.rs/truck-modeling/0.2.1/truck_modeling/errors/enum.Error.html) to `truck_modeling`.
- made [`truck_topology::CompressedShell`](https://docs.rs/truck-topology/0.2.0/truck_topology/struct.CompressedShell.html) public API and added [`truck_topology::CompressedSolid`](https://docs.rs/truck-topology/0.2.0/truck_topology/struct.CompressedSolid.html).

## v0.1

### v0.1.5

- changed a behavior of [`truck_topology::try_add_boundary`](https://docs.rs/truck-topology/0.1.1/truck_topology/struct.Face.html#method.try_add_boundary) and [`truck_topology::add_boundary`](https://docs.rs/truck-topology/0.1.1/truck_topology/struct.Face.html#method.add_boundary).
  - flip the boundary over when adding a boundary to a face with a flipped orientation
  - renew the id of the face which was added boundary

### v0.1.4

- add a method: `truck_rendimpl::*Instance::clone_instance`
- `Clone::clone for *Instance` is deprecated, and will be abolished in v0.2.

### v0.1.3

- fixed two bugs
  - [`truck_modeling::builder::homotopy`](https://docs.rs/truck-modeling/0.1.3/truck_modeling/builder/fn.homotopy.html), the vertices were in the wrong order.
  - [`truck_modeling::Mapped for Shell`](https://docs.rs/truck-modeling/0.1.3/truck_modeling/topo_traits/trait.Mapped.html#impl-Mapped%3CP%2C%20C%2C%20S%3E-for-Shell%3CP%2C%20C%2C%20S%3E), the orientation of surface was wrong.

### v0.1.2

- fixed a bug: [`truck_modeling::builder::try_attach_plane`](https://docs.rs/truck-modeling/0.1.2/truck_modeling/builder/fn.try_attach_plane.html), the orientation of plane was incorrect.

### v0.1.1

- fixed a bug: [`truck_modeling::builder::rsweep`](https://docs.rs/truck-modeling/0.1.1/truck_modeling/builder/fn.rsweep.html), the boundary was incorrect.

### v0.1.0

- first version
