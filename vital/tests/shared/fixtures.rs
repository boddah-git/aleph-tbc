use core::ids::CombatantId;
use slotmap::KeyData;

use vital::domain::default::{DefaultVitalDomain, vital::DefaultVital};

pub const MAX_HP: u32 = 100;

fn combatant_id() -> CombatantId {
    KeyData::from_ffi(1).into()
}

pub fn domain() -> DefaultVitalDomain {
    DefaultVitalDomain::new([(combatant_id(), DefaultVital::new(MAX_HP))])
}

pub fn setup() -> (DefaultVitalDomain, CombatantId) {
    (domain(), combatant())
}

pub fn combatant() -> CombatantId {
    combatant_id()
}
