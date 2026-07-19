use domain::vital::default::DefaultVitalDomain;
use model::{
    combatant::Combatant,
    vitals::{VitalId, Vitals},
};

pub fn domain(id: VitalId) -> DefaultVitalDomain {
    DefaultVitalDomain::new(id, 100.0)
}

pub fn setup() -> (DefaultVitalDomain, Combatant) {
    (domain(0), combatant())
}

pub fn combatant() -> Combatant {
    Combatant::new(
        1,
        Vitals::new(&[100.0], 0, 1),
        vec![],
    )
}