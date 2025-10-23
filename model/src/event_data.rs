use serde::{Deserialize, Serialize};

use crate::events::{
    on_battle_start::OnBattleStartData, on_damage_dealt::OnDamageDealtData, on_death::OnDeathData,
    on_effect::OnEffectData, on_heal::OnHealData, on_parry::OnParryData,
    on_spell_casted::OnSpellCastedData, on_turn_end::OnTurnEndData, on_turn_start::OnTurnStartData,
};

/// Union type containing data for all possible events
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum EventTriggerData {
    OnBattleStart(OnBattleStartData),
    OnTurnStart(OnTurnStartData),
    OnTurnEnd(OnTurnEndData),
    OnSpellCasted(OnSpellCastedData),
    OnDamageDealt(OnDamageDealtData),
    OnParry(OnParryData),
    OnDeath(OnDeathData),
    OnHeal(OnHealData),
    OnEffect(OnEffectData),
}
