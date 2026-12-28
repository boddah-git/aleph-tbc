use aleph_core::ids::{CombatantId, StatId};
use stat::{
    event::{ModifierAdded, ModifierRemoved, StacksAdded, StacksRemoved},
    interface::RemovalResult,
    model::modifier::{ModifierDefinition, ModifierId},
};

use crate::{
    error::{ArenaError, ArenaResult},
    model::{Arena, SharedStat},
};

impl Arena {
    pub fn stat(&self, target: CombatantId, stat: StatId) -> ArenaResult<f64> {
        Ok(self.stat_domain(stat)?.borrow().get(target)?)
    }

    pub fn add_modifier(
        &mut self,
        target: CombatantId,
        stat: StatId,
        id: ModifierId,
        definition: ModifierDefinition,
    ) -> ArenaResult<()> {
        self.stat_domain(stat)?
            .borrow_mut()
            .add_modifier(target, id, definition)?;
        self.resort_turns(stat)?;
        self.emit(ModifierAdded {
            combatant_id: target,
            stat_id: stat,
            modifier_id: id,
            definition,
        })
    }

    pub fn add_modifier_stacks(
        &mut self,
        target: CombatantId,
        stat: StatId,
        id: ModifierId,
        stacks: usize,
    ) -> ArenaResult<usize> {
        let total = self
            .stat_domain(stat)?
            .borrow_mut()
            .add_stacks(target, id, stacks)?;
        self.resort_turns(stat)?;
        self.emit(StacksAdded {
            combatant_id: target,
            stat_id: stat,
            modifier_id: id,
            stacks: total,
        })?;
        Ok(total)
    }

    pub fn remove_modifier(
        &mut self,
        target: CombatantId,
        stat: StatId,
        id: ModifierId,
    ) -> ArenaResult<()> {
        self.stat_domain(stat)?
            .borrow_mut()
            .remove_modifier(target, id)?;
        self.resort_turns(stat)?;
        self.emit(ModifierRemoved {
            combatant_id: target,
            stat_id: stat,
            modifier_id: id,
        })
    }

    pub fn remove_modifier_stacks(
        &mut self,
        target: CombatantId,
        stat: StatId,
        id: ModifierId,
        stacks: usize,
    ) -> ArenaResult<RemovalResult> {
        let result = self
            .stat_domain(stat)?
            .borrow_mut()
            .remove_stacks(target, id, stacks)?;
        self.resort_turns(stat)?;
        match result {
            RemovalResult::StillPresent(stacks) => self.emit(StacksRemoved {
                combatant_id: target,
                stat_id: stat,
                modifier_id: id,
                stacks,
            })?,
            RemovalResult::Removed => self.emit(ModifierRemoved {
                combatant_id: target,
                stat_id: stat,
                modifier_id: id,
            })?,
        }
        Ok(result)
    }

    fn stat_domain(&self, stat: StatId) -> ArenaResult<&SharedStat> {
        self.stats
            .get(usize::from(stat))
            .ok_or(ArenaError::UnknownStat(stat))
    }

    fn resort_turns(&mut self, changed: StatId) -> ArenaResult<()> {
        if let Some((stat, turns)) = &mut self.turns
            && *stat == changed
        {
            turns.resort()?;
        }
        Ok(())
    }
}
