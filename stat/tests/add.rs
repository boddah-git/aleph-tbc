use crate::shared::fixtures::*;
use stat::error::StatError;
use stat::interface::StatDomain;

mod shared;

#[test]
fn add_modifier_to_single_stat() {
    // Arrange
    let (mut domain, combatant, _) = setup();

    // Act
    add!(domain, combatant, MOD_A, additive(10.0));

    // Assert
    let value = domain.get(combatant).unwrap();

    assert!((value - (BASE + 10.0)).abs() < f64::EPSILON);
}

#[test]
fn multiple_modifiers_accumulate_on_same_stat() {
    // Arrange
    let (mut domain, combatant, _) = setup();

    add!(domain, combatant, MOD_A, additive(10.0));

    // Act
    add!(domain, combatant, MOD_B, additive(5.0));

    // Assert
    let value = domain.get(combatant).unwrap();

    assert!((value - (BASE + 15.0)).abs() < f64::EPSILON);
}

#[test]
fn duplicate_identifier_returns_modifier_already_present() {
    // Arrange
    let (mut domain, combatant, _) = setup();

    add!(domain, combatant, MOD_A, additive(10.0));

    // Act
    let result = domain.add_modifier(combatant, MOD_A, additive(50.0));

    // Assert
    assert_eq!(result, Err(StatError::ModifierAlreadyPresent(MOD_A)));

    let value = domain.get(combatant).unwrap();

    assert!((value - (BASE + 10.0)).abs() < f64::EPSILON);
}

#[test]
fn different_identifiers_can_modify_same_stat() {
    // Arrange
    let (mut domain, combatant, _) = setup();

    add!(domain, combatant, MOD_A, additive(10.0));

    // Act
    add!(domain, combatant, MOD_B, additive(20.0));

    // Assert
    let value = domain.get(combatant).unwrap();

    assert!((value - (BASE + 30.0)).abs() < f64::EPSILON);
}

#[test]
fn failed_add_does_not_reserve_identifier() {
    // Arrange
    let (mut domain, combatant, _) = setup();

    let _ = domain.add_modifier(combatant, MOD_A, additive(f64::NAN));

    // Act
    add!(domain, combatant, MOD_A, additive(10.0));

    // Assert
    let value = domain.get(combatant).unwrap();

    assert!((value - (BASE + 10.0)).abs() < f64::EPSILON);
}
