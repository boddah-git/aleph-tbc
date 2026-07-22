use model::combatant::CombatantId;

use crate::error::turn_error::TurnResult;

pub trait TurnApplication {
    fn current_turn(&self) -> TurnResult<CombatantId>;

    fn begin_turn(&mut self) -> TurnResult<CombatantId>;

    fn end_turn(&mut self) -> TurnResult<CombatantId>;

    fn skip_turn(&mut self, combatant: CombatantId) -> TurnResult<()>;
}
