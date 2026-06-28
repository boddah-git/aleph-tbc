use domain::vital::default::DefaultVitalDomain;
use model::{
    combat_stats::CombatStats,
    combatant::Combatant,
    vitals::{VitalId, Vitals},
};

pub fn domain(id: VitalId) -> DefaultVitalDomain {
    DefaultVitalDomain::new(id)
}

pub fn setup() -> (DefaultVitalDomain, Combatant) {
    (domain(0), combatant())
}

pub fn combatant() -> Combatant {
    Combatant::new(
        1,
        Vitals::new(&[100.0], 0, 1),
        CombatStats::new(
            &[100.0],
            &[
                100.0,
                100.0,
            ],
            &[100.0],
            &[100.0],
        ),
        vec![],
    )
}