use crate::{
    combat_stats::HP, combatant::CombatantId, define_events, effect::effect::EffectId,
    events::builder::EventListBuilder, identifiers::Turn, spell::SpellId,
};

use strum::EnumDiscriminants;

pub mod builder;
pub mod macros;

define_events! {
    OnBattleStart => on_battle_start => BattleStartData {
        combatants: Vec<CombatantId>,
    },

    OnDamageDealt => on_damage_dealt => DamageDealtData {
        caster_id: CombatantId,
        target_id: CombatantId,
        value: HP,
    },

    OnDeath => on_death => DeathData {
        combatant_id: CombatantId,
    },

    // Effect events (split structs)
    OnEffectAdded => on_effect_added => EffectAddedData {
        effect_id: EffectId,
        target_id: CombatantId,
        source_id: Option<CombatantId>,
    },

    OnEffectRemoved => on_effect_removed => EffectRemovedData {
        effect_id: EffectId,
        target_id: CombatantId,
        source_id: Option<CombatantId>,
    },

    // Heal
    OnHeal => on_heal => HealData {
        healer_id: CombatantId,
        target_id: CombatantId,
        value: HP,
    },

    // Parry events (split structs)
    OnParrySucceded => on_parry_succeded => ParrySucceededData {
        defender_id: CombatantId,
        attacker_id: CombatantId,
    },

    OnParryFailed => on_parry_failed => ParryFailedData {
        defender_id: CombatantId,
        attacker_id: CombatantId,
    },

    // Spell
    OnSpellCasted => on_spell_casted => SpellCastedData {
        spell_id: SpellId,
        caster_id: CombatantId,
        target_id: CombatantId,
    },

    // Turn events (split structs)
    OnTurnStart => on_turn_start => TurnStartData {
        turn_number: Turn,
        combatant_id: CombatantId,
    },

    OnTurnEnd => on_turn_end => TurnEndData {
        turn_number: Turn,
        combatant_id: CombatantId,
    },
}
