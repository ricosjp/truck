use crate::{wasm_bindgen, IntoWasm, Solid};
use truck_shapeops as shapeops;

const SHAPEOPS_TOLERANCE: f64 = 0.05;

/// Intersection components, an empty array for an empty result, or undefined on failure.
#[wasm_bindgen]
pub fn and(solid0: &Solid, solid1: &Solid, tol: Option<f64>) -> Option<Vec<Solid>> {
    let tol = tol.unwrap_or(SHAPEOPS_TOLERANCE);
    shapeops::and(solid0, solid1, tol)
        .map(|solids| solids.into_iter().map(IntoWasm::into_wasm).collect())
}

/// Union components, an empty array for an empty result, or undefined on failure.
#[wasm_bindgen]
pub fn or(solid0: &Solid, solid1: &Solid, tol: Option<f64>) -> Option<Vec<Solid>> {
    let tol = tol.unwrap_or(SHAPEOPS_TOLERANCE);
    shapeops::or(solid0, solid1, tol)
        .map(|solids| solids.into_iter().map(IntoWasm::into_wasm).collect())
}

/// not operator
#[wasm_bindgen]
pub fn not(solid: &Solid) -> Solid {
    let mut solid = solid.clone();
    solid.not();
    solid
}
