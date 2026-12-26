mod shared;
use aleph_core::testing::fake_combatant_id;
use vital::{error::VitalError, interface::VitalDomain};

use crate::shared::fixtures::setup;

#[test]
fn returns_current_value() {
    let (domain, combatant) = setup();

    assert!(domain.get(combatant).unwrap() == 100.0);
}

#[test]
fn reflects_previous_mutations() {
    let (mut domain, combatant) = setup();

    domain.consume(combatant, 40.0).unwrap();

    assert!(domain.get(combatant).unwrap() == 60.0);
}

#[test]
fn invalid_combatant_returns_error() {
    let (mut domain, _) = setup();
    let bad_id = fake_combatant_id(98);

    assert!(matches!(
        domain.get(bad_id),
        Err(VitalError::CombatantNotFound(_))
    ));

    assert!(matches!(
        domain.consume(bad_id, 10.0),
        Err(VitalError::CombatantNotFound(_))
    ));

    assert!(matches!(
        domain.restore(bad_id, 10.0),
        Err(VitalError::CombatantNotFound(_))
    ));

    assert!(matches!(
        domain.set(bad_id, 10.0),
        Err(VitalError::CombatantNotFound(_))
    ));

    assert!(matches!(
        domain.is_depleted(bad_id),
        Err(VitalError::CombatantNotFound(_))
    ));
}
