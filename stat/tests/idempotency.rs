use crate::shared::fixtures::*;
use stat::{error::StatError, interface::StatDomain};

mod shared;

#[test]
fn failed_add_can_be_retried_successfully() {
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

#[test]
fn failed_remove_is_repeatable() {
    // Arrange
    let (mut domain, combatant, _) = setup();

    // Act
    let first = domain.remove_modifier(combatant, MOD_A);
    let second = domain.remove_modifier(combatant, MOD_A);

    // Assert
    assert_eq!(first, Err(StatError::ModifierNotFound(MOD_A)));
    assert_eq!(second, Err(StatError::ModifierNotFound(MOD_A)));

    let attack = domain.get_stat(combatant, ATTACK).unwrap();
    let defense = domain.get_stat(combatant, DEFENSE).unwrap();

    assert!((attack - BASE_ATK).abs() < f64::EPSILON);
    assert!((defense - BASE_DEF).abs() < f64::EPSILON);
}

#[test]
fn failed_add_stacks_is_repeatable() {
    // Arrange
    let (mut domain, combatant, _) = setup();

    // Act
    let first = domain.add_stacks(combatant, MOD_A, 1);
    let second = domain.add_stacks(combatant, MOD_A, 1);

    // Assert
    assert_eq!(first, Err(StatError::ModifierNotFound(MOD_A)));
    assert_eq!(second, Err(StatError::ModifierNotFound(MOD_A)));

    let attack = domain.get_stat(combatant, ATTACK).unwrap();
    let defense = domain.get_stat(combatant, DEFENSE).unwrap();

    assert!((attack - BASE_ATK).abs() < f64::EPSILON);
    assert!((defense - BASE_DEF).abs() < f64::EPSILON);
}

#[test]
fn failed_remove_stacks_is_repeatable() {
    // Arrange
    let (mut domain, combatant, _) = setup();

    // Act
    let first = domain.remove_stacks(combatant, MOD_A, 1);
    let second = domain.remove_stacks(combatant, MOD_A, 1);

    // Assert
    assert_eq!(first, Err(StatError::ModifierNotFound(MOD_A)));
    assert_eq!(second, Err(StatError::ModifierNotFound(MOD_A)));

    let attack = domain.get_stat(combatant, ATTACK).unwrap();
    let defense = domain.get_stat(combatant, DEFENSE).unwrap();

    assert!((attack - BASE_ATK).abs() < f64::EPSILON);
    assert!((defense - BASE_DEF).abs() < f64::EPSILON);
}

#[test]
fn add_remove_add_same_identifier_behaves_like_new_modifier() {
    // Arrange
    let (mut domain, combatant, _) = setup();

    add!(domain, combatant, MOD_A, &[ATTACK], additive(10.0));

    remove!(domain, combatant, MOD_A);

    // Act
    add!(domain, combatant, MOD_A, &[ATTACK], additive(25.0));

    // Assert
    let attack = domain.get_stat(combatant, ATTACK).unwrap();
    let defense = domain.get_stat(combatant, DEFENSE).unwrap();

    assert!((attack - (BASE_ATK + 25.0)).abs() < f64::EPSILON);
    assert!((defense - BASE_DEF).abs() < f64::EPSILON);
}

#[test]
fn add_remove_add_with_different_target_stats() {
    // Arrange
    let (mut domain, combatant, _) = setup();

    add!(domain, combatant, MOD_A, &[ATTACK], additive(10.0));

    remove!(domain, combatant, MOD_A);

    // Act
    add!(domain, combatant, MOD_A, &[DEFENSE], additive(15.0));

    // Assert
    let attack = domain.get_stat(combatant, ATTACK).unwrap();
    let defense = domain.get_stat(combatant, DEFENSE).unwrap();

    assert!((attack - BASE_ATK).abs() < f64::EPSILON);
    assert!((defense - (BASE_DEF + 15.0)).abs() < f64::EPSILON);
}

#[test]
fn removing_last_stack_allows_identifier_to_be_reused_multiple_times() {
    // Arrange
    let (mut domain, combatant, _) = setup();

    for _ in 0..3 {
        add!(domain, combatant, MOD_A, &[ATTACK], additive(10.0));

        add_stacks!(domain, combatant, MOD_A, 1);

        remove_stacks!(domain, combatant, MOD_A, 2);

        let attack = domain.get_stat(combatant, ATTACK).unwrap();
        let defense = domain.get_stat(combatant, DEFENSE).unwrap();

        assert!((attack - BASE_ATK).abs() < f64::EPSILON);
        assert!((defense - BASE_DEF).abs() < f64::EPSILON);
    }
}

#[test]
fn duplicate_add_does_not_replace_existing_modifier() {
    // Arrange
    let (mut domain, combatant, _) = setup();

    add!(domain, combatant, MOD_A, &[ATTACK], additive(10.0));

    let _ = domain.add_modifier(combatant, MOD_A, &[ATTACK], additive(100.0));

    // Assert
    let attack = domain.get_stat(combatant, ATTACK).unwrap();
    let defense = domain.get_stat(combatant, DEFENSE).unwrap();

    assert!((attack - (BASE_ATK + 10.0)).abs() < f64::EPSILON);
    assert!((defense - BASE_DEF).abs() < f64::EPSILON);
}

#[test]
fn combatant_not_found_fails() {
    let (mut domain, _combatant, _) = setup();
    let bad_id = slotmap::KeyData::from_ffi(98).into();

    let result = domain.add_modifier(bad_id, MOD_A, &[ATTACK], additive(100.0));
    assert_eq!(result, Err(StatError::CombatantNotFound(bad_id)));
}
