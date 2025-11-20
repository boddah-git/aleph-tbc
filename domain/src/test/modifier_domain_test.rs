use interfaces::domain::modifier_domain::ModifierDomain;
use model::{
    combat_stats::{CastSpeed, CombatStats, HP, Load, Poise, SP, SkillSlots},
    combatant::Combatant,
    damage::{DAMAGE_TYPE_COUNT, DamageType},
    identifiers::CombatantId,
    stat_modifier::StatModifier,
};

use crate::modifier_domain_impl::ModifierDomainImpl;

fn make_base_combatant() -> Combatant {
    // base values
    let base_hp: HP = 100;
    let base_sp: SP = 50;
    let base_poise: Poise = 25.0;
    let base_load: Load = 40.0;
    let base_skill_slots: SkillSlots = 3;
    let base_cast_speed: CastSpeed = 10;

    // proficiency and vs arrays default to 1.0
    let proficiency = [1.0f32; DAMAGE_TYPE_COUNT];
    let vs = [1.0f32; DAMAGE_TYPE_COUNT];

    let stats = CombatStats::new(
        base_hp,
        base_sp,
        base_poise,
        base_load,
        base_skill_slots,
        base_cast_speed,
        proficiency,
        vs,
    );

    // CombatantId is a type alias to u32 in your snippets
    let id: CombatantId = 1;
    Combatant::new(id, stats, vec![], None)
}

const EPS: f32 = 1e-6;

const MODIFIER_DOMAIN: ModifierDomainImpl = ModifierDomainImpl;

#[test]
fn test_add_linear_and_multiplicative_hp() {
    // 1. Preconditions
    let mut c = make_base_combatant();

    let modifier = StatModifier::new()
        .with_linear_hp(20)
        .with_multiplicative_hp(0.5);

    // 2. Exercise
    MODIFIER_DOMAIN.add_stat_modifier(&mut c, &modifier);

    // 3. Postconditions
    let expected: HP = (((100u32 + 20u32) as f32) * 1.5f32) as HP;
    assert_eq!(
        c.stats.max_hp.calculate(),
        expected,
        "HP calculate() should match expected after linear+mult"
    );

    // Also ensure current_hp / max_hp relationship unaffected by add_stat_modifier (only stats changed)
    // (If you want to change current_hp behavior in future, add tests accordingly.)
}

#[test]
fn test_add_only_multiplicative_sp() {
    let mut c = make_base_combatant();

    // multiplicative only: +0.25 => final multiplier 1.25
    let modifier = StatModifier::new().with_multiplicative_sp(0.25);

    MODIFIER_DOMAIN.add_stat_modifier(&mut c, &modifier);

    let expected = (((50u32) as f32) * 1.25f32) as SP;
    assert_eq!(
        c.stats.max_sp.calculate(),
        expected,
        "SP calculate() should scale by multiplicative modifier"
    );
}

#[test]
fn test_skill_slots_linear_and_multiplicative() {
    let mut c = make_base_combatant();

    // Skill slots: base 3. Add +1 linear, +0.5 multiplicative => (3+1)*1.5 = 6
    let modifier = StatModifier::new()
        .with_linear_skill_slots(1)
        .with_multiplicative_skill_slots(0.5);

    MODIFIER_DOMAIN.add_stat_modifier(&mut c, &modifier);

    let result = c.stats.skill_slots.calculate();
    assert_eq!(
        result, 6,
        "SkillSlots (u8) should correctly handle linear addition and multiplicative scaling"
    );
}

#[test]
fn test_proficiency_and_vs_arrays_updated() {
    let mut c = make_base_combatant();

    // Pick a damage type (Slash=0)
    let dt = DamageType::Slash;
    let idx = dt as usize;

    // Linear +0.25, multiplicative +0.5 => new = (1.0 + 0.25) * (1.0 + 0.5) = 1.25 * 1.5 = 1.875
    let modifier = StatModifier::new()
        .with_linear_proficiency(dt, 0.25)
        .with_multiplicative_proficiency(dt, 0.5)
        .with_linear_vs(dt, 0.10)
        .with_multiplicative_vs(dt, 0.2);

    MODIFIER_DOMAIN.add_stat_modifier(&mut c, &modifier);

    let prof_value = c.stats.proficiency[idx].calculate();
    let expected_prof = (1.0f32 + 0.25f32) * (1.0f32 + 0.5f32);
    assert!(
        (prof_value - expected_prof).abs() < EPS,
        "proficiency[{:?}] expected {} got {}",
        dt,
        expected_prof,
        prof_value
    );

    let vs_value = c.stats.vs[idx].calculate();
    let expected_vs = (1.0f32 + 0.10f32) * (1.0f32 + 0.2f32);
    assert!(
        (vs_value - expected_vs).abs() < EPS,
        "vs[{:?}] expected {} got {}",
        dt,
        expected_vs,
        vs_value
    );
}

#[test]
fn test_combined_many_fields() {
    let mut c = make_base_combatant();

    let modifier = StatModifier::new()
        .with_linear_hp(10)
        .with_multiplicative_hp(0.1) // +10%
        .with_linear_sp(5)
        .with_multiplicative_sp(0.2) // +20%
        .with_linear_poise(2.0)
        .with_multiplicative_poise(0.5) // +50%
        .with_linear_load(5.0)
        .with_multiplicative_load(0.25) // +25%
        .with_linear_cast_speed(3)
        .with_multiplicative_cast_speed(0.5);

    MODIFIER_DOMAIN.add_stat_modifier(&mut c, &modifier);

    let expected_hp = (((100u32 + 10u32) as f32) * (1.0 + 0.1)) as HP;
    let expected_sp = (((50u32 + 5u32) as f32) * (1.0 + 0.2)) as SP;
    let expected_poise = ((25.0f32 + 2.0f32) * (1.0 + 0.5)) as Poise;
    let expected_load = ((40.0f32 + 5.0f32) * (1.0 + 0.25)) as Load;
    let expected_cast = (((10u32 + 3u32) as f32) * (1.0 + 0.5)) as CastSpeed;

    assert_eq!(c.stats.max_hp.calculate(), expected_hp);
    assert_eq!(c.stats.max_sp.calculate(), expected_sp);
    // floats: compare with epsilon
    assert!((c.stats.max_poise.calculate() - expected_poise).abs() < EPS);
    assert!((c.stats.load.calculate() - expected_load).abs() < EPS);
    assert_eq!(c.stats.cast_speed.calculate(), expected_cast);
}
