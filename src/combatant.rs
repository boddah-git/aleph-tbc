use std::{cmp::min, collections::HashMap};

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::{
    game_state::TriggerType,
    spell::{DamageType, Effect, EffectID, ScalingFactor, SpellID},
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
    pub effect_triggers: HashMap<TriggerType, Vec<EffectID>>,
    pub attributes: Option<Attributes>,
}

impl Combatant {
    /// Helper function for Damage calculation (self is the Attacker), note that this doesn't take into account the target's `defense`
    /// TODO Take into account Scaling
    pub fn calculate_attack_damage(
        &mut self,
        damage_type: Option<DamageType>,
        scaling: Vec<ScalingFactor>,
        base_value: f32,
    ) -> f32 {
        let _ = scaling;
        let proficiency = match damage_type {
            None => 0.0,
            Some(dt) => self.stats.proficiency[dt as usize].calculate(),
        };

        base_value * proficiency
    }

    /// Damage calculation (self is the Target), note that the Caster's `proficiency` has already been taken into account in `base_value`
    pub fn apply_damage(&mut self, damage_type: DamageType, base_value: f32) -> i32 {
        let effective_damage = min(
            (self.stats.vs[damage_type as usize].calculate() * base_value).round() as i32, // base_value * vs
            self.current_hp,
        );

        self.current_hp -= effective_damage;

        effective_damage
    }

    /// Healing calculation (self is the Target), note that the Caster's `proficiency` has already been taken into account in `base_value`
    pub fn apply_heal(&mut self, base_value: f32) -> i32 {
        let effective_healing = min(
            (base_value * self.stats.vs[DamageType::Support as usize].calculate()).round() as i32,
            self.stats.max_hp.calculate() - self.current_hp,
        );

        self.current_hp += effective_healing;

        effective_healing
    }

    /// Adds (or stacks) an effect. Registers any triggers into `effect_triggers`.
    pub fn add_effect(&mut self, effect_id: EffectID, mut data: Value) {
        // 1. Check if it already exists (stacking)
        let stackable = data
            .get("stackable")
            .and_then(Value::as_bool)
            .unwrap_or(false);
        let stack_count = data.get("stacks").and_then(Value::as_u64).unwrap_or(1) as u32;

        if let Some(existing) = self.effects.get_mut(&effect_id) {
            // Already present → only modify if stackable
            if stackable {
                let prev = existing
                    .data
                    .get("stacks")
                    .and_then(Value::as_u64)
                    .unwrap_or(1);
                existing.data["stacks"] = Value::from(prev + 1);
            }
            return;
        }

        // 2. First-time insertion: initialize `stacks` if needed
        if stackable {
            data["stacks"] = Value::from(stack_count);
        }

        // 3. Register each trigger listed in the effect's JSON
        let mut triggers = Vec::<TriggerType>::new();

        if let Some(triggers_arr) = data.get("triggers").and_then(Value::as_array) {
            for t in triggers_arr.iter().filter_map(Value::as_str) {
                // Parse the string into TriggerType, expecting values like "OnParrySuccess", "OnTurnStart", etc.
                if let Ok(trigger_type) = serde_json::from_str::<TriggerType>(&format!("\"{}\"", t))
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

        // 4. Build and insert the new Effect struct into the HashMap
        let effect = Effect {
            id: effect_id.clone(),
            remaining_turns: data.get("turns").and_then(Value::as_u64).map(|v| v as u32),
            triggers: Some(triggers),
            data,
        };
        self.effects.insert(effect_id, effect);
    }

    /// Removes an effect entirely, and also prunes its triggers from `effect_triggers`.
    pub fn remove_effect(&mut self, effect_id: EffectID) {
        // 1. Remove any entries in `effect_triggers` whose value equals `effect_id`
        if let Some(triggers) = &self.effects.get(&effect_id).unwrap().triggers {
            for trigger in triggers {
                self.effect_triggers.get_mut(&trigger).unwrap().retain(|eid| *eid != effect_id)
            }
        }

        // 2. Remove from `effects` map
        self.effects.remove(&effect_id);
    }

    pub fn get_effects_for_trigger(&self, trigger: TriggerType) -> Option<Vec<EffectID>> {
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
