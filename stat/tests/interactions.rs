use stat::interface::StatDomain;
mod shared;

use crate::shared::fixtures::*;

#[test]
fn same_modifier_id_can_be_used_by_different_combatants() {
    // Arrange
    let (mut domain, alice, bob) = setup();

    // Act
    add!(domain, alice, MOD_A, &[ATTACK], additive(10.0));
    add!(domain, bob, MOD_A, &[DEFENSE], additive(20.0));

    // Assert
    let alice_atk = domain.get_stat(alice, ATTACK).unwrap();
    let alice_def = domain.get_stat(alice, DEFENSE).unwrap();

    assert!((alice_atk - (BASE_ATK + 10.0)).abs() < f64::EPSILON);
    assert!((alice_def - BASE_DEF).abs() < f64::EPSILON);

    let bob_atk = domain.get_stat(bob, ATTACK).unwrap();
    let bob_def = domain.get_stat(bob, DEFENSE).unwrap();

    assert!((bob_atk - BASE_ATK).abs() < f64::EPSILON);
    assert!((bob_def - (BASE_DEF + 20.0)).abs() < f64::EPSILON);
}

#[test]
fn removing_modifier_from_one_combatant_does_not_affect_another() {
    // Arrange
    let (mut domain, alice, bob) = setup();

    add!(domain, alice, MOD_A, &[ATTACK], additive(10.0));
    add!(domain, bob, MOD_A, &[ATTACK], additive(25.0));

    // Act
    remove!(domain, alice, MOD_A);

    // Assert
    let alice_atk = domain.get_stat(alice, ATTACK).unwrap();
    let alice_def = domain.get_stat(alice, DEFENSE).unwrap();

    assert!((alice_atk - BASE_ATK).abs() < f64::EPSILON);
    assert!((alice_def - BASE_DEF).abs() < f64::EPSILON);

    let bob_atk = domain.get_stat(bob, ATTACK).unwrap();
    let bob_def = domain.get_stat(bob, DEFENSE).unwrap();

    assert!((bob_atk - (BASE_ATK + 25.0)).abs() < f64::EPSILON);
    assert!((bob_def - BASE_DEF).abs() < f64::EPSILON);
}

#[test]
fn stacking_one_modifier_does_not_change_other_modifiers() {
    // Arrange
    let (mut domain, combatant, _) = setup();

    add!(domain, combatant, MOD_A, &[ATTACK], additive(10.0));
    add!(domain, combatant, MOD_B, &[ATTACK], additive(5.0));

    // Act
    add_stacks!(domain, combatant, MOD_A, 2);

    // Assert
    let attack = domain.get_stat(combatant, ATTACK).unwrap();
    let defense = domain.get_stat(combatant, DEFENSE).unwrap();

    assert!((attack - (BASE_ATK + 30.0 + 5.0)).abs() < f64::EPSILON);
    assert!((defense - BASE_DEF).abs() < f64::EPSILON);
}

#[test]
fn removing_stacks_from_one_modifier_preserves_other_modifier() {
    // Arrange
    let (mut domain, combatant, _) = setup();

    add!(domain, combatant, MOD_A, &[ATTACK], additive(10.0));
    add_stacks!(domain, combatant, MOD_A, 2);
    add!(domain, combatant, MOD_B, &[ATTACK], additive(5.0));

    // Act
    remove_stacks!(domain, combatant, MOD_A, 2);

    // Assert
    let attack = domain.get_stat(combatant, ATTACK).unwrap();
    let defense = domain.get_stat(combatant, DEFENSE).unwrap();

    assert!((attack - (BASE_ATK + 10.0 + 5.0)).abs() < f64::EPSILON);
    assert!((defense - BASE_DEF).abs() < f64::EPSILON);
}

#[test]
fn additive_and_multiplicative_modifiers_stack_together() {
    // Arrange
    let (mut domain, combatant, _) = setup();

    add!(domain, combatant, MOD_A, &[ATTACK], additive(20.0));

    // Act
    add!(domain, combatant, MOD_B, &[ATTACK], multiplicative(1.5));

    // Assert
    let attack = domain.get_stat(combatant, ATTACK).unwrap();
    assert!((attack - ((BASE_ATK + 20.0) * 1.5)).abs() < f64::EPSILON);
}

#[test]
fn modifiers_on_different_stats_are_independent() {
    // Arrange
    let (mut domain, combatant, _) = setup();

    add!(domain, combatant, MOD_A, &[ATTACK], additive(10.0));

    // Act
    add!(domain, combatant, MOD_B, &[DEFENSE], additive(20.0));

    // Assert
    let attack = domain.get_stat(combatant, ATTACK).unwrap();
    let defense = domain.get_stat(combatant, DEFENSE).unwrap();

    assert!((attack - (BASE_ATK + 10.0)).abs() < f64::EPSILON);
    assert!((defense - (BASE_DEF + 20.0)).abs() < f64::EPSILON);
}

#[test]
fn removing_multi_stat_modifier_preserves_single_stat_modifier() {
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
