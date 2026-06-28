
use interfaces::{domain::vital::VitalDomain, error::vital_error::{VitalError, VitalResult}};
use model::{combatant::Combatant, enums::stat_type::StatType, vitals::{Vital, VitalId}};

pub struct DefaultVitalDomain {
    id: VitalId
}

impl DefaultVitalDomain {
    pub fn new(id: VitalId) -> Self {
        Self { id }
    }

    #[inline(always)]
    fn check_id(&self, combatant: &Combatant) -> VitalResult<()> {
        if combatant.vitals().size() <= self.id {
            return Err(VitalError::VitalNotFound(self.id));
        }
        Ok(())
    }
}

impl VitalDomain for DefaultVitalDomain {
    fn get(&self, combatant: &Combatant) -> VitalResult<Vital> {
        self.check_id(combatant)?;

        Ok(combatant.vitals().get(self.id))
    }

    fn set(&self, combatant: &mut Combatant, value: Vital) -> VitalResult<()> {
        self.check_id(combatant)?;

        let max = combatant.stat_value(StatType::VitalCapacity(self.id));
        if max < value { return Err(VitalError::ExceededMaxCapacity); }

        combatant.vitals_mut().set(self.id, value);
        Ok(())
    }

    fn consume(&self, combatant: &mut Combatant, value: Vital) -> VitalResult<Vital> {
        self.check_id(combatant)?;

        Ok(combatant.vitals_mut().sub(self.id, value))
    }

    fn restore(&self, combatant: &mut Combatant, value: Vital) -> VitalResult<Vital> {
        self.check_id(combatant)?;
        let max = combatant.stat_value(StatType::VitalCapacity(self.id));
        let current = combatant.vitals().get(self.id);

        Ok(combatant.vitals_mut().add(self.id, value.min(max-current)))
    }

    fn is_depleted(&self, combatant: &Combatant) -> VitalResult<bool> {
        self.check_id(combatant)?;
        
        Ok(combatant.vitals().is_depleted(self.id))
    }
}