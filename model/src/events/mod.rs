use crate::{
    combatant::CombatantId,
    define_events,
    effect::EffectId,
    events::builder::EventListBuilder,
    spell::SpellId,
    turn::Turn,
    vitals::{VitalId, VitalValue},
};

pub mod builder;
pub mod macros;

define_events! {
    // =========================
    // Battle
    // =========================

    OnBattleStart => on_battle_start => BattleStartData => global {
        combatants: Vec<CombatantId>,
    },

    OnBattleEnded => on_battle_ended => BattleEndedData => global {
        dead_combatants: Vec<CombatantId>
    },

    // =========================
    // Combatants
    // =========================

    OnCombatantJoined => on_combatant_joined => CombatantJoinedData => target(combatant_id) {
        combatant_id: CombatantId
    },

    OnCombatantLeft => on_combatant_left => CombatantLeftData => target(combatant_id) {
        combatant_id: CombatantId
    },

    // =========================
    // Main Vital
    // =========================

    OnDamageDealt => on_damage_dealt => DamageDealtData => target(caster_id) {
        caster_id: CombatantId,
        target_id: CombatantId,
        value: VitalValue,
    },

    OnDamageReceived => on_damage_received => DamageReceivedData => target(target_id) {
        caster_id: CombatantId,
        target_id: CombatantId,
        value: VitalValue,
    },

    OnKill => on_kill => KillData => target(killer_id) {
        killer_id: CombatantId,
        victim_id: CombatantId
    },

    OnDeath => on_death => DeathData => target(victim_id) {
        killer_id: Option<CombatantId>,
        victim_id: CombatantId,
    },

    OnRevived => on_revived => RevivedData => target(combatant_id) {
        combatant_id: CombatantId,
        reviver_id: Option<CombatantId>
    },

    // =========================
    // Secondary Vitals
    // =========================

    OnVitalConsumed => on_vital_consumed => VitalConsumedData => target(combatant_id) {
        combatant_id: CombatantId,
        vital: VitalId,
        amount_consumed: VitalValue
    },

    OnVitalRecovered => on_vital_recovered => VitalRecoveredData => target(combatant_id) {
        combatant_id: CombatantId,
        vital: VitalId,
        amount_restored: VitalValue
    },

    OnVitalDepleted => on_vital_depleted => VitalDepletedData => target(combatant_id) {
        combatant_id: CombatantId,
        vital: VitalId
    },

    // =========================
    // Effects
    // =========================

    OnEffectAdded => on_effect_added => EffectAddedData => target(target_id) {
        effect_id: EffectId,
        target_id: CombatantId,
        source_id: Option<CombatantId>,
    },

    OnEffectRemoved => on_effect_removed => EffectRemovedData => target(target_id) {
        effect_id: EffectId,
        target_id: CombatantId,
        source_id: Option<CombatantId>,
    },

    // =========================
    // Spells
    // =========================

    OnSpellCasted => on_spell_casted => SpellCastedData => target(caster_id) {
        spell_id: SpellId,
        caster_id: CombatantId,
        target_id: CombatantId,
    },

    // =========================
    // Turns
    // =========================

    OnTurnStart => on_turn_start => TurnStartData => target(combatant_id) {
        turn_number: Turn,
        combatant_id: CombatantId,
    },

    OnTurnEnd => on_turn_end => TurnEndData => target(combatant_id) {
        turn_number: Turn,
        combatant_id: CombatantId,
    },

    // =========================
    // Rounds
    // =========================

    OnRoundStart => on_round_start => RoundStartData => global {
    },

    OnRoundEnd => on_round_end => RoundEndData => global {
    }
}
