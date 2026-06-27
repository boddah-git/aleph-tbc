use crate::modifier::fixtures::*;

use interfaces::domain::modifier::{
    ModifierDomain,
    RemovalAmount,
    ModifierScope,
};

#[test]
fn removing_missing_modifier_is_idempotent() {
    let (mut domain, mut combatant) = setup();

    remove!(
        domain,
        combatant,
        MOD_A,
        ModifierScope::AllStats,
        RemovalAmount::All
    );

    remove!(
        domain,
        combatant,
        MOD_A,
        ModifierScope::AllStats,
        RemovalAmount::All
    );

    assert_stats!(
        &combatant,
        ATTACK => BASE_ATK,
        DEFENSE => BASE_DEF,
    );
}

#[test]
fn removing_after_modifier_was_already_removed_is_safe() {
    let (mut domain, mut combatant) = setup();

    add!(
        domain,
        combatant,
        MOD_A,
        ATTACK,
        additive(10.0)
    );

    remove!(
        domain,
        combatant,
        MOD_A,
        ModifierScope::AllStats,
        RemovalAmount::All
    );

    remove!(
        domain,
        combatant,
        MOD_A,
        ModifierScope::AllStats,
        RemovalAmount::All
    );

    assert_stats!(
        &combatant,
        ATTACK => BASE_ATK,
    );
}

#[test]
fn remove_stat_then_remove_all_is_safe() {
    let (mut domain, mut combatant) = setup();

    add!(
        domain,
        combatant,
        MOD_A,
        ATTACK,
        additive(10.0)
    );

    remove!(
        domain,
        combatant,
        MOD_A,
        ModifierScope::Stat(ATTACK),
        RemovalAmount::All
    );

    remove!(
        domain,
        combatant,
        MOD_A,
        ModifierScope::AllStats,
        RemovalAmount::All
    );

    assert_stats!(
        &combatant,
        ATTACK => BASE_ATK,
    );
}

#[test]
fn remove_all_then_remove_stat_is_safe() {
    let (mut domain, mut combatant) = setup();

    add!(
        domain,
        combatant,
        MOD_A,
        ATTACK,
        additive(10.0)
    );

    remove!(
        domain,
        combatant,
        MOD_A,
        ModifierScope::AllStats,
        RemovalAmount::All
    );

    remove!(
        domain,
        combatant,
        MOD_A,
        ModifierScope::Stat(ATTACK),
        RemovalAmount::All
    );

    assert_stats!(
        &combatant,
        ATTACK => BASE_ATK,
    );
}

#[test]
fn repeated_partial_removals_eventually_remove_modifier() {
    let (mut domain, mut combatant) = setup();

    add!(
        domain,
        combatant,
        MOD_A,
        ATTACK,
        additive_stacks(10.0, 3)
    );

    remove!(
        domain,
        combatant,
        MOD_A,
        ModifierScope::Stat(ATTACK),
        RemovalAmount::Count(1)
    );

    remove!(
        domain,
        combatant,
        MOD_A,
        ModifierScope::Stat(ATTACK),
        RemovalAmount::Count(1)
    );

    remove!(
        domain,
        combatant,
        MOD_A,
        ModifierScope::Stat(ATTACK),
        RemovalAmount::Count(1)
    );

    assert_stats!(
        &combatant,
        ATTACK => BASE_ATK,
    );
}

#[test]
fn removing_more_than_once_after_stack_depletion_is_safe() {
    let (mut domain, mut combatant) = setup();

    add!(
        domain,
        combatant,
        MOD_A,
        ATTACK,
        additive_stacks(10.0, 2)
    );

    remove!(
        domain,
        combatant,
        MOD_A,
        ModifierScope::Stat(ATTACK),
        RemovalAmount::Count(10)
    );

    remove!(
        domain,
        combatant,
        MOD_A,
        ModifierScope::Stat(ATTACK),
        RemovalAmount::Count(10)
    );

    assert_stats!(
        &combatant,
        ATTACK => BASE_ATK,
    );
}

#[test]
fn removing_one_modifier_multiple_times_does_not_affect_other_modifiers() {
    let (mut domain, mut combatant) = setup();

    add!(
        domain,
        combatant,
        MOD_A,
        ATTACK,
        additive(10.0)
    );

    add!(
        domain,
        combatant,
        MOD_B,
        ATTACK,
        additive(5.0)
    );

    remove!(
        domain,
        combatant,
        MOD_A,
        ModifierScope::AllStats,
        RemovalAmount::All
    );

    remove!(
        domain,
        combatant,
        MOD_A,
        ModifierScope::AllStats,
        RemovalAmount::All
    );

    assert_stats!(
        &combatant,
        ATTACK => BASE_ATK + 5.0,
    );
}