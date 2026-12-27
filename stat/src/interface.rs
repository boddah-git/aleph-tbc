use aleph_core::ids::CombatantId;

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

/// One stat (attack, speed, ...) for every combatant that has it, along with
/// the modifiers applied to it. Use one domain per stat.
pub trait StatDomain {
    /// Returns the value of the stat, with all modifiers applied.
    ///
    /// # Errors
    ///
    /// - [`StatError::CombatantNotFound`] if the combatant doesn't have this stat
    ///
    /// [`StatError::CombatantNotFound`]: crate::error::StatError::CombatantNotFound
    fn get(&self, combatant: CombatantId) -> StatResult<f64>;

    /// Applies a modifier with one stack.
    ///
    /// The same identifier can be used in several stat domains to mark
    /// modifiers that share an origin. Within one domain it must be unique per
    /// combatant.
    ///
    /// # Errors
    ///
    /// - [`StatError::InvalidValue`] if the modifier's value isn't finite
    /// - [`StatError::CombatantNotFound`] if the combatant doesn't have this stat
    /// - [`StatError::ModifierAlreadyPresent`] if the identifier is taken
    ///
    /// [`StatError::InvalidValue`]: crate::error::StatError::InvalidValue
    /// [`StatError::CombatantNotFound`]: crate::error::StatError::CombatantNotFound
    /// [`StatError::ModifierAlreadyPresent`]: crate::error::StatError::ModifierAlreadyPresent
    fn add_modifier(
        &mut self,
        combatant: CombatantId,
        id: ModifierId,
        definition: ModifierDefinition,
    ) -> StatResult<()>;

    /// Adds stacks to an existing modifier.
    ///
    /// The returned value is the new stack count after the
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
    /// All of its stacks are removed from this stat.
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
