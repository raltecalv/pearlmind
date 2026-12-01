use pearlmind_physics::elements::find_by_symbol;
use pearlmind_physics::{
    axial_stress_mpa, binary_structural_integrity, thermal_expansion_meters,
};

#[test]
fn titanium_grade5_elastic_stress_and_binary_truth() {
    let ti = find_by_symbol("Ti").expect("Titanium must exist in registry");
    // 0.2% elastic strain -> σ = 113.8 GPa * 0.002 = 227.6 MPa < 950 MPa
    let stress = axial_stress_mpa(ti.youngs_modulus_gpa, 0.002);
    assert!((stress - 227.6).abs() < 1e-6);
    assert_eq!(
        binary_structural_integrity(
            stress,
            ti.tensile_strength_mpa,
            300.0,
            ti.melting_point_kelvin,
        ),
        1
    );

    // 1.0% strain exceeds tensile limit -> Binary Truth returns 0 (failure)
    let over_stress = axial_stress_mpa(ti.youngs_modulus_gpa, 0.01);
    assert_eq!(
        binary_structural_integrity(
            over_stress,
            ti.tensile_strength_mpa,
            300.0,
            ti.melting_point_kelvin,
        ),
        0
    );
}

#[test]
fn aluminium_thermal_expansion_matches_nist_formula() {
    let al = find_by_symbol("Al").expect("Aluminium must exist in registry");
    let delta_l = thermal_expansion_meters(al.linear_expansion_alpha_per_k, 10.0, 100.0);
    assert!((delta_l - 0.0236).abs() < 1e-6);
}
