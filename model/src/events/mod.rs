use crate::{
    combatant::CombatantId,
    define_events,
    effect::EffectId,
    events::builder::EventListBuilder,
    spell::SpellId,
    turn::Turn,
    vitals::{VitalId, VitalValue},
};

use strum::EnumDiscriminants;

pub mod builder;
pub mod macros;

define_events! {
    OnBattleStart => on_battle_start => BattleStartData {
        combatants: Vec<CombatantId>,
    },

    OnBattleEnded => on_battle_ended => BattleEndedData {
        // winner
        dead_combatants: Vec<CombatantId>
    },

    OnCombatantJoined => on_combatant_joined => CombatantJoinedData {
        combatant_id: CombatantId
    },

    OnCombatantLeft => on_combatant_left => CombatantLeftData {
        combatant_id: CombatantId
    },

    // Main Vital
    OnDamageDealt => on_damage_dealt => DamageDealtData {
        caster_id: CombatantId,
        target_id: CombatantId,
        value: VitalValue,
    },

    OnDamageReceived => on_damage_received => DamageReceivedData {
        caster_id: CombatantId,
        target_id: CombatantId,
        value: VitalValue,
    },

    OnKill => on_kill => KillData {
        killer_id: CombatantId,
        victim_id: CombatantId
    },

    OnDeath => on_death => DeathData {
        killer_id: Option<CombatantId>,
        victim_id: CombatantId,
    },

    OnRevived => on_revived => RevivedData {
        combatant_id: CombatantId,
        reviver_id: Option<CombatantId>
    },

    // Secondary Vitals
    OnVitalConsumed => on_vital_consumed => VitalConsumedData {
        combatant_id: CombatantId,
        vital: VitalId,
        amount_consumed: VitalValue
    },

    OnVitalRecovered => on_vital_recovered => VitalRecoveredData {
        combatant_id: CombatantId,
        vital: VitalId,
        amount_restored: VitalValue
    },

    OnVitalDepleted => on_vital_depleted => VitalDepletedData {
        combatant_id: CombatantId,
        vital: VitalId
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

    OnRoundStart => on_round_start => RoundStartData {

    },

    OnRoundEnd => on_round_end => RoundEndData {

    }
}
