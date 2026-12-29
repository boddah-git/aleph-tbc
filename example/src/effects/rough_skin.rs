use crate::{
    effects::{Behavior, definition},
    events::DamageDealt,
    game::Game,
};
use aleph_core::ids::EffectId;
use anyhow::Result;
use arena::event::EffectTriggered;
use effect::model::Effect;

pub const ROUGH_SKIN: EffectId = 2;

/// Hurts whoever damages its owner with an attack.
pub(super) struct RoughSkin;

impl Behavior for RoughSkin {
    fn id(&self) -> EffectId {
        ROUGH_SKIN
    }

    fn name(&self) -> &'static str {
        "Rough Skin"
    }

    fn definition(&self) -> Effect {
        definition::<DamageDealt>(ROUGH_SKIN, None)
    }

    fn applies(&self, _: &Game, trigger: &EffectTriggered) -> bool {
        trigger
            .cause
            .downcast_ref::<DamageDealt>()
            .is_some_and(|hit| hit.target == trigger.target_id)
    }

    fn run(&self, game: &mut Game, trigger: &EffectTriggered) -> Result<()> {
        if let Some(hit) = trigger.cause.downcast_ref::<DamageDealt>() {
            let amount = (game.fighter(hit.source).max_hp / 8.0).floor();
            game.arena.consume_vital(hit.source, game.hp, amount)?;
        }
        Ok(())
    }
}
