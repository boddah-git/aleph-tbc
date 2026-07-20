use interfaces::{
    domain::stat::{StatDomain, RemovalResult},
    error::stat_error::StatError,
};

use crate::stats::fixtures::*;

#[test]
fn add_stacks_returns_new_stack_count() {
    // Arrange
    let (mut domain, combatant) = setup();

    add!(
        domain,
        combatant,
        MOD_A,
        &[ATTACK],
        additive(10.0)
    );

    // Act
    let stacks = domain
        .add_stacks(combatant.id(), MOD_A, 2)
        .unwrap();

    // Assert
    assert_eq!(stacks, 3);

    assert_stats!(&domain,
        &combatant,
        ATTACK => BASE_ATK + 30.0,
        DEFENSE => BASE_DEF,
    );
}

#[test]
fn add_stacks_updates_every_targeted_stat() {
    // Arrange
    let (mut domain, combatant) = setup();

    add!(
        domain,
        combatant,
        MOD_A,
        &[ATTACK, DEFENSE],
        additive(5.0)
    );

    // Act
    add_stacks!(
        domain,
        combatant,
        MOD_A,
        3
    );

    // Assert
    assert_stats!(&domain,
        &combatant,
        ATTACK => BASE_ATK + 20.0,
        DEFENSE => BASE_DEF + 20.0,
    );
}

#[test]
fn add_stacks_to_unknown_modifier_returns_not_found() {
    // Arrange
    let (mut domain, combatant) = setup();

    // Act
    let result = domain.add_stacks(
        combatant.id(),
        MOD_A,
        1,
    );

    // Assert
    assert!(matches!(
        result,
        Err(StatError::ModifierNotFound(MOD_A))
    ));

    assert_stats!(&domain,
        &combatant,
        ATTACK => BASE_ATK,
        DEFENSE => BASE_DEF,
    );
}

#[test]
fn exceeding_max_stacks_returns_error() {
    // Arrange
    let (mut domain, combatant) = setup();

    add!(
        domain,
        combatant,
        MOD_A,
        &[ATTACK],
        additive_max(10.0, 3)
    );

    add_stacks!(
        domain,
        combatant,
        MOD_A,
        1
    );

    // Act
    add_stacks!(
        domain,
        combatant,
        MOD_A,
        2
    );

    let result = domain.add_stacks(combatant.id(), MOD_A, 1);

    assert!(result.is_err());

    // Assert
    assert!(matches!(
        result,
        Err(StatError::MaxStacksReached {
            current: 3
        })
    ));

    assert_stats!(&domain,
        &combatant,
        ATTACK => BASE_ATK + 30.0,
        DEFENSE => BASE_DEF,
    );
}

#[test]
fn remove_partial_stacks_returns_still_present() {
    // Arrange
    let (mut domain, combatant) = setup();

    add!(
        domain,
        combatant,
        MOD_A,
        &[ATTACK],
        additive(10.0)
    );

    add_stacks!(
        domain,
        combatant,
        MOD_A,
        3
    );

    // Act
    let result = domain.remove_stacks(
        combatant.id(),
        MOD_A,
        2,
    );

    // Assert
    assert!(matches!(
        result,
        Ok(RemovalResult::StillPresent(2))
    ));

    assert_stats!(&domain,
        &combatant,
        ATTACK => BASE_ATK + 20.0,
        DEFENSE => BASE_DEF,
    );
}

#[test]
fn remove_partial_stacks_updates_every_targeted_stat() {
    // Arrange
    let (mut domain, combatant) = setup();

    add!(
        domain,
        combatant,
        MOD_A,
        &[ATTACK, DEFENSE],
        additive(10.0)
    );

    add_stacks!(
        domain,
        combatant,
        MOD_A,
        4
    );

    // Act
    remove_stacks!(
        domain,
        combatant,
        MOD_A,
        3
    );

    // Assert
    assert_stats!(&domain,
        &combatant,
        ATTACK => BASE_ATK + 20.0,
        DEFENSE => BASE_DEF + 20.0,
    );
}

#[test]
fn removing_last_stack_returns_removed() {
    // Arrange
    let (mut domain, combatant) = setup();

    add!(
        domain,
        combatant,
        MOD_A,
        &[ATTACK],
        additive(10.0)
    );

    add_stacks!(
        domain,
        combatant,
        MOD_A,
        1
    );

    // Act
    let result = domain.remove_stacks(
        combatant.id(),
        MOD_A,
        2,
    );

    // Assert
    assert!(matches!(
        result,
        Ok(RemovalResult::Removed)
    ));

    assert_stats!(&domain,
        &combatant,
        ATTACK => BASE_ATK,
        DEFENSE => BASE_DEF,
    );
}

#[test]
fn removing_more_stacks_than_present_removes_modifier() {
    // Arrange
    let (mut domain, combatant) = setup();

    add!(
        domain,
        combatant,
        MOD_A,
        &[ATTACK],
        additive(10.0)
    );

    add_stacks!(
        domain,
        combatant,
        MOD_A,
        1
    );

    // Act
    let result = domain.remove_stacks(
        combatant.id(),
        MOD_A,
        10,
    );

    // Assert
    assert!(matches!(
        result,
        Ok(RemovalResult::Removed)
    ));

    assert_stats!(&domain,
        &combatant,
        ATTACK => BASE_ATK,
        DEFENSE => BASE_DEF,
    );
}

#[test]
fn remove_stacks_from_unknown_modifier_returns_not_found() {
    // Arrange
    let (mut domain, combatant) = setup();

    // Act
    let result = domain.remove_stacks(
        combatant.id(),
        MOD_A,
        1,
    );

    // Assert
    assert!(matches!(
        result,
        Err(StatError::ModifierNotFound(MOD_A))
    ));

    assert_stats!(&domain,
        &combatant,
        ATTACK => BASE_ATK,
        DEFENSE => BASE_DEF,
    );
}

#[test]
fn modifier_identifier_can_be_reused_after_last_stack_is_removed() {
    // Arrange
    let (mut domain, combatant) = setup();

    add!(
        domain,
        combatant,
        MOD_A,
        &[ATTACK],
        additive(10.0)
    );

    add_stacks!(
        domain,
        combatant,
        MOD_A,
        1
    );

    remove_stacks!(
        domain,
        combatant,
        MOD_A,
        2
    );

    // Act
    add!(
        domain,
        combatant,
        MOD_A,
        &[DEFENSE],
        additive(5.0)
    );

    // Assert
    assert_stats!(&domain,
        &combatant,
        ATTACK => BASE_ATK,
        DEFENSE => BASE_DEF + 5.0,
    );
}