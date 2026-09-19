use core::ids::CombatantId;
use std::hash::Hash;

use crate::{error::VitalError, model::VitalValue};

pub type VitalResult<T> = Result<T, VitalError>;

pub trait VitalDomain {
    type Vital: Copy + Eq + Hash;

    /// Retrieves the current value of the managed vital from the given combatant.
    ///
    /// # Errors
    ///
    /// - [`VitalError::VitalNotFound`] if the internal vital ID falls outside
    /// the bounds of the combatant's current vitals allocation size.
    ///
    /// [`VitalError::VitalNotFound`]: crate::error::vital_error::VitalError::VitalNotFound
    fn get(&self, combatant: CombatantId) -> VitalResult<Self::Vital>;

    /// Sets the managed vital to an absolute value, verifying capacity restrictions.
    ///
    /// # Errors
    ///
    /// - [`VitalError::VitalNotFound`] if the internal vital ID is invalid for the combatant.
    /// - [`VitalError::ExceededMaxCapacity`] if the provided `value` exceeds the combatant's
    ///   configured maximum limit for this specific vital capacity stat type.
    ///
    /// [`VitalError::VitalNotFound`]: crate::error::vital_error::VitalError::VitalNotFound
    /// [`VitalError::ExceededMaxCapacity`]: crate::error::vital_error::VitalError::ExceededMaxCapacity
    fn set(&mut self, combatant: CombatantId, value: VitalValue) -> VitalResult<()>;

    /// Consumes a specified amount from the managed vital.
    ///
    /// Deducts the value from the current balance using safe mathematical bounds wrapping
    /// or reduction checking down to `0.0`.
    ///
    /// # Errors
    ///
    /// - [`VitalError::VitalNotFound`] if the internal vital ID falls outside
    /// the bounds of the combatant's current vitals allocation size.
    ///
    /// [`VitalError::VitalNotFound`]: crate::error::vital_error::VitalError::VitalNotFound
    fn consume(&mut self, combatant: CombatantId, value: VitalValue) -> VitalResult<VitalValue>;

    /// Restores a specified amount to the managed vital.
    ///
    /// Increments the value up to its capacity threshold.
    ///
    /// # Errors
    ///
    /// - [`VitalError::VitalNotFound`] if the internal vital ID falls outside
    /// the bounds of the combatant's current vitals allocation size.
    ///
    /// [`VitalError::VitalNotFound`]: crate::error::vital_error::VitalError::VitalNotFound
    fn restore(&mut self, combatant: CombatantId, value: VitalValue) -> VitalResult<VitalValue>;

    /// Checks whether the managed vital has completely dropped to zero.
    ///
    /// # Errors
    ///
    /// - [`VitalError::VitalNotFound`] if the internal vital ID falls outside
    /// the bounds of the combatant's current vitals allocation size.
    ///
    /// [`VitalError::VitalNotFound`]: crate::error::vital_error::VitalError::VitalNotFound
    fn is_depleted(&self, combatant: CombatantId) -> VitalResult<bool>;
}
