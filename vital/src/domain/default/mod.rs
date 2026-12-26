pub mod vital;

use core::ids::CombatantId;

use slotmap::SecondaryMap;

use crate::{
    domain::default::vital::CappedVital,
    error::VitalError,
    interface::{VitalDomain, VitalResult},
    model::VitalType,
};

pub struct CappedVitalDomain {
    combatants: SecondaryMap<CombatantId, CappedVital>,
}

impl VitalDomain for CappedVitalDomain {
    fn get(&self, combatant: CombatantId) -> VitalResult<VitalType> {
        Ok(self.get_vital(combatant)?.get())
    }

    fn set(&mut self, combatant: CombatantId, value: VitalType) -> VitalResult<()> {
        let vital = self.get_vital_mut(combatant)?;
        if value <= vital.max() {
            vital.set(value);
            Ok(())
        } else {
            Err(VitalError::ExceededMaxCapacity)
        }
    }

    fn consume(&mut self, combatant: CombatantId, value: VitalType) -> VitalResult<VitalType> {
        Ok(self.get_vital_mut(combatant)?.sub(value))
    }

    fn restore(&mut self, combatant: CombatantId, value: VitalType) -> VitalResult<VitalType> {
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
        let mut store = SecondaryMap::new();
        for (id, v) in combatants {
            store.insert(id, v);
        }
        Self { combatants: store }
    }

    fn get_vital(&self, combatant: CombatantId) -> VitalResult<&CappedVital> {
        self.combatants
            .get(combatant)
            .ok_or_else(|| VitalError::CombatantNotFound(combatant))
    }

    fn get_vital_mut(&mut self, combatant: CombatantId) -> VitalResult<&mut CappedVital> {
        self.combatants
            .get_mut(combatant)
            .ok_or_else(|| VitalError::CombatantNotFound(combatant))
    }
}
