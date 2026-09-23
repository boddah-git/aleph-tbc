mod shared;
use crate::shared::fixtures::domain;
use vital::{error::VitalError, interface::VitalDomain};

use crate::shared::fixtures::setup;

#[test]
fn returns_current_value() {
    let (domain, combatant) = setup();

    assert_eq!(domain.get(combatant).unwrap().get(), 100);
}

#[test]
fn reflects_previous_mutations() {
    let (mut domain, combatant) = setup();

    domain.consume(combatant, 40).unwrap();

    assert_eq!(domain.get(combatant).unwrap().get(), 60);
}

#[test]
fn invalid_combatant_returns_error() {
    let mut domain = domain();
    let bad_id = slotmap::KeyData::from_ffi(98).into();

    assert!(matches!(
        domain.get(bad_id),
        Err(VitalError::CombatantNotFound(_bad_id))
    ));

    assert!(matches!(
        domain.consume(bad_id, 10),
        Err(VitalError::CombatantNotFound(_bad_id))
    ));

    assert!(matches!(
        domain.restore(bad_id, 10),
        Err(VitalError::CombatantNotFound(_bad_id))
    ));

    assert!(matches!(
        domain.set(bad_id, 10),
        Err(VitalError::CombatantNotFound(_bad_id))
    ));

    assert!(matches!(
        domain.is_depleted(bad_id),
        Err(VitalError::CombatantNotFound(_bad_id))
    ));
}
