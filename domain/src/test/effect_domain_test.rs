use std::collections::HashSet;

use model::{
    combat_stats::CombatStats, combatant::Combatant, damage::DAMAGE_TYPE_COUNT, effect::Effect,
    enums::event_type::EventType,
};

use crate::effect_domain_impl::EffectDomainImpl;
use interfaces::domain::effect_domain::EffectDomain;

fn make_stats() -> CombatStats {
    CombatStats::new(
        100,
        50,
        10.0,
        0.0,
        1,
        10,
        [1.0; DAMAGE_TYPE_COUNT],
        [1.0; DAMAGE_TYPE_COUNT],
    )
}

const EFFECT_DOMAIN: EffectDomainImpl = EffectDomainImpl;

#[test]
fn add_effect_inserts_into_active_and_triggers() {
    let stats = make_stats();
    let mut combatant = Combatant::new(1u32, stats, Vec::new(), None);

    let e1 = Effect {
        id: "e1".to_string(),
        triggers: vec![EventType::OnSpellCasted],
        turns_left: Some(3),
    };

    EFFECT_DOMAIN.add_effect(&mut combatant, &e1);

    assert!(combatant.active_effects.contains_key(&e1.id));

    let set = combatant
        .get_effects_for_trigger(&EventType::OnSpellCasted)
        .expect("trigger set should exist");
    assert!(set.contains(&e1.id));

    let e2 = Effect {
        id: "e2".to_string(),
        triggers: vec![EventType::OnSpellCasted],
        turns_left: None,
    };

    EFFECT_DOMAIN.add_effect(&mut combatant, &e2);

    let set_after = combatant
        .get_effects_for_trigger(&EventType::OnSpellCasted)
        .expect("trigger set should exist after adding second");
    assert_eq!(set_after.len(), 2);
    assert!(set_after.contains(&e1.id));
    assert!(set_after.contains(&e2.id));
}

#[test]
fn remove_effect_cleans_up_active_and_triggers() {
    let stats = make_stats();
    let mut combatant = Combatant::new(2u32, stats, Vec::new(), None);

    let e1 = Effect {
        id: "r1".to_string(),
        triggers: vec![EventType::OnHeal, EventType::OnSpellCasted],
        turns_left: Some(1),
    };

    let e2 = Effect {
        id: "r2".to_string(),
        triggers: vec![EventType::OnSpellCasted],
        turns_left: None,
    };

    EFFECT_DOMAIN.add_effect(&mut combatant, &e1);
    EFFECT_DOMAIN.add_effect(&mut combatant, &e2);

    EFFECT_DOMAIN.remove_effect(&mut combatant, &e1.id);

    assert!(!combatant.active_effects.contains_key(&e1.id));
    let heal_set = combatant.get_effects_for_trigger(&EventType::OnHeal);
    assert!(heal_set.is_none() || !heal_set.unwrap().contains(&e1.id));

    let spell_set = combatant
        .get_effects_for_trigger(&EventType::OnSpellCasted)
        .expect("spell set should exist");
    assert!(spell_set.contains(&e2.id));
    assert!(!spell_set.contains(&e1.id));

    let before_active: HashSet<_> = combatant.active_effects.keys().cloned().collect();
    EFFECT_DOMAIN.remove_effect(&mut combatant, &"nope".to_string());
    let after_active: HashSet<_> = combatant.active_effects.keys().cloned().collect();
    assert_eq!(before_active, after_active);
}
