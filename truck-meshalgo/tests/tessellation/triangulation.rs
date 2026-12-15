use super::*;
use itertools::Itertools;
use std::f64::consts::{FRAC_PI_2, FRAC_PI_4, PI};
use std::ops::Range;

type CompressedSolid = truck_topology::compress::CompressedSolid<Point3, Curve, Surface>;

macro_rules! dir ( () => { concat!(env!("CARGO_MANIFEST_DIR"), "/../resources/shape/") });

const SHAPE_JSONS: &[&str] = &[
    concat!(dir!(), "bottle.json"),
    concat!(dir!(), "punched-cube.json"),
    concat!(dir!(), "torus-punched-cube.json"),
    concat!(dir!(), "sphere.json"),
    concat!(dir!(), "torus.json"),
];

fn read_jsons() -> Vec<Vec<u8>> {
    let closure = |json| std::fs::read(json).unwrap();
    SHAPE_JSONS.iter().map(closure).collect()
}

#[test]
fn solid_is_closed() {
    for (i, json) in read_jsons().into_iter().enumerate() {
        let solid: Solid = serde_json::from_reader(json.as_slice()).unwrap();
        let mut poly = solid.triangulation(0.01).to_polygon();
        poly.put_together_same_attrs(TOLERANCE * 2.0)
            .remove_degenerate_faces()
            .remove_unused_attrs();
        assert_eq!(
            poly.shell_condition(),
            ShellCondition::Closed,
            "not closed: file no. {i}"
        );
    }
}

#[test]
fn csolid_is_closed() {
    for (i, json) in read_jsons().into_iter().enumerate() {
        let solid: CompressedSolid = serde_json::from_reader(json.as_slice()).unwrap();
        let mut poly = solid.triangulation(0.01).to_polygon();
        poly.put_together_same_attrs(TOLERANCE * 2.0)
            .remove_degenerate_faces()
            .remove_unused_attrs();
        assert_eq!(
            poly.shell_condition(),
            ShellCondition::Closed,
            "not closed: file no. {i}"
        );
    }
}

#[test]
fn compare_occt_mesh() {
    let jsons = read_jsons();
    let solid: Solid = serde_json::from_slice(jsons[2].as_slice()).unwrap();
    let res = solid.triangulation(0.005).to_polygon();
    let path = concat!(dir!(), "../obj/by_occt.obj");
    let ans = obj::read(std::fs::read(path).unwrap().as_slice()).unwrap();
    assert!(res.is_clung_to_by(ans.positions(), 0.05));
    assert!(ans.is_clung_to_by(res.positions(), 0.05));
}

#[test]
fn compare_occt_mesh_csolid() {
    let jsons = read_jsons();
    let solid: CompressedSolid = serde_json::from_slice(jsons[2].as_slice()).unwrap();
    let res = solid.triangulation(0.005).to_polygon();
    let path = concat!(dir!(), "../obj/by_occt.obj");
    let ans = obj::read(std::fs::read(path).unwrap().as_slice()).unwrap();
    assert!(res.is_clung_to_by(ans.positions(), 0.05));
    assert!(ans.is_clung_to_by(res.positions(), 0.05));
}

#[test]
fn large_number_meshing() {
    let json = std::fs::read(concat!(dir!(), "large-torus.json")).unwrap();
    let torus: Solid = serde_json::from_slice(json.as_slice()).unwrap();
    let _ = torus.triangulation(1.0).to_polygon();
}

fn special_cylinder_model() -> Shell {
    let v0 = builder::vertex(Point3::new(0.0, 1.0, 0.0));
    let v1 = builder::vertex(Point3::new(0.0, 1.0, 1.0));
    let v2 = builder::vertex(Point3::new(0.0, -1.0, 0.0));
    let v3 = builder::vertex(Point3::new(0.0, -1.0, 1.0));

    let edge0 = builder::line(&v0, &v1);
    let edge1 = builder::line(&v2, &v3);
    let edge2 = builder::circle_arc(&v0, &v2, Point3::new(-1.0, 0.0, 0.0));
    let edge3 = builder::circle_arc(&v2, &v0, Point3::new(1.0, 0.0, 0.0));
    let edge4 = builder::circle_arc(&v1, &v3, Point3::new(-1.0, 0.0, 1.0));
    let edge5 = builder::circle_arc(&v3, &v1, Point3::new(1.0, 0.0, 1.0));

    let face0 =
        builder::try_attach_plane(&[vec![edge2.inverse(), edge3.inverse()].into()]).unwrap();
    let face1 = builder::try_attach_plane(&[vec![edge4.clone(), edge5.clone()].into()]).unwrap();

    let surface_row = RevolutedCurve::<Curve>::by_revolution(
        Line(Point3::new(1.0, 0.0, 1.0), Point3::new(1.0, 0.0, 0.0)).into(),
        Point3::origin(),
        Vector3::unit_z(),
    );
    let surface: Surface = Processor::new(surface_row).into();

    let face2 = Face::new(
        vec![vec![edge2, edge1.clone(), edge4.inverse(), edge0.inverse()].into()],
        surface.clone(),
    );
    let face3 = Face::new(
        vec![vec![edge3, edge0, edge5.inverse(), edge1.inverse()].into()],
        surface,
    );

    vec![face0, face1, face2, face3].into()
}

#[test]
fn special_cylinder() {
    let shell = special_cylinder_model();
    let mut mesh = shell.triangulation(0.01).to_polygon();
    mesh.put_together_same_attrs(TOLERANCE)
        .remove_degenerate_faces()
        .remove_unused_attrs();
    assert_eq!(mesh.shell_condition(), ShellCondition::Closed);
}

#[test]
fn special_cylinder_csolid() {
    let shell = special_cylinder_model().compress();
    let mut mesh = shell.triangulation(0.01).to_polygon();
    mesh.put_together_same_attrs(TOLERANCE)
        .remove_degenerate_faces()
        .remove_unused_attrs();
    assert_eq!(mesh.shell_condition(), ShellCondition::Closed);
}

#[test]
fn robust_closed() {
    let cube: Solid = {
        let v = builder::vertex(Point3::origin());
        let e = builder::tsweep(&v, Vector3::unit_x());
        let f = builder::tsweep(&e, Vector3::unit_y());
        builder::tsweep(&f, Vector3::unit_z())
    };

    let o = Point3::new(0.5, 0.5, 0.5);
    cube.edge_iter().for_each(|edge| {
        let curve = edge.curve();

        if let Curve::Line(line) = curve {
            let m = line.subs(0.5);
            let p = m + 0.2 * (o - m);
            let bsp = BSplineCurve::new(KnotVec::bezier_knot(2), vec![line.0, p, line.1]);
            edge.set_curve(bsp.into());
        }
    });

    assert!(cube
        .triangulation(0.01)
        .face_iter()
        .all(|face| face.surface().is_none()));

    let mut mesh = cube.robust_triangulation(0.01).to_polygon();
    mesh.put_together_same_attrs(TOLERANCE2)
        .remove_unused_attrs();
    assert_eq!(mesh.shell_condition(), ShellCondition::Closed);
}

/// A corner of a loop of a face on a surface of revolution around the z axis, the angle in
/// radians.
#[derive(Clone, Copy, Debug)]
struct Corner {
    z: f64,
    angle: f64,
}

/// The corner at `z` and `angle`.
fn corner(z: f64, angle: f64) -> Corner { Corner { z, angle } }

/// The corners of a loop of a face on a surface of revolution around the z axis. Consecutive
/// corners share their z, and are joined by an arc, or their angle, and are joined by a line.
type Corners = Vec<Corner>;

/// The order of the parameters of the surface of `cone_face`.
#[derive(Clone, Copy, Debug)]
enum Order {
    ZAngle,
    AngleZ,
}

/// A cone, or a cylinder, around the z axis.
#[derive(Clone, Copy, Debug)]
struct Cone {
    /// The radius at z = 0.
    radius: f64,
    /// How much the radius grows per unit of z.
    taper: f64,
}

impl Cone {
    fn cylinder(radius: f64) -> Self { Self { radius, taper: 0.0 } }

    fn radius_at(&self, z: f64) -> f64 { self.radius + self.taper * z }

    fn point(&self, Corner { z, angle }: Corner) -> Point3 {
        let r = self.radius_at(z);
        Point3::new(r * angle.cos(), r * angle.sin(), z)
    }

    /// The surface, with the parameters (z / `z_per_parameter`, angle).
    fn surface(&self, z_per_parameter: f64) -> RevolutedCurve<Curve> {
        RevolutedCurve::by_revolution(
            Line(
                self.point(corner(0.0, 0.0)),
                self.point(corner(z_per_parameter, 0.0)),
            )
            .into(),
            Point3::origin(),
            Vector3::unit_z(),
        )
    }

    /// How deep inside the surface the deepest centroid or edge midpoint of a triangle of `mesh`
    /// lies.
    fn depth(&self, mesh: &PolygonMesh) -> f64 {
        let positions = mesh.positions();
        let slope = f64::hypot(1.0, self.taper);
        let depth = |p: Point3| (self.radius_at(p.z) - f64::hypot(p.x, p.y)) / slope;
        mesh.faces()
            .triangle_iter()
            .flat_map(|tri| {
                let [a, b, c] = tri.map(|v| positions[v.pos]);
                [
                    a.midpoint(b),
                    b.midpoint(c),
                    c.midpoint(a),
                    a + (b - a + (c - a)) / 3.0,
                ]
            })
            .map(depth)
            .fold(0.0, f64::max)
    }
}

/// A face on `cone.surface(z_per_parameter)` bounded by `loops`: first the outer one,
/// counterclockwise in (z, angle), then the holes, clockwise.
fn cone_face(loops: &[Corners], cone: Cone, z_per_parameter: f64, order: Order) -> Shell {
    let wires: Vec<Wire> = loops
        .iter()
        .map(|corners| {
            let vertices: Vec<Vertex> = corners
                .iter()
                .map(|c| builder::vertex(cone.point(*c)))
                .collect();
            corners
                .iter()
                .zip(&vertices)
                .circular_tuple_windows()
                .map(|((c0, v0), (c1, v1))| match c0.z == c1.z {
                    true => {
                        let transit = cone.point(corner(c0.z, (c0.angle + c1.angle) / 2.0));
                        builder::circle_arc(v0, v1, transit)
                    }
                    false => builder::line(v0, v1),
                })
                .collect()
        })
        .collect();
    let surface = Processor::new(cone.surface(z_per_parameter));
    let face = match order {
        Order::ZAngle => Face::new(wires, surface.into()),
        Order::AngleZ => Face::new(
            wires.iter().map(Wire::inverse).collect(),
            surface.inverse().into(),
        ),
    };
    vec![face].into()
}

/// A face on the cylinder of radius `radius`, as `cone_face` gives.
fn cylinder_face(loops: &[Corners], radius: f64, z_per_parameter: f64, order: Order) -> Shell {
    cone_face(loops, Cone::cylinder(radius), z_per_parameter, order)
}

/// The outer loop of a quarter of a surface of revolution from z = 0 to z = `length`.
fn quarter(length: f64) -> Corners {
    vec![
        corner(0.0, 0.0),
        corner(length, 0.0),
        corner(length, FRAC_PI_2),
        corner(0.0, FRAC_PI_2),
    ]
}

/// The outer loop of a quarter of a surface of revolution from z = 0 to z = 10, with a notch over
/// `4.0..6.0` in z cut into its side at 90°, down to the angle `notch`.
fn notched_quarter(notch: f64) -> Corners { notched(10.0, 4.0..6.0, notch) }

/// The outer loop of a quarter of a surface of revolution from z = 0 to z = `length`, with a notch
/// over `z` cut into its side at 90°, down to the angle `notch`.
fn notched(length: f64, z: Range<f64>, notch: f64) -> Corners {
    vec![
        corner(0.0, 0.0),
        corner(length, 0.0),
        corner(length, FRAC_PI_2),
        corner(z.end, FRAC_PI_2),
        corner(z.end, notch),
        corner(z.start, notch),
        corner(z.start, FRAC_PI_2),
        corner(0.0, FRAC_PI_2),
    ]
}

/// The angles at which the grid of a quarter of the cylinder of radius 1, from z = 0 to z = 10,
/// is divided at the tolerance `tol`.
fn grid_angles(tol: f64) -> Vec<f64> {
    let cylinder = Cone::cylinder(1.0).surface(1.0);
    let (_, angles) = cylinder.parameter_division(((0.0, 10.0), (0.0, FRAC_PI_2)), tol);
    angles
}

/// How deep inside the cylinder of radius `radius` around the z axis the deepest triangle of `mesh`
/// goes.
fn depth_in(mesh: &PolygonMesh, radius: f64) -> f64 { Cone::cylinder(radius).depth(mesh) }

/// How deep inside the cylinder of radius 1 around the z axis the deepest triangle of `mesh` goes.
fn depth_in_cylinder(mesh: &PolygonMesh) -> f64 { depth_in(mesh, 1.0) }

/// The area of `mesh`.
fn area(mesh: &PolygonMesh) -> f64 {
    let positions = mesh.positions();
    mesh.faces()
        .triangle_iter()
        .map(|tri| {
            let [a, b, c] = tri.map(|v| positions[v.pos]);
            (b - a).cross(c - a).magnitude() / 2.0
        })
        .sum()
}

/// The edges of the mesh of a single face, on a surface of revolution around the z axis, that
/// only one triangle uses but that do not lie on `loops`: the sides of holes in the mesh.
fn open_edges_inside(mesh: &PolygonMesh, loops: &[Corners]) -> usize {
    let positions = mesh.positions();
    let mut uses = std::collections::HashMap::<(usize, usize), usize>::new();
    for tri in mesh.faces().triangle_iter() {
        for (a, b) in [(0, 1), (1, 2), (2, 0)] {
            let (a, b) = (tri[a].pos, tri[b].pos);
            *uses.entry((a.min(b), a.max(b))).or_default() += 1;
        }
    }
    let on_loops = |p: Point3| {
        let (z, angle) = (p.z, p.y.atan2(p.x));
        let within = |x: f64, a: f64, b: f64| a.min(b) - 1.0e-9 <= x && x <= a.max(b) + 1.0e-9;
        loops.iter().any(|corners| {
            corners
                .iter()
                .circular_tuple_windows()
                .any(|(c0, c1)| match c0.z == c1.z {
                    true => f64::abs(z - c0.z) < 1.0e-9 && within(angle, c0.angle, c1.angle),
                    false => f64::abs(angle - c0.angle) < 1.0e-9 && within(z, c0.z, c1.z),
                })
        })
    };
    uses.iter()
        .filter(|(_, n)| **n == 1)
        .filter(|((a, b), _)| !on_loops(positions[*a]) || !on_loops(positions[*b]))
        .count()
}

const ORDERS: [Order; 2] = [Order::ZAngle, Order::AngleZ];

#[test]
fn long_cylinder_face_follows_its_curvature() {
    const TOL: f64 = 0.01;
    let loops = [notched_quarter(80f64.to_radians())];
    for order in ORDERS {
        let mesh = cylinder_face(&loops, 1.0, 1.0, order)
            .triangulation(TOL)
            .to_polygon();
        let depth = depth_in_cylinder(&mesh);
        assert!(
            depth < TOL,
            "{order:?}: a triangle is {depth} inside the cylinder"
        );
        assert_eq!(open_edges_inside(&mesh, &loops), 0, "{order:?}");
    }
}

#[test]
fn wide_cylinder_face_follows_its_curvature() {
    // Lengths along the axis outweigh angles in the parameter space of a cylinder of radius 5.
    const TOL: f64 = 0.01;
    for z in [12.0, 18.0, 30.0] {
        let loops = [notched(60.0, z..z + 3.0, FRAC_PI_4)];
        for order in ORDERS {
            let mesh = cylinder_face(&loops, 5.0, 1.0, order)
                .triangulation(TOL)
                .to_polygon();
            let depth = depth_in(&mesh, 5.0);
            assert!(
                depth < TOL,
                "{order:?}, notch at {z}: a triangle is {depth} inside"
            );
        }
    }
}

#[test]
fn short_wide_cylinder_face_follows_its_curvature() {
    // A face of radius 50 shorter than a step of its grid along the axis.
    const TOL: f64 = 0.1;
    let loops = [notched(5.0, 2.0..3.0, FRAC_PI_4)];
    for order in ORDERS {
        let mesh = cylinder_face(&loops, 50.0, 1.0, order)
            .triangulation(TOL)
            .to_polygon();
        let depth = depth_in(&mesh, 50.0);
        assert!(
            depth < TOL,
            "{order:?}: a triangle is {depth} inside the cylinder"
        );
    }
}

#[test]
fn notched_cone_face_follows_its_curvature() {
    // Quarters of cones from radius 0.2 to 10 and from 10 to 0.2 over a length of 50, notched
    // near their narrow end, their middle and their wide end.
    const TOL: f64 = 0.01;
    for cone in [
        Cone {
            radius: 0.2,
            taper: 9.8 / 50.0,
        },
        Cone {
            radius: 10.0,
            taper: -9.8 / 50.0,
        },
    ] {
        for z in [3.0, 23.0, 43.0] {
            let loops = [notched(50.0, z..z + 4.0, FRAC_PI_4)];
            for order in ORDERS {
                let mesh = cone_face(&loops, cone, 1.0, order)
                    .triangulation(TOL)
                    .to_polygon();
                let depth = cone.depth(&mesh);
                assert!(
                    depth < TOL,
                    "{cone:?}, {order:?}, notch at {z}: a triangle is {depth} inside"
                );
                assert_eq!(open_edges_inside(&mesh, &loops), 0, "{cone:?}, {order:?}");
            }
        }
    }
}

#[test]
fn slotted_half_cylinder_keeps_its_area() {
    // A half cylinder of radius 25 and height 5, shorter than a step of its grid along the axis,
    // with a slot 1.5° wide from its bottom edge to 3.5 above it.
    const RADIUS: f64 = 25.0;
    const HEIGHT: f64 = 5.0;
    const TOL: f64 = 0.1;
    let (slot0, slot1, slot_height) = (1.54, 1.54 + f64::to_radians(1.5), 3.5);
    let outline = vec![
        corner(0.0, 0.0),
        corner(HEIGHT, 0.0),
        corner(HEIGHT, PI),
        corner(0.0, PI),
        corner(0.0, slot1),
        corner(slot_height, slot1),
        corner(slot_height, slot0),
        corner(0.0, slot0),
    ];
    let expected = RADIUS * (PI * HEIGHT - (slot1 - slot0) * slot_height);
    for order in ORDERS {
        let mesh = cylinder_face(std::slice::from_ref(&outline), RADIUS, 1.0, order)
            .triangulation(TOL)
            .to_polygon();
        let depth = depth_in(&mesh, RADIUS);
        assert!(
            depth < TOL,
            "{order:?}: a triangle is {depth} inside the cylinder"
        );
        let area = area(&mesh);
        assert!(
            (area - expected).abs() < 0.01 * expected,
            "{order:?}: the mesh covers {area} out of {expected}",
        );
    }
}

#[test]
fn notch_next_to_a_grid_line_keeps_its_edge() {
    const TOL: f64 = 0.01;
    let angles = grid_angles(TOL);
    let loops = [notched_quarter(angles[angles.len() * 9 / 10] + 1.01e-6)];
    for order in ORDERS {
        let mesh = cylinder_face(&loops, 1.0, 1.0, order)
            .triangulation(TOL)
            .to_polygon();
        assert_eq!(open_edges_inside(&mesh, &loops), 0, "{order:?}");
        let depth = depth_in_cylinder(&mesh);
        assert!(
            depth < TOL,
            "{order:?}: a triangle is {depth} inside the cylinder"
        );
    }
}

#[test]
fn slot_next_to_a_grid_line_keeps_its_edges() {
    const TOL: f64 = 0.01;
    let angles = grid_angles(TOL);
    let start = angles[angles.len() / 2] + 1.01e-6;
    let slot = vec![
        corner(4.0, start),
        corner(4.0, start + 0.01),
        corner(6.0, start + 0.01),
        corner(6.0, start),
    ];
    let loops = [quarter(10.0), slot];
    for order in ORDERS {
        let mesh = cylinder_face(&loops, 1.0, 1.0, order)
            .triangulation(TOL)
            .to_polygon();
        assert_eq!(open_edges_inside(&mesh, &loops), 0, "{order:?}");
        let depth = depth_in_cylinder(&mesh);
        assert!(
            depth < TOL,
            "{order:?}: a triangle is {depth} inside the cylinder"
        );
    }
}

#[test]
fn finely_scaled_parameter_follows_its_curvature() {
    // Notched quarters of cylinders whose axial parameter spans 2.5e-5 over their length.
    for (radius, length, tol) in [(5.0, 60.0, 0.01), (0.01, 0.25, 1.0e-4)] {
        let loops = [notched(length, length * 0.2..length * 0.8, 0.4)];
        for order in ORDERS {
            let mesh = cylinder_face(&loops, radius, length / 2.5e-5, order)
                .triangulation(tol)
                .to_polygon();
            assert_eq!(open_edges_inside(&mesh, &loops), 0, "{radius}, {order:?}");
            let depth = depth_in(&mesh, radius);
            assert!(
                depth < tol,
                "{radius}, {order:?}: a triangle is {depth} inside the cylinder"
            );
        }
    }
}

#[test]
fn thin_long_cylinder_grid_follows_the_tolerance() {
    // A notched quarter of a cylinder of radius 0.01 and length 0.25: a step that follows the
    // tolerance along its axis is about 3e-3 long, against about 4e-4 for the division of its arc.
    const TOL: f64 = 1.0e-4;
    let loops = [notched(0.25, 0.1..0.15, FRAC_PI_4)];
    for order in ORDERS {
        let mesh = cylinder_face(&loops, 0.01, 1.0, order)
            .triangulation(TOL)
            .to_polygon();
        let triangles = mesh.faces().len();
        assert!(triangles < 10_000, "{order:?}: {triangles} triangles");
        let depth = depth_in(&mesh, 0.01);
        assert!(
            depth < TOL,
            "{order:?}: a triangle is {depth} inside the cylinder"
        );
    }
}

#[test]
fn very_long_cylinder_grid_is_bounded() {
    let loops = [notched(1.0e9, 4.0e8..6.0e8, FRAC_PI_4)];
    for order in ORDERS {
        let shell = cylinder_face(&loops, 1.0, 1.0, order);
        let triangles = shell.triangulation(0.01).to_polygon().faces().len();
        assert!(triangles < 100_000, "{order:?}: {triangles} triangles");
    }
}

#[test]
fn fine_long_cylinder_grid_is_bounded() {
    // A notched quarter of a cylinder of radius 1 and length 1000 at a tolerance of 1e-4, which
    // a grid of steps as long as those of its arc would split into millions of points.
    const TOL: f64 = 1.0e-4;
    let loops = [notched(1000.0, 400.0..450.0, FRAC_PI_4)];
    let mesh = cylinder_face(&loops, 1.0, 1.0, Order::ZAngle)
        .triangulation(TOL)
        .to_polygon();
    let triangles = mesh.faces().len();
    assert!(triangles < 200_000, "{triangles} triangles");
    let depth = depth_in_cylinder(&mesh);
    assert!(depth < TOL, "a triangle is {depth} inside the cylinder");
}

#[test]
fn plain_cylinder_face_keeps_its_mesh() {
    // A quarter of a cylinder of radius 1 and length 100, whose mesh from its boundary alone
    // follows its curvature.
    const TOL: f64 = 1.0e-4;
    for order in ORDERS {
        let mesh = cylinder_face(&[quarter(100.0)], 1.0, 1.0, order)
            .triangulation(TOL)
            .to_polygon();
        let triangles = mesh.faces().len();
        assert!(triangles < 1_000, "{order:?}: {triangles} triangles");
        let depth = depth_in_cylinder(&mesh);
        assert!(
            depth < TOL,
            "{order:?}: a triangle is {depth} inside the cylinder"
        );
    }
}

#[test]
fn revolved_tube_keeps_its_mesh() {
    // A tube of radii 1 and 2 and length 100 turned around the z axis: its faces are cylinders
    // and flat annuli, whose meshes from their boundaries alone follow them.
    let points = [(1.0, 0.0), (2.0, 0.0), (2.0, 100.0), (1.0, 100.0)];
    let vertices: Vec<Vertex> = points
        .iter()
        .map(|(x, z)| builder::vertex(Point3::new(*x, 0.0, *z)))
        .collect();
    let profile: Wire = vertices
        .iter()
        .circular_tuple_windows()
        .map(|(v0, v1)| builder::line(v0, v1))
        .collect();
    let shell: Shell = builder::rsweep(
        &profile,
        Point3::origin(),
        Vector3::unit_z(),
        Rad(2.0 * PI),
        3,
    );
    let mut mesh = shell.triangulation(0.001).to_polygon();
    let triangles = mesh.faces().len();
    assert!(triangles < 2_000, "{triangles} triangles");
    mesh.put_together_same_attrs(TOLERANCE * 2.0)
        .remove_degenerate_faces();
    assert_eq!(mesh.shell_condition(), ShellCondition::Closed);
}

#[test]
fn revolved_rod_is_closed() {
    // A rod of radius 2 and length 20 turned around the z axis: its end caps are discs, whose
    // surface collapses to a point on the axis.
    let points = [(0.0, 0.0), (2.0, 0.0), (2.0, 20.0), (0.0, 20.0)];
    let vertices: Vec<Vertex> = points
        .iter()
        .map(|(x, z)| builder::vertex(Point3::new(*x, 0.0, *z)))
        .collect();
    let profile: Wire = vertices
        .windows(2)
        .map(|v| builder::line(&v[0], &v[1]))
        .collect();
    for division in 2..=4 {
        let shell: Shell = builder::rsweep(
            &profile,
            Point3::origin(),
            Vector3::unit_z(),
            Rad(2.0 * PI),
            division,
        );
        for tol in [0.05, 0.01] {
            let mut mesh = shell.triangulation(tol).to_polygon();
            mesh.put_together_same_attrs(TOLERANCE * 2.0)
                .remove_degenerate_faces();
            assert_eq!(
                mesh.shell_condition(),
                ShellCondition::Closed,
                "{division} divisions, tolerance {tol}",
            );
        }
    }
}
