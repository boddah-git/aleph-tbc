use std::{cell::RefCell, rc::Rc};

use anyhow::{Ok, Result};

use crate::{
    combatant::{Combatant, CombatantID},
    game_state::{GameState, Team},
    spell::{DamageType, EffectID},
};

pub struct HostApi {
    pub game_state: Rc<RefCell<GameState>>,
    pub logs: Vec<String>,
}

impl HostApi {
    pub fn new(game_state: Rc<RefCell<GameState>>) -> Self {
        Self {
            game_state,
            logs: Vec::new(),
        }
    }

    pub fn next_turn(&mut self) {
        self.game_state.borrow_mut().next_turn();
    }

    pub fn current_actor(&self) -> Result<CombatantID> {
        Ok(self.game_state.borrow().current_actor())
    }

    pub fn add_combatant(&mut self, combatant: Combatant, team: Team) -> Result<()> {
        self.game_state.borrow_mut().add_combatant(combatant, team)
    }

    pub fn switch_team(&mut self, id: CombatantID, new_team: Team) -> Result<()> {
        self.game_state.borrow_mut().switch_team(id, new_team)
    }

    pub fn combatant_exists(&self, id: CombatantID) -> bool {
        self.game_state.borrow().combatants.contains_key(&id)
    }

    pub fn get_combatant(&self, id: CombatantID) -> Result<Combatant> {
        Ok(self.game_state.borrow().get_combatant(id)?.clone())
    }

    pub fn deal_damage(
        &mut self,
        target_id: CombatantID,
        amount: f32,
        damage_type: DamageType,
    ) -> Result<i32> {
        self.game_state
            .borrow_mut()
            .apply_damage(target_id, amount, damage_type)
    }

    pub fn heal(&mut self, target_id: CombatantID, amount: f32) -> Result<i32> {
        self.game_state.borrow_mut().apply_heal(target_id, amount)
    }

    pub fn add_effect(
        &mut self,
        target_id: CombatantID,
        effect_id: EffectID,
        data: serde_json::Value,
    ) -> Result<()> {
        self.game_state
            .borrow_mut()
            .add_effect(target_id, effect_id, data)
    }

    pub fn remove_effect(&mut self, target_id: CombatantID, effect_id: EffectID) -> Result<()> {
        self.game_state
            .borrow_mut()
            .remove_effect(target_id, effect_id)
    }

    pub fn get_allies_of(&self, id: CombatantID) -> Result<Vec<CombatantID>> {
        self.game_state.borrow().get_allies_of(id)
    }

    pub fn get_enemies_of(&self, id: CombatantID) -> Result<Vec<CombatantID>> {
        self.game_state.borrow().get_enemies_of(id)
    }

    pub fn is_dead(&self, id: CombatantID) -> Result<bool> {
        self.game_state.borrow().is_dead(id)
    }

    pub fn log(&mut self, msg: &str) {
        println!("[WASM LOG]: {}", msg);
        self.logs.push(msg.to_string());
    }

    pub fn clear_logs(&mut self) {
        self.logs.clear();
    }

    pub fn get_logs(&self) -> &[String] {
        &self.logs
    }
}
