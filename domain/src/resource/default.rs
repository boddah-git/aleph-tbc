use interfaces::domain::resource::ResourceBehaviour;
use model::{combatant::Combatant, enums::stat_type::StatType, vitals::{Vital, VitalId}};

pub struct DefaultResourceBehaviour {}

impl ResourceBehaviour for DefaultResourceBehaviour {
    fn consume(&self, target: &mut Combatant, vital_id: VitalId, value: Vital) -> Vital {
        target.vitals_mut().sub(vital_id, value)
    }

    fn restore(&self, target: &mut Combatant, vital_id: VitalId, value: Vital) -> Vital {
        let current = target.vitals().get(vital_id);
        let max = target.stat_value(StatType::VitalCapacity(vital_id));

        target.vitals_mut().add(vital_id, value.min(max - current))
    }

    fn reset(&self, target: &mut Combatant, vital_id: VitalId) -> Vital {
        let max = target.stat_value(StatType::VitalCapacity(vital_id));

        target.vitals_mut().set(vital_id, max)
    }
}