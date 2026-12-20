use crate::alternative::Alternative;

use super::*;
use truck_geometry::prelude::*;
use truck_meshalgo::prelude::*;
use truck_topology::*;

/// Only solids consisting of faces whose surface is implemented this trait can be used for set operations.
pub trait ShapeOpsSurface:
    ParametricSurface3D
    + ParameterDivision2D
    + SearchParameter<D2, Point = Point3>
    + SearchNearestParameter<D2, Point = Point3>
    + Invertible
    + Send
    + Sync {
}
impl<S> ShapeOpsSurface for S where S: ParametricSurface3D
        + ParameterDivision2D
        + SearchParameter<D2, Point = Point3>
        + SearchNearestParameter<D2, Point = Point3>
        + Invertible
        + Send
        + Sync
{
}

/// Only solids consisting of edges whose curve is implemented this trait can be used for set operations.
pub trait ShapeOpsCurve<S: ShapeOpsSurface>:
    ParametricCurve3D
    + ParameterDivision1D<Point = Point3>
    + Cut
    + Invertible
    + From<IntersectionCurve<BSplineCurve<Point3>, S, S>>
    + SearchParameter<D1, Point = Point3>
    + SearchNearestParameter<D1, Point = Point3>
    + Send
    + Sync {
}
impl<C, S: ShapeOpsSurface> ShapeOpsCurve<S> for C where C: ParametricCurve3D
        + ParameterDivision1D<Point = Point3>
        + Cut
        + Invertible
        + From<IntersectionCurve<BSplineCurve<Point3>, S, S>>
        + SearchParameter<D1, Point = Point3>
        + SearchNearestParameter<D1, Point = Point3>
        + Send
        + Sync
{
}

type AltCurveShell<C, S> =
    Shell<Point3, Alternative<C, IntersectionCurve<PolylineCurve<Point3>, S, S>>, S>;

fn altshell_to_shell<C: ShapeOpsCurve<S>, S: ShapeOpsSurface>(
    altshell: &AltCurveShell<C, S>,
    tol: f64,
) -> Option<Shell<Point3, C, S>> {
    altshell.try_mapped(
        |p| Some(*p),
        |c| match c {
            Alternative::FirstType(c) => Some(c.clone()),
            Alternative::SecondType(ic) => {
                let (start, end) = ic.range_tuple();
                let mut bsp = BSplineCurve::quadratic_approximation(ic, (start, end), tol, 100)?;
                // Projection needs a nonzero leader tangent. A quadratic fit
                // through unevenly spaced points can stop at an endpoint.
                if bsp.der(start).so_small() || bsp.der(end).so_small() {
                    let points = ic.leader().to_vec();
                    let mut knots = KnotVec::uniform_knot(1, points.len() - 1);
                    knots.transform(end - start, start);
                    bsp = BSplineCurve::new(knots, points);
                }
                Some(
                    IntersectionCurve::new(ic.surface0().clone(), ic.surface1().clone(), bsp)
                        .into(),
                )
            }
        },
        |s| Some(s.clone()),
    )
}

enum Operation {
    And,
    Or,
}

// Keep each outer shell first, followed by its cavities. An island inside a
// cavity starts a new solid, so the smallest enclosing outer shell wins.
fn group_shells<C: ShapeOpsCurve<S>, S: ShapeOpsSurface>(
    shells: Vec<Shell<Point3, C, S>>,
    unbounded: bool,
    tol: f64,
) -> Option<Vec<Solid<Point3, C, S>>> {
    match shells.len() {
        // A boundary-free complement (all space) cannot be encoded as a Solid.
        0 => return (!unbounded).then(Vec::new),
        1 => return Some(vec![Solid::try_new(shells).ok()?]),
        _ => {}
    }
    let mut outers = Vec::new();
    let mut cavities = Vec::new();
    for shell in shells {
        let mesh = oriented_mesh(&shell.triangulation(tol))?;
        let volume = mesh.volume();
        if !volume.is_finite() || volume == 0.0 {
            return None;
        }
        if volume > 0.0 {
            outers.push((volume, mesh, vec![shell]));
        } else {
            cavities.push(shell);
        }
    }
    outers.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut exterior = Vec::new();
    for shell in cavities {
        // Distinct boundary components do not intersect, so any vertex
        // works. A centroid could lie outside a concave shell.
        let point = shell.vertex_iter().next()?.point();
        if let Some((_, _, boundaries)) = outers.iter_mut().find(|(_, mesh, _)| mesh.inside(point))
        {
            boundaries.push(shell);
        } else if unbounded {
            exterior.push(shell);
        } else {
            return None;
        }
    }
    let mut solids = Vec::new();
    if unbounded {
        if exterior.is_empty() {
            return None;
        }
        solids.push(Solid::try_new(exterior).ok()?);
    }
    for (_, _, boundaries) in outers {
        solids.push(Solid::try_new(boundaries).ok()?);
    }
    Some(solids)
}

// Unlike to_polygon(), fail if a face could not be tessellated.
fn oriented_mesh(
    shell: &Shell<Point3, PolylineCurve<Point3>, Option<PolygonMesh>>,
) -> Option<PolygonMesh> {
    let mut mesh = PolygonMesh::default();
    for face in shell {
        let mut polygon = face.surface()?;
        if !face.orientation() {
            polygon.invert();
        }
        mesh.merge(polygon);
    }
    Some(mesh)
}

fn boolean<C: ShapeOpsCurve<S>, S: ShapeOpsSurface>(
    solid0: &Solid<Point3, C, S>,
    solid1: &Solid<Point3, C, S>,
    tol: f64,
    op: Operation,
) -> Option<Vec<Solid<Point3, C, S>>> {
    nonpositive_tolerance!(tol);
    // Classify against all boundaries at once, including inward-facing cavities.
    let shell0: Shell<_, _, _> = solid0.face_iter().cloned().collect();
    let shell1: Shell<_, _, _> = solid1.face_iter().cloned().collect();
    let poly_shell0 = shell0.triangulation(tol);
    let poly_shell1 = shell1.triangulation(tol);
    let altshell0: AltCurveShell<C, S> =
        shell0.mapped(|x| *x, |c| Alternative::FirstType(c.clone()), Clone::clone);
    let altshell1: AltCurveShell<C, S> =
        shell1.mapped(|x| *x, |c| Alternative::FirstType(c.clone()), Clone::clone);
    let loops_store::LoopsStoreQuadruple {
        geom_loops_store0: loops_store0,
        geom_loops_store1: loops_store1,
        ..
    } = loops_store::create_loops_stores(&altshell0, &poly_shell0, &altshell1, &poly_shell1)?;
    let mut cls0 = divide_face::divide_faces(&altshell0, &loops_store0, tol)?;
    cls0.integrate_by_component();
    let mut cls1 = divide_face::divide_faces(&altshell1, &loops_store1, tol)?;
    cls1.integrate_by_component();
    let [mut and0, mut or0, unknown0] = cls0.and_or_unknown();
    let [mut and1, mut or1, unknown1] = cls1.and_or_unknown();
    let mesh0 = oriented_mesh(&poly_shell0)?;
    let mesh1 = oriented_mesh(&poly_shell1)?;
    // Inverting a solid reverses its signed volume and includes infinity.
    let exterior0 = mesh0.volume() < 0.0;
    let exterior1 = mesh1.volume() < 0.0;
    for (unknown, other, exterior, inside, outside) in [
        (unknown0, &mesh1, exterior1, &mut and0, &mut or0),
        (unknown1, &mesh0, exterior0, &mut and1, &mut or1),
    ] {
        for face in unknown {
            let pt = face.vertex_iter().next()?.point();
            let dir = hash::take_one_unit(pt);
            let count = other.signed_crossing_faces(pt, dir);
            if count + isize::from(exterior) >= 1 {
                inside.push(face);
            } else {
                outside.push(face);
            }
        }
    }
    let (mut result, mut other, unbounded) = match op {
        Operation::And => (and0, and1, exterior0 && exterior1),
        Operation::Or => (or0, or1, exterior0 || exterior1),
    };
    result.append(&mut other);
    let shell = altshell_to_shell(&result, tol)?;
    group_shells(shell.connected_components(), unbounded, tol)
}

/// Intersects two solids, returning one solid per connected component.
///
/// Cavities remain boundaries of their enclosing solid. An empty intersection
/// returns `Some(vec![])`. Returns `None` if the operation fails.
pub fn and<C: ShapeOpsCurve<S>, S: ShapeOpsSurface>(
    solid0: &Solid<Point3, C, S>,
    solid1: &Solid<Point3, C, S>,
    tol: f64,
) -> Option<Vec<Solid<Point3, C, S>>> {
    boolean(solid0, solid1, tol, Operation::And)
}

/// Unites two solids, returning one solid per connected component.
///
/// Cavities remain boundaries of their enclosing solid. An empty union returns
/// `Some(vec![])`. Returns `None` on failure or if the result is all space.
pub fn or<C: ShapeOpsCurve<S>, S: ShapeOpsSurface>(
    solid0: &Solid<Point3, C, S>,
    solid1: &Solid<Point3, C, S>,
    tol: f64,
) -> Option<Vec<Solid<Point3, C, S>>> {
    boolean(solid0, solid1, tol, Operation::Or)
}

#[cfg(test)]
mod tests;
