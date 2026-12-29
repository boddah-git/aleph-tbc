use crate::{
    damage::PokemonType,
    effects::{Behavior, definition},
    game::Game,
    spells,
};
use aleph_core::ids::{Caster, EffectId};
use anyhow::Result;
use arena::event::{EffectTriggered, SpellCasting};
use effect::model::Effect;

pub const DAMP: EffectId = 3;

/// A one-time counter-spell against Fire attacks.
pub(super) struct Damp;

impl Behavior for Damp {
    fn id(&self) -> EffectId {
        DAMP
    }

    fn name(&self) -> &'static str {
        "Damp"
    }

    fn definition(&self) -> Effect {
        definition::<SpellCasting>(DAMP, None)
    }

    fn applies(&self, _: &Game, trigger: &EffectTriggered) -> bool {
        trigger
            .cause
            .downcast_ref::<SpellCasting>()
            .is_some_and(|cast| {
                cast.context.target() == Caster::Combatant(trigger.target_id)
                    && spells::attack(cast.context.spell_id())
                        .is_some_and(|attack| attack.kind == PokemonType::Fire)
            })
    }

    fn run(&self, game: &mut Game, trigger: &EffectTriggered) -> Result<()> {
        game.arena.counter(trigger.cause.id())?;
        game.arena
            .remove_effect(trigger.target_id, trigger.source_id, DAMP)?;
        Ok(())
    }
}
