use crate::modifier::fixtures::*;

use interfaces::domain::modifier::{
    ModifierDomain,
    RemovalAmount,
    ModifierScope,
};

#[test]
fn partial_remove_all_then_remove_all_again() {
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
        ModifierScope::AllStats,
        RemovalAmount::Count(2)
    );

    remove!(
        domain,
        &mut combatant,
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
fn partial_remove_all_then_remove_single_stat() {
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
        ModifierScope::AllStats,
        RemovalAmount::Count(1)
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

#[test]
fn partial_remove_all_keeps_tracker_for_multiple_stats() {
    let (mut domain, mut combatant) = setup();

    add!(
        domain,
        &mut combatant,
        MOD_A,
        ATTACK,
        additive_stacks(5.0, 5)
    );

    add!(
        domain,
        &mut combatant,
        MOD_A,
        DEFENSE,
        additive_stacks(2.0, 5)
    );

    remove!(
        domain,
        &mut combatant,
        MOD_A,
        ModifierScope::AllStats,
        RemovalAmount::Count(1)
    );

    remove!(
        domain,
        &mut combatant,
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