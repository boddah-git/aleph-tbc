use model::{stat::{Stat, ToStat}, vitals::{MAX_VITALS, VitalValue}};
use smallvec::SmallVec;

use crate::stat::default::id::StatId;

type VitalCapacitiesArray = SmallVec<[Stat; MAX_VITALS]>;
type DamageTypeArray = Vec<Stat>;

pub struct Stats {
    vital_capacities: VitalCapacitiesArray,
    proficiency: DamageTypeArray, // Damage Dealt Multiplier
    vs: DamageTypeArray,          // Damage Received Divider
}

impl Stats {
    pub fn new(vitals: &[VitalValue], proficiency: &[f64], vs: &[f64]) -> Self {
        Stats {
            vital_capacities: vitals.iter().map(|x| x.to_stat()).collect(),
            proficiency: proficiency.iter().map(|x| x.to_stat()).collect(),
            vs: vs.iter().map(|x| x.to_stat()).collect(),
        }
    }

    pub(crate) fn get_value(&self, stat: StatId) -> f64 {
        match stat {
            StatId::VitalCapacity(vital) => &self.vital_capacities[vital as usize],
            StatId::Proficiency(damage_type) => &self.proficiency[damage_type as usize],
            StatId::Vs(damage_type) => &self.vs[damage_type as usize],
        }.value()
    }

    pub(crate) fn get_stat_mut(&mut self, stat_type: StatId) -> &mut Stat {
        match stat_type {
            StatId::VitalCapacity(idx) => &mut self.vital_capacities[idx as usize],
            StatId::Proficiency(idx) => &mut self.proficiency[idx as usize],
            StatId::Vs(idx) => &mut self.vs[idx as usize],
        }
    }
}