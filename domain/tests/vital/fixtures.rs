use domain::vital::default::{DefaultVitalDomain, vital::DefaultVital};
use model::{
    combatant::{Combatant, CombatantId}, vitals::Vitals,
};

pub const MAX_HP: u32 = 100;
pub const COMBATANT_ID: CombatantId = 1;

pub fn domain() -> DefaultVitalDomain {
    DefaultVitalDomain::new([(COMBATANT_ID, DefaultVital::new(MAX_HP))])
}

pub fn setup() -> (DefaultVitalDomain, Combatant) {
    (domain(), combatant())
}

pub fn combatant() -> Combatant {
    Combatant::new(
        COMBATANT_ID,
        Vitals::new(&[100.0], 0, 1),
        vec![],
    )
}