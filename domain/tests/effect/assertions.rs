use domain::{effect::default::DefaultEffectDomain, effect_registry::DefaultEffectRegistry};
use interfaces::{domain::effect::EffectDomain, error::effect_error::EffectError};
use model::{
    combatant::CombatantId,
    effect::{Caster, EffectId},
};

pub fn assert_exists(
    domain: &DefaultEffectDomain<DefaultEffectRegistry>,
    target: CombatantId,
    effect: EffectId,
    caster: Option<Caster>,
) {
    assert!(
        domain.get_instance(target, effect, caster).is_ok(),
        "expected effect {effect:?} on target {target:?} (caster {caster:?}) to exist, but it was not found"
    );
}

pub fn assert_missing(
    domain: &DefaultEffectDomain<DefaultEffectRegistry>,
    target: CombatantId,
    effect: EffectId,
    caster: Option<Caster>,
) {
    assert!(
        domain.get_instance(target, effect, caster).is_err(),
        "expected effect {effect:?} on target {target:?} (caster {caster:?}) to be absent, but it was found"
    );
}

pub fn assert_stacks(
    domain: &DefaultEffectDomain<DefaultEffectRegistry>,
    target: CombatantId,
    effect: EffectId,
    caster: Option<Caster>,
    expected: usize,
) {
    let instance = domain
        .get_instance(target, effect, caster)
        .unwrap_or_else(|_| {
            panic!("expected effect {effect:?} to exist on {target:?} to check stacks")
        });
    assert_eq!(instance.stacks(), expected, "unexpected stack count");
}

pub fn assert_duration(
    domain: &DefaultEffectDomain<DefaultEffectRegistry>,
    target: CombatantId,
    effect: EffectId,
    caster: Option<Caster>,
    expected: usize,
) {
    let instance = domain
        .get_instance(target, effect, caster)
        .unwrap_or_else(|_| {
            panic!("expected effect {effect:?} to exist on {target:?} to check duration")
        });
    assert_eq!(instance.duration(), expected, "unexpected duration");
}

pub fn assert_combatant_not_found<T: std::fmt::Debug>(
    result: Result<T, EffectError>,
    expected: CombatantId,
) {
    match result {
        Err(EffectError::CombatantNotFound(id)) => assert_eq!(id, expected),
        other => panic!("expected Err(CombatantNotFound({expected})), got {other:?}"),
    }
}

pub fn assert_effect_not_found<T: std::fmt::Debug>(
    result: Result<T, EffectError>,
    expected: EffectId,
) {
    match result {
        Err(EffectError::EffectNotFound(id)) => assert_eq!(id, expected),
        other => panic!("expected Err(EffectNotFound({expected})), got {other:?}"),
    }
}
