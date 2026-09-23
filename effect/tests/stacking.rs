mod shared;

use effect::error::effect::EffectError;
use effect::interface::effect::EffectDomain;
use effect::model::EffectIdentity;

use crate::shared::fixtures::*;

#[test]
fn add_stacks_increases_stack_count() {
    let (target_1, _, _, _) = setup();
    let effect = stacking_effect(EFFECT_A, EffectIdentity::Global, None);
    let registry = registry([effect]);
    let mut domain = domain(&registry);

    domain.add_effect(target_1, None, EFFECT_A).unwrap();
    domain.add_stacks(target_1, None, EFFECT_A, 3).unwrap();

    let instance = domain.get_instance(target_1, EFFECT_A, None).unwrap();
    assert_eq!(instance.stacks(), 4);
}

#[test]
fn add_stacks_is_capped_at_max_stacks() {
    let (target_1, _, _, _) = setup();
    let effect = stacking_effect(EFFECT_A, EffectIdentity::Global, Some(3));
    let registry = registry([effect]);
    let mut domain = domain(&registry);

    domain.add_effect(target_1, None, EFFECT_A).unwrap();
    domain.add_stacks(target_1, None, EFFECT_A, 10).unwrap();

    let instance = domain.get_instance(target_1, EFFECT_A, None).unwrap();
    assert_eq!(instance.stacks(), 3);
}

#[test]
fn add_stacks_by_zero_is_a_noop() {
    let (target_1, _, _, _) = setup();
    let effect = stacking_effect(EFFECT_A, EffectIdentity::Global, None);
    let registry = registry([effect]);
    let mut domain = domain(&registry);

    domain.add_effect(target_1, None, EFFECT_A).unwrap();
    domain.add_stacks(target_1, None, EFFECT_A, 0).unwrap();

    let instance = domain.get_instance(target_1, EFFECT_A, None).unwrap();
    assert_eq!(instance.stacks(), 1);
}

#[test]
fn add_stacks_on_missing_effect_errors() {
    let (target_1, _, _, _) = setup();
    let effect = global_effect(EFFECT_A);
    let registry = registry([effect]);
    let mut domain = domain(&registry);

    domain.add_effect(target_1, None, EFFECT_A).unwrap();

    let result = domain.add_stacks(target_1, None, EFFECT_B, 1);

    assert!(matches!(result, Err(EffectError::EffectNotFound(EFFECT_B))));
}

#[test]
fn add_stacks_on_untracked_combatant_errors() {
    let (target_1, _, _, _) = setup();
    let effect = global_effect(EFFECT_A);
    let registry = registry([effect]);
    let mut domain = domain(&registry);

    let result = domain.add_stacks(target_1, None, EFFECT_A, 1);

    assert!(matches!(
        result,
        Err(EffectError::CombatantNotFound(id)) if id == target_1
    ));
}

#[test]
fn partial_remove_stacks_reduces_stacks_but_keeps_the_effect_alive() {
    let (target_1, _, _, _) = setup();
    let effect = stacking_effect(EFFECT_A, EffectIdentity::Global, None);
    let registry = registry([effect]);
    let mut domain = domain(&registry);

    domain.add_effect(target_1, None, EFFECT_A).unwrap();
    domain.add_stacks(target_1, None, EFFECT_A, 4).unwrap(); // 5 stacks total

    let remaining = domain.remove_stacks(target_1, None, EFFECT_A, 2).unwrap();

    assert_eq!(remaining, 3);
    let instance = domain.get_instance(target_1, EFFECT_A, None).unwrap();
    assert_eq!(instance.stacks(), 3);
}

#[test]
fn remove_stacks_return_value_reflects_remaining_stacks_not_the_input() {
    let (target_1, _, _, _) = setup();
    let effect = stacking_effect(EFFECT_A, EffectIdentity::Global, None);
    let registry = registry([effect]);
    let mut domain = domain(&registry);

    domain.add_effect(target_1, None, EFFECT_A).unwrap();
    domain.add_stacks(target_1, None, EFFECT_A, 9).unwrap(); // 10 stacks total

    let remaining = domain.remove_stacks(target_1, None, EFFECT_A, 4).unwrap();

    assert_eq!(remaining, 6);
    let instance = domain.get_instance(target_1, EFFECT_A, None).unwrap();
    assert_eq!(instance.stacks(), 6);
}

#[test]
fn removing_the_last_stack_removes_the_effect() {
    let (target_1, _, _, _) = setup();
    let effect = global_effect(EFFECT_A);
    let registry = registry([effect]);
    let mut domain = domain(&registry);

    domain.add_effect(target_1, None, EFFECT_A).unwrap(); // 1 stack

    let remaining = domain.remove_stacks(target_1, None, EFFECT_A, 1).unwrap();

    assert_eq!(remaining, 0);
    assert!(domain.get_instance(target_1, EFFECT_A, None).is_err());
}

#[test]
fn removing_more_stacks_than_present_saturates_to_zero_and_removes_the_effect() {
    let (target_1, _, _, _) = setup();
    let effect = global_effect(EFFECT_A);
    let registry = registry([effect]);
    let mut domain = domain(&registry);

    domain.add_effect(target_1, None, EFFECT_A).unwrap(); // 1 stack

    let remaining = domain.remove_stacks(target_1, None, EFFECT_A, 100).unwrap();

    assert_eq!(remaining, 0);
    assert!(domain.get_instance(target_1, EFFECT_A, None).is_err());
}

#[test]
fn removing_zero_stacks_is_a_true_noop() {
    let (target_1, _, _, _) = setup();
    let effect = stacking_effect(EFFECT_A, EffectIdentity::Global, None);
    let registry = registry([effect]);
    let mut domain = domain(&registry);

    domain.add_effect(target_1, None, EFFECT_A).unwrap();
    domain.add_stacks(target_1, None, EFFECT_A, 4).unwrap(); // 5 stacks

    let remaining = domain.remove_stacks(target_1, None, EFFECT_A, 0).unwrap();

    assert_eq!(remaining, 5);
    let instance = domain.get_instance(target_1, EFFECT_A, None).unwrap();
    assert_eq!(instance.stacks(), 5);
}

#[test]
fn remove_stacks_on_missing_effect_errors() {
    let (target_1, _, _, _) = setup();
    let effect = global_effect(EFFECT_A);
    let registry = registry([effect]);
    let mut domain = domain(&registry);

    domain.add_effect(target_1, None, EFFECT_A).unwrap();

    let result = domain.remove_stacks(target_1, None, EFFECT_B, 1);

    assert!(matches!(result, Err(EffectError::EffectNotFound(EFFECT_B))));
}

#[test]
fn remove_stacks_on_untracked_combatant_errors() {
    let (target_1, _, _, _) = setup();
    let registry = registry([]);
    let mut domain = domain(&registry);

    let result = domain.remove_stacks(target_1, None, EFFECT_A, 1);

    assert!(matches!(
        result,
        Err(EffectError::CombatantNotFound(id)) if id == target_1
    ));
}
