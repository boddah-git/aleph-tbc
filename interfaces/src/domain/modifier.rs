use model::{
    combatant::Combatant,
    enums::stat_type::StatType,
    stat::modifier::{Modifier, ModifierId},
};

use crate::error::modifier_error::ModifierResult;

#[derive(Debug, Clone, Copy)]
pub enum RemovalAmount {
    All,
    Count(usize),
}

#[derive(Debug, Clone, Copy)]
pub enum ModifierScope {
    AllStats,
    Stat(StatType),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RemovalResult {
    NotFound,
    StillPresent,
    Removed,
}

pub trait ModifierDomain {
    /// Applies a modifier to a specific stat of the given combatant.
    ///
    /// If a modifier with the same identifier already exists on the target stat,
    /// its previous effect is replaced by the newly provided modifier.
    ///
    /// The domain internally tracks which stats are affected by each modifier,
    /// allowing future removal operations to target either a single stat or all
    /// affected stats.
    ///
    /// # Errors
    ///
    /// Returns any error produced while applying the modifier to the target stat.
    fn add_modifier(
        &mut self,
        combatant: &mut Combatant,
        identifier: ModifierId,
        stat: StatType,
        modifier: Modifier,
    ) -> ModifierResult<()>;

    // fn add_stacks(
    //     &mut self,
    //     combatant: &mut Combatant,
    //     id: ModifierId,
    //     stacks: usize
    // ) -> ModifierResult<usize>;

    /// Removes a modifier from one or more stats of the given combatant.
    ///
    /// The behavior is determined by both [`RemovalScope`] and [`RemovalAmount`]:
    ///
    /// - [`RemovalScope::Stat`] affects only the specified stat.
    /// - [`RemovalScope::AllStats`] affects every stat currently associated with
    ///   the modifier identifier.
    /// - [`RemovalAmount::All`] removes the modifier entirely.
    /// - [`RemovalAmount::Count`] removes up to the specified number of stacks.
    ///
    /// Returns a [`RemovalResult`] describing whether the modifier was found,
    /// completely removed, or still remains after the operation.
    ///
    /// # Errors
    ///
    /// Returns any error produced while removing the modifier or if an internal
    /// domain invariant is violated.
    fn remove_modifier(
        &mut self,
        combatant: &mut Combatant,
        id: ModifierId,
        scope: ModifierScope,
        amount: RemovalAmount,
    ) -> ModifierResult<RemovalResult>;

    // fn remove_stacks(
    //     &mut self,
    //     combatant: &mut Combatant,
    //     id: ModifierId,
    //     stacks: usize
    // ) -> ModifierResult<RemovalResult>;
}
