//! PearlMind UMAM 24/7 Continuous Tick Kernel & Time Compression Engine.
//!
//! Governs perpetual simulation ticks across UMAM, SMM, OPSM, OSSM/OGSM, LMM,
//! and Creative/Offline modes without session pauses.

/// Operational multiverse server mode classification.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MultiverseMode {
    /// Union Multiplayer Adventure Mode (24/7 perpetual civilization).
    Umam,
    /// Seasonal Multiplayer Mode (planetary invitations & competitions).
    Smm,
    /// One Planet System Mode (single-planet orbital boundary).
    Opsm,
    /// One Star System Mode (multi-planet star system).
    Ossm,
    /// One Galaxy System Mode (relativistic interstellar scale).
    Ogsm,
    /// Local Multiplayer Mode (LAN/P2P mesh).
    Lmm,
    /// Air-gapped creative/offline simulation with empirical limits enforced.
    CreativeOffline,
}

/// Deterministic simulation tick clock with configurable compression factor.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TickClock {
    pub tick_index: u64,
    pub base_dt_seconds: f64,
    pub compression_ratio: f64,
}

impl TickClock {
    pub const fn new(base_dt_seconds: f64, compression_ratio: f64) -> Self {
        Self {
            tick_index: 0,
            base_dt_seconds,
            compression_ratio,
        }
    }

    /// Advances the continuous universe clock by one deterministic tick.
    pub fn step(&mut self) -> f64 {
        self.tick_index += 1;
        self.base_dt_seconds * self.compression_ratio
    }

    /// Maps simulated PearlMind elapsed seconds back to real-world elapsed seconds.
    pub fn real_world_seconds(&self) -> f64 {
        (self.tick_index as f64) * self.base_dt_seconds
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tick_clock_advances_deterministically() {
        let mut clock = TickClock::new(1.0 / 60.0, 12.0);
        let sim_dt = clock.step();
        assert!((sim_dt - 0.2).abs() < 1e-12);
        assert_eq!(clock.tick_index, 1);
    }
}
