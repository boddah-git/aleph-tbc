use model::{
    combatant::Combatant,
    enums::stat_type::StatType,
    stat::modifier::{Modifier, ModifierId},
};

use crate::error::modifier_error::ModifierResult;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RemovalResult {
    StillPresent(usize),
    Removed,
}

pub trait ModifierDomain {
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
    /// - [`ModifierError::ModifierAlreadyPresent`] if the combatant already has
    ///   a modifier with the provided identifier.
    ///
    /// [`ModifierError::ModifierAlreadyPresent`]: crate::error::modifier_error::ModifierError::ModifierAlreadyPresent
    fn add_modifier(
        &mut self,
        combatant: &mut Combatant,
        identifier: ModifierId,
        stat_types: &[StatType],
        modifier: Modifier,
    ) -> ModifierResult<()>;

    /// Adds stacks to an existing modifier.
    ///
    /// Since a modifier represents a single logical effect, the specified number
    /// of stacks is applied uniformly to every stat currently affected by the
    /// modifier. The returned value is the new shared stack count after the
    /// operation completes.
    ///
    /// # Errors
    ///
    /// - [`ModifierError::ModifierNotFound`] if the combatant does not have a
    ///   modifier with the provided identifier.
    /// - [`ModifierError::MaxStacksReached`] if adding the requested number of
    ///   stacks would exceed the modifier's configured stack limit.
    ///
    /// [`ModifierError::ModifierNotFound`]: crate::error::modifier_error::ModifierError::ModifierNotFound
    /// [`ModifierError::MaxStacksReached`]: crate::error::modifier_error::ModifierError::MaxStacksReached
    fn add_stacks(
        &mut self,
        combatant: &mut Combatant,
        id: ModifierId,
        stacks: usize,
    ) -> ModifierResult<usize>;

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
    /// - [`ModifierError::ModifierNotFound`] if the combatant does not have a
    ///   modifier with the provided identifier.
    ///
    /// [`ModifierError::ModifierNotFound`]: crate::error::modifier_error::ModifierError::ModifierNotFound
    fn remove_modifier(
        &mut self,
        combatant: &mut Combatant,
        id: ModifierId,
    ) -> ModifierResult<RemovalResult>;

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
    /// - [`ModifierError::ModifierNotFound`] if the combatant does not have a
    ///   modifier with the provided identifier.
    ///
    /// [`ModifierError::ModifierNotFound`]: crate::error::modifier_error::ModifierError::ModifierNotFound
    fn remove_stacks(
        &mut self,
        combatant: &mut Combatant,
        id: ModifierId,
        stacks: usize,
    ) -> ModifierResult<RemovalResult>;
}
