use model::combatant::Combatant;
use model::vitals::{Vital, VitalId};

pub fn assert_vital(
    combatant: &Combatant,
    vital: VitalId,
    expected: Vital,
) {
    assert_eq!(combatant.vitals().get(vital), expected);
}