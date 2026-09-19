mod shared;
use vital::interface::VitalDomain;

use crate::shared::assertions::assert_vital;
use crate::shared::fixtures::setup;

#[test]
fn consumes_partial_amount() {
    let (mut domain, combatant) = setup();

    let remaining = domain.consume(combatant, 25).unwrap();

    assert_eq!(remaining, 75);
    assert_vital(&domain, combatant, 75);
}

#[test]
fn consumes_entire_vital() {
    let (mut domain, combatant) = setup();

    let remaining = domain.consume(combatant, 100).unwrap();

    assert_eq!(remaining, 0);
    assert_vital(&domain, combatant, 0);
}

#[test]
fn consuming_more_than_available_saturates() {
    let (mut domain, combatant) = setup();

    let remaining = domain.consume(combatant, 500).unwrap();

    assert_eq!(remaining, 0);
    assert_vital(&domain, combatant, 0);
}

#[test]
fn consuming_zero_is_noop() {
    let (mut domain, combatant) = setup();

    let remaining = domain.consume(combatant, 0).unwrap();

    assert_eq!(remaining, 100);
    assert_vital(&domain, combatant, 100);
}

#[test]
fn repeated_consumes_accumulate() {
    let (mut domain, combatant) = setup();

    domain.consume(combatant, 10).unwrap();
    let remaining = domain.consume(combatant, 15).unwrap();

    assert_eq!(remaining, 75);
    assert_vital(&domain, combatant, 75);
}
