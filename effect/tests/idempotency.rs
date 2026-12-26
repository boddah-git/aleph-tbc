mod shared;

use effect::{interface::effect::EffectDomain, model::EffectIdentity};

use crate::shared::fixtures::*;

#[test]
fn removing_the_same_effect_twice_errors_the_second_time() {
    let (target_1, _, _, _) = setup();
    let effect = global_effect(EFFECT_A);
    let registry = registry([effect]);
    let mut domain = domain(registry);

    domain.add_effect(target_1, None, EFFECT_A).unwrap();
    domain.remove_effect(target_1, EFFECT_A, None).unwrap();

    let second_removal = domain.remove_effect(target_1, EFFECT_A, None);

    assert!(second_removal.is_err());
}

#[test]
fn re_adding_after_removal_creates_a_fresh_instance_not_a_recast() {
    let (target_1, _, _, _) = setup();
    let effect = stacking_effect(EFFECT_A, EffectIdentity::Global, None);
    let registry = registry([effect]);
    let mut domain = domain(registry);

    domain.add_effect(target_1, None, EFFECT_A).unwrap();
    domain.add_stacks(target_1, None, EFFECT_A, 4).unwrap(); // 5 stacks
    domain.remove_effect(target_1, EFFECT_A, None).unwrap();

    domain.add_effect(target_1, None, EFFECT_A).unwrap();

    let instance = domain.get_instance(target_1, EFFECT_A, None).unwrap();
    assert_eq!(instance.stacks(), 1);
    assert_eq!(instance.elapsed_turns(), 0);
}

#[test]
fn recasting_does_not_change_which_target_or_caster_the_instance_belongs_to() {
    let (target_1, _, caster_1, _) = setup();
    let effect = per_caster_effect(EFFECT_A);
    let registry = registry([effect]);
    let mut domain = domain(registry);

    domain
        .add_effect(target_1, Some(caster_1), EFFECT_A)
        .unwrap();

    domain
        .add_effect(target_1, Some(caster_1), EFFECT_A)
        .unwrap();

    let instance = domain
        .get_instance(target_1, EFFECT_A, Some(caster_1))
        .unwrap();
    assert_eq!(instance.target(), target_1);
    assert_eq!(instance.caster(), Some(caster_1));
}

#[test]
fn adding_the_same_effect_repeatedly_never_creates_duplicate_entries_in_effects_on() {
    let (target_1, _, _, _) = setup();
    let effect = stacking_effect(EFFECT_A, EffectIdentity::Global, None);
    let registry = registry([effect]);
    let mut domain = domain(registry);

    for _ in 0..5 {
        domain.add_effect(target_1, None, EFFECT_A).unwrap();
    }

    assert_eq!(domain.effects_on(target_1).count(), 1);
}
