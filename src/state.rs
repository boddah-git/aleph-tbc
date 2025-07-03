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
    pub fn add_combatant(
        &mut self,
        combatant: Combatant,
        combatant_type: CombatantType,
    ) -> anyhow::Result<(), Error> {
        let id = combatant.id;
        let vec = match combatant_type {
            CombatantType::ALLY => &mut self.allies,
            CombatantType::ENEMY => &mut self.enemies,
        };

        trace!("Verifying if Combatant {} is already in battle", id,);
        if self.combatants.contains_key(&id) && vec.contains(&id) {
            return Err(anyhow!("Combatant is already in battle"));
        }

        trace!("Adding Combatant {} into battle", id);
        self.combatants.insert(id, combatant);
        vec.push(id);

        Ok(())
    }

    pub fn trigger_event(&mut self, event: EventTriggerType) -> anyhow::Result<(), Error> {
        for combatant in self.combatants.values() {
            if let Some(effects) = combatant.effect_triggers.get(&event) {
                for effect_id in effects {
                    get_registry().handle_event_for_effect(effect_id.to_string(), event.clone())?;
                }
            } else {
                trace!("No trigger found for combatant {}", combatant.id);
            }
        }

        Ok(())
    }

    pub fn next_turn(&mut self) -> anyhow::Result<(u32, CombatantID)> {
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
