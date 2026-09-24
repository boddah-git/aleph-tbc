mod shared;

use core::ids::{Caster, CombatantId, EffectId, Target};
use std::any::TypeId;

use effect::{interface::effect::EffectDomain, model::EffectIdentity};

use crate::shared::fixtures::*;

pub struct OnEffectAdded {
    pub effect_id: EffectId,
    pub source_id: Option<Caster>,
    pub target_id: Target,
}

pub struct OnEffectRemoved {
    pub effect_id: EffectId,
    pub source_id: Option<Caster>,
    pub target_id: CombatantId,
}

#[test]
fn effects_on_returns_all_effects_for_a_target_only() {
    let (target_1, target_2, _, _) = setup();
    let effect_a = global_effect(EFFECT_A);
    let effect_b = global_effect(EFFECT_B);
    let effect_c = global_effect(EFFECT_C);
    let registry = registry([effect_a, effect_b, effect_c]);
    let mut domain = domain(&registry);

    domain.add_effect(target_1, None, EFFECT_A).unwrap();
    domain.add_effect(target_1, None, EFFECT_B).unwrap();
    domain.add_effect(target_2, None, EFFECT_C).unwrap();

    let ids: Vec<_> = domain.effects_on(target_1).map(|i| i.effect()).collect();

    assert_eq!(ids.len(), 2);
    assert!(ids.contains(&EFFECT_A));
    assert!(ids.contains(&EFFECT_B));
}

#[test]
fn effects_on_an_untracked_target_yields_an_empty_iterator() {
    let (target_1, _, _, _) = setup();
    let registry = registry([]);
    let domain = domain(&registry);

    assert_eq!(domain.effects_on(target_1).count(), 0);
}

#[test]
fn effects_from_returns_only_effects_cast_by_that_caster() {
    let (target_1, target_2, caster_1, caster_2) = setup();
    let effect_a = per_caster_effect(EFFECT_A);
    let effect_b = per_caster_effect(EFFECT_B);
    let registry = registry([effect_a, effect_b]);
    let mut domain = domain(&registry);

    domain
        .add_effect(target_1, Some(caster_1), EFFECT_A)
        .unwrap();
    domain
        .add_effect(target_1, Some(caster_2), EFFECT_A)
        .unwrap();
    domain
        .add_effect(target_2, Some(caster_1), EFFECT_B)
        .unwrap();

    let ids: Vec<_> = domain.effects_from(caster_1).map(|i| i.effect()).collect();

    assert_eq!(ids.len(), 2);
    assert!(ids.contains(&EFFECT_A));
    assert!(ids.contains(&EFFECT_B));
}

#[test]
fn effects_from_an_unrelated_caster_yields_an_empty_iterator() {
    let (target_1, _, caster_1, caster_2) = setup();
    let effect = per_caster_effect(EFFECT_A);
    let registry = registry([effect]);
    let mut domain = domain(&registry);

    domain
        .add_effect(target_1, Some(caster_1), EFFECT_A)
        .unwrap();

    assert_eq!(domain.effects_from(caster_2).count(), 0);
}

#[test]
fn listeners_returns_only_effects_registered_for_that_event() {
    let (target_1, _, _, _) = setup();
    let effect_a = effect_with_events(
        EFFECT_A,
        EffectIdentity::Global,
        vec![TypeId::of::<OnEffectAdded>()],
    );
    let effect_b = effect_with_events(
        EFFECT_B,
        EffectIdentity::Global,
        vec![TypeId::of::<OnEffectRemoved>()],
    );
    let registry = registry([effect_a, effect_b]);
    let mut domain = domain(&registry);

    domain.add_effect(target_1, None, EFFECT_A).unwrap();
    domain.add_effect(target_1, None, EFFECT_B).unwrap();

    let ids: Vec<_> = domain
        .listeners(TypeId::of::<OnEffectAdded>())
        .map(|i| i.effect())
        .collect();

    assert_eq!(ids, vec![EFFECT_A]);
}

#[test]
fn an_effect_can_listen_to_multiple_events() {
    let (target_1, _, _, _) = setup();
    let effect = effect_with_events(
        EFFECT_A,
        EffectIdentity::Global,
        vec![
            TypeId::of::<OnEffectAdded>(),
            TypeId::of::<OnEffectRemoved>(),
        ],
    );
    let registry = registry([effect]);
    let mut domain = domain(&registry);

    domain.add_effect(target_1, None, EFFECT_A).unwrap();

    assert_eq!(domain.listeners(TypeId::of::<OnEffectAdded>()).count(), 1);
    assert_eq!(domain.listeners(TypeId::of::<OnEffectRemoved>()).count(), 1);
}

#[test]
fn listeners_for_an_event_nobody_registered_is_empty() {
    let registry = registry([]);
    let domain = domain(&registry);

    assert_eq!(domain.listeners(TypeId::of::<OnEffectAdded>()).count(), 0);
}

#[test]
fn effect_with_no_events_never_shows_up_in_any_listeners_query() {
    let (target_1, _, _, _) = setup();
    let effect = global_effect(EFFECT_A);
    let registry = registry([effect]);
    let mut domain = domain(&registry);

    domain.add_effect(target_1, None, EFFECT_A).unwrap();

    assert_eq!(domain.listeners(TypeId::of::<OnEffectAdded>()).count(), 0);
    assert_eq!(domain.listeners(TypeId::of::<OnEffectRemoved>()).count(), 0);
}

#[test]
fn global_effect_added_with_a_caster_is_still_visible_via_effects_on() {
    let (target_1, _, caster_1, _) = setup();
    let effect = global_effect(EFFECT_A);
    let registry = registry([effect]);
    let mut domain = domain(&registry);

    domain
        .add_effect(target_1, Some(caster_1), EFFECT_A)
        .unwrap();

    assert_eq!(domain.effects_on(target_1).count(), 1);
}

#[test]
fn global_effect_instance_reports_no_caster_regardless_of_how_it_was_added() {
    let (target_1, _, caster_1, _) = setup();
    let effect = global_effect(EFFECT_A);
    let registry = registry([effect]);
    let mut domain = domain(&registry);

    domain
        .add_effect(target_1, Some(caster_1), EFFECT_A)
        .unwrap();

    let instance = domain.get_instance(target_1, EFFECT_A, None).unwrap();

    assert_eq!(instance.caster(), None);
}
