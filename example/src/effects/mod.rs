//! Effects are spells that answer to events. The arena only stores their data.

mod burn;
mod damp;
mod rough_skin;
mod safeguard;

pub use burn::{BURN, BURN_TURNS};
pub use damp::DAMP;
pub use rough_skin::ROUGH_SKIN;
pub use safeguard::{SAFEGUARD, SAFEGUARD_CHARGES};

use std::any::TypeId;

use aleph_core::ids::{Caster, CombatantId, EffectId};
use anyhow::{Context, Result};
use arena::event::EffectTriggered;
use effect::model::{Effect, EffectIdentity, RecastPolicy};

use crate::game::Game;

use self::{burn::Burn, damp::Damp, rough_skin::RoughSkin, safeguard::Safeguard};

pub trait Behavior {
    fn id(&self) -> EffectId;
    fn name(&self) -> &'static str;
    fn definition(&self) -> Effect;
    /// Whether this trigger concerns the effect's owner.
    fn applies(&self, game: &Game, trigger: &EffectTriggered) -> bool;
    fn run(&self, game: &mut Game, trigger: &EffectTriggered) -> Result<()>;
}

pub fn all() -> [&'static dyn Behavior; 4] {
    [&Burn, &RoughSkin, &Damp, &Safeguard]
}

pub fn find(id: EffectId) -> Result<&'static dyn Behavior> {
    all()
        .into_iter()
        .find(|effect| effect.id() == id)
        .with_context(|| format!("no behavior for effect {id}"))
}

/// Applies an effect whose stacks count the uses it has left.
pub fn apply_timed(
    game: &mut Game,
    source: CombatantId,
    target: CombatantId,
    effect: EffectId,
    uses: usize,
) -> Result<()> {
    let source = Some(Caster::Combatant(source));
    game.arena.add_effect(target, source, effect)?;
    game.arena.add_effect_stacks(target, source, effect, uses)?;
    Ok(())
}

fn definition<T: 'static>(id: EffectId, max_stacks: Option<usize>) -> Effect {
    Effect::new(
        id,
        [TypeId::of::<T>()],
        RecastPolicy::Ignore,
        EffectIdentity::Global,
        max_stacks,
    )
}
