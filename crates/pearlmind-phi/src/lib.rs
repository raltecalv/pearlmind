//! PHI Imagnetor CAD Expansion Math & Conflict Simulation Algorithms.

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LabEnvelopeMeters {
    pub width: f64,
    pub length: f64,
    pub height: f64,
    pub internal_pressure_atm: f64,
}

impl LabEnvelopeMeters {
    /// Compact Rubik's-scale backpack cube state.
    pub const fn compact_cube() -> Self {
        Self {
            width: 0.08,
            length: 0.08,
            height: 0.08,
            internal_pressure_atm: 1.0,
        }
    }

    /// Expanded 12m × 8m hermetically sealed laboratory state.
    pub const fn expanded_lab() -> Self {
        Self {
            width: 8.0,
            length: 12.0,
            height: 3.4,
            internal_pressure_atm: 1.0,
        }
    }

    /// Linearly interpolates lab deployment state (`t` in `[0.0, 1.0]`).
    pub fn interpolate(t: f64) -> Self {
        let clamped = t.clamp(0.0, 1.0);
        let c = Self::compact_cube();
        let e = Self::expanded_lab();
        Self {
            width: c.width + (e.width - c.width) * clamped,
            length: c.length + (e.length - c.length) * clamped,
            height: c.height + (e.height - c.height) * clamped,
            internal_pressure_atm: 1.0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn expanded_lab_matches_spec_dimensions() {
        let lab = LabEnvelopeMeters::interpolate(1.0);
        assert!((lab.length - 12.0).abs() < 1e-9);
        assert!((lab.width - 8.0).abs() < 1e-9);
    }
}
