use crate::modifier::fixtures::*;

use interfaces::domain::modifier::{
    ModifierDomain,
    RemovalAmount,
    ModifierScope,
};

#[test]
fn remove_all_from_single_stat() {
    let (mut domain, mut combatant) = setup();

    add!(
        domain,
        &mut combatant,
        MOD_A,
        ATTACK,
        additive(10.0)
    );

    remove!(
        domain,
        &mut combatant,
        MOD_A,
        ModifierScope::Stat(ATTACK),
        RemovalAmount::All
    );

    assert_stats!(
        &combatant,
        ATTACK => BASE_ATK,
        DEFENSE => BASE_DEF,
    );
}

#[test]
fn remove_partial_stacks_from_single_stat() {
    let (mut domain, mut combatant) = setup();

    add!(
        domain,
        &mut combatant,
        MOD_A,
        ATTACK,
        additive_stacks(10.0, 5)
    );

    remove!(
        domain,
        &mut combatant,
        MOD_A,
        ModifierScope::Stat(ATTACK),
        RemovalAmount::Count(2)
    );

    assert_stats!(
        &combatant,
        ATTACK => BASE_ATK + (10.0 * 3.0),
    );
}

#[test]
fn remove_exact_stack_count_removes_modifier() {
    let (mut domain, mut combatant) = setup();

    add!(
        domain,
        &mut combatant,
        MOD_A,
        ATTACK,
        additive_stacks(10.0, 3)
    );

    remove!(
        domain,
        &mut combatant,
        MOD_A,
        ModifierScope::Stat(ATTACK),
        RemovalAmount::Count(3)
    );

    assert_stats!(
        &combatant,
        ATTACK => BASE_ATK,
    );
}

#[test]
fn remove_more_stacks_than_available_removes_modifier() {
    let (mut domain, mut combatant) = setup();

    add!(
        domain,
        &mut combatant,
        MOD_A,
        ATTACK,
        additive_stacks(10.0, 2)
    );

    remove!(
        domain,
        &mut combatant,
        MOD_A,
        ModifierScope::Stat(ATTACK),
        RemovalAmount::Count(100)
    );

    assert_stats!(
        &combatant,
        ATTACK => BASE_ATK,
    );
}

#[test]
fn removing_wrong_stat_does_not_affect_modifier() {
    let (mut domain, mut combatant) = setup();

    add!(
        domain,
        &mut combatant,
        MOD_A,
        ATTACK,
        additive(15.0)
    );

    remove!(
        domain,
        &mut combatant,
        MOD_A,
        ModifierScope::Stat(DEFENSE),
        RemovalAmount::All
    );

    assert_stats!(
        &combatant,
        ATTACK => BASE_ATK + 15.0,
        DEFENSE => BASE_DEF,
    );
}

#[test]
fn removing_nonexistent_modifier_is_noop() {
    let (mut domain, mut combatant) = setup();

    remove!(
        domain,
        &mut combatant,
        MOD_A,
        ModifierScope::Stat(ATTACK),
        RemovalAmount::All
    );

    assert_stats!(
        &combatant,
        ATTACK => BASE_ATK,
        DEFENSE => BASE_DEF,
    );
}

#[test]
fn removing_modifier_from_one_stat_preserves_other_stat() {
    let (mut domain, mut combatant) = setup();

    add!(
        domain,
        &mut combatant,
        MOD_A,
        ATTACK,
        additive(10.0)
    );

    add!(
        domain,
        &mut combatant,
        MOD_A,
        DEFENSE,
        additive(20.0)
    );

    remove!(
        domain,
        &mut combatant,
        MOD_A,
        ModifierScope::Stat(ATTACK),
        RemovalAmount::All
    );

    assert_stats!(
        &combatant,
        ATTACK => BASE_ATK,
        DEFENSE => BASE_DEF + 20.0,
    );
}

#[test]
fn partial_remove_from_one_stat_preserves_other_stat() {
    let (mut domain, mut combatant) = setup();

    add!(
        domain,
        &mut combatant,
        MOD_A,
        ATTACK,
        additive_stacks(10.0, 5)
    );

    add!(
        domain,
        &mut combatant,
        MOD_A,
        DEFENSE,
        additive_stacks(5.0, 2)
    );

    remove!(
        domain,
        &mut combatant,
        MOD_A,
        ModifierScope::Stat(ATTACK),
        RemovalAmount::Count(2)
    );

    assert_stats!(
        &combatant,
        ATTACK => BASE_ATK + (10.0 * 3.0),
        DEFENSE => BASE_DEF + (5.0 * 2.0),
    );
}

#[test]
fn removing_same_modifier_twice_is_safe() {
    let (mut domain, mut combatant) = setup();

    add!(
        domain,
        &mut combatant,
        MOD_A,
        ATTACK,
        additive(10.0)
    );

    remove!(
        domain,
        &mut combatant,
        MOD_A,
        ModifierScope::Stat(ATTACK),
        RemovalAmount::All
    );

    remove!(
        domain,
        &mut combatant,
        MOD_A,
        ModifierScope::Stat(ATTACK),
        RemovalAmount::All
    );

    assert_stats!(
        &combatant,
        ATTACK => BASE_ATK,
    );
}