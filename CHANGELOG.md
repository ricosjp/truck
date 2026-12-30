# Change Log

The version is of the bottom crate `truck-rendimpl`.

## Unreleased

- Centralize Cargo dependencies in the workspace manifest
- Fix panics in `parameter_division` for a circle scaled so that the tolerance falls below `TOLERANCE` and for a sphere smaller than the tolerance ([#149](https://github.com/ricosjp/truck/issues/149)).

### Latest `cargo upgrade`

2026-12-21

## v0.7

### Additional APIs

- Add `truck-assembly` to represent assemblies as directed acyclic graphs with part attributes and instance transforms.
  - Read STEP assemblies with `Table::step_assy` and write them with `StepDesign::new`.
  - Read part and instance attributes from `PRODUCT` and `NEXT_ASSEMBLY_USAGE_OCCURRENCE`.
- Add `truck-drafting` for 2D drawing, including polylines, circular arcs, Bézier curves, multi-edge connectors, fillets, and chamfers.
- Add single-edge fillets in `truck-shapeops`. Each endpoint must have exactly three incident edges. Continuous fillets across multiple edges are not yet supported.
- Add opt-in repairs in `truck_stepio::r#in::healing`. Apply them to the parsed table before converting a shell.
  - `repair_axis2_placements_3d` repairs degenerate reference directions and normalizes axes. It uses global Y when the default global X is nearly parallel to the Z axis.
  - `convert_conical_surface_angle_from_degrees` converts the semi-angle of a specified cone from degrees to radians.
- Add `builder::vertices` and the `rect`, `circle`, and `cuboid` primitives to `truck-modeling`. `builder::circle_arc` now accepts a tangent at the start point or a point on the arc.
- Add `Face::border_wires` to find shared boundaries between faces. Add the `prelude!`, `wire!`, and `shell!` macros to `truck-topology`.
- Add `truck_base::newton::solve` for Newton iteration.
- Add `truck_base::ders::{CurveDers, SurfaceDers}` to store derivatives up to order 10. Use `ders` on a curve or surface to compute them together. Add `cgmath_extend_traits::abs_ders` for derivatives of a vector's norm.
- Add `prop_assert_near!` and `prop_assert_near2!` for approximate comparisons in property tests.
- Add `ToSameGeometry` and the `SelfSameGeometry` derive macro. Supported conversions include 2D STEP geometry and conversion of an extruded line to a plane.
- Add closest-point and intersection searches for pairs of curves in `truck_geotrait::algo::curve`. Use `algo::surface::search_intersection_parameter` for curve–surface intersections.
- Add `PolynomialCurve` and `PolynomialSurface` under the `polynomial` feature of `truck-geotrait`.
- Add `Plane::xy`, `Plane::yz`, and `Plane::zx` for the coordinate planes.
- Add `Offset` and `NormalField` for offset geometry, `HomotopySurface` for linear interpolation between curves, and `EdgeBlendSurface` for smooth joins.
- Add `RbfSurface`, `RbfContactCurve`, and `ApproxFilletSurface` for rolling-ball fillets.
- Add `BSplineCurve::interpole` and `try_interpole` for interpolation, `quadratic_approximation` for curve approximation, and `least_square` for fitting B-spline curves and surfaces.
- Add `TransformedAttributes` and implement `Transformed<Matrix4>` for `PolygonMesh`.
- Add `Camera::parallel_view_fitting` and `Camera::perspective_view_fitting` to fit a set of points in the view.
- Add `Scene::remove_object_by_id` and `Scene::remove_objects_by_ids` to remove render objects by `RenderID`.

### Updated APIs

- **Breaking** `truck-shapeops` and `truck-js`
  - `truck_shapeops::and` and `truck_shapeops::or` now return `Option<Vec<Solid>>` instead of `Option<Solid>`. The JavaScript bindings now return `Solid[] | undefined`.
  - Each connected component is a separate solid. Cavities stay with the solid that encloses them.
  - An empty result is `Some(vec![])` (`[]` in JavaScript). Failure returns `None` (`undefined` in JavaScript).
  - Custom `ShapeOpsCurve<S>` types must implement `From<IntersectionCurve<BSplineCurve<Point3>, S, S>>`. The intersection leader is now a B-spline.
  - Remove the `step-test` and implicit `truck-stepio` features from `truck-shapeops`. `truck-stepio` is now a dev-dependency. The STEP import test runs even with `--no-default-features`.
- **Breaking** `truck-modeling`
  - Pass a final `division` argument to `builder::rsweep`, its JavaScript binding, and `builder::cone`. Use at least two divisions for a full revolution and at least one for a partial revolution.
  - Builders now work with multiple geometry types, including geometry imported from STEP. Specify the result type when inference is ambiguous, e.g. `let edge: Edge = builder::line(&v0, &v1);`.
  - `Mapped<T>` takes a single transformation. `Sweep`, `MultiSweep`, and `ClosedSweep` take transformation, connector, and output types as generic parameters. Use `GeometricMapping` and `Connector` for custom operations.
  - `Curve::IntersectionCurve` now stores a boxed `Curve` as its leader and two boxed surfaces. Remove uses of `Leader` and `Curve::to_bspline_leader`. Import `PolylineCurve` directly from `truck_polymesh`.
- **Breaking** `truck-stepio`
  - `truck_stepio::r#in::ruststep` now re-exports `ruststep` 0.5. Use this re-export or update direct dependencies to 0.5 when passing STEP entities to `Table`.
  - Replace `truck_stepio::r#in::alias` imports with `truck_stepio::r#in::step_geometry`. The variants of `step_geometry::Surface` now hold their values directly. Use `..Default::default()` in `Table` literals to initialize the new entity maps.
  - For a single model, replace `CompleteStepDisplay::new(model, header)` with `StepDisplay::new(header, StepDesign::from_model(model))`. The former `StepDisplay` for individual entities is now `StepDataDisplay`.
  - Replace `StepModels` and its `push_shell` and `push_solid` methods with `StepModel` and `StepDesign`. Collect shell references into one `StepModel` or use an assembly for multiple models.
- **Breaking** `truck-base`
  - Replace `Homogeneous<S>` bounds with `Homogeneous<Scalar = S>`.
  - The `Homogeneous` methods `rat_der`, `rat_der2`, and `rat_cross_der` have been removed. Use the free functions in `cgmath_extend_traits` for rational derivatives. For example, replace `p.rat_der2(d1, d2)` with `rat_der(&[p, d1, d2])`. Use `multi_rat_der` for mixed derivatives and `rat_ders` or `multi_rat_ders` for all orders at once.
  - Replace `V: TangentSpace<S, Space = P>` with `P: EuclideanSpace<Scalar = S, Diff = V>`.
  - Implement `DIM` and `from_vec` for custom `ControlPoint` types. Both the point and its `Diff` must support indexing and mutable indexing by `usize`.
  - Implement `dimension(self) -> usize` for custom `bounding_box::Bounded` types.
- **Breaking** `truck-geotrait` and `truck-derivers`
  - Implement `der_n` for `ParametricCurve` and `der_mn` for `ParametricSurface`. Both traits require `Vector: Zero + Copy`. The derive macros also generate these methods and `ders`. Bring `CurveDers` and `SurfaceDers` into scope when deriving the respective traits.
  - The unit type `()` no longer implements the parametric and bounded curve and surface traits or `IncludeCurve<()>`.
  - Replace `algo::surface::search_parameter2d` and `search_parameter3d` with `algo::surface::search_parameter`. Both it and `search_nearest_parameter` are generic over the point and surface types.
- **Breaking** `truck-geometry`
  - `KnotVec::bspline_basis_functions` and `try_bspline_basis_functions` now take `(degree, der_rank, t)` and produce a `BasisWindow`. Use rank zero for basis values and `to_full_array()` to recover the full vector.
  - `IntersectionCurve<C, S0, S1>` accepts two different surface types. Replace `new_unchecked` with `IntersectionCurve::new(surface0, surface1, leader)` and pass the iteration limit to `search_triple`.
  - Use `surface0_mut`, `surface1_mut`, and `leader_mut` to edit an intersection curve, or `destruct` to recover its parts. The old `editor`, `change_leader`, `tolerance`, and public `double_projection` APIs have been removed.
  - Replace `Line::to_bspline` with `BSplineCurve::from(line)` and `Plane::into_bspline` with `BSplineSurface::from(plane)`. For `Plane::into_nurbs`, convert the resulting B-spline surface to `NurbsSurface<Vector4>`.
  - Import `Invertible` to call `invert` on B-spline and NURBS curves. It now returns `()`. Import `ParametricSurface` to evaluate a NURBS surface and its derivatives.
  - Rename `Processor::constract` to `Processor::contract`. Use `Processor::with_transform` to specify the initial transform.
  - Handle the new `Error::GaussianEliminationFailure` variant in exhaustive matches.
- **Breaking** `truck-meshalgo`
  - Rename `WithPointCloud::collide_with_neiborhood_of` to `collide_with_neighborhood_of`.
- **Breaking** `truck-platform`
  - Replace `Camera::perspective_camera` and `Camera::parallel_camera` with a `Camera` configured via `matrix`, `method`, `near_clip`, and `far_clip`. Use `ProjectionMethod::perspective(fov)` or `ProjectionMethod::parallel(screen_size)` for `method`.
  - Read `camera.method` in place of `camera.projection_type()`. Match on `ProjectionMethod` in place of `ProjectionType`.
  - `truck_platform::wgpu` now re-exports version 31. Pass the adapter, device, and queue directly to `DeviceHandler::new`. The accessors return references to the underlying objects.
- Support STEP output for surfaces of revolution, including `CYLINDRICAL_SURFACE` for lines swept about a parallel axis.
- Use the parameter hint when searching for a point or its nearest point on `UnitCircle`.

### Bug fix

- Improve unions of solids that share part of a planar face ([#57](https://github.com/ricosjp/truck/issues/57), [PR #110](https://github.com/ricosjp/truck/pull/110)). Some coplanar configurations still return `None`.
  - Fix a panic on empty inputs and incorrect results for disjoint solids and inverted shells.
  - Preserve small intersections when removing degenerate loops during face division.
  - Fix cuts through cavities by assigning each hole to its innermost enclosing boundary.
- Return an error from `Table::to_compressed_shell` when a required entity is missing or unsupported. Assign indices only to converted vertices and edges ([#133](https://github.com/ricosjp/truck/issues/133), [#147](https://github.com/ricosjp/truck/issues/147)).
  - Resolve `VERTEX_LOOP` point boundaries without creating an edge wire ([#144](https://github.com/ricosjp/truck/issues/144)).
- Correct STEP import of parabolas and the parameter ranges of 3D hyperbolas ([#132](https://github.com/ricosjp/truck/issues/132)).
- Accept empty lists (`()`) as STEP parameter values and decode doubled apostrophes in STEP strings with `ruststep` 0.5 ([ruststep PR #251](https://github.com/ricosjp/ruststep/pull/251)).
- Fix compilation of `truck-stepio` with only the `in` feature enabled.
- Write distinct STEP entity IDs for the two surfaces of an intersection curve ([PR #129](https://github.com/ricosjp/truck/pull/129)). Apply transforms when exporting cylinders and correct the STEP header description.
- Fix the orientation of converted surfaces of revolution and curve containment checks on transformed surfaces of revolution ([#75](https://github.com/ricosjp/truck/issues/75)).
- Fix circular arc construction and the trimming of consecutive corners in `truck-drafting`. Improve Newton iteration for 2D fillets and use nearest-parameter search at degenerate sharp corners.
- Fix `NormalField` evaluation and its partial derivatives, and correct parameter subdivision when tessellating offset surfaces.
- Check every dimension in `BoundingBox::is_empty` so that disjoint boxes have an empty intersection.
- Fix reads of binary STL files larger than 8 KiB and write a space after `solid` in ASCII STL files.
- Fix gaps in meshes produced by `robust_triangulation` when edges deviate from their supporting surfaces.
- Fix parallel camera zoom in the viewers and the `SceneInfo` layout in the polygon shader.

### Internal Improvements

- Use inline storage for small B-spline basis windows. Reduce the work needed for least-squares fitting.
- Refine surface parameter searches, double projection, and derivative evaluation on intersection curves.
- Improve triangle aspect ratios on general surfaces and reduce memory use in `put_together_same_attrs`.
- Migrate property tests to `#[property_test]` and expand geometry and STEP regression tests.

### Misc

- Update the deterministic hash function in `truck-base`. The same input may yield a different value than in v0.6.
- Disable the `compression` feature of `vtkio`.
- Update the GPU test container, build tasks, and documentation toolchain.
- Fix the example pages on macOS and clarify the origin of the name `truck` in the README.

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
