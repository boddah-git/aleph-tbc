use std::{cmp::min, collections::HashMap};

use log::{info, trace};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::{
    effect::{Effect, EffectID, EventTriggerType},
    spell::{DamageType, SpellID},
    stats::{CombatStats, EffectiveValue},
};

/// The basis of a Combat Character
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Combatant {
    pub id: CombatantID,

    pub current_hp: i32,
    pub current_sp: i32,
    pub current_poise: i32,

    pub stats: CombatStats,
    pub spells: Vec<SpellID>,
    pub effects: HashMap<EffectID, Effect>,
    pub effect_triggers: HashMap<EventTriggerType, Vec<EffectID>>,
    pub attributes: Option<Attributes>,
}

impl Combatant {
    /// Helper function for Damage calculation (self is the Attacker), note that this doesn't take into account the target's `defense`
    pub fn calculate_attack_damage(&mut self, data: DamageData) -> f32 {
        trace!("Entering damage calculation for Combatant {}", self.id);

        let proficiency = match data.damage_type {
            None => 1.0,
            Some(dt) => self.stats.proficiency[dt as usize].calculate(),
        };

        info!(
            "Total damage: {} * {} = {}",
            data.base_value,
            proficiency,
            data.base_value * proficiency
        );
        data.base_value * proficiency
    }

    /// Damage calculation (self is the Target), note that the Caster's `proficiency` has already been taken into account in `base_value`
    pub fn apply_damage(&mut self, data: DamageData) -> i32 {
        trace!("Dealing damage to Combatant {}", self.id);

        let vs = match data.damage_type {
            None => 1.0,
            Some(dt) => self.stats.vs[dt as usize].calculate(),
        };

        let effective_damage = min(
            (vs * data.base_value).round() as i32, // base_value * vs
            self.current_hp,
        );

        self.current_hp -= effective_damage;

        info!("Damage dealt: {}", effective_damage);
        info!("Current health: {}", self.current_hp);
        effective_damage
    }

    /// Healing calculation (self is the Target), note that the Caster's `proficiency` has already been taken into account in `base_value`
    pub fn apply_heal(&mut self, base_value: f32) -> i32 {
        trace!("Healing Combatant {}", self.id);

        let effective_healing = min(
            (base_value * self.stats.vs[DamageType::Support as usize].calculate()).round() as i32,
            self.stats.max_hp.calculate() - self.current_hp,
        );

        self.current_hp += effective_healing;

        info!("Healing dealt: {}", effective_healing);
        info!("Current health: {}", self.current_hp);
        effective_healing
    }

    /// Adds (or stacks) an effect. Registers any triggers into `effect_triggers`.
    pub fn add_effect(&mut self, effect_id: EffectID, mut data: Value) {
        trace!("Adding Effect {} to Combatant {}", effect_id, self.id);

        trace!("Checking the effect's stackability and existance");
        let stackable = data
            .get("stackable")
            .and_then(Value::as_bool)
            .unwrap_or(false);

        let stack_count = data.get("stacks").and_then(Value::as_u64).unwrap_or(1) as u32;
        info!(
            "Effect is{}stackable",
            if stackable { " " } else { " not " }
        );

        if let Some(existing) = self.effects.get_mut(&effect_id) {
            info!("The combatant {} already has this effect", self.id);

            if stackable {
                let prev = existing
                    .data
                    .get("stacks")
                    .and_then(Value::as_u64)
                    .unwrap_or(1);
                existing.data["stacks"] = Value::from(prev + 1);
                info!(
                    "Current stacks of Effect {} on Combatant {}: {}",
                    effect_id,
                    self.id,
                    prev + 1
                );
            }
            return;
        }

        info!("The effect is not present, adding...");
        if stackable {
            trace!("Initializing stacks...");
            data["stacks"] = Value::from(stack_count);
        }

        trace!("Registering triggers...");
        let mut triggers = Vec::<EventTriggerType>::new();

        if let Some(triggers_arr) = data.get("triggers").and_then(Value::as_array) {
            for t in triggers_arr.iter().filter_map(Value::as_str) {
                // Parse the string into TriggerType, expecting values like "OnParrySuccess", "OnTurnStart", etc.
                if let Ok(trigger_type) =
                    serde_json::from_str::<EventTriggerType>(&format!("\"{}\"", t))
                {
                    triggers.push(trigger_type.clone());

                    if let Some(vec) = self.effect_triggers.get_mut(&trigger_type) {
                        vec.push(effect_id.clone());
                    } else {
                        let mut vec = Vec::<EffectID>::new();
                        vec.push(effect_id.clone());

                        self.effect_triggers.insert(trigger_type, vec);
                    }
                }
            }
        }

        trace!("Adding effect to combatant...");
        let effect = Effect {
            id: effect_id.clone(),
            remaining_turns: data.get("turns").and_then(Value::as_u64).map(|v| v as u32),
            events: Some(triggers),
            data,
        };
        self.effects.insert(effect_id, effect);
    }

    /// Removes an effect entirely, and also prunes its triggers from `effect_triggers`.
    pub fn remove_effect(&mut self, effect_id: EffectID) {
        // TODO Add OnRemoveTrigger
        // 1. Remove any entries in `effect_triggers` whose value equals `effect_id`
        if let Some(triggers) = &self.effects.get(&effect_id).unwrap().events {
            for trigger in triggers {
                self.effect_triggers
                    .get_mut(&trigger)
                    .unwrap()
                    .retain(|eid| *eid != effect_id)
            }
        }

        // 2. Remove from `effects` map
        self.effects.remove(&effect_id);
    }

    pub fn get_effects_for_trigger(&self, trigger: EventTriggerType) -> Option<Vec<EffectID>> {
        self.effect_triggers.get(&trigger).cloned()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum AttributeType {
    Vitality = 0,
    Mind,
    Agility,
    Luck,
    Endurance,
    Power,
    Hex,
}

pub const ATTRIBUTE_TYPE_COUNT: usize = 7;
pub type CombatantID = u32;
pub type Attributes = [EffectiveValue<i32>; ATTRIBUTE_TYPE_COUNT];

pub struct DamageData {
    pub damage_type: Option<DamageType>,
    pub base_value: f32,
}
