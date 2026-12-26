use aleph_core::ids::{Caster, CombatantId, EffectId};
use std::{any::TypeId, hash::Hash};

use crate::error::effect::EffectError;

pub type EffectResult<T> = Result<T, EffectError>;

/// Tracks which effects are on which combatants.
///
/// Effects here are metadata only: stacks, duration, caster and the events they
/// listen to. Running an effect's behavior is the caller's job.
pub trait EffectDomain {
    type Instance: Eq + Hash;

    /// Adds an effect, or applies its recast policy if it is already present.
    ///
    /// # Errors
    ///
    /// `EffectNotFound` if the effect isn't registered, `MissingCaster` if it is
    /// tracked per caster and `caster` is `None`, and `CombatantNotFound` if
    /// `target` is a stale id.
    fn add_effect(
        &mut self,
        target: CombatantId,
        caster: Option<Caster>,
        effect: EffectId,
    ) -> EffectResult<()>;

    /// Removes an effect with all its stacks.
    ///
    /// # Errors
    ///
    /// `EffectNotFound` or `CombatantNotFound` if there is nothing to remove.
    fn remove_effect(
        &mut self,
        target: CombatantId,
        id: EffectId,
        caster: Option<Caster>,
    ) -> EffectResult<()>;

    /// Adds stacks, stopping at the effect's maximum, and returns the new count.
    ///
    /// # Errors
    ///
    /// `EffectNotFound` or `CombatantNotFound` if the effect isn't on `target`.
    fn add_stacks(
        &mut self,
        target: CombatantId,
        caster: Option<Caster>,
        effect: EffectId,
        stacks: usize,
    ) -> EffectResult<usize>;
    /// Removes stacks and returns how many remain. The effect is removed at zero.
    ///
    /// # Errors
    ///
    /// `EffectNotFound` or `CombatantNotFound` if the effect isn't on `target`.
    fn remove_stacks(
        &mut self,
        target: CombatantId,
        caster: Option<Caster>,
        effect: EffectId,
        stacks: usize,
    ) -> EffectResult<usize>;

    /// Advances time by one step for `target`, or for everyone if `None`.
    /// What a step means (a turn, a clock interval) is up to the implementation.
    /// Ticking never removes an effect.
    ///
    /// # Errors
    ///
    /// `CombatantNotFound` if `target` has no effects.
    fn tick(&mut self, target: Option<CombatantId>) -> EffectResult<()>;

    /// Looks up one instance. `caster` is ignored for global effects.
    ///
    /// # Errors
    ///
    /// `EffectNotFound` or `CombatantNotFound` if there is no such instance.
    fn get_instance(
        &self,
        target: CombatantId,
        effect: EffectId,
        caster: Option<Caster>,
    ) -> EffectResult<&Self::Instance>;

    /// Every effect currently on `target`, in no particular order.
    fn effects_on(&self, target: CombatantId) -> impl Iterator<Item = &Self::Instance>;
    /// Every per-caster effect applied by `caster`, in no particular order.
    fn effects_from(&self, caster: Caster) -> impl Iterator<Item = &Self::Instance>;
    /// Instances listening to `event`. The order is unspecified, so don't rely on
    /// it to resolve triggers.
    fn listeners(&self, event: TypeId) -> impl Iterator<Item = &Self::Instance>;
}
