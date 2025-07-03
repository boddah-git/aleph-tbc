use serde::{Deserialize, Serialize};

/// An effect is an Event Listener
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Effect {
    pub id: EffectID,
    pub remaining_turns: Option<u32>, // Can have infinite turns (mainly caused by passives or items)
    pub events: Option<Vec<EventTriggerType>>, // List of triggers listened by the Effect
    pub data: serde_json::Value,      // ? Maybe unnecessary/not correct
}

pub trait EffectTrait {
    fn id(&self) -> &EffectID;
    fn get_events(&self) -> &Option<Vec<EventTriggerType>>;
    fn handle_event(&self, event: EventTriggerType);
}

pub type EffectID = String; // ? Maybe use int

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum EventTriggerType {
    OnBattleStart,
    OnTurnStart,
    OnTurnEnd,
    OnAttack,
    OnDealDamage,
    OnReceiveDamage,
    OnParrySucceeded,
    OnParryFailed,
    OnKill,
    OnDeath,
    OnHeal,
    OnEffectAdded,
    OnEffectRemoved,
}
