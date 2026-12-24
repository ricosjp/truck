use truck_stepio::r#in::*;

const STEP_DIRECTORY: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../resources/step/");

#[test]
fn occt_assy() {
    let step_string = std::fs::read_to_string([STEP_DIRECTORY, "occt-assy.step"].concat()).unwrap();
    let table = Table::from_step(&step_string).unwrap();
    let assy = table.step_assy().unwrap();
    assert_eq!(assy.len(), 3);
    let top = assy.top_nodes().next().unwrap();
    let paths = assy.maximal_paths_iter(top.index()).collect::<Vec<_>>();
    assert_eq!(paths.len(), 5);
}

#[test]
fn assembly_preserves_shell_conversion_error() {
    let step_string = std::fs::read_to_string([STEP_DIRECTORY, "occt-assy.step"].concat()).unwrap();
    let mut table = Table::from_step(&step_string).unwrap();
    table.edge_curve.remove(&85).unwrap();
    let error = table.step_assy().unwrap_err().to_string();
    assert!(error.contains("representation item #79"), "{error}");
    assert!(error.contains("EDGE_CURVE #85"), "{error}");
}
