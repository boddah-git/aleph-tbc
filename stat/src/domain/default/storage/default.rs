use smallvec::SmallVec;

pub const MAX_VITALS: usize = 16;
pub const MAX_DAMAGE_TYPES: usize = 32;

use crate::{
    domain::default::{id::DefaultStatId, storage::StatStorage},
    model::{Stat, ToStat},
};

type VitalCapacitiesArray = SmallVec<[Stat; MAX_VITALS]>;
type DamageTypeArray = Vec<Stat>;

pub struct DefaultStatStorage {
    vital_capacities: VitalCapacitiesArray,
    proficiency: DamageTypeArray, // Damage Dealt Multiplier
    vs: DamageTypeArray,          // Damage Received Divider
    crit_rate: Stat,
    crit_mult: Stat,
}

impl DefaultStatStorage {
    pub fn new(
        vitals: &[f64],
        proficiency: &[f64],
        vs: &[f64],
        crit_rate: f64,
        crit_mult: f64,
    ) -> Self {
        assert_eq!(
            proficiency.len(),
            vs.len(),
            "Proficiency and VS must have equal length"
        );
        DefaultStatStorage {
            vital_capacities: vitals.iter().map(|x| x.to_stat()).collect(),
            proficiency: proficiency.iter().map(|x| x.to_stat()).collect(),
            vs: vs.iter().map(|x| x.to_stat()).collect(),
            crit_rate: crit_rate.to_stat(),
            crit_mult: crit_mult.to_stat(),
        }
    }
}

impl StatStorage<DefaultStatId> for DefaultStatStorage {
    fn get_value(&self, key: DefaultStatId) -> f64 {
        match key {
            DefaultStatId::VitalCapacity(vital) => &self.vital_capacities[vital as usize],
            DefaultStatId::Proficiency(damage_type) => &self.proficiency[damage_type as usize],
            DefaultStatId::Vs(damage_type) => &self.vs[damage_type as usize],
            DefaultStatId::CritRate => &self.crit_rate,
            DefaultStatId::CritMultiplier => &self.crit_mult,
        }
        .value()
    }

    fn get_stat_mut(&mut self, key: DefaultStatId) -> &mut Stat {
        match key {
            DefaultStatId::VitalCapacity(idx) => &mut self.vital_capacities[idx as usize],
            DefaultStatId::Proficiency(idx) => &mut self.proficiency[idx as usize],
            DefaultStatId::Vs(idx) => &mut self.vs[idx as usize],
            DefaultStatId::CritRate => &mut self.crit_rate,
            DefaultStatId::CritMultiplier => &mut self.crit_mult,
        }
    }
}
