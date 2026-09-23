mod shared;
use stat::{
    error::StatError,
    interface::{RemovalResult, StatDomain},
};

use crate::shared::fixtures::*;

#[test]
fn add_stacks_returns_new_stack_count() {
    // Arrange
    let (mut domain, combatant, _) = setup();

    add!(domain, combatant, MOD_A, &[ATTACK], additive(10.0));

    // Act
    let stacks = domain.add_stacks(combatant, MOD_A, 2).unwrap();

    // Assert
    assert_eq!(stacks, 3);

    let attack = domain.get_stat(combatant, ATTACK).unwrap();
    let defense = domain.get_stat(combatant, DEFENSE).unwrap();

    assert!((attack - (BASE_ATK + 30.0)).abs() < f64::EPSILON);
    assert!((defense - BASE_DEF).abs() < f64::EPSILON);
}

#[test]
fn add_stacks_updates_every_targeted_stat() {
    // Arrange
    let (mut domain, combatant, _) = setup();

    add!(domain, combatant, MOD_A, &[ATTACK, DEFENSE], additive(5.0));

    // Act
    add_stacks!(domain, combatant, MOD_A, 3);

    // Assert
    let attack = domain.get_stat(combatant, ATTACK).unwrap();
    let defense = domain.get_stat(combatant, DEFENSE).unwrap();

    assert!((attack - (BASE_ATK + 20.0)).abs() < f64::EPSILON);
    assert!((defense - (BASE_DEF + 20.0)).abs() < f64::EPSILON);
}

#[test]
fn add_stacks_to_unknown_modifier_returns_not_found() {
    // Arrange
    let (mut domain, combatant, _) = setup();

    // Act
    let result = domain.add_stacks(combatant, MOD_A, 1);

    // Assert
    assert_eq!(result, Err(StatError::ModifierNotFound(MOD_A)));

    let attack = domain.get_stat(combatant, ATTACK).unwrap();
    let defense = domain.get_stat(combatant, DEFENSE).unwrap();

    assert!((attack - BASE_ATK).abs() < f64::EPSILON);
    assert!((defense - BASE_DEF).abs() < f64::EPSILON);
}

#[test]
fn exceeding_max_stacks_returns_error() {
    // Arrange
    let (mut domain, combatant, _) = setup();

    add!(domain, combatant, MOD_A, &[ATTACK], additive_max(10.0, 3));

    add_stacks!(domain, combatant, MOD_A, 1);

    // Act
    add_stacks!(domain, combatant, MOD_A, 2);

    let result = domain.add_stacks(combatant, MOD_A, 1);

    // Assert
    assert_eq!(result, Err(StatError::MaxStacksReached(3)));

    let attack = domain.get_stat(combatant, ATTACK).unwrap();
    let defense = domain.get_stat(combatant, DEFENSE).unwrap();

    assert!((attack - (BASE_ATK + 30.0)).abs() < f64::EPSILON);
    assert!((defense - BASE_DEF).abs() < f64::EPSILON);
}

#[test]
fn remove_partial_stacks_returns_still_present() {
    // Arrange
    let (mut domain, combatant, _) = setup();

    add!(domain, combatant, MOD_A, &[ATTACK], additive(10.0));

    add_stacks!(domain, combatant, MOD_A, 3);

    // Act
    let result = domain.remove_stacks(combatant, MOD_A, 2);

    // Assert
    assert_eq!(result, Ok(RemovalResult::StillPresent(2)));

    let attack = domain.get_stat(combatant, ATTACK).unwrap();
    let defense = domain.get_stat(combatant, DEFENSE).unwrap();

    assert!((attack - (BASE_ATK + 20.0)).abs() < f64::EPSILON);
    assert!((defense - BASE_DEF).abs() < f64::EPSILON);
}

#[test]
fn remove_partial_stacks_updates_every_targeted_stat() {
    // Arrange
    let (mut domain, combatant, _) = setup();

    add!(domain, combatant, MOD_A, &[ATTACK, DEFENSE], additive(10.0));

    add_stacks!(domain, combatant, MOD_A, 4);

    // Act
    remove_stacks!(domain, combatant, MOD_A, 3);

    // Assert
    let attack = domain.get_stat(combatant, ATTACK).unwrap();
    let defense = domain.get_stat(combatant, DEFENSE).unwrap();

    assert!((attack - (BASE_ATK + 20.0)).abs() < f64::EPSILON);
    assert!((defense - (BASE_DEF + 20.0)).abs() < f64::EPSILON);
}

#[test]
fn removing_last_stack_returns_removed() {
    // Arrange
    let (mut domain, combatant, _) = setup();

    add!(domain, combatant, MOD_A, &[ATTACK], additive(10.0));

    add_stacks!(domain, combatant, MOD_A, 1);

    // Act
    let result = domain.remove_stacks(combatant, MOD_A, 2);

    // Assert
    assert_eq!(result, Ok(RemovalResult::Removed));

    let attack = domain.get_stat(combatant, ATTACK).unwrap();
    let defense = domain.get_stat(combatant, DEFENSE).unwrap();

    assert!((attack - BASE_ATK).abs() < f64::EPSILON);
    assert!((defense - BASE_DEF).abs() < f64::EPSILON);
}

#[test]
fn removing_more_stacks_than_present_removes_modifier() {
    // Arrange
    let (mut domain, combatant, _) = setup();

    add!(domain, combatant, MOD_A, &[ATTACK], additive(10.0));

    add_stacks!(domain, combatant, MOD_A, 1);

    // Act
    let result = domain.remove_stacks(combatant, MOD_A, 10);

    // Assert
    assert_eq!(result, Ok(RemovalResult::Removed));

    let attack = domain.get_stat(combatant, ATTACK).unwrap();
    let defense = domain.get_stat(combatant, DEFENSE).unwrap();

    assert!((attack - BASE_ATK).abs() < f64::EPSILON);
    assert!((defense - BASE_DEF).abs() < f64::EPSILON);
}

#[test]
fn remove_stacks_from_unknown_modifier_returns_not_found() {
    // Arrange
    let (mut domain, combatant, _) = setup();

    // Act
    let result = domain.remove_stacks(combatant, MOD_A, 1);

    // Assert
    assert_eq!(result, Err(StatError::ModifierNotFound(MOD_A)));

    let attack = domain.get_stat(combatant, ATTACK).unwrap();
    let defense = domain.get_stat(combatant, DEFENSE).unwrap();

    assert!((attack - BASE_ATK).abs() < f64::EPSILON);
    assert!((defense - BASE_DEF).abs() < f64::EPSILON);
}

#[test]
fn modifier_identifier_can_be_reused_after_last_stack_is_removed() {
    // Arrange
    let (mut domain, combatant, _) = setup();

    add!(domain, combatant, MOD_A, &[ATTACK], additive(10.0));

    add_stacks!(domain, combatant, MOD_A, 1);

    remove_stacks!(domain, combatant, MOD_A, 2);

    // Act
    add!(domain, combatant, MOD_A, &[DEFENSE], additive(5.0));

    // Assert
    let attack = domain.get_stat(combatant, ATTACK).unwrap();
    let defense = domain.get_stat(combatant, DEFENSE).unwrap();

    assert!((attack - BASE_ATK).abs() < f64::EPSILON);
    assert!((defense - (BASE_DEF + 5.0)).abs() < f64::EPSILON);
}
