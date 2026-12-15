use truck_geometry::prelude::*;
use truck_stepio::r#in::*;
use truck_topology::compress::*;

const STEP_DIRECTORY: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../resources/step/");

/// Whether each edge of `wire` starts where the previous one ends, the last one where the first
/// one starts.
fn is_closed<C, S>(shell: &CompressedShell<impl Copy, C, S>, wire: &[CompressedEdgeIndex]) -> bool {
    let ends = |e: &CompressedEdgeIndex| {
        let (front, back) = shell.edges[e.index].vertices;
        match e.orientation {
            true => (front, back),
            false => (back, front),
        }
    };
    wire.iter()
        .zip(wire.iter().cycle().skip(1))
        .all(|(e, next)| ends(e).1 == ends(next).0)
}

#[test]
fn unreadable_edge_skips_its_faces() {
    let step_string = std::fs::read_to_string([STEP_DIRECTORY, "occt-cube.step"].concat()).unwrap();
    // The first edge of the cube takes its curve from its pcurve, whose first associated geometry
    // is now the plane itself: it cannot be read.
    let line = "#26 = SURFACE_CURVE('',#27,(#31,#43),.PCURVE_S1.);";
    assert!(step_string.contains(line));
    let step_string =
        step_string.replace(line, "#26 = SURFACE_CURVE('',#27,(#32,#43),.PCURVE_S1.);");
    let table = Table::from_step(&step_string).unwrap();
    let step_shell = table.shell.values().next().unwrap();
    let shell = table.to_compressed_shell(step_shell).unwrap();
    assert_eq!(shell.edges.len(), 11);
    // The two faces along the edge are skipped; the others keep their own edges.
    assert_eq!(shell.faces.len(), 4);
    for face in &shell.faces {
        for wire in &face.boundaries {
            assert!(wire.iter().all(|e| e.index < shell.edges.len()));
            assert!(is_closed(&shell, wire));
        }
    }
}

#[test]
fn unreadable_vertex_skips_its_faces() {
    let step_string = std::fs::read_to_string([STEP_DIRECTORY, "occt-cube.step"].concat()).unwrap();
    // A vertex of the cube now refers to a direction for its point: it cannot be read.
    let line = "#22 = VERTEX_POINT('',#23);";
    assert!(step_string.contains(line));
    let step_string = step_string.replace(line, "#22 = VERTEX_POINT('',#30);");
    let table = Table::from_step(&step_string).unwrap();
    let step_shell = table.shell.values().next().unwrap();
    let shell = table.to_compressed_shell(step_shell).unwrap();
    // The three edges at the vertex and the three faces around it are skipped.
    assert_eq!(shell.vertices.len(), 7);
    assert_eq!(shell.edges.len(), 9);
    assert_eq!(shell.faces.len(), 3);
    for edge in &shell.edges {
        let (t0, t1) = edge.curve.range_tuple();
        assert!(edge.curve.subs(t0).near(&shell.vertices[edge.vertices.0]));
        assert!(edge.curve.subs(t1).near(&shell.vertices[edge.vertices.1]));
    }
    for face in &shell.faces {
        for wire in &face.boundaries {
            assert!(is_closed(&shell, wire));
        }
    }
}

/// Reads occt-cube.step with `line` replaced by `broken`, and checks that only the face that it
/// bounds is skipped.
fn assert_unreadable_bound_skips_its_face(line: &str, broken: &str) {
    let step_string = std::fs::read_to_string([STEP_DIRECTORY, "occt-cube.step"].concat()).unwrap();
    assert!(step_string.contains(line));
    let table = Table::from_step(&step_string.replace(line, broken)).unwrap();
    let step_shell = table.shell.values().next().unwrap();
    let shell = table.to_compressed_shell(step_shell).unwrap();
    // Every edge of the face also bounds another face.
    assert_eq!(shell.vertices.len(), 8);
    assert_eq!(shell.edges.len(), 12);
    assert_eq!(shell.faces.len(), 5);
    for face in &shell.faces {
        assert_eq!(face.boundaries.len(), 1);
        assert!(is_closed(&shell, &face.boundaries[0]));
    }
}

#[test]
fn unreadable_loop_skips_its_face() {
    // The edges of the loop are no longer a list: the loop cannot be read.
    assert_unreadable_bound_skips_its_face(
        "#19 = EDGE_LOOP('',(#20,#55,#83,#111));",
        "#19 = EDGE_LOOP('',#20);",
    );
}

#[test]
fn unreadable_face_bound_skips_its_face() {
    // The orientation of the bound is not a boolean: the bound cannot be read.
    assert_unreadable_bound_skips_its_face(
        "#18 = FACE_BOUND('',#19,.F.);",
        "#18 = FACE_BOUND('',#19,.X.);",
    );
}
