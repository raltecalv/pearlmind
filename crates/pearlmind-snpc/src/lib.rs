//! Autonomous Special Non-Player Character (SNPC) Castes & Judicial Daemons.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SnpcCaste {
    /// Physical Immigrant Detective Officer SNPC (Border & UMAM vetting).
    Pidosnpc,
    /// Planetary Atmospheric & Climate Stabilizer SNPC.
    StormStriker,
    /// Forensic Investigation & Middle Line Judicial Court SNPC.
    LawFarmDetective,
    /// Inter-World Diplomatic & Real-World Subsidiary Courier.
    HyperExclusiveCourier,
    /// Constitutional Interim Head of State.
    Presidential,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BorderScreeningResult {
    Approved,
    Quarantined24h,
    RejectedInvalidRmiasin,
}

/// Screens an incoming RMIASIN onboarding credential for UMAM entry.
pub fn pidosnpc_screen_entry(rmiasin_valid: bool, dossier_complete: bool) -> BorderScreeningResult {
    if !rmiasin_valid {
        BorderScreeningResult::RejectedInvalidRmiasin
    } else if !dossier_complete {
        BorderScreeningResult::Quarantined24h
    } else {
        BorderScreeningResult::Approved
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pidosnpc_rejects_invalid_rmiasin() {
        assert_eq!(
            pidosnpc_screen_entry(false, true),
            BorderScreeningResult::RejectedInvalidRmiasin
        );
    }
}
