use std::
    collections::HashMap
;

use anyhow::{Ok, Result, anyhow};
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::{
    combatant::{Combatant, CombatantID},
    spell::{DamageType, EffectID},
    wasm_runner::WasmRunner,
};

pub struct GameState {
    pub combatants: HashMap<CombatantID, Combatant>,
    pub ally_ids: Vec<CombatantID>,
    pub enemy_ids: Vec<CombatantID>,
    pub turn_order: Vec<CombatantID>,
    pub current_turn_idx: usize,
    // pub wasm_runner: WasmRunner,
}

impl GameState {
    pub fn new(allies: Vec<Combatant>, enemies: Vec<Combatant>, _wasm_runner: WasmRunner) -> Self {
        let mut combatants = HashMap::new();
        let mut ally_ids = Vec::new();
        let mut enemy_ids = Vec::new();

        for c in allies {
            ally_ids.push(c.id);
            combatants.insert(c.id, c);
        }

        for c in enemies {
            enemy_ids.push(c.id);
            combatants.insert(c.id, c);
        }

        let mut turn_order: Vec<CombatantID> = combatants.values().map(|c| c.id).collect();

        turn_order.sort_by(|a, b| {
            let a_speed = combatants.get(a).unwrap().stats.cast_speed.calculate();
            let b_speed = combatants.get(b).unwrap().stats.cast_speed.calculate();
            b_speed
                .partial_cmp(&a_speed)
                .unwrap_or(std::cmp::Ordering::Equal)
        });

        GameState {
            combatants,
            ally_ids,
            enemy_ids,
            turn_order,
            current_turn_idx: 0,
            // wasm_runner,
        }
    }

    pub fn next_turn(&mut self) {
        self.current_turn_idx = (self.current_turn_idx + 1) % self.turn_order.len();
    }

    pub fn current_actor(&self) -> CombatantID {
        self.turn_order[self.current_turn_idx]
    }

    pub fn sort_turn_order(&mut self) {
        self.turn_order.sort_by(|a, b| {
            let a_speed = self.combatants.get(a).unwrap().stats.cast_speed.calculate();
            let b_speed = self.combatants.get(b).unwrap().stats.cast_speed.calculate();
            b_speed
                .partial_cmp(&a_speed)
                .unwrap_or(std::cmp::Ordering::Equal)
        });
    }

    pub fn add_combatant(&mut self, combatant: Combatant, team: Team) -> Result<()> {
        let id = combatant.id;
        if self.combatants.contains_key(&id) {
            return Err(anyhow!(
                "Combatant is already fighting, if you want them to switch teams, use switch_team()"
            ));
        }

        match team {
            Team::Ally => self.ally_ids.push(id),
            Team::Enemy => self.enemy_ids.push(id),
        }

        self.combatants.insert(id, combatant);
        self.turn_order.push(id);
        self.sort_turn_order();
        Ok(())
    }

    pub fn switch_team(&mut self, id: CombatantID, new_team: Team) -> Result<()> {
        if !self.combatants.contains_key(&id) {
            return Err(anyhow!("No combatant id found in GameState"));
        }

        self.ally_ids.retain(|&x| x != id);
        self.enemy_ids.retain(|&x| x != id);

        match new_team {
            Team::Ally => self.ally_ids.push(id),
            Team::Enemy => self.enemy_ids.push(id),
        }
        Ok(())
    }

    pub fn get_combatant_mut(&mut self, id: CombatantID) -> Result<&mut Combatant> {
        self.combatants
            .get_mut(&id)
            .ok_or_else(|| anyhow!("Combatant {id} not found"))
    }

    pub fn get_combatant(&self, id: CombatantID) -> Result<&Combatant> {
        self.combatants
            .get(&id)
            .ok_or_else(|| anyhow!("Combatant {id} not found"))
    }

    pub fn apply_damage(
        &mut self,
        id: CombatantID,
        base_value: f32,
        damage_type: DamageType,
    ) -> Result<i32> {
        let combatant = self.get_combatant_mut(id)?;
        Ok(combatant.apply_damage(damage_type, base_value))
    }

    pub fn apply_heal(&mut self, id: CombatantID, base_value: f32) -> Result<i32> {
        let combatant = self.get_combatant_mut(id)?;
        Ok(combatant.apply_heal(base_value))
    }

    pub fn add_effect(
        &mut self,
        id: CombatantID,
        effect_id: EffectID,
        data: serde_json::Value,
    ) -> Result<()> {
        let combatant = self.get_combatant_mut(id)?;
        combatant.add_effect(effect_id, data);
        Ok(())
    }

    pub fn remove_effect(&mut self, id: CombatantID, effect_id: EffectID) -> Result<()> {
        let combatant = self.get_combatant_mut(id)?;
        combatant.remove_effect(effect_id);
        Ok(())
    }

    pub fn get_effects_for_trigger(&mut self, source: CombatantID, trigger: TriggerType) -> Result<Option<Vec<EffectID>>> {
        let combatant = self.get_combatant(source)?;
        Ok(combatant.get_effects_for_trigger(trigger))
    }

    pub fn get_allies_of(&self, id: CombatantID) -> Result<Vec<CombatantID>> {
        let is_ally = self.ally_ids.contains(&id);
        let is_enemy = self.enemy_ids.contains(&id);

        match (is_ally, is_enemy) {
            (true, false) => Ok(self.ally_ids.iter().copied().filter(|&x| x != id).collect()),
            (false, true) => Ok(self
                .enemy_ids
                .iter()
                .copied()
                .filter(|&x| x != id)
                .collect()),
            _ => Err(anyhow!("No combatant id found in GameState")),
        }
    }

    pub fn get_enemies_of(&self, id: CombatantID) -> Result<Vec<CombatantID>> {
        let is_ally = self.ally_ids.contains(&id);
        let is_enemy = self.enemy_ids.contains(&id);
        match (is_ally, is_enemy) {
            (true, false) => Ok(self.enemy_ids.clone()),
            (false, true) => Ok(self.ally_ids.clone()),
            _ => Err(anyhow!("No combatant id found in GameState")),
        }
    }

    pub fn is_dead(&self, id: CombatantID) -> Result<bool> {
        let combatant = self.get_combatant(id)?;
        Ok(combatant.current_hp <= 0)
    }

    pub fn run_trigger(
        &mut self,
        trigger: TriggerType,
        source: CombatantID,
        data: serde_json::Value,
    ) -> Result<()> {
        let combatant = self.get_combatant_mut(source)?;

        let mut ctx = json!({"trigger": format!("{:?}", trigger), "combatant_source": source,});

        if let (serde_json::Value::Object(map1), serde_json::Value::Object(map2)) = (&mut ctx, data) {
            for (key, value) in map2 {
                map1.insert(key, value);
            }
        }

        if let Some(_effect_id) = combatant.effect_triggers.get(&trigger) {
            // TODO
        }

        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Team {
    Ally,
    Enemy,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum TriggerType {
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
