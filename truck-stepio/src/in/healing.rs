//! Opt-in repairs to apply to parsed STEP data.

use super::{
    Axis2Placement3dHolder, CartesianPointHolder, DirectionHolder, InnerSpace, Name, PlaceHolder,
    Table, Vector3, TOLERANCE2,
};
use derive_more::{Display, Error};
use std::collections::HashMap;

/// A 3D placement that could not be repaired.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Display, Error)]
pub enum PlacementError {
    /// The location is missing, unresolved, or not a finite 3D point.
    #[display("location must resolve to a finite 3D point")]
    InvalidLocation,
    /// The explicit Z direction is unresolved, zero, or not a finite 3D direction.
    #[display("axis must resolve to a finite, nonzero 3D direction")]
    InvalidAxis,
    /// The explicit reference direction is unresolved or not a finite 3D direction.
    #[display("reference direction must resolve to a finite 3D direction")]
    InvalidReferenceDirection,
}

/// Results of repairing 3D placements, sorted by STEP entity ID.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct PlacementReport {
    /// IDs of placements that changed.
    pub repaired: Vec<u64>,
    /// IDs and reasons for placements left with unresolved errors.
    pub unresolved: Vec<(u64, PlacementError)>,
}

/// Repairs directions in the table's `AXIS2_PLACEMENT_3D` entities.
///
/// Placement conversion already defaults to global X when `ref_direction` is omitted.
/// When global X is nearly parallel to the placement's Z axis, this repair supplies
/// global Y so the projected reference direction stays nonzero. A zero or nearly
/// parallel explicit reference direction is replaced with global X when usable and
/// global Y otherwise.
///
/// The repair also normalizes non-unit Z axes. Replacing a degenerate reference
/// direction can choose a new orientation around Z.
/// Replacements belong to the placement, so shared `DIRECTION` entities are preserved.
/// Placements with unresolved errors are left as they were.
pub fn repair_axis2_placements_3d(table: &mut Table) -> PlacementReport {
    let mut report = PlacementReport::default();
    for (&id, placement) in &mut table.axis2_placement_3d {
        match repair_placement(placement, &table.cartesian_point, &table.direction) {
            Ok(true) => report.repaired.push(id),
            Ok(false) => {}
            Err(error) => report.unresolved.push((id, error)),
        }
    }
    report.repaired.sort_unstable();
    report.unresolved.sort_unstable_by_key(|&(id, _)| id);
    report
}

fn repair_placement(
    placement: &mut Axis2Placement3dHolder,
    points: &HashMap<u64, CartesianPointHolder>,
    directions: &HashMap<u64, DirectionHolder>,
) -> Result<bool, PlacementError> {
    use PlacementError::*;
    resolve(&placement.location, points)
        .and_then(|point| finite_vector(&point.coordinates))
        .ok_or(InvalidLocation)?;

    let axis = read_direction(placement.axis.as_ref(), directions, Vector3::unit_z())
        .ok_or(InvalidAxis)?;
    let unit_axis = unit_direction(axis).ok_or(InvalidAxis)?;
    let reference = read_direction(
        placement.ref_direction.as_ref(),
        directions,
        Vector3::unit_x(),
    )
    .ok_or(InvalidReferenceDirection)?;

    let parallel = |direction: Vector3| unit_axis.cross(direction).magnitude2() <= TOLERANCE2;
    let replacement_reference = match unit_direction(reference) {
        Some(direction) if !parallel(direction) => {
            // The placement conversion normalizes the projected reference direction.
            // Scale extreme ratios first so its squared length is representable.
            (!reference.magnitude2().is_normal()).then_some(direction)
        }
        _ if parallel(Vector3::unit_x()) => Some(Vector3::unit_y()),
        _ => Some(Vector3::unit_x()),
    };
    let replace_axis = (axis.magnitude2() - 1.0).abs() > 16.0 * f64::EPSILON;
    if replace_axis {
        placement.axis = Some(owned_direction(unit_axis));
    }
    if let Some(reference) = replacement_reference {
        placement.ref_direction = Some(owned_direction(reference));
    }
    Ok(replace_axis || replacement_reference.is_some())
}

fn resolve<'a, T>(value: &'a PlaceHolder<T>, entities: &'a HashMap<u64, T>) -> Option<&'a T> {
    match value {
        PlaceHolder::Owned(value) => Some(value),
        PlaceHolder::Ref(Name::Entity(id)) => entities.get(id),
        PlaceHolder::Ref(_) => None,
    }
}

fn read_direction(
    value: Option<&PlaceHolder<DirectionHolder>>,
    directions: &HashMap<u64, DirectionHolder>,
    default: Vector3,
) -> Option<Vector3> {
    match value {
        Some(value) => finite_vector(&resolve(value, directions)?.direction_ratios),
        None => Some(default),
    }
}

fn finite_vector(values: &[f64]) -> Option<Vector3> {
    match *values {
        [x, y, z] if x.is_finite() && y.is_finite() && z.is_finite() => Some(Vector3::new(x, y, z)),
        _ => None,
    }
}

fn unit_direction(vector: Vector3) -> Option<Vector3> {
    // Scale first to avoid underflow or overflow when computing the length.
    let scale = vector.x.abs().max(vector.y.abs()).max(vector.z.abs());
    (scale > 0.0).then(|| (vector / scale).normalize())
}

fn owned_direction(vector: Vector3) -> PlaceHolder<DirectionHolder> {
    PlaceHolder::Owned(DirectionHolder {
        label: String::new(),
        direction_ratios: vec![vector.x, vector.y, vector.z],
    })
}

/// A conical surface angle that could not be converted.
#[derive(Debug, Clone, Copy, PartialEq, Display, Error)]
pub enum ConicalAngleError {
    /// No conical surface has the given STEP entity ID.
    #[display("the STEP entity is not a conical surface in this table")]
    MissingSurface,
    /// The supplied angle is non-finite or has a magnitude of 90 degrees or more.
    #[display("the original semi-angle must be between -90 and 90 degrees")]
    InvalidDegrees,
    /// The stored angle matches neither the supplied degrees nor their radian equivalent.
    #[display("stored semi-angle {actual} differs from the original and converted values")]
    UnexpectedAngle {
        /// The angle currently stored in the table.
        actual: f64,
    },
}

/// Converts the semi-angle of one `CONICAL_SURFACE` from degrees to radians.
///
/// Pass the original semi-angle as written in the STEP file for an entity known to use
/// degrees. The conversion matches this value exactly before editing. It returns
/// `Ok(true)` after a change and `Ok(false)` when the radian value is already present.
pub fn convert_conical_surface_angle_from_degrees(
    table: &mut Table,
    id: u64,
    original_degrees: f64,
) -> Result<bool, ConicalAngleError> {
    use ConicalAngleError::*;
    if !(-90.0 < original_degrees && original_degrees < 90.0) {
        return Err(InvalidDegrees);
    }
    let surface = table.conical_surface.get_mut(&id).ok_or(MissingSurface)?;
    let radians = original_degrees.to_radians();
    if surface.semi_angle == radians {
        return Ok(false);
    }
    if surface.semi_angle != original_degrees {
        return Err(UnexpectedAngle {
            actual: surface.semi_angle,
        });
    }
    surface.semi_angle = radians;
    Ok(true)
}
