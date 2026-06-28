use interfaces::{
    domain::vital::VitalDomain,
    error::vital_error::VitalError,
};

use crate::vital::{
    assertions::*,
    fixtures::*,
};

#[test]
fn consumes_partial_amount() {
    let (domain, mut combatant) = setup();

    let remaining = domain.consume(&mut combatant, 25.0).unwrap();

    assert_eq!(remaining, 75.0);
    assert_vital(&combatant, 0, 75.0);
}

#[test]
fn consumes_entire_vital() {
    let (domain, mut combatant) = setup();

    let remaining = domain.consume(&mut combatant, 100.0).unwrap();

    assert_eq!(remaining, 0.0);
    assert_vital(&combatant, 0, 0.0);
}

#[test]
fn consuming_more_than_available_saturates() {
    let (domain, mut combatant) = setup();

    let remaining = domain.consume(&mut combatant, 500.0).unwrap();

    assert_eq!(remaining, 0.0);
    assert_vital(&combatant, 0, 0.0);
}

#[test]
fn consuming_zero_is_noop() {
    let (domain, mut combatant) = setup();

    let remaining = domain.consume(&mut combatant, 0.0).unwrap();

    assert_eq!(remaining, 100.0);
    assert_vital(&combatant, 0, 100.0);
}

#[test]
fn repeated_consumes_accumulate() {
    let (domain, mut combatant) = setup();

    domain.consume(&mut combatant, 10.0).unwrap();
    let remaining = domain.consume(&mut combatant, 15.0).unwrap();

    assert_eq!(remaining, 75.0);
    assert_vital(&combatant, 0, 75.0);
}

#[test]
fn invalid_vital_returns_error() {
    let mut combatant = combatant();
    let domain = domain(1);

    assert!(matches!(
        domain.consume(&mut combatant, 10.0),
        Err(VitalError::VitalNotFound(1))
    ));
}