use truck_meshalgo::prelude::*;
use truck_modeling::*;

fn cube(origin: Point3, size: f64) -> Solid {
    let v = builder::vertex(origin);
    let e = builder::tsweep(&v, Vector3::unit_x() * size);
    let f = builder::tsweep(&e, Vector3::unit_y() * size);
    builder::tsweep(&f, Vector3::unit_z() * size)
}

fn single(solids: Vec<Solid>) -> Solid {
    let [solid]: [Solid; 1] = solids.try_into().unwrap();
    solid
}

fn volume(solid: &Solid) -> f64 { solid.triangulation(0.01).to_polygon().volume() }

#[test]
fn disjoint_cubes() {
    let a = cube(Point3::origin(), 1.0);
    let b = cube(Point3::new(0.1, 0.1, 1.1), 1.0);
    // The ray from (1, 1, 0) enters through the reversed bottom face of b
    // and exits through its top face. The two crossings must cancel.
    for (left, right) in [(&a, &b), (&b, &a)] {
        let union = crate::or(left, right, 0.01).unwrap();
        assert_eq!(union.len(), 2);
        for solid in union {
            assert_eq!(solid.boundaries().len(), 1);
            assert_near!(volume(&solid), 1.0);
        }
        let common = crate::and(left, right, 0.01).unwrap();
        assert!(common.is_empty());
    }
}

#[test]
fn nested_cubes() {
    let outer = cube(Point3::origin(), 1.0);
    let inner = cube(Point3::new(0.25, 0.25, 0.25), 0.5);
    for (left, right) in [(&outer, &inner), (&inner, &outer)] {
        let union = single(crate::or(left, right, 0.01).unwrap());
        let common = single(crate::and(left, right, 0.01).unwrap());
        assert_eq!(union.boundaries().len(), 1);
        assert_eq!(common.boundaries().len(), 1);
        assert_near!(volume(&union), 1.0);
        assert_near!(volume(&common), 0.125);
    }
}

#[test]
fn empty_solid() {
    let empty = Solid::new(Vec::new());
    let a = cube(Point3::origin(), 1.0);
    for (left, right) in [(&a, &empty), (&empty, &a)] {
        assert!(crate::and(left, right, 0.01).unwrap().is_empty());
        assert_near!(volume(&single(crate::or(left, right, 0.01).unwrap())), 1.0);
    }
    assert!(crate::or(&empty, &empty, 0.01).unwrap().is_empty());
}

#[test]
fn hollow_cube_and_island() {
    let outer = cube(Point3::origin(), 1.0);
    let mut hole = cube(Point3::new(0.25, 0.25, 0.25), 0.5);
    hole.not();
    let island = cube(Point3::new(0.375, 0.375, 0.375), 0.25);
    for (left, right) in [(&outer, &hole), (&hole, &outer)] {
        let hollow = single(crate::and(left, right, 0.01).unwrap());
        let shells = hollow.boundaries();
        assert_eq!(shells.len(), 2);
        assert_near!(shells[0].triangulation(0.01).to_polygon().volume(), 1.0);
        assert_near!(shells[1].triangulation(0.01).to_polygon().volume(), -0.125);
        assert!(crate::and(&hollow, &island, 0.01).unwrap().is_empty());
        let mut union = crate::or(&island, &hollow, 0.01).unwrap();
        union.sort_by_key(|s| s.boundaries().len());
        assert_eq!(union.len(), 2);
        assert_near!(volume(&union[0]), 0.25_f64.powi(3));
        assert_near!(volume(&union[1]), 0.875);
    }
}

#[test]
fn cut_through_cavity() {
    let outer = cube(Point3::origin(), 1.0);
    let mut hole = cube(Point3::new(0.25, 0.25, 0.25), 0.5);
    hole.not();
    let hollow = single(crate::and(&outer, &hole, 0.01).unwrap());

    // Cutting through the cavity opens it to the outside. The cut face is a frame.
    let cutter = cube(Point3::new(-1.5, -0.5, -0.5), 2.0);
    for (left, right) in [(&hollow, &cutter), (&cutter, &hollow)] {
        let half = single(crate::and(left, right, 0.01).unwrap());
        assert_eq!(half.boundaries().len(), 1);
        assert_near!(volume(&half), 0.4375);
    }

    // Removing the slab 0.4 < x < 0.6 leaves two separate open cavities.
    let origin = Point3::new(0.4, -0.5, -0.5);
    let mut slab = builder::scaled(&cube(origin, 2.0), origin, Vector3::new(0.1, 1.0, 1.0));
    slab.not();
    let parts = crate::and(&hollow, &slab, 0.01).unwrap();
    assert_eq!(parts.len(), 2);
    for part in parts {
        assert_eq!(part.boundaries().len(), 1);
        assert_near!(volume(&part), 0.3625);
    }
}

#[test]
fn disjoint_difference() {
    let a = cube(Point3::origin(), 1.0);
    let mut b = cube(Point3::new(3.0, 3.0, 3.0), 1.0);
    b.not();
    assert_near!(volume(&single(crate::and(&a, &b, 0.01).unwrap())), 1.0);
}

#[test]
fn disconnected_input() {
    // A union from the old API could contain two independent outer shells.
    let a = cube(Point3::origin(), 1.0);
    let b = cube(Point3::new(3.0, 3.0, 3.0), 1.0);
    let pair = Solid::new(vec![a.boundaries()[0].clone(), b.boundaries()[0].clone()]);
    let inner = cube(Point3::new(0.25, 0.25, 0.25), 0.5);
    assert_near!(
        volume(&single(crate::and(&pair, &inner, 0.01).unwrap())),
        0.125
    );

    // Only one shell intersects the cutter. The other remains closed.
    let cutter = cube(Point3::new(0.5, 0.5, 0.5), 1.0);
    let mut union = crate::or(&cutter, &pair, 0.01).unwrap();
    union.sort_by_key(|s| s.face_iter().count());
    assert_eq!(union.len(), 2);
    assert_near!(volume(&union[0]), 1.0);
    assert_near!(volume(&union[1]), 1.875);
}

#[test]
fn unbounded_component() {
    let mut a = cube(Point3::origin(), 1.0);
    let mut b = cube(Point3::new(3.0, 3.0, 3.0), 1.0);
    a.not();
    b.not();
    let exterior = single(crate::and(&a, &b, 0.01).unwrap());
    assert_eq!(exterior.boundaries().len(), 2);
    assert_near!(volume(&exterior), -2.0);
    // The union of these complements is all space.
    assert!(crate::or(&a, &b, 0.01).is_none());
}

#[test]
fn split_cube() {
    let a = cube(Point3::origin(), 1.0);
    let origin = Point3::new(0.25, -0.5, -0.5);
    let mut cutter = builder::scaled(&cube(origin, 2.0), origin, Vector3::new(0.25, 1.0, 1.0));
    cutter.not();
    // Roundoff after rotation can put a point on the cut just inside its inverse loop.
    let axis = Vector3::new(1.0, 2.0, 3.0).normalize();
    let rotate = |s: &Solid| builder::rotated(s, Point3::origin(), axis, Rad(0.5));
    for (solid, tool) in [(&a, &cutter), (&rotate(&a), &rotate(&cutter))] {
        let halves = crate::and(solid, tool, 0.01).unwrap();
        assert_eq!(halves.len(), 2);
        for half in halves {
            assert_eq!(half.boundaries().len(), 1);
            assert_near!(volume(&half), 0.25);
        }
    }
}

#[test]
fn partial_face_contact_or_issue_57() {
    let a = cube(Point3::origin(), 1.0);
    let b = cube(Point3::new(0.1, 0.1, 1.0), 1.0);
    for (left, right) in [(&a, &b), (&b, &a)] {
        let union = single(crate::or(left, right, 0.01).unwrap());
        assert_eq!(union.boundaries().len(), 1);
        let mesh = union.triangulation(0.01).to_polygon();
        assert_near!(mesh.volume(), 2.0);
        // Volume alone would not detect an internal pair of coincident faces.
        let area: f64 = mesh
            .tri_faces()
            .iter()
            .map(|tri| {
                let [p, q, r] = tri.map(|v| mesh.positions()[v.pos]);
                (q - p).cross(r - p).magnitude() / 2.0
            })
            .sum();
        assert_near!(area, 12.0 - 2.0 * 0.9 * 0.9);
    }
}

#[test]
fn coincident_boundaries_do_not_panic() {
    let a = cube(Point3::origin(), 1.0);
    // Full face contact can leave an open shell. Shared edges can produce a
    // non-simple wire. Either operation may fail, but must not panic.
    for y in [0.0, 0.5] {
        let b = cube(Point3::new(0.0, y, 1.0), 1.0);
        if let Some(union) = crate::or(&a, &b, 0.01) {
            let union = single(union);
            assert_eq!(union.boundaries().len(), 1);
            assert_near!(union.triangulation(0.01).to_polygon().volume(), 2.0);
        }
        if let Some(common) = crate::and(&a, &b, 0.01) {
            assert!(common.is_empty());
        }
    }
}

#[test]
fn small_overlap_and() {
    for size in [0.1, 1.0, 10.0] {
        let a = cube(Point3::origin(), size);
        let b = cube(Point3::new(0.95, 0.95, 0.95) * size, size);
        let common = single(crate::and(&a, &b, 0.01 * size).unwrap());
        assert_eq!(common.boundaries().len(), 1);
        let volume = common.triangulation(0.001 * size).to_polygon().volume();
        assert_near!(volume / size.powi(3), 0.05_f64.powi(3));
    }
}

#[test]
fn punched_cube() {
    let v = builder::vertex(Point3::origin());
    let e = builder::tsweep(&v, Vector3::unit_x());
    let f = builder::tsweep(&e, Vector3::unit_y());
    let cube: Solid = builder::tsweep(&f, Vector3::unit_z());

    let v = builder::vertex(Point3::new(0.5, 0.25, -0.5));
    let w = builder::rsweep(
        &v,
        Point3::new(0.5, 0.5, 0.0),
        Vector3::unit_z(),
        Rad(7.0),
        3,
    );
    let f = builder::try_attach_plane(&[w]).unwrap();
    let mut cylinder = builder::tsweep(&f, Vector3::unit_z() * 2.0);
    cylinder.not();
    let and = crate::and(&cube, &cylinder, 0.05).unwrap();

    let poly = single(and).triangulation(0.01).to_polygon();
    let file = std::fs::File::create("punched-cube.obj").unwrap();
    obj::write(&poly, file).unwrap();
}

#[test]
fn adjacent_cubes_or() {
    let v = builder::vertex(Point3::origin());
    let e = builder::tsweep(&v, Vector3::unit_x());
    let f = builder::tsweep(&e, Vector3::unit_y());
    let cube: Solid = builder::tsweep(&f, Vector3::unit_z());

    let v = builder::vertex(Point3::new(0.5, 0.5, 1.0));
    let w = builder::tsweep(&v, Vector3::unit_x());
    let f = builder::tsweep(&w, Vector3::unit_y());
    let cube2: Solid = builder::tsweep(&f, Vector3::unit_z());

    let result = crate::or(&cube, &cube2, 0.05);
    assert!(
        result.is_some(),
        "Boolean OR of adjacent cubes should succeed"
    );
    let solid = single(result.unwrap());

    // The result should be a single solid (one shell)
    assert_eq!(solid.boundaries().len(), 1);

    // Triangulate to check volume and bounding box
    let poly = solid.triangulation(0.01).to_polygon();

    // The volume of two unit cubes sharing only a portion of their boundary should be 2.0
    assert_near!(poly.volume(), 2.0);

    // Check the center of gravity
    let homog = poly.center_of_gravity();
    assert_near!(homog.to_point(), Point3::new(0.75, 0.75, 1.0));

    // Check the bounding box
    let bbx = poly.bounding_box();
    assert_near!(bbx.min(), Point3::new(0.0, 0.0, 0.0));
    assert_near!(bbx.max(), Point3::new(1.5, 1.5, 2.0));

    // Optional: check face count.
    // Two cubes normally have 6 faces each.
    // After union, the internal shared part is removed.
    // We expect around 12 faces as analyzed.
    assert_eq!(solid.face_iter().count(), 12);
}
