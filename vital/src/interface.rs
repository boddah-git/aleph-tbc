use aleph_core::ids::CombatantId;

use crate::{error::VitalError, model::VitalValue};

pub type VitalResult<T> = Result<T, VitalError>;

/// One vital (health, mana, ...) for every combatant that has it.
/// Use one domain per vital.
pub trait VitalDomain {
    /// Current value.
    ///
    /// # Errors
    ///
    /// `CombatantNotFound` if the combatant doesn't have this vital.
    fn get(&self, combatant: CombatantId) -> VitalResult<VitalValue>;

    /// Sets an absolute value.
    ///
    /// # Errors
    ///
    /// `CombatantNotFound`, `InvalidValue` if `value` is negative or not
    /// finite, or `ExceededMaxCapacity` if it is above the maximum.
    fn set(&mut self, combatant: CombatantId, value: VitalValue) -> VitalResult<()>;

    /// Subtracts `value`, stopping at zero, and returns what is left.
    ///
    /// # Errors
    ///
    /// `CombatantNotFound`, or `InvalidValue` if `value` is negative or not finite.
    fn consume(&mut self, combatant: CombatantId, value: VitalValue) -> VitalResult<VitalValue>;

    /// Adds `value`, stopping at the maximum, and returns the new value.
    ///
    /// # Errors
    ///
    /// `CombatantNotFound`, or `InvalidValue` if `value` is negative or not finite.
    fn restore(&mut self, combatant: CombatantId, value: VitalValue) -> VitalResult<VitalValue>;

    /// Whether the vital is at zero.
    ///
    /// # Errors
    ///
    /// `CombatantNotFound` if the combatant doesn't have this vital.
    fn is_depleted(&self, combatant: CombatantId) -> VitalResult<bool>;
}
