//! Empirical 118-element material registry and physical failure models.
//! Every element registered in `pearlmind-physics/src/elements/` must declare
//! empirical NIST/IUPAC density, Young's modulus, yield limits, hardness, and
//! thermal properties.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FailureMode {
    DuctilePlastic,
    BrittleCleavage,
    FatigueFracture,
    CreepFailure,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WaterReactivity {
    Violent,
    Moderate,
    Slow,
    Inert,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ElementSpec {
    pub atomic_number: u8,
    pub symbol: &'static str,
    pub name: &'static str,
    pub density_g_cm3: f64,
    pub youngs_modulus_gpa: f64,
    pub tensile_strength_mpa: f64,
    pub melting_point_kelvin: f64,
    pub thermal_conductivity_w_mk: f64,
    pub linear_expansion_alpha_per_k: f64,
    pub mohs_hardness: f64,
    pub reactivity_water: WaterReactivity,
    pub failure_mode: FailureMode,
}

pub const CORE_ELEMENTS: &[ElementSpec] = &[
    ElementSpec {
        atomic_number: 6,
        symbol: "C",
        name: "Carbon (Graphene & Diamond Lattice)",
        density_g_cm3: 2.267,
        youngs_modulus_gpa: 1050.0,
        tensile_strength_mpa: 130_000.0,
        melting_point_kelvin: 3823.0,
        thermal_conductivity_w_mk: 4000.0,
        linear_expansion_alpha_per_k: 1.0e-6,
        mohs_hardness: 10.0,
        reactivity_water: WaterReactivity::Inert,
        failure_mode: FailureMode::BrittleCleavage,
    },
    ElementSpec {
        atomic_number: 13,
        symbol: "Al",
        name: "Aluminium (Aerospace Grade 7075-T6)",
        density_g_cm3: 2.70,
        youngs_modulus_gpa: 71.7,
        tensile_strength_mpa: 572.0,
        melting_point_kelvin: 933.47,
        thermal_conductivity_w_mk: 237.0,
        linear_expansion_alpha_per_k: 23.6e-6,
        mohs_hardness: 2.75,
        reactivity_water: WaterReactivity::Slow,
        failure_mode: FailureMode::DuctilePlastic,
    },
    ElementSpec {
        atomic_number: 22,
        symbol: "Ti",
        name: "Titanium (Grade 5 Ti-6Al-4V)",
        density_g_cm3: 4.43,
        youngs_modulus_gpa: 113.8,
        tensile_strength_mpa: 950.0,
        melting_point_kelvin: 1941.0,
        thermal_conductivity_w_mk: 6.7,
        linear_expansion_alpha_per_k: 8.6e-6,
        mohs_hardness: 6.0,
        reactivity_water: WaterReactivity::Inert,
        failure_mode: FailureMode::FatigueFracture,
    },
    ElementSpec {
        atomic_number: 26,
        symbol: "Fe",
        name: "Iron (Austenitic Structural Steel)",
        density_g_cm3: 7.874,
        youngs_modulus_gpa: 200.0,
        tensile_strength_mpa: 450.0,
        melting_point_kelvin: 1811.0,
        thermal_conductivity_w_mk: 80.4,
        linear_expansion_alpha_per_k: 11.8e-6,
        mohs_hardness: 4.0,
        reactivity_water: WaterReactivity::Slow,
        failure_mode: FailureMode::DuctilePlastic,
    },
    ElementSpec {
        atomic_number: 74,
        symbol: "W",
        name: "Tungsten (Pure Sintered Refractory)",
        density_g_cm3: 19.25,
        youngs_modulus_gpa: 411.0,
        tensile_strength_mpa: 1510.0,
        melting_point_kelvin: 3695.0,
        thermal_conductivity_w_mk: 173.0,
        linear_expansion_alpha_per_k: 4.5e-6,
        mohs_hardness: 7.5,
        reactivity_water: WaterReactivity::Inert,
        failure_mode: FailureMode::BrittleCleavage,
    },
    ElementSpec {
        atomic_number: 78,
        symbol: "Pt",
        name: "Platinum (Noble Catalytic Grade)",
        density_g_cm3: 21.45,
        youngs_modulus_gpa: 168.0,
        tensile_strength_mpa: 125.0,
        melting_point_kelvin: 2041.4,
        thermal_conductivity_w_mk: 71.6,
        linear_expansion_alpha_per_k: 8.8e-6,
        mohs_hardness: 3.5,
        reactivity_water: WaterReactivity::Inert,
        failure_mode: FailureMode::DuctilePlastic,
    },
];

pub fn find_by_symbol(symbol: &str) -> Option<&'static ElementSpec> {
    CORE_ELEMENTS.iter().find(|e| e.symbol == symbol)
}
