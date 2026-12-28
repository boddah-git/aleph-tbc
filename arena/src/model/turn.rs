use aleph_core::ids::CombatantId;
use turn::{event::TurnAdvanced, interface::TurnDomain};

use crate::{
    error::{ArenaError, ArenaResult},
    model::Arena,
};

impl Arena {
    pub fn current_turn(&self) -> ArenaResult<CombatantId> {
        let (_, turns) = self.turns.as_ref().ok_or(ArenaError::NoTurnOrder)?;
        Ok(turns.peek_current()?)
    }

    pub fn next_turn(&mut self) -> ArenaResult<CombatantId> {
        let (_, turns) = self.turns.as_mut().ok_or(ArenaError::NoTurnOrder)?;
        turns.next()?;
        let combatant_id = turns.peek_current()?;
        self.emit(TurnAdvanced { combatant_id })?;
        Ok(combatant_id)
    }
}
