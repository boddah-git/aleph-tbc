mod shared;
use crate::shared::fixtures::setup;

use vital::error::VitalError;
use vital::interface::VitalDomain;

#[test]
fn sets_lower_value() {
    let (mut domain, combatant) = setup();

    domain.set(combatant, 75).unwrap();

    assert!(domain.get(combatant).unwrap().get() == 75);
}

#[test]
fn sets_zero() {
    let (mut domain, combatant) = setup();

    domain.set(combatant, 0).unwrap();

    assert!(domain.get(combatant).unwrap().get() == 0);
}

#[test]
fn sets_exact_capacity() {
    let (mut domain, combatant) = setup();

    domain.set(combatant, 100).unwrap();

    assert!(domain.get(combatant).unwrap().get() == 100);
}

#[test]
fn overwrites_previous_value() {
    let (mut domain, combatant) = setup();

    domain.set(combatant, 20).unwrap();
    domain.set(combatant, 80).unwrap();

    assert!(domain.get(combatant).unwrap().get() == 80);
}

#[test]
fn setting_same_value_is_idempotent() {
    let (mut domain, combatant) = setup();

    domain.set(combatant, 100).unwrap();
    domain.set(combatant, 100).unwrap();

    assert!(domain.get(combatant).unwrap().get() == 100);
}

#[test]
fn rejects_values_above_capacity() {
    let (mut domain, combatant) = setup();

    assert!(matches!(
        domain.set(combatant, 101),
        Err(VitalError::ExceededMaxCapacity)
    ));
}
