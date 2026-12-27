use aleph_core::ids::CombatantId;

use crate::error::TurnError;

pub type TurnResult<T> = Result<T, TurnError>;

pub trait TurnDomain {
    fn peek_current(&self) -> TurnResult<CombatantId>;

    fn next(&mut self) -> TurnResult<()>;

    fn iter(&self) -> impl Iterator<Item = CombatantId>;

    fn add_combatant(&mut self, combatant: CombatantId) -> TurnResult<()>;
}
