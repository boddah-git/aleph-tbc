use interfaces::domain::vital::VitalDomain;
use interfaces::error::vital_error::VitalError;

use crate::vital::{
    assertions::*,
    fixtures::*,
};

#[test]
fn sets_lower_value() {
    let (domain, mut combatant) = setup();

    domain.set(&mut combatant, 75.0).unwrap();

    assert_vital(&combatant, 0, 75.0);
}

#[test]
fn sets_zero() {
    let (domain, mut combatant) = setup();

    domain.set(&mut combatant, 0.0).unwrap();

    assert_vital(&combatant, 0, 0.0);
}

#[test]
fn sets_exact_capacity() {
    let (domain, mut combatant) = setup();

    domain.set(&mut combatant, 100.0).unwrap();

    assert_vital(&combatant, 0, 100.0);
}

#[test]
fn overwrites_previous_value() {
    let (domain, mut combatant) = setup();

    domain.set(&mut combatant, 20.0).unwrap();
    domain.set(&mut combatant, 80.0).unwrap();

    assert_vital(&combatant, 0, 80.0);
}

#[test]
fn setting_same_value_is_idempotent() {
    let (domain, mut combatant) = setup();

    domain.set(&mut combatant, 100.0).unwrap();
    domain.set(&mut combatant, 100.0).unwrap();

    assert_vital(&combatant, 0, 100.0);
}

#[test]
fn rejects_values_above_capacity() {
    let (domain, mut combatant) = setup();

    assert!(matches!(
        domain.set(&mut combatant, 101.0),
        Err(VitalError::ExceededMaxCapacity)
    ));
}

#[test]
fn invalid_vital_returns_error() {
    let mut combatant = combatant();
    let domain = domain(1);

    assert!(matches!(
        domain.set(&mut combatant, 0.0),
        Err(VitalError::VitalNotFound(1))
    ));
}