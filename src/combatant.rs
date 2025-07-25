use std::{cmp::min, collections::HashMap};

use anyhow::anyhow;
use log::{info, trace};
use serde::{Deserialize, Serialize};

use crate::{
    effect::{EffectData, EffectID, EventTriggerType},
    registry::NATIVE_REGISTRY,
    spell::{DamageType, SpellID},
    stats::{CombatStats, EffectiveValue, HP, Poise, SP},
};

/// The basis of a Combat Character
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Combatant {
    pub id: CombatantID,

    pub current_hp: HP,
    pub current_sp: SP,
    pub current_poise: Poise,

    pub stats: CombatStats,
    pub spells: Vec<SpellID>,
    pub effects: HashMap<EffectID, EffectData>,
    pub effect_triggers: HashMap<EventTriggerType, Vec<EffectID>>,
    pub attributes: Option<Attributes>,
}

impl Combatant {
    /// Helper function for Damage calculation (self is the Attacker), note that this doesn't take into account the target's `defense`
    pub fn calculate_attack_damage(&self, data: &DamageData) -> f32 {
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
    pub fn apply_damage(&mut self, data: &DamageData) -> HP {
        trace!("Dealing damage to Combatant {}", self.id);

        let vs = match data.damage_type {
            None => 1.0,
            Some(dt) => self.stats.vs[dt as usize].calculate(),
        };

        let effective_damage = min(
            (vs * data.base_value).round() as HP, // base_value * vs
            self.current_hp,
        );

        self.current_hp -= effective_damage;

        info!("Damage dealt: {}", effective_damage);
        info!("Current health: {}", self.current_hp);
        effective_damage
    }

    /// Healing calculation (self is the Target), note that the Caster's `proficiency` has already been taken into account in `base_value`
    pub fn apply_heal(&mut self, base_value: &f32) -> HP {
        trace!("Healing Combatant {}", self.id);

        let effective_healing = min(
            (base_value * self.stats.vs[DamageType::Support as usize].calculate()).round() as HP,
            self.stats.max_hp.calculate() - self.current_hp,
        );

        self.current_hp += effective_healing;

        info!("Healing dealt: {}", effective_healing);
        info!("Current health: {}", self.current_hp);
        effective_healing
    }

    /// Adds (or stacks) an effect. Registers any triggers into `effect_triggers`.
    pub fn add_effect(&mut self, effect_id: &EffectID, mut data: EffectData) -> anyhow::Result<()> {
        trace!("Adding Effect {} to Combatant {}", effect_id, self.id);

        trace!("Checking the effect's stackability and existance");
        let stackable = data.stacks.is_some();

        info!(
            "Effect is{}stackable",
            if stackable { " " } else { " not " }
        );

        if let Some(existing) = self.effects.get_mut(effect_id) {
            // ! THIS IS INTENTIONAL: IF ANOTHER CASTER CASTS A PREVIOUSLY ADDED EFFECT, IT WILL ADD A STACK REGARDLESS OF WHO THE CASTER IS
            info!("The combatant {} already has this effect", self.id);

            if stackable {
                if let Some(mut stacks) = existing.stacks {
                    stacks += 1;
                }
            }
            return Ok(());
        }

        info!("The effect is not present, adding the effect...");
        if stackable && data.stacks.is_none() {
            trace!("Initializing stacks...");
            data.stacks = Some(1);
        }

        if self.register_events(effect_id).is_ok() {
            trace!("Adding effect to combatant...");
            self.effects.insert(effect_id.clone(), data);
            return Ok(());
        }

        Err(anyhow!("Could not add effect {}", effect_id))
    }

    fn register_events(&mut self, effect_id: &EffectID) -> anyhow::Result<()> {
        trace!("Registering triggers...");
        if let Some(event_vec) = NATIVE_REGISTRY.get_effect_events(effect_id).ok() {
            for event in event_vec {
                if let Some(vec) = self.effect_triggers.get_mut(&event) {
                    vec.push(effect_id.clone()); // If the combatant was already triggered by that event...
                } else {
                    let vec = vec![effect_id.clone()]; // If not, I need to create the vector
                    self.effect_triggers.insert(event, vec);
                }
            }
            return Ok(());
        }
        Err(anyhow!(
            "Could not register events for effect {}",
            effect_id
        ))
    }

    /// Removes an effect entirely, and also prunes its triggers from `effect_triggers`.
    pub fn remove_effect(&mut self, effect_id: &EffectID) {
        // TODO Add OnRemoveTrigger
        // 1. Remove any entries in `effect_triggers` whose value equals `effect_id`
        self.remove_effect_from_events(effect_id);

        // 2. Remove from `effects` map
        self.effects.remove(effect_id);
    }

    // TODO Tracing
    fn remove_effect_from_events(&mut self, effect_id: &EffectID) {
        if let Some(event_vec) = NATIVE_REGISTRY.get_effect_events(effect_id).ok() {
            for event in event_vec {
                if let Some(vec) = self.effect_triggers.get_mut(&event) {
                    vec.retain(|e| !e.eq(effect_id));
                    if vec.is_empty() {
                        self.effect_triggers.remove(&event);
                    }
                }
            }
        }
    }

    pub fn get_effects_for_trigger(&self, trigger: &EventTriggerType) -> Option<Vec<EffectID>> {
        self.effect_triggers.get(trigger).cloned()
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

#[derive(Copy, Clone, Debug)]
pub struct DamageData {
    pub damage_type: Option<DamageType>,
    pub base_value: f32,
}
