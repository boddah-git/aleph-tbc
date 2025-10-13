use anyhow::{Result, anyhow};
use log::{info, trace};
use model::{
    combatant::Combatant,
    enums::event_type::EventTriggerType,
    event_data::EventTriggerData,
    identifiers::{CombatantId, Turn},
};
use std::collections::HashMap;

/// Application service managing battle state and flow
pub struct BattleState {
    pub combatants: HashMap<CombatantId, Combatant>,
    pub allies: Vec<CombatantId>,
    pub enemies: Vec<CombatantId>,

    pub turn: Turn,
    pub turn_idx: Turn,
    pub turn_order: Vec<CombatantId>,
}

impl BattleState {
    /// Creates a new battle state with empty combatant lists
    pub fn new() -> Self {
        Self {
            combatants: HashMap::new(),
            allies: Vec::new(),
            enemies: Vec::new(),
            turn: 1,
            turn_idx: 0,
            turn_order: Vec::new(),
        }
    }

    pub fn with_combatants<I>(ally_group: I, enemy_group: I) -> Self
    where
        I: IntoIterator<Item = Combatant>,
    {
        let mut combatants = HashMap::new();
        let mut allies = Vec::new();
        let mut enemies = Vec::new();
        let mut turn_order = Vec::new();

        for combatant in ally_group {
            let id = combatant.id;
            combatants.insert(id, combatant);
            allies.push(id);
            turn_order.push(id);
        }

        for combatant in enemy_group {
            let id = combatant.id;
            combatants.insert(id, combatant);
            enemies.push(id);
            turn_order.push(id);
        }

        turn_order.sort();
        turn_order.reverse();

        Self {
            combatants: combatants,
            allies: allies,
            enemies: enemies,
            turn: 1,
            turn_idx: 0,
            turn_order: turn_order,
        }
    }

    /// Adds a combatant to the battle and assigns them to a team
    pub fn add_combatant(
        &mut self,
        combatant: Combatant,
        combatant_type: CombatantType,
    ) -> Result<()> {
        let id = combatant.id;

        trace!("Verifying if Combatant {} is already in battle", id);
        if self.combatants.contains_key(&id) {
            return Err(anyhow!("Combatant {} is already in battle", id));
        }

        trace!("Adding Combatant {} to battle", id);

        // Add to global combatant list
        self.combatants.insert(id, combatant);

        // Add to appropriate team
        match combatant_type {
            CombatantType::Ally => {
                self.allies.push(id);
                info!("Added combatant {} to ally team", id);
            }
            CombatantType::Enemy => {
                self.enemies.push(id);
                info!("Added combatant {} to enemy team", id);
            }
        }

        self.turn_order.push(id);
        self.turn_order.sort();
        self.turn_order.reverse();

        Ok(())
    }

    /// Removes a combatant from battle (used for death, fleeing, etc.)
    pub fn remove_combatant(&mut self, combatant_id: &CombatantId) -> Result<Combatant> {
        trace!("Removing combatant {} from battle", combatant_id);

        // Remove from combatants map
        let combatant = self
            .combatants
            .remove(combatant_id)
            .ok_or_else(|| anyhow!("Combatant {} not found in battle", combatant_id))?;

        // Remove from team lists
        self.allies.retain(|id| id != combatant_id);
        self.enemies.retain(|id| id != combatant_id);

        // Remove from turn order
        self.turn_order.retain(|id| id != combatant_id);

        info!(
            "Successfully removed combatant {} from battle",
            combatant_id
        );
        Ok(combatant)
    }

    /// Gets a reference to a combatant
    pub fn get_combatant(&self, id: &CombatantId) -> Option<&Combatant> {
        self.combatants.get(id)
    }

    /// Gets a mutable reference to a combatant
    pub fn get_combatant_mut(&mut self, id: &CombatantId) -> Option<&mut Combatant> {
        self.combatants.get_mut(id)
    }

    /// Advances to the next turn and returns the current turn and active combatant
    pub fn next_turn(&mut self) -> Result<(Turn, CombatantId)> {
        if self.turn_order.is_empty() {
            return Err(anyhow!("No combatants in turn order"));
        }

        let size = self.turn_order.len() as Turn;
        self.turn_idx = (self.turn_idx + 1) % size;

        // If we've cycled through all combatants, increment the overall turn
        if self.turn_idx == 0 {
            self.turn += 1;
            info!("Turn completed, beginning turn {}", self.turn);
        }

        let current_combatant = self.turn_order[self.turn_idx as usize];

        info!(
            "Turn {}, Combatant {} is now active",
            self.turn, current_combatant
        );
        Ok((self.turn, current_combatant))
    }

    /// Gets the currently active combatant ID
    pub fn current_combatant(&self) -> Result<CombatantId> {
        if self.turn_order.is_empty() {
            return Err(anyhow!("No combatants in turn order"));
        }

        Ok(self.turn_order[self.turn_idx as usize])
    }

    /// Checks if the battle is over (one side has no living combatants)
    pub fn is_battle_over(&self) -> bool {
        let allies_alive = self
            .allies
            .iter()
            .any(|id| self.combatants.get(id).map_or(false, |c| c.is_alive()));

        let enemies_alive = self
            .enemies
            .iter()
            .any(|id| self.combatants.get(id).map_or(false, |c| c.is_alive()));

        !allies_alive || !enemies_alive
    }

    /// Gets the winner of the battle (if any)
    pub fn get_winner(&self) -> Option<CombatantType> {
        if !self.is_battle_over() {
            return None;
        }

        let allies_alive = self
            .allies
            .iter()
            .any(|id| self.combatants.get(id).map_or(false, |c| c.is_alive()));

        if allies_alive {
            Some(CombatantType::Ally)
        } else {
            Some(CombatantType::Enemy)
        }
    }

    /// Triggers an event for all combatants and processes their effects
    pub fn trigger_event(
        &mut self,
        event: &EventTriggerType,
        event_data: &EventTriggerData,
    ) -> Result<()> {
        let _ = event_data;
        trace!("Triggering event {:?}", event);

        // Collect all effect IDs that should trigger for this event
        let mut effects_to_trigger = Vec::new();

        for combatant in self.combatants.values() {
            if let Some(effect_ids) = combatant.get_effects_for_trigger(event) {
                for effect_id in effect_ids {
                    effects_to_trigger.push((combatant.id, effect_id));
                }
            }
        }

        // Execute effect triggers
        for (combatant_id, effect_id) in effects_to_trigger {
            trace!(
                "Executing effect {} for combatant {}",
                effect_id, combatant_id
            );
            // TODO: Execute effect through registry
            // This would involve looking up the effect in the registry and calling its handler
        }

        info!("Successfully triggered event {:?}", event);
        Ok(())
    }
}

/// Represents which team a combatant belongs to
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CombatantType {
    Ally,
    Enemy,
}
