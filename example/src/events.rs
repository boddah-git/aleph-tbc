//! Events of this game. The engine reports *what* changed; these add *who* did it
//! and *why*.

use aleph_core::ids::CombatantId;

#[derive(Debug, Clone, Copy)]
pub struct DamageDealt {
    pub source: CombatantId,
    pub target: CombatantId,
}

/// Announced before the damage of an attack that isn't neutral.
#[derive(Debug, Clone, Copy)]
pub struct Effectiveness(pub f64);

/// A stat was already as high as it can go.
#[derive(Debug, Clone, Copy)]
pub struct BoostFailed {
    pub target: CombatantId,
}
