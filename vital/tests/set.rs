mod shared;
use crate::shared::fixtures::setup;

use vital::error::VitalError;
use vital::interface::VitalDomain;

#[test]
fn sets_lower_value() {
    let (mut domain, combatant) = setup();

    domain.set(combatant, 75.0).unwrap();

    assert!(domain.get(combatant).unwrap() == 75.0);
}

#[test]
fn sets_zero() {
    let (mut domain, combatant) = setup();

    domain.set(combatant, 0.0).unwrap();

    assert!(domain.get(combatant).unwrap() == 0.0);
}

#[test]
fn sets_exact_capacity() {
    let (mut domain, combatant) = setup();

    domain.set(combatant, 100.0).unwrap();

    assert!(domain.get(combatant).unwrap() == 100.0);
}

#[test]
fn overwrites_previous_value() {
    let (mut domain, combatant) = setup();

    domain.set(combatant, 20.0).unwrap();
    domain.set(combatant, 80.0).unwrap();

    assert!(domain.get(combatant).unwrap() == 80.0);
}

#[test]
fn setting_same_value_is_idempotent() {
    let (mut domain, combatant) = setup();

    domain.set(combatant, 100.0).unwrap();
    domain.set(combatant, 100.0).unwrap();

    assert!(domain.get(combatant).unwrap() == 100.0);
}

#[test]
fn rejects_values_above_capacity() {
    let (mut domain, combatant) = setup();

    assert!(matches!(
        domain.set(combatant, 101.0),
        Err(VitalError::ExceededMaxCapacity)
    ));
}
