use crate::shared::fixtures::*;
use stat::error::StatError;
use stat::interface::StatDomain;

mod shared;

#[test]
fn add_modifier_to_single_stat() {
    // Arrange
    let (mut domain, combatant, _) = setup();

    // Act
    add!(domain, combatant, MOD_A, &[ATTACK], additive(10.0));

    // Assert
    let attack = domain.get_stat(combatant, ATTACK).unwrap();
    let defense = domain.get_stat(combatant, DEFENSE).unwrap();

    assert!((attack - (BASE_ATK + 10.0)).abs() < f64::EPSILON);
    assert!((defense - BASE_DEF).abs() < f64::EPSILON);
}

#[test]
fn add_modifier_to_multiple_stats() {
    // Arrange
    let (mut domain, combatant, _) = setup();

    // Act
    add!(domain, combatant, MOD_A, &[ATTACK, DEFENSE], additive(10.0));

    // Assert
    let attack = domain.get_stat(combatant, ATTACK).unwrap();
    let defense = domain.get_stat(combatant, DEFENSE).unwrap();

    assert!((attack - (BASE_ATK + 10.0)).abs() < f64::EPSILON);
    assert!((defense - (BASE_DEF + 10.0)).abs() < f64::EPSILON);
}

#[test]
fn multiple_modifiers_accumulate_on_same_stat() {
    // Arrange
    let (mut domain, combatant, _) = setup();

    add!(domain, combatant, MOD_A, &[ATTACK], additive(10.0));

    // Act
    add!(domain, combatant, MOD_B, &[ATTACK], additive(5.0));

    // Assert
    let attack = domain.get_stat(combatant, ATTACK).unwrap();
    let defense = domain.get_stat(combatant, DEFENSE).unwrap();

    assert!((attack - (BASE_ATK + 15.0)).abs() < f64::EPSILON);
    assert!((defense - BASE_DEF).abs() < f64::EPSILON);
}

#[test]
fn same_modifier_can_affect_multiple_stats_simultaneously() {
    // Arrange
    let (mut domain, combatant, _) = setup();

    // Act
    add!(domain, combatant, MOD_A, &[ATTACK, DEFENSE], additive(25.0));

    // Assert
    let attack = domain.get_stat(combatant, ATTACK).unwrap();
    let defense = domain.get_stat(combatant, DEFENSE).unwrap();

    assert!((attack - (BASE_ATK + 25.0)).abs() < f64::EPSILON);
    assert!((defense - (BASE_DEF + 25.0)).abs() < f64::EPSILON);
}

#[test]
fn duplicate_identifier_returns_modifier_already_present() {
    // Arrange
    let (mut domain, combatant, _) = setup();

    add!(domain, combatant, MOD_A, &[ATTACK], additive(10.0));

    // Act
    let result = domain.add_modifier(combatant, MOD_A, &[DEFENSE], additive(50.0));

    // Assert
    assert_eq!(result, Err(StatError::ModifierAlreadyPresent(MOD_A)));

    let attack = domain.get_stat(combatant, ATTACK).unwrap();
    let defense = domain.get_stat(combatant, DEFENSE).unwrap();

    assert!((attack - (BASE_ATK + 10.0)).abs() < f64::EPSILON);
    assert!((defense - BASE_DEF).abs() < f64::EPSILON);
}

#[test]
fn different_identifiers_can_modify_same_stat() {
    // Arrange
    let (mut domain, combatant, _) = setup();

    add!(domain, combatant, MOD_A, &[ATTACK], additive(10.0));

    // Act
    add!(domain, combatant, MOD_B, &[ATTACK], additive(20.0));

    // Assert
    let attack = domain.get_stat(combatant, ATTACK).unwrap();
    let defense = domain.get_stat(combatant, DEFENSE).unwrap();

    assert!((attack - (BASE_ATK + 30.0)).abs() < f64::EPSILON);
    assert!((defense - BASE_DEF).abs() < f64::EPSILON);
}

#[test]
fn empty_stat_list_returns_no_stats_for_modifier() {
    // Arrange
    let (mut domain, combatant, _) = setup();

    // Act
    let result = domain.add_modifier(combatant, MOD_A, &[], additive(10.0));

    // Assert
    assert_eq!(result, Err(StatError::NoStatsForModifier()));

    let attack = domain.get_stat(combatant, ATTACK).unwrap();
    let defense = domain.get_stat(combatant, DEFENSE).unwrap();

    assert!((attack - BASE_ATK).abs() < f64::EPSILON);
    assert!((defense - BASE_DEF).abs() < f64::EPSILON);
}

#[test]
fn failed_add_does_not_reserve_identifier() {
    // Arrange
    let (mut domain, combatant, _) = setup();

    let _ = domain.add_modifier(combatant, MOD_A, &[], additive(10.0));

    // Act
    add!(domain, combatant, MOD_A, &[ATTACK], additive(10.0));

    // Assert
    let attack = domain.get_stat(combatant, ATTACK).unwrap();
    let defense = domain.get_stat(combatant, DEFENSE).unwrap();

    assert!((attack - (BASE_ATK + 10.0)).abs() < f64::EPSILON);
    assert!((defense - BASE_DEF).abs() < f64::EPSILON);
}
