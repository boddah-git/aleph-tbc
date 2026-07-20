use interfaces::{
    domain::stat::StatDomain,
    error::stat_error::StatError,
};

use crate::stats::fixtures::*;

#[test]
fn failed_add_can_be_retried_successfully() {
    // Arrange
    let (mut domain, combatant) = setup();

    let _ = domain.add_modifier(
        combatant.id(),
        MOD_A,
        &[],
        additive(10.0),
    );

    // Act
    add!(
        domain,
        combatant,
        MOD_A,
        &[ATTACK],
        additive(10.0)
    );

    // Assert
    assert_stats!(&domain,
        &combatant,
        ATTACK => BASE_ATK + 10.0,
        DEFENSE => BASE_DEF,
    );
}

#[test]
fn failed_remove_is_repeatable() {
    // Arrange
    let (mut domain, combatant) = setup();

    // Act
    let first = domain.remove_modifier(combatant.id(), MOD_A);
    let second = domain.remove_modifier(combatant.id(), MOD_A);

    // Assert
    assert!(matches!(
        first,
        Err(StatError::ModifierNotFound(MOD_A))
    ));

    assert!(matches!(
        second,
        Err(StatError::ModifierNotFound(MOD_A))
    ));

    assert_stats!(&domain,
        &combatant,
        ATTACK => BASE_ATK,
        DEFENSE => BASE_DEF,
    );
}

#[test]
fn failed_add_stacks_is_repeatable() {
    // Arrange
    let (mut domain, combatant) = setup();

    // Act
    let first = domain.add_stacks(combatant.id(), MOD_A, 1);
    let second = domain.add_stacks(combatant.id(), MOD_A, 1);

    // Assert
    assert!(matches!(
        first,
        Err(StatError::ModifierNotFound(MOD_A))
    ));

    assert!(matches!(
        second,
        Err(StatError::ModifierNotFound(MOD_A))
    ));

    assert_stats!(&domain,
        &combatant,
        ATTACK => BASE_ATK,
        DEFENSE => BASE_DEF,
    );
}

#[test]
fn failed_remove_stacks_is_repeatable() {
    // Arrange
    let (mut domain, combatant) = setup();

    // Act
    let first = domain.remove_stacks(combatant.id(), MOD_A, 1);
    let second = domain.remove_stacks(combatant.id(), MOD_A, 1);

    // Assert
    assert!(matches!(
        first,
        Err(StatError::ModifierNotFound(MOD_A))
    ));

    assert!(matches!(
        second,
        Err(StatError::ModifierNotFound(MOD_A))
    ));

    assert_stats!(&domain,
        &combatant,
        ATTACK => BASE_ATK,
        DEFENSE => BASE_DEF,
    );
}

#[test]
fn add_remove_add_same_identifier_behaves_like_new_modifier() {
    // Arrange
    let (mut domain, combatant) = setup();

    add!(
        domain,
        combatant,
        MOD_A,
        &[ATTACK],
        additive(10.0)
    );

    remove!(
        domain,
        combatant,
        MOD_A
    );

    // Act
    add!(
        domain,
        combatant,
        MOD_A,
        &[ATTACK],
        additive(25.0)
    );

    // Assert
    assert_stats!(&domain,
        &combatant,
        ATTACK => BASE_ATK + 25.0,
        DEFENSE => BASE_DEF,
    );
}

#[test]
fn add_remove_add_with_different_target_stats() {
    // Arrange
    let (mut domain, combatant) = setup();

    add!(
        domain,
        combatant,
        MOD_A,
        &[ATTACK],
        additive(10.0)
    );

    remove!(
        domain,
        combatant,
        MOD_A
    );

    // Act
    add!(
        domain,
        combatant,
        MOD_A,
        &[DEFENSE],
        additive(15.0)
    );

    // Assert
    assert_stats!(&domain,
        &combatant,
        ATTACK => BASE_ATK,
        DEFENSE => BASE_DEF + 15.0,
    );
}

#[test]
fn removing_last_stack_allows_identifier_to_be_reused_multiple_times() {
    // Arrange
    let (mut domain, combatant) = setup();

    for _ in 0..3 {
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

        assert_stats!(&domain,
            &combatant,
            ATTACK => BASE_ATK,
            DEFENSE => BASE_DEF,
        );
    }
}

#[test]
fn duplicate_add_does_not_replace_existing_modifier() {
    // Arrange
    let (mut domain, combatant) = setup();

    add!(
        domain,
        combatant,
        MOD_A,
        &[ATTACK],
        additive(10.0)
    );

    let _ = domain.add_modifier(
        combatant.id(),
        MOD_A,
        &[ATTACK],
        additive(100.0),
    );

    // Assert
    assert_stats!(&domain,
        &combatant,
        ATTACK => BASE_ATK + 10.0,
        DEFENSE => BASE_DEF,
    );
}

#[test]
fn combatant_not_found_fails() {
    let (mut domain, _combatant) = setup();

    assert!(matches!(
        domain.add_modifier(98, MOD_A, &[ATTACK], additive(100.0)),
        Err(StatError::CombatantNotFound(98))
    ));
}