use truck_meshalgo::prelude::*;
use truck_modeling::*;

fn cube(origin: Point3, size: f64) -> Solid {
    let v = builder::vertex(origin);
    let e = builder::tsweep(&v, Vector3::unit_x() * size);
    let f = builder::tsweep(&e, Vector3::unit_y() * size);
    builder::tsweep(&f, Vector3::unit_z() * size)
}

#[test]
fn disjoint_cubes() {
    let a = cube(Point3::origin(), 1.0);
    let b = cube(Point3::new(0.1, 0.1, 1.1), 1.0);
    // The ray from (1, 1, 0) enters through the reversed bottom face of b
    // and exits through its top face. The two crossings must cancel.
    for (left, right) in [(&a, &b), (&b, &a)] {
        let union = crate::or(left, right, 0.01).unwrap();
        assert_eq!(union.boundaries().len(), 2);
        for shell in union.boundaries() {
            assert_near!(shell.triangulation(0.01).to_polygon().volume(), 1.0);
        }
        let common = crate::and(left, right, 0.01).unwrap();
        assert!(common.boundaries().is_empty());
    }
}

#[test]
fn nested_cubes() {
    let outer = cube(Point3::origin(), 1.0);
    let inner = cube(Point3::new(0.25, 0.25, 0.25), 0.5);
    for (left, right) in [(&outer, &inner), (&inner, &outer)] {
        let union = crate::or(left, right, 0.01).unwrap();
        let common = crate::and(left, right, 0.01).unwrap();
        assert_eq!(union.boundaries().len(), 1);
        assert_eq!(common.boundaries().len(), 1);
        assert_near!(union.triangulation(0.01).to_polygon().volume(), 1.0);
        assert_near!(common.triangulation(0.01).to_polygon().volume(), 0.125);
    }
}

#[test]
fn partial_face_contact_or_issue_57() {
    let a = cube(Point3::origin(), 1.0);
    let b = cube(Point3::new(0.1, 0.1, 1.0), 1.0);
    for (left, right) in [(&a, &b), (&b, &a)] {
        let union = crate::or(left, right, 0.01).unwrap();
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
            assert_eq!(union.boundaries().len(), 1);
            assert_near!(union.triangulation(0.01).to_polygon().volume(), 2.0);
        }
        if let Some(common) = crate::and(&a, &b, 0.01) {
            assert!(common.boundaries().is_empty());
        }
    }
}

#[test]
fn small_overlap_and() {
    for size in [0.1, 1.0, 10.0] {
        let a = cube(Point3::origin(), size);
        let b = cube(Point3::new(0.95, 0.95, 0.95) * size, size);
        let common = crate::and(&a, &b, 0.01 * size).unwrap();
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

    let poly = and.triangulation(0.01).to_polygon();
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
    let solid = result.unwrap();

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
