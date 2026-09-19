use core::ids::CombatantId;

use vital::domain::default::{DefaultVitalDomain, vital::DefaultVital};

pub const MAX_HP: u32 = 100;
pub const COMBATANT_ID: CombatantId = 1;

pub fn domain() -> DefaultVitalDomain {
    DefaultVitalDomain::new([(COMBATANT_ID, DefaultVital::new(MAX_HP))])
}

pub fn setup() -> (DefaultVitalDomain, CombatantId) {
    (domain(), combatant())
}

pub fn combatant() -> CombatantId {
    COMBATANT_ID
}
