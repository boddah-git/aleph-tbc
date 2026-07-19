use model::{stat::{Stat, ToStat}, vitals::{MAX_VITALS, VitalValue}};
use smallvec::SmallVec;

use crate::stat::default::{id::DefaultStatId, storage::StatStorage};

type VitalCapacitiesArray = SmallVec<[Stat; MAX_VITALS]>;
type DamageTypeArray = Vec<Stat>;

pub struct DefaultStatStorage {
    vital_capacities: VitalCapacitiesArray,
    proficiency: DamageTypeArray, // Damage Dealt Multiplier
    vs: DamageTypeArray,          // Damage Received Divider
}

impl DefaultStatStorage {
    pub fn new(vitals: &[VitalValue], proficiency: &[f64], vs: &[f64]) -> Self {
        DefaultStatStorage {
            vital_capacities: vitals.iter().map(|x| x.to_stat()).collect(),
            proficiency: proficiency.iter().map(|x| x.to_stat()).collect(),
            vs: vs.iter().map(|x| x.to_stat()).collect(),
        }
    }
}

impl StatStorage<DefaultStatId> for DefaultStatStorage {
    fn get_value(&self, key: DefaultStatId) -> f64 {
        match key {
            DefaultStatId::VitalCapacity(vital) => &self.vital_capacities[vital as usize],
            DefaultStatId::Proficiency(damage_type) => &self.proficiency[damage_type as usize],
            DefaultStatId::Vs(damage_type) => &self.vs[damage_type as usize],
        }.value()
    }

    fn get_stat_mut(&mut self, key: DefaultStatId) -> &mut Stat {
        match key {
            DefaultStatId::VitalCapacity(idx) => &mut self.vital_capacities[idx as usize],
            DefaultStatId::Proficiency(idx) => &mut self.proficiency[idx as usize],
            DefaultStatId::Vs(idx) => &mut self.vs[idx as usize],
        }
    }
}