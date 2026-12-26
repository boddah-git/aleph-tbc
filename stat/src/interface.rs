use aleph_core::ids::CombatantId;
use std::hash::Hash;

use crate::{
    error::StatError,
    model::modifier::{ModifierDefinition, ModifierId},
};

pub type StatResult<T> = Result<T, StatError>;

/// What is left of a modifier after a removal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RemovalResult {
    StillPresent(usize),
    Removed,
}

/// Stats and the modifiers applied to them.
pub trait StatDomain {
    type StatId: Copy + Eq + Hash;

    /// Returns the absolute value of a certain Stat.
    ///
    /// # Errors
    ///
    /// - [`StatError::CombatantNotFound`] if the combatant is not present
    /// - [`StatError::StatNotFound`] if it doesn't have that stat
    ///
    /// [`StatError::CombatantNotFound`]: crate::error::StatError::CombatantNotFound
    /// [`StatError::StatNotFound`]: crate::error::StatError::StatNotFound
    fn get_stat(&self, combatant: CombatantId, stat: Self::StatId) -> StatResult<f64>;

    /// Applies a modifier to one or more stats of the given combatant.
    ///
    /// A modifier identifier represents a single logical modifier that may affect
    /// multiple stats simultaneously. The same modifier instance is applied to
    /// every stat listed in `stat_types`, sharing the same configuration and
    /// stack count across all affected stats.
    ///
    /// If a modifier with the same identifier is already present on the combatant,
    /// the operation fails instead of replacing or merging the existing modifier.
    ///
    /// # Errors
    ///
    /// - [`StatError::ModifierAlreadyPresent`] if the combatant already has
    ///   a modifier with the provided identifier.
    /// - [`StatError::CombatantNotFound`] if the combatant is not present
    /// - [`StatError::NoStatsForModifier`] if `stat_types` is empty
    /// - [`StatError::StatNotFound`] if any of the stats doesn't exist
    /// - [`StatError::InvalidValue`] if the modifier's value isn't finite
    ///
    /// [`StatError::NoStatsForModifier`]: crate::error::StatError::NoStatsForModifier
    /// [`StatError::StatNotFound`]: crate::error::StatError::StatNotFound
    /// [`StatError::InvalidValue`]: crate::error::StatError::InvalidValue
    /// [`StatError::ModifierAlreadyPresent`]: crate::error::StatError::ModifierAlreadyPresent
    /// [`StatError::CombatantNotFound`]: crate::error::StatError::CombatantNotFound
    fn add_modifier(
        &mut self,
        combatant: CombatantId,
        identifier: ModifierId,
        stat_types: &[Self::StatId],
        modifier: ModifierDefinition,
    ) -> StatResult<()>;

    /// Adds stacks to an existing modifier.
    ///
    /// Since a modifier represents a single logical effect, the specified number
    /// of stacks is applied uniformly to every stat currently affected by the
    /// modifier. The returned value is the new shared stack count after the
    /// operation completes.
    ///
    /// # Errors
    ///
    /// - [`StatError::ModifierNotFound`] if the combatant does not have a
    ///   modifier with the provided identifier.
    /// - [`StatError::MaxStacksReached`] if the modifier is already at its
    ///   limit. Otherwise, extra stacks above the limit are discarded.
    /// - [`StatError::CombatantNotFound`] if the combatant is not present
    ///
    /// [`StatError::ModifierNotFound`]: crate::error::StatError::ModifierNotFound
    /// [`StatError::MaxStacksReached`]: crate::error::StatError::MaxStacksReached
    /// [`StatError::CombatantNotFound`]: crate::error::StatError::CombatantNotFound
    fn add_stacks(
        &mut self,
        combatant: CombatantId,
        id: ModifierId,
        stacks: usize,
    ) -> StatResult<usize>;

    /// Removes a modifier from the given combatant.
    ///
    /// The modifier is removed from every stat it currently affects. If the
    /// operation succeeds, the modifier is guaranteed to no longer exist on the
    /// combatant.
    ///
    /// Returns [`RemovalResult::Removed`] when the modifier is successfully
    /// removed.
    ///
    /// # Errors
    ///
    /// - [`StatError::ModifierNotFound`] if the combatant does not have a
    ///   modifier with the provided identifier.
    /// - [`StatError::CombatantNotFound`] if the combatant is not present
    ///
    /// [`StatError::ModifierNotFound`]: crate::error::StatError::ModifierNotFound
    /// [`StatError::CombatantNotFound`]: crate::error::StatError::CombatantNotFound
    fn remove_modifier(
        &mut self,
        combatant: CombatantId,
        id: ModifierId,
    ) -> StatResult<RemovalResult>;

    /// Removes stacks from an existing modifier.
    ///
    /// Since a modifier represents a single logical effect, the specified number
    /// of stacks is removed uniformly from every stat currently affected by the
    /// modifier.
    ///
    /// Returns [`RemovalResult::Removed`] if the modifier is completely removed
    /// after the operation, or [`RemovalResult::StillPresent`] if one or more
    /// stacks remain active.
    ///
    /// # Errors
    ///
    /// - [`StatError::ModifierNotFound`] if the combatant does not have a
    ///   modifier with the provided identifier.
    /// - [`StatError::CombatantNotFound`] if the combatant is not present
    ///
    /// [`StatError::ModifierNotFound`]: crate::error::StatError::ModifierNotFound
    /// [`StatError::CombatantNotFound`]: crate::error::StatError::CombatantNotFound
    fn remove_stacks(
        &mut self,
        combatant: CombatantId,
        id: ModifierId,
        stacks: usize,
    ) -> StatResult<RemovalResult>;
}
