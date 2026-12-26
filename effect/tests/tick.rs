mod shared;

use effect::error::effect::EffectError;
use effect::interface::effect::EffectDomain;

use crate::shared::fixtures::*;

#[test]
fn tick_advances_duration_by_one() {
    let (target_1, _, _, _) = setup();
    let effect = global_effect(EFFECT_A);
    let registry = registry([effect]);
    let mut domain = domain(registry);

    domain.add_effect(target_1, None, EFFECT_A).unwrap();

    domain.tick(Some(target_1)).unwrap();

    let instance = domain.get_instance(target_1, EFFECT_A, None).unwrap();
    assert_eq!(instance.elapsed_turns(), 1);
}

#[test]
fn tick_advances_every_effect_on_a_target_together() {
    let (target_1, _, _, _) = setup();
    let effect_a = global_effect(EFFECT_A);
    let effect_b = global_effect(EFFECT_B);
    let registry = registry([effect_a, effect_b]);
    let mut domain = domain(registry);

    domain.add_effect(target_1, None, EFFECT_A).unwrap();
    domain.add_effect(target_1, None, EFFECT_B).unwrap();

    domain.tick(Some(target_1)).unwrap();

    let inst_a = domain.get_instance(target_1, EFFECT_A, None).unwrap();
    let inst_b = domain.get_instance(target_1, EFFECT_B, None).unwrap();
    assert_eq!(inst_a.elapsed_turns(), 1);
    assert_eq!(inst_b.elapsed_turns(), 1);
}

#[test]
fn tick_on_an_untracked_combatant_errors() {
    let (target_1, _, _, _) = setup();
    let registry = registry([]);
    let mut domain = domain(registry);

    let result = domain.tick(Some(target_1));

    assert!(matches!(
        result,
        Err(EffectError::CombatantNotFound(id)) if id == target_1
    ));
}

#[test]
fn tick_none_does_not_error_when_nothing_is_tracked() {
    let registry = registry([]);
    let mut domain = domain(registry);

    assert!(domain.tick(None).is_ok());
}

#[test]
fn tick_none_advances_every_tracked_combatant() {
    let (target_1, target_2, _, _) = setup();
    let effect = global_effect(EFFECT_A);
    let registry = registry([effect]);
    let mut domain = domain(registry);

    domain.add_effect(target_1, None, EFFECT_A).unwrap();
    domain.add_effect(target_2, None, EFFECT_A).unwrap();

    domain.tick(None).unwrap();

    let inst1 = domain.get_instance(target_1, EFFECT_A, None).unwrap();
    let inst2 = domain.get_instance(target_2, EFFECT_A, None).unwrap();
    assert_eq!(inst1.elapsed_turns(), 1);
    assert_eq!(inst2.elapsed_turns(), 1);
}

#[test]
fn repeated_ticks_accumulate_duration() {
    let (target_1, _, _, _) = setup();
    let effect = global_effect(EFFECT_A);
    let registry = registry([effect]);
    let mut domain = domain(registry);

    domain.add_effect(target_1, None, EFFECT_A).unwrap();

    for _ in 0..5 {
        domain.tick(Some(target_1)).unwrap();
    }

    let instance = domain.get_instance(target_1, EFFECT_A, None).unwrap();
    assert_eq!(instance.elapsed_turns(), 5);
}
