use core::{ids::CombatantId, testing::TestCombatants};

use vital::domain::default::{DefaultVitalDomain, vital::DefaultVital};

pub const MAX_HP: u32 = 100;

pub fn setup() -> (DefaultVitalDomain, CombatantId) {
    let mut combatants = TestCombatants::new();
    let target = combatants.spawn();
    let domain = DefaultVitalDomain::new([(target, DefaultVital::new(MAX_HP))]);
    (domain, target)
}
