use crate::{
    effects::{Behavior, ROUGH_SKIN, definition},
    game::Game,
};
use aleph_core::ids::EffectId;
use anyhow::Result;
use arena::event::{EffectActivating, EffectTriggered};
use effect::model::Effect;

pub const SAFEGUARD: EffectId = 4;
pub const SAFEGUARD_CHARGES: usize = 2;

/// A counter-effect against an opponent's Rough Skin.
pub(super) struct Safeguard;

impl Behavior for Safeguard {
    fn id(&self) -> EffectId {
        SAFEGUARD
    }

    fn name(&self) -> &'static str {
        "Safeguard"
    }

    fn definition(&self) -> Effect {
        definition::<EffectActivating>(SAFEGUARD, Some(SAFEGUARD_CHARGES))
    }

    fn applies(&self, _: &Game, trigger: &EffectTriggered) -> bool {
        trigger
            .cause
            .downcast_ref::<EffectActivating>()
            .is_some_and(|other| {
                other.effect_id == ROUGH_SKIN && other.target_id != trigger.target_id
            })
    }

    fn run(&self, game: &mut Game, trigger: &EffectTriggered) -> Result<()> {
        game.arena.counter(trigger.cause.id())?;
        game.arena
            .remove_effect_stacks(trigger.target_id, trigger.source_id, SAFEGUARD, 1)?;
        Ok(())
    }
}
