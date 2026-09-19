use core::ids::CombatantId;

use vital::{domain::default::DefaultVitalDomain, interface::VitalDomain};

pub fn assert_vital(domain: &DefaultVitalDomain, combatant: CombatantId, expected: u32) {
    assert_eq!(domain.get(combatant).unwrap().get(), expected);
}
