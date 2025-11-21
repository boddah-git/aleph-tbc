use interfaces::domain::resource_domain::ResourceDomain;
use model::{
    combat_stats::{CombatStats, HP, SP},
    combatant::Combatant,
    damage::{DAMAGE_TYPE_COUNT, DamageData, DamageType},
};

use crate::resource_domain_impl::ResourceDomainImpl; // bring trait into scope so associated method is callable

const TEST_PROFICIENCY: [f32; DAMAGE_TYPE_COUNT] = [
    0.57, 1.12, 1.84, 0.92, 1.45, 1.73, 0.66, 1.28, 1.97, 0.83, 1.51, 0.59, 1.36,
];

const TEST_VS: [f32; DAMAGE_TYPE_COUNT] = [
    0.12, 0.47, 0.89, 0.33, 0.58, 0.91, 0.04, 0.76, 0.27, 0.63, 0.15, 0.99, 0.41,
];

const RESOURCE_DOMAIN: ResourceDomainImpl = ResourceDomainImpl;

/// Helper to build a CombatStats with deterministic values.
fn make_stats(max_hp: HP) -> CombatStats {
    CombatStats::new(max_hp, 500, 13.0, 15.0, 5, 32, TEST_PROFICIENCY, TEST_VS)
}

#[test]
fn damage_typed_reduces_target_hp() {
    // 1. Preconditions
    let attacker_stats = make_stats(100);
    let target_stats = make_stats(100);

    let attacker = Combatant::new(1u32, attacker_stats, Vec::new(), None);
    let mut target = Combatant::new(2u32, target_stats, Vec::new(), None);

    let dd = DamageData::typed(DamageType::Slash, 30.0);

    // 2. Exercise
    RESOURCE_DOMAIN.damage(&mut target, &attacker, &dd);

    // 3. Postconditions
    assert_eq!(target.is_at_full_health(), false);
    assert_eq!(attacker.is_at_full_health(), true);
}

#[test]
fn damage_pure_applies_without_type() {
    // 1. Preconditions
    let attacker_stats = make_stats(50);
    let target_stats = make_stats(50);

    let attacker = Combatant::new(3u32, attacker_stats, Vec::new(), None);
    let mut target = Combatant::new(4u32, target_stats, Vec::new(), None);

    let dd = DamageData::pure(17.0);

    // 2. Exercise
    RESOURCE_DOMAIN.damage(&mut target, &attacker, &dd);

    // 3. Postconditions
    assert_eq!(target.is_at_full_health(), false);
    assert_eq!(attacker.is_at_full_health(), true);
}

#[test]
fn damage_kill() {
    // 1. Preconditions
    let attacker_stats = make_stats(50);
    let target_stats = make_stats(50);

    let attacker = Combatant::new(3u32, attacker_stats, Vec::new(), None);
    let mut target = Combatant::new(4u32, target_stats, Vec::new(), None);

    let dd = DamageData::pure(9999.0);

    // 2. Exercise
    RESOURCE_DOMAIN.damage(&mut target, &attacker, &dd);

    // 3. Postconditions
    assert_eq!(target.is_alive(), false);
}

#[test]
fn heal() {
    // 1. Preconditions
    let attacker_stats = make_stats(50);
    let target_stats = make_stats(50);

    let healer = Combatant::new(3u32, attacker_stats, Vec::new(), None);
    let mut target = Combatant::new(4u32, target_stats, Vec::new(), None);
    target.current_hp -= 20;

    let hd = DamageData::new(Some(DamageType::Support), 50.0);

    // 2. Exercise
    RESOURCE_DOMAIN.heal(&mut target, &healer, &hd);

    // 3. Postconditions
    assert_eq!(target.current_hp > target.max_hp() - 20, true);
}

#[test]
fn heal_without_type_applies_base_value() {
    // 1. Preconditions
    let caster_stats = make_stats(50);
    let target_stats = make_stats(50);

    let healer = Combatant::new(5u32, caster_stats, Vec::new(), None);
    let mut target = Combatant::new(6u32, target_stats, Vec::new(), None);
    target.current_hp = 10;

    let hd = DamageData::pure(20.0);

    // 2. Exercise
    RESOURCE_DOMAIN.heal(&mut target, &healer, &hd);

    // 3. Postconditions:
    assert_eq!(target.current_hp, 30);
}

#[test]
fn consume_sp_reduces_sp_and_saturates() {
    // 1. Preconditions
    let stats = make_stats(50);
    let mut target = Combatant::new(7u32, stats, Vec::new(), None);

    let initial_sp = target.current_sp;

    // 2. Exercise
    RESOURCE_DOMAIN.consume_sp(&mut target, 100 as SP);

    // 3. Postconditions
    assert_eq!(target.current_sp, initial_sp.saturating_sub(100));

    // 2. Exercise
    RESOURCE_DOMAIN.consume_sp(&mut target, 9999 as SP);

    // 3. Postconditions
    assert_eq!(target.current_sp, 0);
}
