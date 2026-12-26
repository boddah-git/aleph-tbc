pub mod vital;

use aleph_core::ids::CombatantId;

use slotmap::SecondaryMap;

use crate::{
    domain::capped::vital::CappedVital,
    error::VitalError,
    interface::{VitalDomain, VitalResult},
    model::VitalValue,
};

/// A [`VitalDomain`] whose values stay between zero and a fixed maximum.
pub struct CappedVitalDomain {
    combatants: SecondaryMap<CombatantId, CappedVital>,
}

impl VitalDomain for CappedVitalDomain {
    fn get(&self, combatant: CombatantId) -> VitalResult<VitalValue> {
        Ok(self.get_vital(combatant)?.get())
    }

    fn set(&mut self, combatant: CombatantId, value: VitalValue) -> VitalResult<()> {
        Self::validate(value)?;
        let vital = self.get_vital_mut(combatant)?;
        if value <= vital.max() {
            vital.set(value);
            Ok(())
        } else {
            Err(VitalError::ExceededMaxCapacity)
        }
    }

    fn consume(&mut self, combatant: CombatantId, value: VitalValue) -> VitalResult<VitalValue> {
        Self::validate(value)?;
        Ok(self.get_vital_mut(combatant)?.sub(value))
    }

    fn restore(&mut self, combatant: CombatantId, value: VitalValue) -> VitalResult<VitalValue> {
        Self::validate(value)?;
        Ok(self.get_vital_mut(combatant)?.add(value))
    }

    fn is_depleted(&self, combatant: CombatantId) -> VitalResult<bool> {
        Ok(self.get_vital(combatant)?.get() == 0.0)
    }
}

impl CappedVitalDomain {
    pub fn new<I>(combatants: I) -> Self
    where
        I: IntoIterator<Item = (CombatantId, CappedVital)>,
    {
        Self {
            combatants: combatants.into_iter().collect(),
        }
    }

    fn validate(value: VitalValue) -> VitalResult<()> {
        if value.is_finite() && value >= 0.0 {
            Ok(())
        } else {
            Err(VitalError::InvalidValue)
        }
    }

    fn get_vital(&self, combatant: CombatantId) -> VitalResult<&CappedVital> {
        self.combatants
            .get(combatant)
            .ok_or(VitalError::CombatantNotFound(combatant))
    }

    fn get_vital_mut(&mut self, combatant: CombatantId) -> VitalResult<&mut CappedVital> {
        self.combatants
            .get_mut(combatant)
            .ok_or(VitalError::CombatantNotFound(combatant))
    }
}
