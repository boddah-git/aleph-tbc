mod shared;
use stat::{
    error::StatError,
    interface::{RemovalResult, StatDomain},
};

use crate::shared::fixtures::*;

#[test]
fn remove_existing_modifier_returns_removed() {
    // Arrange
    let (mut domain, combatant, _) = setup();

    add!(domain, combatant, MOD_A, additive(10.0));

    // Act
    let result = domain.remove_modifier(combatant, MOD_A);

    // Assert
    assert_eq!(result, Ok(RemovalResult::Removed));

    let value = domain.get(combatant).unwrap();

    assert!((value - BASE).abs() < f64::EPSILON);
}

#[test]
fn removing_one_modifier_preserves_other_modifiers() {
    // Arrange
    let (mut domain, combatant, _) = setup();

    add!(domain, combatant, MOD_A, additive(10.0));
    add!(domain, combatant, MOD_B, additive(20.0));

    // Act
    remove!(domain, combatant, MOD_A);

    // Assert
    let value = domain.get(combatant).unwrap();

    assert!((value - (BASE + 20.0)).abs() < f64::EPSILON);
}

#[test]
fn removing_unknown_modifier_returns_not_found() {
    // Arrange
    let (mut domain, combatant, _) = setup();

    // Act
    let result = domain.remove_modifier(combatant, MOD_A);

    // Assert
    assert_eq!(result, Err(StatError::ModifierNotFound(MOD_A)));

    let value = domain.get(combatant).unwrap();

    assert!((value - BASE).abs() < f64::EPSILON);
}

#[test]
fn removing_same_modifier_twice_returns_not_found() {
    // Arrange
    let (mut domain, combatant, _) = setup();

    add!(domain, combatant, MOD_A, additive(10.0));

    remove!(domain, combatant, MOD_A);

    // Act
    let result = domain.remove_modifier(combatant, MOD_A);

    // Assert
    assert_eq!(result, Err(StatError::ModifierNotFound(MOD_A)));

    let value = domain.get(combatant).unwrap();

    assert!((value - BASE).abs() < f64::EPSILON);
}

#[test]
fn removed_identifier_can_be_added_again() {
    // Arrange
    let (mut domain, combatant, _) = setup();

    add!(domain, combatant, MOD_A, additive(10.0));

    remove!(domain, combatant, MOD_A);

    // Act
    add!(domain, combatant, MOD_A, additive(20.0));

    // Assert
    let value = domain.get(combatant).unwrap();

    assert!((value - (BASE + 20.0)).abs() < f64::EPSILON);
}
