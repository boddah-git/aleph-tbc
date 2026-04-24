use std::collections::{HashMap, HashSet};

use serde::{Deserialize, Serialize};

use crate::{
    combatant::CombatantId,
    effect::{
        effect::EffectId,
        instance::{EffectInstance, EffectInstanceId},
    },
    events::EventType,
};

pub mod getters;
pub mod query;

#[cfg(feature = "mutable")]
pub mod setters;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EffectBank {
    instances: HashMap<EffectInstanceId, EffectInstance>,

    events: HashMap<EventType, HashSet<EffectInstanceId>>,

    by_effect: HashMap<EffectId, HashSet<EffectInstanceId>>,
    by_source: HashMap<CombatantId, HashSet<EffectInstanceId>>,

    next_instance_id: EffectInstanceId,
}

impl EffectBank {
    pub fn new() -> Self {
        Self {
            instances: HashMap::new(),
            events: HashMap::new(),
            by_effect: HashMap::new(),
            by_source: HashMap::new(),
            next_instance_id: 0,
        }
    }
}
