use effect::interface::effect::EffectDomain;
mod shared;
use crate::shared::{
    assertions::{assert_combatant_not_found, assert_duration},
    fixtures::*,
};

#[test]
fn tick_advances_duration_by_one() {
    let effect = global_effect(EFFECT_A);
    let registry = registry([effect]);
    let mut domain = domain(&registry);

    domain.add_effect(target(), None, EFFECT_A).unwrap();

    domain.tick(Some(target())).unwrap();

    assert_duration(&domain, target(), EFFECT_A, None, 1);
}

#[test]
fn tick_advances_every_effect_on_a_target_together() {
    let effect_a = global_effect(EFFECT_A);
    let effect_b = global_effect(EFFECT_B);
    let registry = registry([effect_a, effect_b]);
    let mut domain = domain(&registry);

    domain.add_effect(target(), None, EFFECT_A).unwrap();
    domain.add_effect(target(), None, EFFECT_B).unwrap();

    domain.tick(Some(target())).unwrap();

    assert_duration(&domain, target(), EFFECT_A, None, 1);
    assert_duration(&domain, target(), EFFECT_B, None, 1);
}

#[test]
fn tick_on_an_untracked_combatant_errors() {
    let registry = registry([]);
    let mut domain = domain(&registry);

    let result = domain.tick(Some(target()));

    assert_combatant_not_found(result, target());
}

#[test]
fn tick_none_does_not_error_when_nothing_is_tracked() {
    let registry = registry([]);
    let mut domain = domain(&registry);

    assert!(domain.tick(None).is_ok());
}

#[test]
fn tick_none_advances_every_tracked_combatant() {
    let effect = global_effect(EFFECT_A);
    let registry = registry([effect]);
    let mut domain = domain(&registry);

    domain.add_effect(target(), None, EFFECT_A).unwrap();
    domain.add_effect(other_target(), None, EFFECT_A).unwrap();

    domain.tick(None).unwrap();

    assert_duration(&domain, target(), EFFECT_A, None, 1);
    assert_duration(&domain, other_target(), EFFECT_A, None, 1);
}

#[test]
fn repeated_ticks_accumulate_duration() {
    let effect = global_effect(EFFECT_A);
    let registry = registry([effect]);
    let mut domain = domain(&registry);

    domain.add_effect(target(), None, EFFECT_A).unwrap();

    for _ in 0..5 {
        domain.tick(Some(target())).unwrap();
    }

    assert_duration(&domain, target(), EFFECT_A, None, 5);
}
