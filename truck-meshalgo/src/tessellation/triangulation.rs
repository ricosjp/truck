#![allow(clippy::many_single_char_names)]

use super::*;
use crate::filters::NormalFilters;
use crate::Point2;
use array_macro::array;
use handles::FixedVertexHandle;
use itertools::Itertools;
use rustc_hash::FxHashMap as HashMap;
use std::borrow::Cow;

#[cfg(not(target_arch = "wasm32"))]
use rayon::prelude::*;

type SPoint2 = spade::Point2<f64>;
type Cdt = ConstrainedDelaunayTriangulation<SPoint2>;
type MeshedShell = Shell<Point3, PolylineCurve, Option<PolygonMesh>>;
type MeshedCShell = CompressedShell<Point3, PolylineCurve, Option<PolygonMesh>>;

pub(super) trait SP<S>:
    Fn(&S, Point3, Option<(f64, f64)>) -> Option<(f64, f64)> + Parallelizable {
}
impl<S, F> SP<S> for F where F: Fn(&S, Point3, Option<(f64, f64)>) -> Option<(f64, f64)> + Parallelizable {}

pub(super) fn by_search_parameter<S>(
    surface: &S,
    point: Point3,
    hint: Option<(f64, f64)>,
) -> Option<(f64, f64)>
where
    S: MeshableSurface,
{
    surface
        .search_parameter(point, hint, 100)
        .or_else(|| surface.search_parameter(point, None, 100))
}

pub(super) fn by_search_nearest_parameter<S>(
    surface: &S,
    point: Point3,
    hint: Option<(f64, f64)>,
) -> Option<(f64, f64)>
where
    S: RobustMeshableSurface,
{
    surface
        .search_parameter(point, hint, 100)
        .or_else(|| surface.search_parameter(point, None, 100))
        .or_else(|| surface.search_nearest_parameter(point, hint, 100))
        .or_else(|| surface.search_nearest_parameter(point, None, 100))
}

/// Tessellates faces
#[cfg(not(target_arch = "wasm32"))]
pub(super) fn shell_tessellation<'a, C, S>(
    shell: &Shell<Point3, C, S>,
    tol: f64,
    sp: impl SP<S>,
) -> MeshedShell
where
    C: PolylineableCurve + 'a,
    S: PreMeshableSurface + 'a,
{
    let vmap: HashMap<_, _> = shell
        .vertex_par_iter()
        .map(|v| (v.id(), v.mapped(Point3::clone)))
        .collect();
    let eset: HashMap<_, _> = shell.edge_par_iter().map(move |e| (e.id(), e)).collect();
    let edge_map: HashMap<_, _> = eset
        .into_par_iter()
        .map(move |(id, edge)| {
            let v0 = vmap.get(&edge.absolute_front().id()).unwrap();
            let v1 = vmap.get(&edge.absolute_back().id()).unwrap();
            let curve = edge.curve();
            let poly = PolylineCurve::from_curve(&curve, curve.range_tuple(), tol);
            (id, Edge::debug_new(v0, v1, poly))
        })
        .collect();
    let create_edge = |edge: &Edge<Point3, C>| -> Edge<_, _> {
        let new_edge = edge_map.get(&edge.id()).unwrap();
        match edge.orientation() {
            true => new_edge.clone(),
            false => new_edge.inverse(),
        }
    };
    let create_boundary =
        |wire: &Wire<Point3, C>| -> Wire<_, _> { wire.edge_iter().map(create_edge).collect() };
    let create_face = move |face: &Face<Point3, C, S>| -> Face<_, _, _> {
        let wires: Vec<_> = face
            .absolute_boundaries()
            .iter()
            .map(create_boundary)
            .collect();
        shell_create_polygon(&face.surface(), wires, face.orientation(), tol, &sp)
    };
    shell.face_par_iter().map(create_face).collect()
}

/// Tessellates faces
#[cfg(any(target_arch = "wasm32", test))]
pub(super) fn shell_tessellation_single_thread<'a, C, S>(
    shell: &'a Shell<Point3, C, S>,
    tol: f64,
    sp: impl SP<S>,
) -> MeshedShell
where
    C: PolylineableCurve + 'a,
    S: PreMeshableSurface + 'a,
{
    use truck_base::entry_map::FxEntryMap as EntryMap;
    use truck_topology::Vertex as TVertex;
    let mut vmap = EntryMap::new(
        move |v: &TVertex<Point3>| v.id(),
        move |v| v.mapped(Point3::clone),
    );
    let mut edge_map = EntryMap::new(
        move |edge: &'a Edge<Point3, C>| edge.id(),
        move |edge| {
            let vf = edge.absolute_front();
            let v0 = vmap.entry_or_insert(vf).clone();
            let vb = edge.absolute_back();
            let v1 = vmap.entry_or_insert(vb).clone();
            let curve = edge.curve();
            let poly = PolylineCurve::from_curve(&curve, curve.range_tuple(), tol);
            Edge::debug_new(&v0, &v1, poly)
        },
    );
    let mut create_edge = move |edge: &'a Edge<Point3, C>| -> Edge<_, _> {
        let new_edge = edge_map.entry_or_insert(edge);
        match edge.orientation() {
            true => new_edge.clone(),
            false => new_edge.inverse(),
        }
    };
    let mut create_boundary = move |wire: &'a Wire<Point3, C>| -> Wire<_, _> {
        wire.edge_iter().map(&mut create_edge).collect()
    };
    let create_face = move |face: &'a Face<Point3, C, S>| -> Face<_, _, _> {
        let wires: Vec<_> = face
            .absolute_boundaries()
            .iter()
            .map(&mut create_boundary)
            .collect();
        shell_create_polygon(&face.surface(), wires, face.orientation(), tol, &sp)
    };
    shell.face_iter().map(create_face).collect()
}

/// Tessellates faces
pub(super) fn cshell_tessellation<'a, C, S>(
    shell: &CompressedShell<Point3, C, S>,
    tol: f64,
    sp: impl SP<S>,
) -> MeshedCShell
where
    C: PolylineableCurve + 'a,
    S: PreMeshableSurface + 'a,
{
    let vertices = shell.vertices.clone();
    let tessellate_edge = |edge: &CompressedEdge<C>| {
        let curve = &edge.curve;
        CompressedEdge {
            vertices: edge.vertices,
            curve: PolylineCurve::from_curve(curve, curve.range_tuple(), tol),
        }
    };
    #[cfg(not(target_arch = "wasm32"))]
    let edges: Vec<_> = shell.edges.par_iter().map(tessellate_edge).collect();
    #[cfg(target_arch = "wasm32")]
    let edges: Vec<_> = shell.edges.iter().map(tessellate_edge).collect();
    let tessellate_face = |face: &CompressedFace<S>| {
        let boundaries = face.boundaries.clone();
        let surface = &face.surface;
        let create_edge = |edge_idx: &CompressedEdgeIndex| match edge_idx.orientation {
            true => Some(edges.get(edge_idx.index)?.curve.clone()),
            false => Some(edges.get(edge_idx.index)?.curve.inverse()),
        };
        let create_boundary = |wire: &Vec<CompressedEdgeIndex>| {
            let wire_iter = wire.iter().filter_map(create_edge);
            PolyBoundaryPiece::try_new(surface, wire_iter, &sp)
        };
        let preboundary: Option<Vec<_>> = boundaries.iter().map(create_boundary).collect();
        let polygon: Option<PolygonMesh> = preboundary.map(|preboundary| {
            let boundary = PolyBoundary::new(preboundary, &surface, tol);
            trimming_tessellation(&surface, &boundary, tol)
        });
        CompressedFace {
            boundaries,
            orientation: face.orientation,
            surface: polygon,
        }
    };
    #[cfg(not(target_arch = "wasm32"))]
    let faces = shell.faces.par_iter().map(tessellate_face).collect();
    #[cfg(target_arch = "wasm32")]
    let faces = shell.faces.iter().map(tessellate_face).collect();
    MeshedCShell {
        vertices,
        edges,
        faces,
    }
}

fn shell_create_polygon<S: PreMeshableSurface>(
    surface: &S,
    wires: Vec<Wire<Point3, PolylineCurve>>,
    orientation: bool,
    tol: f64,
    sp: impl SP<S>,
) -> Face<Point3, PolylineCurve, Option<PolygonMesh>> {
    let preboundary = wires
        .iter()
        .map(|wire: &Wire<_, _>| {
            let wire_iter = wire.iter().map(Edge::oriented_curve);
            PolyBoundaryPiece::try_new(surface, wire_iter, &sp)
        })
        .collect::<Option<Vec<_>>>();
    let polygon: Option<PolygonMesh> = preboundary.map(|preboundary| {
        let boundary = PolyBoundary::new(preboundary, &surface, tol);
        trimming_tessellation(surface, &boundary, tol)
    });
    let mut new_face = Face::debug_new(wires, polygon);
    if !orientation {
        new_face.invert();
    }
    new_face
}

#[derive(Clone, Copy, Debug, derive_more::Deref, derive_more::DerefMut)]
struct SurfacePoint {
    point: Point3,
    #[deref]
    #[deref_mut]
    uv: Point2,
}

impl From<(Point2, Point3)> for SurfacePoint {
    fn from((uv, point): (Point2, Point3)) -> Self { Self { point, uv } }
}

#[derive(Debug, Default, Clone)]
struct PolyBoundaryPiece(Vec<SurfacePoint>);

impl PolyBoundaryPiece {
    fn try_new<S: PreMeshableSurface>(
        surface: &S,
        wire: impl Iterator<Item = PolylineCurve>,
        sp: impl SP<S>,
    ) -> Option<Self> {
        let (up, vp) = (surface.u_period(), surface.v_period());
        let (urange, vrange) = surface.try_range_tuple();
        let mut bdry3d: Vec<Point3> = wire
            .flat_map(|poly_edge| {
                let n = poly_edge.len() - 1;
                poly_edge.into_iter().take(n)
            })
            .collect();
        bdry3d.push(bdry3d[0]);
        let mut previous = None;
        let mut vec = bdry3d
            .into_iter()
            .flat_map(|pt| {
                let (mut u, mut v) = match sp(surface, pt, previous) {
                    Some(hint) => hint,
                    None => return vec![None],
                };
                if let (Some(up), Some((u0, _))) = (up, previous) {
                    u = get_mindiff(u, u0, up);
                }
                if let (Some(vp), Some((_, v0))) = (vp, previous) {
                    v = get_mindiff(v, v0, vp);
                }
                let res = (|| {
                    if let Some((u0, v0)) = previous {
                        if !u0.near(&u) && surface.uder(u0, v0).so_small() {
                            return vec![
                                Some((Point2::new(u, v0), pt).into()),
                                Some((Point2::new(u, v), pt).into()),
                            ];
                        } else if !v0.near(&v) && surface.vder(u0, v0).so_small() {
                            return vec![
                                Some((Point2::new(u0, v), pt).into()),
                                Some((Point2::new(u, v), pt).into()),
                            ];
                        }
                    }
                    vec![Some((Point2::new(u, v), pt).into())]
                })();
                previous = Some((u, v));
                res
            })
            .collect::<Option<Vec<SurfacePoint>>>()?;
        let grav = vec.iter().fold(Point2::origin(), |g, p| g + p.uv.to_vec()) / vec.len() as f64;
        if let (Some(up), Some((u0, _))) = (up, urange) {
            let quot = f64::floor((grav.x - u0) / up);
            vec.iter_mut().for_each(|p| p.x -= quot * up);
        }
        if let (Some(vp), Some((v0, _))) = (vp, vrange) {
            let quot = f64::floor((grav.y - v0) / vp);
            vec.iter_mut().for_each(|p| p.y -= quot * vp);
        }
        let last = *vec.last().unwrap();
        if !vec[0].near(&last) {
            let Point2 { x: u0, y: v0 } = last.uv;
            if surface.uder(u0, v0).so_small() || surface.vder(u0, v0).so_small() {
                vec.push(vec[0]);
            }
        }
        Some(Self(vec))
    }
}

fn abs_diff(previous: f64) -> impl Fn(&f64, &f64) -> std::cmp::Ordering {
    let f = move |x: &f64| f64::abs(x - previous);
    move |x: &f64, y: &f64| f(x).partial_cmp(&f(y)).unwrap()
}
fn get_mindiff(u: f64, u0: f64, up: f64) -> f64 {
    let closure = |i| u + i as f64 * up;
    (-2..=2).map(closure).min_by(abs_diff(u0)).unwrap()
}

#[derive(Debug, Default, Clone)]
struct PolyBoundary(Vec<Vec<SurfacePoint>>);

fn normalize_range(curve: &mut Vec<SurfacePoint>, compidx: usize, (u0, u1): (f64, f64)) {
    let p = curve[0];
    let q = curve[curve.len() - 1];
    let tmp = f64::min(p[compidx], q[compidx]) + TOLERANCE;
    let del = f64::floor((tmp - u0) / (u1 - u0)) * (u1 - u0);
    curve.iter_mut().for_each(|p| p[compidx] -= del);
    let Some(i) = curve
        .iter()
        .position(|p| (curve[0][compidx] - u1) * (p[compidx] - u1) < 0.0)
    else {
        return;
    };
    let mut curve1 = curve.split_off(i + 1);
    curve1.pop();
    curve1.insert(0, curve[i]);
    match curve[0][compidx] < curve[curve.len() - 1][compidx] {
        true => curve1.iter_mut(),
        false => curve.iter_mut(),
    }
    .for_each(|p| p[compidx] -= u1 - u0);
    curve1.append(curve);
    *curve = curve1;
}

fn loop_orientation(curve: &[SurfacePoint]) -> bool {
    curve
        .iter()
        .circular_tuple_windows()
        .fold(0.0, |sum, (p, q)| sum + (q.x + p.x) * (q.y - p.y))
        > 0.0
}

impl PolyBoundary {
    fn new(pieces: Vec<PolyBoundaryPiece>, surface: &impl PreMeshableSurface, tol: f64) -> Self {
        let (mut closed, mut open) = (Vec::new(), Vec::new());
        pieces.into_iter().for_each(|PolyBoundaryPiece(mut vec)| {
            match vec[0].uv.distance(vec[vec.len() - 1].uv) < 1.0e-3 {
                true => {
                    vec.pop();
                    closed.push(vec)
                }
                false => open.push(vec),
            }
        });
        fn connect_edges<P>(vecs: impl IntoIterator<Item = Vec<P>>) -> Vec<P> {
            let closure = |vec: Vec<P>| {
                let len = vec.len();
                vec.into_iter().take(len - 1)
            };
            vecs.into_iter().flat_map(closure).collect()
        }
        match open.len() {
            1 => {
                let mut curve = open.pop().unwrap();
                let p = curve[0];
                let q = curve[curve.len() - 1];
                if let (Some((u0, u1)), Some((v0, v1))) = surface.try_range_tuple() {
                    if p.x < q.x - TOLERANCE {
                        normalize_range(&mut curve, 0, (u0, u1));
                        let p = curve[0];
                        let q = curve[curve.len() - 1];
                        let x = (Point2::new(u0, v1), surface.subs(u0, v1)).into();
                        let y = (Point2::new(u1, v1), surface.subs(u1, v1)).into();
                        let vec0 = polyline_on_surface(surface, q, y, tol);
                        let vec1 = polyline_on_surface(surface, y, x, tol);
                        let vec2 = polyline_on_surface(surface, x, p, tol);
                        closed.push(connect_edges([vec0, vec1, vec2, curve]));
                    } else if q.x < p.x - TOLERANCE {
                        normalize_range(&mut curve, 0, (u0, u1));
                        let p = curve[0];
                        let q = curve[curve.len() - 1];
                        let x = (Point2::new(u1, v0), surface.subs(u1, v0)).into();
                        let y = (Point2::new(u0, v0), surface.subs(u0, v0)).into();
                        let vec0 = polyline_on_surface(surface, q, y, tol);
                        let vec1 = polyline_on_surface(surface, y, x, tol);
                        let vec2 = polyline_on_surface(surface, x, p, tol);
                        closed.push(connect_edges([vec0, vec1, vec2, curve]));
                    } else if p.y < q.y - TOLERANCE {
                        normalize_range(&mut curve, 1, (v0, v1));
                        let p = curve[0];
                        let q = curve[curve.len() - 1];
                        let x = (Point2::new(u0, v0), surface.subs(u0, v0)).into();
                        let y = (Point2::new(u0, v1), surface.subs(u0, v1)).into();
                        let vec0 = polyline_on_surface(surface, q, y, tol);
                        let vec1 = polyline_on_surface(surface, y, x, tol);
                        let vec2 = polyline_on_surface(surface, x, p, tol);
                        closed.push(connect_edges([vec0, vec1, vec2, curve]));
                    } else if q.y < p.y - TOLERANCE {
                        normalize_range(&mut curve, 1, (v0, v1));
                        let p = curve[0];
                        let q = curve[curve.len() - 1];
                        let x = (Point2::new(u1, v1), surface.subs(u1, v1)).into();
                        let y = (Point2::new(u1, v0), surface.subs(u1, v0)).into();
                        let vec0 = polyline_on_surface(surface, q, y, tol);
                        let vec1 = polyline_on_surface(surface, y, x, tol);
                        let vec2 = polyline_on_surface(surface, x, p, tol);
                        closed.push(connect_edges([vec0, vec1, vec2, curve]));
                    }
                }
            }
            2 => {
                let mut curve1 = open.pop().unwrap();
                let mut curve0 = open.pop().unwrap();
                fn end_pts<T: Copy>(vec: &[T]) -> (T, T) { (vec[0], vec[vec.len() - 1]) }
                let ((p0, p1), (q0, q1)) = (end_pts(&curve0), end_pts(&curve1));
                if !p0.x.near(&p1.x) && !q0.x.near(&q1.x) {
                    if let (Some(urange), _) = surface.try_range_tuple() {
                        normalize_range(&mut curve0, 0, urange);
                        normalize_range(&mut curve1, 0, urange);
                    }
                } else if !p0.y.near(&p1.y) && !q0.y.near(&q1.y) {
                    if let (_, Some(vrange)) = surface.try_range_tuple() {
                        normalize_range(&mut curve0, 1, vrange);
                        normalize_range(&mut curve1, 1, vrange);
                    }
                }
                let ((p0, p1), (q0, q1)) = (end_pts(&curve0), end_pts(&curve1));
                let vec0 = polyline_on_surface(surface, p1, q0, tol);
                let vec1 = polyline_on_surface(surface, q1, p0, tol);
                closed.push(connect_edges([curve0, vec0, curve1, vec1]));
            }
            _ => {}
        }
        if !closed.iter().any(|curve| loop_orientation(curve)) {
            if let (Some((u0, u1)), Some((v0, v1))) = surface.try_range_tuple() {
                let p = [
                    (Point2::new(u0, v0), surface.subs(u0, v0)).into(),
                    (Point2::new(u1, v0), surface.subs(u1, v0)).into(),
                    (Point2::new(u1, v1), surface.subs(u1, v1)).into(),
                    (Point2::new(u0, v1), surface.subs(u0, v1)).into(),
                ];
                let vec0 = polyline_on_surface(surface, p[0], p[1], tol);
                let vec1 = polyline_on_surface(surface, p[1], p[2], tol);
                let vec2 = polyline_on_surface(surface, p[2], p[3], tol);
                let vec3 = polyline_on_surface(surface, p[3], p[0], tol);
                closed.push(connect_edges([vec0, vec1, vec2, vec3]));
            }
        }
        Self(closed)
    }

    /// whether `c` is included in the domain with boundary = `self`.
    fn include(&self, c: Point2) -> bool {
        let t = 2.0 * std::f64::consts::PI * HashGen::hash1(c);
        let r = Vector2::new(f64::cos(t), f64::sin(t));
        self.0
            .iter()
            .flat_map(|vec| vec.iter().circular_tuple_windows())
            .try_fold(0_i32, move |counter, (p0, p1)| {
                let a = **p0 - c;
                let b = **p1 - c;
                let s0 = r.x * a.y - r.y * a.x; // v times a
                let s1 = r.x * b.y - r.y * b.x; // v times b
                let s2 = a.x * b.y - a.y * b.x; // a times b
                let x = s2 / (s1 - s0);
                if x.so_small() && s0 * s1 < 0.0 {
                    None
                } else if x > 0.0 && s0 <= 0.0 && s1 > 0.0 {
                    Some(counter + 1)
                } else if x > 0.0 && s0 >= 0.0 && s1 < 0.0 {
                    Some(counter - 1)
                } else {
                    Some(counter)
                }
            })
            .map(|counter| counter > 0)
            .unwrap_or(false)
    }

    /// Whether `c` is included in the domain and at least `margin` away from every boundary
    /// segment.
    fn include_clear(&self, c: Point2, margin: f64) -> bool {
        if !self.include(c) {
            return false;
        }
        if margin <= 0.0 {
            return true;
        }
        self.0
            .iter()
            .flat_map(|vec| vec.iter().circular_tuple_windows())
            .all(|(p0, p1)| {
                let (a, d) = (**p0 - c, **p1 - **p0);
                let t = match d.magnitude2() > 0.0 {
                    true => f64::clamp(-a.dot(d) / d.magnitude2(), 0.0, 1.0),
                    false => 0.0,
                };
                (a + d * t).magnitude() >= margin
            })
    }

    /// The boundary with its parameters multiplied by `scale`.
    fn scaled(&self, scale: Vector2) -> Self {
        let scaled = |p: &SurfacePoint| SurfacePoint {
            point: p.point,
            uv: Point2::new(p.x * scale.x, p.y * scale.y),
        };
        Self(
            self.0
                .iter()
                .map(|vec| vec.iter().map(scaled).collect())
                .collect(),
        )
    }

    /// Inserts points and adds constraint into triangulation.
    fn insert_to(
        &self,
        triangulation: &mut Cdt,
        boundary_map: &mut HashMap<FixedVertexHandle, Point3>,
    ) {
        let poly2tri: Vec<_> = self
            .0
            .iter()
            .flatten()
            .map(|pt| {
                let p = [spade_round(pt.x), spade_round(pt.y)];
                match triangulation.insert(SPoint2::from(p)) {
                    Err(_) => None,
                    Ok(idx) => {
                        boundary_map.insert(idx, pt.point);
                        Some(idx)
                    }
                }
            })
            .collect();
        let mut prev: Option<usize> = None;
        let mut counter = 0;
        self.0
            .iter()
            .map(Vec::len)
            .flat_map(|len| {
                let range = counter..counter + len;
                counter += len;
                range.circular_tuple_windows()
            })
            .for_each(|(i, j)| {
                let Some(vj) = poly2tri[j] else { return };
                if let Some(p) = prev {
                    let Some(v) = poly2tri[p] else { return };
                    if triangulation.can_add_constraint(v, vj) {
                        triangulation.add_constraint(v, vj);
                        prev = None;
                    }
                } else {
                    let Some(vi) = poly2tri[i] else { return };
                    if triangulation.can_add_constraint(vi, vj) {
                        triangulation.add_constraint(vi, vj);
                    } else {
                        prev = Some(i);
                    }
                }
            });
    }
}

fn spade_round(x: f64) -> f64 {
    match f64::abs(x) < MIN_ALLOWED_VALUE {
        true => 0.0,
        false => x,
    }
}

/// Tessellates one surface trimmed by polyline. A face whose grid `fill_straight` completes is
/// first meshed without the completed points, and meshed again with them only if that mesh lies
/// farther than `StraightFill::allowed` from the surface.
fn trimming_tessellation<S>(surface: &S, polyboundary: &PolyBoundary, tol: f64) -> PolygonMesh
where S: PreMeshableSurface {
    let (udiv, vdiv) = division(surface, polyboundary, tol);
    let fill = fill_straight(surface, (&udiv, &vdiv), tol);
    let mesh = triangulate(surface, polyboundary, &Grid::new(udiv, vdiv));
    let mut mesh = match fill {
        Some(fill) if deviation(&mesh, surface) > fill.allowed => {
            triangulate(surface, polyboundary, &fill.grid)
        }
        _ => mesh,
    };
    mesh.make_face_compatible_to_normal();
    mesh
}

/// Triangulates the face of `surface` bounded by `polyboundary`, with the points of `grid` inside.
fn triangulate(
    surface: &impl PreMeshableSurface,
    polyboundary: &PolyBoundary,
    grid: &Grid,
) -> PolygonMesh {
    let boundary = match grid.scale == Vector2::new(1.0, 1.0) {
        true => Cow::Borrowed(polyboundary),
        false => Cow::Owned(polyboundary.scaled(grid.scale)),
    };
    let mut triangulation = Cdt::new();
    let mut boundary_map = HashMap::<FixedVertexHandle, Point3>::default();
    boundary.insert_to(&mut triangulation, &mut boundary_map);
    insert_surface(&mut triangulation, grid, &boundary);
    triangulation_into_polymesh(
        triangulation.vertices(),
        triangulation.inner_faces(),
        surface,
        &boundary,
        &boundary_map,
        grid.scale,
    )
}

/// The parameter values of the points inserted inside a face.
struct Grid {
    udiv: Vec<f64>,
    vdiv: Vec<f64>,
    /// The factors by which the parameters are multiplied in the triangulation, where the
    /// boundary and the points of the grid are compared.
    scale: Vector2,
    /// How far from the boundary, in the scaled parameters, a point must be to be inserted.
    margin: f64,
}

impl Grid {
    /// The grid `(udiv, vdiv)`, triangulated in its own parameters, whose points are inserted
    /// wherever they are inside the face.
    fn new(udiv: Vec<f64>, vdiv: Vec<f64>) -> Self {
        Self {
            udiv,
            vdiv,
            scale: Vector2::new(1.0, 1.0),
            margin: 0.0,
        }
    }

    /// The grid `(udiv, vdiv)`, triangulated in its parameters multiplied by `scale`, whose points
    /// keep `MARGIN_TOLERANCES` times `tol` from the boundary there.
    fn completed(udiv: Vec<f64>, vdiv: Vec<f64>, scale: Vector2, tol: f64) -> Self {
        Self {
            udiv,
            vdiv,
            scale,
            margin: f64::max(MARGIN_TOLERANCES * tol, MIN_MARGIN),
        }
    }
}

/// A grid completed along the straight direction of a surface.
struct StraightFill {
    grid: Grid,
    /// How far from the surface the triangles of a mesh may be before the grid is needed: the
    /// tolerance, or the sagitta of the division across, if larger.
    allowed: f64,
}

/// The grid `(udiv, vdiv)` of `surface`, completed if `parameter_division` divided a direction
/// only at its two ends while the other has interior values. Such a surface is straight in that
/// direction, as a cylinder is along its axis, and no point of the grid lies inside the face: the
/// mesh is made of its boundary points alone, and a constrained Delaunay triangulation may fan
/// triangles from one of them across the curvature. The straight direction is then split into
/// equal steps as long in space as `straight_step` gives. The grid is not completed where the
/// surface collapses to a point at one of its ends, as a disc does at its center, since points
/// between them would make flat triangles there.
///
/// A completed grid is triangulated on parameters scaled to lengths in space, as the lengths
/// along the axis of a cylinder against the angles around it: in the raw parameters, the
/// Delaunay criterion would still fan triangles across many steps of the curvature. Its points
/// keep twice the tolerance from the boundary: the boundary is a polyline up to the tolerance away
/// from the edges, and a point closer to it would make thin triangles that fold over, or that are
/// taken for outside the face and leave a hole in the mesh.
fn fill_straight(
    surface: &impl PreMeshableSurface,
    (udiv, vdiv): (&[f64], &[f64]),
    tol: f64,
) -> Option<StraightFill> {
    let collapses = |division: &[f64], curve: &dyn Fn(f64) -> Point3| {
        longest_step(division, curve) <= TOLERANCE
    };
    let ucollapses = |u: &f64| collapses(vdiv, &|v| surface.subs(*u, v));
    let vcollapses = |v: &f64| collapses(udiv, &|u| surface.subs(u, *v));
    match (udiv.len(), vdiv.len()) {
        (2, n) if n > 2 && !udiv.iter().any(ucollapses) => {
            let split = split_straight(udiv, vdiv, |u, v| surface.subs(u, v), tol);
            let scale = Vector2::new(split.straight_scale, split.across_scale);
            Some(StraightFill {
                grid: Grid::completed(split.division, vdiv.to_vec(), scale, tol),
                allowed: split.allowed,
            })
        }
        (n, 2) if n > 2 && !vdiv.iter().any(vcollapses) => {
            let split = split_straight(vdiv, udiv, |v, u| surface.subs(u, v), tol);
            let scale = Vector2::new(split.across_scale, split.straight_scale);
            Some(StraightFill {
                grid: Grid::completed(udiv.to_vec(), split.division, scale, tol),
                allowed: split.allowed,
            })
        }
        _ => None,
    }
}

/// A straight direction split into steps, with the lengths in space per unit of each parameter.
struct StraightSplit {
    division: Vec<f64>,
    straight_scale: f64,
    across_scale: f64,
    /// The tolerance, or the sagitta of the division across, if larger.
    allowed: f64,
}

/// Splits the two-value `straight` division of a surface whose point at the parameters
/// `(straight, across)` is `point`, across which the division is `across`.
fn split_straight(
    straight: &[f64],
    across: &[f64],
    point: impl Fn(f64, f64) -> Point3,
    tol: f64,
) -> StraightSplit {
    let middle = |div: &[f64]| (div[0] + div[div.len() - 1]) / 2.0;
    let (s, c) = (middle(straight), middle(across));
    let curve = |c| point(s, c);
    let length = point(straight[0], c).distance(point(straight[1], c));
    let step = straight_step(across, curve, tol);
    let max_steps = usize::min(
        MAX_STRAIGHT_STEPS_PER_STEP * (across.len() - 1),
        MAX_GRID_POINTS / across.len(),
    );
    StraightSplit {
        division: split(straight, length, step, max_steps),
        straight_scale: per_parameter(length, straight),
        across_scale: per_parameter(path_length(across, curve), across),
        allowed: f64::max(tol, sagitta(across, curve)),
    }
}

/// How many times the tolerance a point of a completed grid keeps from the boundary, in space.
const MARGIN_TOLERANCES: f64 = 2.0;

/// The smallest margin that a point of a completed grid keeps from the boundary, in the scaled
/// parameters. `PolyBoundary::include` takes a point that close to the boundary for outside, so the
/// centroid of a triangle between that point and the boundary must be farther.
const MIN_MARGIN: f64 = 3.0 * TOLERANCE;

/// The most steps into which a straight direction is split, per step of the division across.
const MAX_STRAIGHT_STEPS_PER_STEP: usize = 64;

/// The most points of a completed grid. Each is tested against the whole boundary.
const MAX_GRID_POINTS: usize = 1 << 14;

/// The length in space of the steps into which a straight direction is split, from the points of
/// `curve` across that direction at the parameters of `division`: the longest step of `division`,
/// or, if longer, the shortest of the steps along `curve` whose sagitta would reach `tol`. The
/// second bound keeps the grid small where `division` is much finer than `tol` needs.
fn straight_step(division: &[f64], curve: impl Fn(f64) -> Point3, tol: f64) -> f64 {
    let longest = longest_step(division, &curve);
    let tol_step = division
        .windows(2)
        .filter_map(|w| {
            let (a, b) = (curve(w[0]), curve(w[1]));
            let sagitta = curve((w[0] + w[1]) / 2.0).distance(a.midpoint(b));
            // The sagitta of a short arc grows with the square of its chord.
            (sagitta > 0.0).then(|| a.distance(b) * f64::sqrt(tol / sagitta))
        })
        .fold(f64::INFINITY, f64::min);
    match tol_step.is_finite() {
        true => longest.max(tol_step),
        false => longest,
    }
}

/// The largest distance between the point of `curve` in the middle of a step of `division` and
/// the chord of that step.
fn sagitta(division: &[f64], curve: impl Fn(f64) -> Point3) -> f64 {
    division
        .windows(2)
        .map(|w| {
            let chord = curve(w[0]).midpoint(curve(w[1]));
            curve((w[0] + w[1]) / 2.0).distance(chord)
        })
        .fold(0.0, f64::max)
}

/// The largest distance between `surface` and the centroids and inner edge midpoints of the
/// triangles of `mesh`, from the mean of the parameters of their vertices (`distance_to`). The
/// edges on the boundary are left out: they follow the edges of the face.
fn deviation(mesh: &PolygonMesh, surface: &impl ParametricSurface3D) -> f64 {
    let (positions, uv_coords) = (mesh.positions(), mesh.uv_coords());
    let distance = |vertices: &[StandardVertex]| {
        let n = vertices.len() as f64;
        let point = vertices
            .iter()
            .map(|v| positions[v.pos].to_vec())
            .sum::<Vector3>()
            / n;
        let uv = vertices
            .iter()
            .filter_map(|v| v.uv)
            .map(|i| uv_coords[i])
            .sum::<Vector2>()
            / n;
        distance_to(surface, Point3::from_vec(point), uv)
    };
    let key = |a: &StandardVertex, b: &StandardVertex| (usize::min(a.pos, b.pos), a.pos.max(b.pos));
    let mut edge_uses = HashMap::<(usize, usize), usize>::default();
    mesh.faces().triangle_iter().for_each(|[a, b, c]| {
        [(a, b), (b, c), (c, a)]
            .into_iter()
            .for_each(|(p, q)| *edge_uses.entry(key(&p, &q)).or_default() += 1)
    });
    let (edge_uses, distance) = (&edge_uses, &distance);
    let centroids = mesh.faces().triangle_iter().map(|tri| distance(&tri));
    let midpoints = mesh.faces().triangle_iter().flat_map(|[a, b, c]| {
        [(a, b), (b, c), (c, a)]
            .into_iter()
            .filter(move |(p, q)| edge_uses[&key(p, q)] > 1)
            .map(move |(p, q)| distance(&[p, q]))
    });
    centroids.chain(midpoints).fold(0.0, f64::max)
}

/// How many Gauss-Newton steps `distance_to` takes towards the foot of a point.
const PROJECTION_STEPS: usize = 3;

/// The distance between `point` and `surface`, measured along the normal of `surface` at the
/// parameters reached from `uv` by `PROJECTION_STEPS` Gauss-Newton steps towards the foot of
/// `point`. From `uv` alone, a point between two edges of a cone would be measured off the
/// tangent plane at a point beside its foot, farther than it lies.
fn distance_to(surface: &impl ParametricSurface3D, point: Point3, mut uv: Vector2) -> f64 {
    for _ in 0..PROJECTION_STEPS {
        let offset = point - surface.subs(uv.x, uv.y);
        let (su, sv) = (surface.uder(uv.x, uv.y), surface.vder(uv.x, uv.y));
        let (a, b, c) = (su.dot(su), su.dot(sv), sv.dot(sv));
        let det = a * c - b * b;
        if det.is_nan() || det <= 0.0 {
            break;
        }
        let (p, q) = (su.dot(offset), sv.dot(offset));
        uv += Vector2::new(c * p - b * q, a * q - b * p) / det;
    }
    let offset = point - surface.subs(uv.x, uv.y);
    offset.dot(surface.normal(uv.x, uv.y)).abs()
}

/// The length of the polyline through the points of `curve` at the parameters of `division`.
fn path_length(division: &[f64], curve: impl Fn(f64) -> Point3) -> f64 {
    division
        .windows(2)
        .map(|w| curve(w[0]).distance(curve(w[1])))
        .sum()
}

/// The length in space of a unit of the parameter whose range `division` spans `length`, or 1 if
/// that range has no length.
fn per_parameter(length: f64, division: &[f64]) -> f64 {
    let ratio = length / (division[division.len() - 1] - division[0]);
    match ratio.is_finite() && ratio > TOLERANCE {
        true => ratio,
        false => 1.0,
    }
}

/// The longest distance between the points of `curve` at consecutive parameters of `division`.
fn longest_step(division: &[f64], curve: impl Fn(f64) -> Point3) -> f64 {
    division
        .windows(2)
        .map(|w| curve(w[0]).distance(curve(w[1])))
        .fold(0.0, f64::max)
}

/// The two-value `division`, of a range `length` long in space, split into equal steps no longer
/// than `step`, or into `max_steps` steps if that takes more.
fn split(division: &[f64], length: f64, step: f64, max_steps: usize) -> Vec<f64> {
    if step <= TOLERANCE {
        return division.to_vec();
    }
    let (start, end) = (division[0], division[1]);
    let steps = f64::min(length / step, max_steps as f64).ceil().max(1.0) as usize;
    (0..=steps)
        .map(|i| start + (end - start) * i as f64 / steps as f64)
        .collect()
}

/// The division of the parameters of `surface` over the face bounded by `polyline`.
fn division(
    surface: &impl PreMeshableSurface,
    polyline: &PolyBoundary,
    tol: f64,
) -> (Vec<f64>, Vec<f64>) {
    let bdb: BoundingBox<Point2> = polyline
        .0
        .iter()
        .flatten()
        .map(std::ops::Deref::deref)
        .collect();
    let range = ((bdb.min()[0], bdb.max()[0]), (bdb.min()[1], bdb.max()[1]));
    surface.parameter_division(range, tol)
}

/// Inserts the points of `grid` inside the face bounded by `polyline`, in the scaled parameters
/// of `grid`, into triangulation, with constraints between neighbors.
fn insert_surface(triangulation: &mut Cdt, grid: &Grid, polyline: &PolyBoundary) {
    let scale = grid.scale;
    let insert_res: Vec<Vec<Option<_>>> = grid
        .udiv
        .iter()
        .map(|u| {
            grid.vdiv
                .iter()
                .map(|v| {
                    let p = Point2::new(u * scale.x, v * scale.y);
                    match polyline.include_clear(p, grid.margin) {
                        true => triangulation.insert(SPoint2::new(p.x, p.y)).ok(),
                        false => None,
                    }
                })
                .collect()
        })
        .collect();
    insert_res.windows(2).for_each(|vec| {
        vec[0].windows(2).zip(&vec[1]).for_each(|(a, z)| {
            if let Some(x) = a[0] {
                if let Some(y) = a[1] {
                    if triangulation.can_add_constraint(x, y) {
                        triangulation.add_constraint(x, y);
                    }
                }
                if let Some(z) = z {
                    if triangulation.can_add_constraint(x, *z) {
                        triangulation.add_constraint(x, *z);
                    }
                }
            }
        });
        let idx = vec[0].len() - 1;
        if let (Some(x), Some(y)) = (vec[0][idx], vec[1][idx]) {
            if triangulation.can_add_constraint(x, y) {
                triangulation.add_constraint(x, y);
            }
        }
    });
}

/// Converts triangulation into `PolygonMesh`.
fn triangulation_into_polymesh<'a>(
    vertices: VertexIterator<'a, SPoint2, (), CdtEdge<()>, ()>,
    triangles: InnerFaceIterator<'a, SPoint2, (), CdtEdge<()>, ()>,
    surface: &impl ParametricSurface3D,
    polyline: &PolyBoundary,
    boundary_map: &HashMap<FixedVertexHandle, Point3>,
    scale: Vector2,
) -> PolygonMesh {
    let uv = |p: SPoint2| Point2::new(p.x / scale.x, p.y / scale.y);
    let sp2cg = |p: SPoint2| Point2::new(p.x, p.y);
    let mut positions = Vec::<Point3>::new();
    let mut uv_coords = Vec::<Vector2>::new();
    let mut normals = Vec::<Vector3>::new();
    let vmap: HashMap<_, _> = vertices
        .enumerate()
        .map(|(i, v)| {
            let p = uv(*v.as_ref());
            let idx = v.fix();
            let point = match boundary_map.get(&idx) {
                Some(point) => *point,
                None => surface.subs(p.x, p.y),
            };
            positions.push(point);
            uv_coords.push(Vector2::new(p.x, p.y));
            normals.push(surface.normal(p.x, p.y));
            (idx, i)
        })
        .collect();
    let tri_faces: Vec<[StandardVertex; 3]> = triangles
        .map(|tri| tri.vertices())
        .filter(|tri| {
            let tri = array![i => sp2cg(*tri[i].as_ref()); 3];
            let (a, b) = (tri[1] - tri[0], tri[2] - tri[0]);
            let c = tri[0] + (a + b) / 3.0;
            let area = a.x * b.y - a.y * b.x;
            polyline.include(c) && !area.so_small2()
        })
        .map(|tri| {
            let idcs = array![i => vmap[&tri[i].fix()]; 3];
            array![i => [idcs[i], idcs[i], idcs[i]].into(); 3]
        })
        .collect();
    PolygonMesh::debug_new(
        StandardAttributes {
            positions,
            uv_coords,
            normals,
        },
        Faces::from_tri_and_quad_faces(tri_faces, Vec::new()),
    )
}

fn polyline_on_surface(
    surface: impl PreMeshableSurface,
    p: SurfacePoint,
    q: SurfacePoint,
    tol: f64,
) -> Vec<SurfacePoint> {
    use truck_geometry::prelude::*;
    let line = Line(p.uv, q.uv);
    let pcurve = PCurve::new(line, &surface);
    let (vec, _) = pcurve.parameter_division(pcurve.range_tuple(), tol);
    vec.into_iter()
        .map(|t| {
            let uv = line.subs(t);
            (uv, surface.subs(uv.x, uv.y)).into()
        })
        .collect()
}

#[test]
#[ignore]
#[cfg(not(target_arch = "wasm32"))]
fn par_bench() {
    use std::time::Instant;
    use truck_modeling::*;
    const JSON: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../resources/shape/bottle.json"
    ));
    let solid: Solid = serde_json::from_str(JSON).unwrap();
    let shell = solid.into_boundaries().pop().unwrap();

    let instant = Instant::now();
    (0..100).for_each(|_| {
        let _shell = shell_tessellation(&shell, 0.01, by_search_parameter);
    });
    println!("{}ms", instant.elapsed().as_millis());

    let instant = Instant::now();
    (0..100).for_each(|_| {
        let _shell = shell_tessellation_single_thread(&shell, 0.01, by_search_parameter);
    });
    println!("{}ms", instant.elapsed().as_millis());
}
