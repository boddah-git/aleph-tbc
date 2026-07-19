pub mod vital;

use std::collections::HashMap;

use interfaces::{domain::vital::VitalDomain, error::vital_error::{VitalError, VitalResult}};
use model::{combatant::CombatantId, vitals::VitalValue};

use crate::vital::default::vital::DefaultVital;

pub struct DefaultVitalDomain {
    combatants: HashMap<CombatantId, DefaultVital>
}

impl VitalDomain for DefaultVitalDomain {
    type Vital = DefaultVital;
    
    fn get(&self, combatant: CombatantId) -> VitalResult<Self::Vital> {
        self.get_vital(combatant).copied()
    }
    
    fn set(&mut self, combatant: CombatantId, value: VitalValue) -> VitalResult<()> {
        let vital = self.get_vital_mut(combatant)?;
        if value <= vital.max() {
            vital.set(value);
            Ok(())
        } else {
            Err(VitalError::ExceededMaxCapacity)
        }
    }
    
    fn consume(&mut self, combatant: CombatantId, value: VitalValue) -> VitalResult<VitalValue> {
        Ok(self.get_vital_mut(combatant)?.sub(value))
    }
    
    fn restore(&mut self, combatant: CombatantId, value: VitalValue) -> VitalResult<VitalValue> {
        Ok(self.get_vital_mut(combatant)?.add(value))
    }
    
    fn is_depleted(&self, combatant: CombatantId) -> VitalResult<bool> {
        Ok(self.get_vital(combatant)?.get() == 0)
    }
    
  
}

impl DefaultVitalDomain {
    pub fn new<I>(combatants: I) -> Self
    where
        I: IntoIterator<Item = (CombatantId, DefaultVital)>,
    {
        Self {
            combatants: combatants.into_iter().collect(),
        }
    }

    fn get_vital(&self, combatant: CombatantId) -> VitalResult<&DefaultVital> {
        self.combatants
            .get(&combatant)
            .ok_or_else(|| VitalError::CombatantNotFound(combatant))
    }

    fn get_vital_mut(&mut self, combatant: CombatantId) -> VitalResult<&mut DefaultVital> {
        self.combatants
            .get_mut(&combatant)
            .ok_or_else(|| VitalError::CombatantNotFound(combatant))
    }
}
