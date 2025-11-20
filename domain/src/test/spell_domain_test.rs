use interfaces::domain::spell_domain::SpellDomain;
use model::{
    combat_stats::CombatStats, combatant::Combatant, damage::DAMAGE_TYPE_COUNT, spell::Spell,
};

use crate::spell_domain_impl::SpellDomainImpl;

fn make_stats() -> CombatStats {
    CombatStats::new(
        100,
        100,
        10.0,
        0.0,
        1,
        10,
        [1.0; DAMAGE_TYPE_COUNT],
        [1.0; DAMAGE_TYPE_COUNT],
    )
}

const SPELL_DOMAIN: SpellDomainImpl = SpellDomainImpl;

#[test]
fn cast_spell_applies_all_costs() {
    let stats = make_stats();
    let mut combatant = Combatant::new(1u32, stats, Vec::new(), None);

    let initial_hp = combatant.current_hp;
    let initial_sp = combatant.current_sp;
    let initial_poise = combatant.current_poise;

    let spell = Spell {
        id: "s1".to_string(),
        hp_cost: Some(30),
        sp_cost: Some(20),
        poise_cost: Some(1.5),
    };

    SPELL_DOMAIN.cast_spell(&mut combatant, &spell);

    assert_eq!(combatant.current_hp, initial_hp.saturating_sub(30));
    assert_eq!(combatant.current_sp, initial_sp.saturating_sub(20));
    assert_eq!(combatant.current_poise, initial_poise - 1.5);
}

#[test]
fn cast_spell_saturates_hp_and_sp_to_zero() {
    let stats = make_stats();
    let mut combatant = Combatant::new(2u32, stats, Vec::new(), None);

    combatant.current_hp = 10;
    combatant.current_sp = 5;

    let spell = Spell {
        id: "s2".to_string(),
        hp_cost: Some(50),
        sp_cost: Some(10),
        poise_cost: None,
    };

    SPELL_DOMAIN.cast_spell(&mut combatant, &spell);

    assert_eq!(combatant.current_hp, 0);
    assert_eq!(combatant.current_sp, 0);
}

#[test]
fn cast_spell_with_no_costs_changes_nothing() {
    let stats = make_stats();
    let mut combatant = Combatant::new(3u32, stats, Vec::new(), None);

    let before_hp = combatant.current_hp;
    let before_sp = combatant.current_sp;
    let before_poise = combatant.current_poise;

    let spell = Spell {
        id: "s3".to_string(),
        hp_cost: None,
        sp_cost: None,
        poise_cost: None,
    };

    SPELL_DOMAIN.cast_spell(&mut combatant, &spell);

    assert_eq!(combatant.current_hp, before_hp);
    assert_eq!(combatant.current_sp, before_sp);
    assert_eq!(combatant.current_poise, before_poise);
}
