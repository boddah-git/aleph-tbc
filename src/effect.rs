use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::combatant::CombatantID;

/// An effect is an Event Listener
pub struct Effect {
    pub id: EffectID,
    pub turns: Option<u32>, // Can have infinite turns (mainly caused by passives or items)
    pub stackable: bool,

    pub events: HashMap<EventTriggerType, Box<dyn Fn(EffectData) -> anyhow::Result<()> + Send + Sync>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EffectData {
    pub elapsed_turns: u32,
    pub caster: CombatantID,
    pub target: CombatantID,
    
    pub stacks: Option<u8>,
    
    pub extra_data: Option<serde_json::Value>
}

pub trait EffectTrait { // ? Maybe use something else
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
