use interfaces::domain::vital::VitalDomain;
use interfaces::error::vital_error::VitalError;

use crate::vital::{
    assertions::*,
    fixtures::*,
};

#[test]
fn sets_lower_value() {
    let (mut domain, combatant) = setup();

    domain.set(combatant.id(), 75).unwrap();

    assert_vital(&domain, &combatant, 75);
}

#[test]
fn sets_zero() {
    let (mut domain, combatant) = setup();

    domain.set(combatant.id(), 0).unwrap();

    assert_vital(&domain, &combatant, 0);
}

#[test]
fn sets_exact_capacity() {
    let (mut domain, combatant) = setup();

    domain.set(combatant.id(), 100).unwrap();

    assert_vital(&domain, &combatant, 100);
}

#[test]
fn overwrites_previous_value() {
    let (mut domain, combatant) = setup();

    domain.set(combatant.id(), 20).unwrap();
    domain.set(combatant.id(), 80).unwrap();

    assert_vital(&domain, &combatant, 80);
}

#[test]
fn setting_same_value_is_idempotent() {
    let (mut domain, combatant) = setup();

    domain.set(combatant.id(), 100).unwrap();
    domain.set(combatant.id(), 100).unwrap();

    assert_vital(&domain, &combatant, 100);
}

#[test]
fn rejects_values_above_capacity() {
    let (mut domain, combatant) = setup();

    assert!(matches!(
        domain.set(combatant.id(), 101),
        Err(VitalError::ExceededMaxCapacity)
    ));
}
