use ruststep::{ast::Name, tables::PlaceHolder};
use truck_meshalgo::prelude::*;
use truck_stepio::r#in::*;
use truck_topology::shell::ShellCondition;

const STEP_DIRECTORY: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../resources/step/");

const STEP_FILES: &[&str] = &[
    "occt-cone.step",
    "occt-cube.step",
    "occt-cylinder.step",
    "occt-sphere.step",
    "occt-torus.step",
    "abc-0000.step",
    "abc-0006.step",
    "abc-0008.step",
    "abc-0035.step",
];

#[test]
fn tessellate_shape() {
    STEP_FILES.iter().for_each(|name| {
        let path = [STEP_DIRECTORY, name].concat();
        let step_string = std::fs::read_to_string(path).unwrap();
        let table = Table::from_step(&step_string).unwrap();
        table.shell.values().for_each(|step_shell| {
            let cshell = table.to_compressed_shell(step_shell).unwrap();
            let bdb = cshell.triangulation(0.01).to_polygon().bounding_box();
            let diag = bdb.max() - bdb.min();
            let r = diag.x.min(diag.y).min(diag.z);
            let mut poly = cshell.triangulation(0.01 * r).to_polygon();
            poly.put_together_same_attrs(TOLERANCE * 50.0)
                .remove_degenerate_faces();
            assert_eq!(poly.shell_condition(), ShellCondition::Closed, "{name}");
        });
    });
}

#[test]
fn shell_conversion_reports_a_missing_edge_curve() {
    let mut table = Table::from_step(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../resources/step/occt-cube.step",
    )))
    .unwrap();
    let intact = table.to_compressed_shell(&table.shell[&16]).unwrap();
    assert_eq!(intact.vertices.len(), 8);
    assert_eq!(intact.edges.len(), 12);
    assert_eq!(intact.faces.len(), 6);

    table.edge_curve.get_mut(&56).unwrap().edge_geometry = PlaceHolder::Ref(Name::Entity(1000));
    let error = table
        .to_compressed_shell(&table.shell[&16])
        .unwrap_err()
        .to_string();
    assert!(error.contains("EDGE_CURVE #56"), "{error}");
    assert!(error.contains("#1000"), "{error}");
    assert_eq!(
        table
            .to_compressed_solid(&table.manifold_solid_brep[&15])
            .unwrap_err()
            .to_string(),
        error,
    );

    let other_shell = ShellHolder {
        label: String::new(),
        cfs_faces: vec![PlaceHolder::Ref(Name::Entity(137))],
    };
    let shell = table.to_compressed_shell(&other_shell).unwrap();
    assert_eq!(shell.faces.len(), 1);
    assert_eq!(shell.edges.len(), 4);
}

#[test]
fn shell_conversion_reports_other_missing_topology() {
    let table = Table::from_step(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../resources/step/occt-cube.step",
    )))
    .unwrap();
    let mut missing_vertex = table.clone();
    missing_vertex.vertex_point.remove(&57).unwrap();
    let error = missing_vertex
        .to_compressed_shell(&missing_vertex.shell[&16])
        .unwrap_err()
        .to_string();
    assert!(error.contains("EDGE_CURVE #56"), "{error}");
    assert!(error.contains("VERTEX_POINT #57"), "{error}");

    let mut missing_boundary = table;
    missing_boundary.face_bound.remove(&18).unwrap();
    let error = missing_boundary
        .to_compressed_shell(&missing_boundary.shell[&16])
        .unwrap_err()
        .to_string();
    assert!(error.contains("face #17"), "{error}");
    assert!(error.contains("face bound #18"), "{error}");
}

#[test]
fn shell_conversion_resolves_vertex_loop() {
    let mut table = Table::from_step(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../resources/step/occt-sphere.step",
    )))
    .unwrap();
    let step_shell = &table.shell[&16];
    let shell = table.to_compressed_shell(step_shell).unwrap();
    assert_eq!(shell.faces.len(), 1);
    assert!(shell.faces[0].boundaries.is_empty());

    table.vertex_point.remove(&20).unwrap();
    let error = table
        .to_compressed_shell(step_shell)
        .unwrap_err()
        .to_string();
    assert!(error.contains("VERTEX_LOOP #19"), "{error}");
    assert!(error.contains("#20"), "{error}");
}
