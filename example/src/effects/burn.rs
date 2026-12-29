use crate::{
    effects::{Behavior, definition},
    game::Game,
};
use aleph_core::ids::EffectId;
use anyhow::Result;
use arena::event::EffectTriggered;
use effect::model::Effect;
use turn::event::TurnAdvanced;

pub const BURN: EffectId = 1;
pub const BURN_TURNS: usize = 3;

/// Hurts its owner at the start of each of their turns.
pub(super) struct Burn;

impl Behavior for Burn {
    fn id(&self) -> EffectId {
        BURN
    }

    fn name(&self) -> &'static str {
        "Burn"
    }

    fn definition(&self) -> Effect {
        definition::<TurnAdvanced>(BURN, Some(BURN_TURNS))
    }

    fn applies(&self, _: &Game, trigger: &EffectTriggered) -> bool {
        trigger
            .cause
            .downcast_ref::<TurnAdvanced>()
            .is_some_and(|turn| turn.combatant_id == trigger.target_id)
    }

    fn run(&self, game: &mut Game, trigger: &EffectTriggered) -> Result<()> {
        let owner = trigger.target_id;
        let amount = (game.fighter(owner).max_hp / 16.0).floor();
        game.arena.consume_vital(owner, game.hp, amount)?;
        game.arena
            .remove_effect_stacks(owner, trigger.source_id, BURN, 1)?;
        Ok(())
    }
}
