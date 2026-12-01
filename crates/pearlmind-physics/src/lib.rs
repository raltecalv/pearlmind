//! PearlMind 118-Element Empirical Physics & Stress Solver Crate.
//!
//! Implements the Binary Truth Principle ("1 is yes and 0 is no") with
//! zero synthetic hit-points.

pub mod elements;

/// Computes axial stress σ (MPa) from Young's Modulus E (GPa) and dimensionless strain ε.
/// σ = E · ε  (1 GPa = 1000 MPa)
pub fn axial_stress_mpa(youngs_modulus_gpa: f64, strain: f64) -> f64 {
    (youngs_modulus_gpa * 1000.0) * strain
}

/// Computes linear thermal expansion ΔL (meters) via ΔL = α_L · L₀ · ΔT.
pub fn thermal_expansion_meters(alpha_l: f64, length_m: f64, delta_temp_k: f64) -> f64 {
    alpha_l * length_m * delta_temp_k
}

/// Binary structural integrity check (1 = intact, 0 = yielded/ruptured).
pub fn binary_structural_integrity(
    applied_stress_mpa: f64,
    tensile_strength_mpa: f64,
    temp_k: f64,
    melting_point_k: f64,
) -> u8 {
    if applied_stress_mpa < tensile_strength_mpa && temp_k < melting_point_k {
        1
    } else {
        0
    }
}
