use interfaces::{
    domain::vital::VitalDomain,
    error::vital_error::VitalError,
};

use crate::vital::{
    assertions::*,
    fixtures::*,
};

#[test]
fn restores_partial_amount() {
    let (domain, mut combatant) = setup();

    domain.consume(&mut combatant, 50.0).unwrap();

    let restored = domain.restore(&mut combatant, 20.0).unwrap();

    assert_eq!(restored, 70.0);
    assert_vital(&combatant, 0, 70.0);
}

#[test]
fn restores_from_zero() {
    let (domain, mut combatant) = setup();

    domain.consume(&mut combatant, 100.0).unwrap();

    let restored = domain.restore(&mut combatant, 30.0).unwrap();

    assert_eq!(restored, 30.0);
    assert_vital(&combatant, 0, 30.0);
}

#[test]
fn restoring_to_exact_capacity() {
    let (domain, mut combatant) = setup();

    domain.consume(&mut combatant, 20.0).unwrap();

    let restored = domain.restore(&mut combatant, 20.0).unwrap();

    assert_eq!(restored, 100.0);
    assert_vital(&combatant, 0, 100.0);
}

#[test]
fn restoring_past_capacity_clamps() {
    let (domain, mut combatant) = setup();

    domain.consume(&mut combatant, 80.0).unwrap();

    let restored = domain.restore(&mut combatant, 200.0).unwrap();

    assert_eq!(100.0, restored);
    assert_vital(&combatant, 0, 100.0);
}

#[test]
fn restoring_zero_is_noop() {
    let (domain, mut combatant) = setup();

    let restored = domain.restore(&mut combatant, 0.0).unwrap();

    assert_eq!(restored, 100.0);
    assert_vital(&combatant, 0, 100.0);
}

#[test]
fn repeated_restores_stop_at_capacity() {
    let (domain, mut combatant) = setup();

    domain.consume(&mut combatant, 80.0).unwrap();

    domain.restore(&mut combatant, 10.0).unwrap();
    let restored = domain.restore(&mut combatant, 50.0).unwrap();

    assert_eq!(restored, 80.0);
    assert_vital(&combatant, 0, 80.0);
}

#[test]
fn invalid_vital_returns_error() {
    let mut combatant = combatant();
    let domain = domain(1);

    assert!(matches!(
        domain.restore(&mut combatant, 10.0),
        Err(VitalError::VitalNotFound(1))
    ));
}