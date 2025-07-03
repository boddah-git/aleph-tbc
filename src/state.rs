use std::collections::HashMap;

use anyhow::{Error, Ok, anyhow};
use log::{info, trace};

use crate::{
    combatant::{Combatant, CombatantID},
    effect::EventTriggerType,
    registry::get_registry,
};

pub struct BattleState {
    pub combatants: HashMap<CombatantID, Combatant>,
    pub allies: Vec<CombatantID>,
    pub enemies: Vec<CombatantID>,

    pub turn: u32,
    pub turn_idx: u32,
    pub turn_order: Vec<CombatantID>,
}

impl BattleState {
    /// Add a combatant to the battle state, used for Summons, new Encounters, etc.
    ///
    /// # Errors
    ///
    /// This function will return an error if the combatant ID is already present in the field.
    pub fn add_combatant(
        &mut self,
        combatant: Combatant,
        combatant_type: CombatantType,
    ) -> anyhow::Result<(), Error> {
        let id = combatant.id;

        trace!("Verifying if Combatant {} is already in battle", id);
        if self.combatants.contains_key(&id) {
            return Err(anyhow!("Combatant is already in battle"));
        }

        trace!("Adding Combatant {} into battle", id);
        self.combatants.insert(id, combatant); // Adding to global combatant list
        match combatant_type {
            CombatantType::ALLY => self.allies.push(id), // Adding to respective team
            CombatantType::ENEMY => self.allies.push(id),
        }

        Ok(())
    }

    /// Call all effects from all combatants triggered by a certain event.
    ///
    /// # Errors
    ///
    /// This function will return an error if an effect ID that should be triggered in any combatant doesn't exist.
    pub fn trigger_event(&mut self, event: EventTriggerType) -> anyhow::Result<(), Error> {
        for combatant in self.combatants.values() {
            if let Some(effects) = combatant.effect_triggers.get(&event) {
                trace!("Trigger found for combatant {}", combatant.id);
                for effect_id in effects {
                    get_registry().handle_event_for_effect(effect_id.to_string(), event.clone())?; // ? May be incorrect
                }
            } else {
                trace!("No trigger found for combatant {}", combatant.id);
            }
        }

        Ok(())
    }

    /// Proceeds to the next turn. Returns the overall turn and the waiting combatant's ID.
    ///
    /// # Errors
    ///
    /// This function will return an error if somehow the next combatant doesn't have an ID.
    pub fn next_turn(&mut self) -> anyhow::Result<(u32, CombatantID)> {
        // ? Maybe have absolute and mutable turn queues for temporal turns that are cleaned up every overall turn completion

        let size = self.turn_order.len() as u32;
        self.turn_idx = (self.turn_idx + 1) % size;

        if self.turn_idx == 0 {
            info!("Turn completed, beginning turn {}", self.turn);
            self.turn += 1;
        }

        if let Some(current_combatant) = self.turn_order.get(self.turn_idx as usize) {
            Ok((self.turn, current_combatant.clone()))
        } else {
            return Err(anyhow!("No combatant id in index {}", self.turn_idx));
        }
    }
}

pub enum CombatantType {
    ALLY,
    ENEMY,
}
