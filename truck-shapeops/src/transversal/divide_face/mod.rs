#![allow(clippy::many_single_char_names)]

use super::faces_classification::FacesClassification;
use super::loops_store::*;
use rustc_hash::FxHashMap as HashMap;
use std::ops::Deref;
use truck_meshalgo::prelude::*;
use truck_topology::*;

fn create_parameter_boundary<P, C, S>(
    face: &Face<P, C, S>,
    wire: &Wire<P, C>,
    polys: &mut HashMap<EdgeID<C>, PolylineCurve<P>>,
    tol: f64,
) -> Option<PolylineCurve<Point2>>
where
    P: Copy,
    C: BoundedCurve<Point = P> + ParameterDivision1D<Point = P>,
    S: Clone + SearchParameter<D2, Point = P>,
{
    let surface = face.surface();
    let pt = wire.front_vertex()?.point();
    let p: Point2 = surface.search_parameter(pt, None, 100)?.into();
    let vec = wire.edge_iter().try_fold(vec![p], |mut vec, edge| {
        let poly = polys.entry(edge.id()).or_insert_with(|| {
            let curve = edge.curve();
            let div = curve.parameter_division(curve.range_tuple(), tol).1;
            PolylineCurve(div)
        });
        let mut p = *vec.last().unwrap();
        let closure = |q: &P| -> Option<Point2> {
            p = surface.search_parameter(*q, Some(p.into()), 100)?.into();
            Some(p)
        };
        let add: Option<Vec<Point2>> = match edge.orientation() {
            true => poly.iter().skip(1).map(closure).collect(),
            false => poly.iter().rev().skip(1).map(closure).collect(),
        };
        vec.append(&mut add?);
        Some(vec)
    })?;
    Some(PolylineCurve(vec))
}

// A coarse division can reduce both a thin lens and a retraced segment to A-B-A.
// Force interior samples and refine each quarter at the kernel tolerance.
fn refine_edge<C>(edge: &Edge<Point3, C>) -> PolylineCurve<Point3>
where C: BoundedCurve<Point = Point3> + ParameterDivision1D<Point = Point3> {
    let curve = edge.curve();
    let (start, end) = curve.range_tuple();
    let mut points = vec![curve.front()];
    let mut t = start;
    for u in [0.25, 0.5, 0.75, 1.0] {
        let next = (1.0 - u) * start + u * end;
        let (_, samples) = curve.parameter_division((t, next), TOLERANCE);
        points.extend(samples.into_iter().skip(1));
        t = next;
    }
    PolylineCurve(points)
}

// Project onto the chord so the two edges need not have the same parameterization.
fn follows_segment<C>(edge: &Edge<Point3, C>, points: &[Point3]) -> bool {
    let [first, interior @ .., last] = points else {
        return false;
    };
    let a = edge.absolute_front().point();
    let b = edge.absolute_back().point();
    if a.near(&b) || !first.near2(&a) || !last.near2(&b) {
        return false;
    }
    // Use the stricter near2 check for discarding geometry, independent of the
    // requested tessellation tolerance. Endpoints can project just outside [0, 1].
    let chord = b - a;
    let mut previous = 0.0;
    interior.iter().all(|&p| {
        let t = (p - a).dot(chord) / chord.magnitude2();
        let on_segment = (previous..=1.0).contains(&t) && p.near2(&(a + t * chord));
        previous = t;
        on_segment
    })
}

// Closed two-edge wires share their endpoints, even when the edge IDs differ.
fn retraces_segment<C>(
    wire: &Wire<Point3, C>,
    polys: &HashMap<EdgeID<C>, PolylineCurve<Point3>>,
) -> bool {
    wire.len() == 2
        && wire.is_closed()
        && wire
            .iter()
            .all(|edge| follows_segment(edge, &polys[&edge.id()]))
}

#[derive(Clone, Debug)]
struct WireChunk<'a, C> {
    poly: PolylineCurve<Point2>,
    area: f64,
    wire: &'a BoundaryWire<Point3, C>,
}

type FaceWithShapesOpStatus<C, S> = (Face<Point3, C, S>, ShapesOpStatus);
fn divide_one_face<C, S>(
    face: &Face<Point3, C, S>,
    loops: &Loops<Point3, C>,
    tol: f64,
) -> Option<Vec<FaceWithShapesOpStatus<C, S>>>
where
    C: BoundedCurve<Point = Point3> + ParameterDivision1D<Point = Point3>,
    S: Clone + SearchParameter<D2, Point = Point3>,
{
    let (mut pre_faces, mut negative_wires) = (Vec::new(), Vec::new());
    let mut map = HashMap::default();
    loops.iter().try_for_each(|wire| {
        let mut poly = create_parameter_boundary(face, wire, &mut map, tol)?;
        if retraces_segment(wire, &map) && poly.front().near(&poly.back()) {
            let mut refined = wire
                .iter()
                .map(|edge| (edge.id(), refine_edge(edge)))
                .collect();
            if retraces_segment(wire, &refined) {
                // Never drop an unclassified boundary of the original face.
                return (wire.status() != ShapesOpStatus::Unknown).then_some(());
            }
            poly = create_parameter_boundary(face, wire, &mut refined, TOLERANCE)?;
        }
        // The sign determines orientation. Compare positive areas to resolve nesting.
        let area = poly.area();
        if !area.is_finite() || area == 0.0 {
            return None;
        }
        let chunk = WireChunk { poly, area, wire };
        match area > 0.0 {
            true => pre_faces.push(vec![chunk]),
            false => negative_wires.push(chunk),
        }
        Some(())
    })?;
    if pre_faces.is_empty() {
        return None;
    }
    negative_wires.into_iter().try_for_each(|chunk| {
        // The opposite side of a closed cut shares the test vertex. Skip it
        // before calling include, which is ambiguous on the boundary.
        let vertex = chunk.wire.front_vertex()?;
        let pt = chunk.poly.front();
        let outer = pre_faces
            .iter_mut()
            .filter(|face| {
                !face[0].wire.iter().any(|edge| edge.front() == vertex) && face[0].poly.include(pt)
            })
            .min_by(|a, b| a[0].area.total_cmp(&b[0].area))?;
        outer.push(chunk);
        Some(())
    })?;
    pre_faces
        .into_iter()
        .map(|pre_face| {
            let surface = face.surface();
            let op = pre_face
                .iter()
                .find(|chunk| chunk.wire.status() != ShapesOpStatus::Unknown);
            let status = match op {
                Some(chunk) => chunk.wire.status(),
                None => ShapesOpStatus::Unknown,
            };
            let wires: Vec<Wire<Point3, C>> = pre_face
                .into_iter()
                .map(|chunk| chunk.wire.deref().clone())
                .collect();
            let mut new_face = Face::try_new(wires, surface).ok()?;
            if !face.orientation() {
                new_face.invert();
            }
            Some((new_face, status))
        })
        .collect()
}

pub fn divide_faces<C, S>(
    shell: &Shell<Point3, C, S>,
    loops_store: &LoopsStore<Point3, C>,
    tol: f64,
) -> Option<FacesClassification<Point3, C, S>>
where
    C: BoundedCurve<Point = Point3> + ParameterDivision1D<Point = Point3>,
    S: Clone + SearchParameter<D2, Point = Point3>,
{
    let mut res = FacesClassification::<Point3, C, S>::default();
    shell
        .iter()
        .zip(loops_store)
        .try_for_each(|(face, loops)| {
            if loops
                .iter()
                .all(|wire| wire.status() == ShapesOpStatus::Unknown)
            {
                res.push(face.clone(), ShapesOpStatus::Unknown);
            } else {
                let vec = divide_one_face(face, loops, tol)?;
                vec.into_iter()
                    .for_each(|(face, status)| res.push(face, status));
            }
            Some(())
        })?;
    Some(res)
}

#[cfg(test)]
mod tests;
