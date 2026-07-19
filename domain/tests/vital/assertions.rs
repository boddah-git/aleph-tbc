use domain::vital::default::DefaultVitalDomain;
use interfaces::domain::vital::VitalDomain;
use model::combatant::Combatant;

pub fn assert_vital(
    domain: &DefaultVitalDomain,
    combatant: &Combatant,
    expected: u32,
) {
    assert_eq!(domain.get(combatant.id()).unwrap().get(), expected);
}