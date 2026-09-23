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

    add!(domain, combatant, MOD_A, &[ATTACK], additive(10.0));

    // Act
    let result = domain.remove_modifier(combatant, MOD_A);

    // Assert
    assert_eq!(result, Ok(RemovalResult::Removed));

    let attack = domain.get_stat(combatant, ATTACK).unwrap();
    let defense = domain.get_stat(combatant, DEFENSE).unwrap();

    assert!((attack - BASE_ATK).abs() < f64::EPSILON);
    assert!((defense - BASE_DEF).abs() < f64::EPSILON);
}

#[test]
fn remove_multi_stat_modifier_restores_all_stats() {
    // Arrange
    let (mut domain, combatant, _) = setup();

    add!(domain, combatant, MOD_A, &[ATTACK, DEFENSE], additive(15.0));

    // Act
    remove!(domain, combatant, MOD_A);

    // Assert
    let attack = domain.get_stat(combatant, ATTACK).unwrap();
    let defense = domain.get_stat(combatant, DEFENSE).unwrap();

    assert!((attack - BASE_ATK).abs() < f64::EPSILON);
    assert!((defense - BASE_DEF).abs() < f64::EPSILON);
}

#[test]
fn removing_one_modifier_preserves_other_modifiers() {
    // Arrange
    let (mut domain, combatant, _) = setup();

    add!(domain, combatant, MOD_A, &[ATTACK], additive(10.0));
    add!(domain, combatant, MOD_B, &[ATTACK], additive(20.0));

    // Act
    remove!(domain, combatant, MOD_A);

    // Assert
    let attack = domain.get_stat(combatant, ATTACK).unwrap();
    let defense = domain.get_stat(combatant, DEFENSE).unwrap();

    assert!((attack - (BASE_ATK + 20.0)).abs() < f64::EPSILON);
    assert!((defense - BASE_DEF).abs() < f64::EPSILON);
}

#[test]
fn removing_multi_stat_modifier_preserves_unrelated_modifiers() {
    // Arrange
    let (mut domain, combatant, _) = setup();

    add!(domain, combatant, MOD_A, &[ATTACK, DEFENSE], additive(10.0));
    add!(domain, combatant, MOD_B, &[ATTACK], additive(5.0));

    // Act
    remove!(domain, combatant, MOD_A);

    // Assert
    let attack = domain.get_stat(combatant, ATTACK).unwrap();
    let defense = domain.get_stat(combatant, DEFENSE).unwrap();

    assert!((attack - (BASE_ATK + 5.0)).abs() < f64::EPSILON);
    assert!((defense - BASE_DEF).abs() < f64::EPSILON);
}

#[test]
fn removing_unknown_modifier_returns_not_found() {
    // Arrange
    let (mut domain, combatant, _) = setup();

    // Act
    let result = domain.remove_modifier(combatant, MOD_A);

    // Assert
    assert_eq!(result, Err(StatError::ModifierNotFound(MOD_A)));

    let attack = domain.get_stat(combatant, ATTACK).unwrap();
    let defense = domain.get_stat(combatant, DEFENSE).unwrap();

    assert!((attack - BASE_ATK).abs() < f64::EPSILON);
    assert!((defense - BASE_DEF).abs() < f64::EPSILON);
}

#[test]
fn removing_same_modifier_twice_returns_not_found() {
    // Arrange
    let (mut domain, combatant, _) = setup();

    add!(domain, combatant, MOD_A, &[ATTACK], additive(10.0));

    remove!(domain, combatant, MOD_A);

    // Act
    let result = domain.remove_modifier(combatant, MOD_A);

    // Assert
    assert_eq!(result, Err(StatError::ModifierNotFound(MOD_A)));

    let attack = domain.get_stat(combatant, ATTACK).unwrap();
    let defense = domain.get_stat(combatant, DEFENSE).unwrap();

    assert!((attack - BASE_ATK).abs() < f64::EPSILON);
    assert!((defense - BASE_DEF).abs() < f64::EPSILON);
}

#[test]
fn removed_identifier_can_be_added_again() {
    // Arrange
    let (mut domain, combatant, _) = setup();

    add!(domain, combatant, MOD_A, &[ATTACK], additive(10.0));

    remove!(domain, combatant, MOD_A);

    // Act
    add!(domain, combatant, MOD_A, &[DEFENSE], additive(20.0));

    // Assert
    let attack = domain.get_stat(combatant, ATTACK).unwrap();
    let defense = domain.get_stat(combatant, DEFENSE).unwrap();

    assert!((attack - BASE_ATK).abs() < f64::EPSILON);
    assert!((defense - (BASE_DEF + 20.0)).abs() < f64::EPSILON);
}

#[test]
fn removing_modifier_does_not_affect_unmodified_stats() {
    // Arrange
    let (mut domain, combatant, _) = setup();

    add!(domain, combatant, MOD_A, &[ATTACK], additive(30.0));

    // Act
    remove!(domain, combatant, MOD_A);

    // Assert
    let attack = domain.get_stat(combatant, ATTACK).unwrap();
    let defense = domain.get_stat(combatant, DEFENSE).unwrap();

    assert!((attack - BASE_ATK).abs() < f64::EPSILON);
    assert!((defense - BASE_DEF).abs() < f64::EPSILON);
}
