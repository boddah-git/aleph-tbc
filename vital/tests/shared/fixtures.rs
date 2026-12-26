use aleph_core::{ids::CombatantId, testing::TestCombatants};

use vital::domain::capped::{CappedVitalDomain, vital::CappedVital};

pub const MAX_HP: f64 = 100.0;

pub fn setup() -> (CappedVitalDomain, CombatantId) {
    let mut combatants = TestCombatants::new();
    let target = combatants.spawn();
    let domain = CappedVitalDomain::new([(target, CappedVital::new(MAX_HP))]);
    (domain, target)
}
