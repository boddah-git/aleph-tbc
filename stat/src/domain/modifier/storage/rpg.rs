use smallvec::SmallVec;

pub const MAX_VITALS: usize = 16;
pub const MAX_DAMAGE_TYPES: usize = 32;

use crate::{
    domain::modifier::{id::RpgStatId, storage::StatStorage},
    model::{Stat, ToStat},
};

type VitalCapacitiesArray = SmallVec<[Stat; MAX_VITALS]>;
type DamageTypeArray = Vec<Stat>;

pub struct RpgStatStorage {
    vital_capacities: VitalCapacitiesArray,
    proficiency: DamageTypeArray, // Damage Dealt Multiplier
    vs: DamageTypeArray,          // Damage Received Divider
    crit_rate: Stat,
    crit_mult: Stat,
}

impl RpgStatStorage {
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
        RpgStatStorage {
            vital_capacities: vitals.iter().map(|x| x.to_stat()).collect(),
            proficiency: proficiency.iter().map(|x| x.to_stat()).collect(),
            vs: vs.iter().map(|x| x.to_stat()).collect(),
            crit_rate: crit_rate.to_stat(),
            crit_mult: crit_mult.to_stat(),
        }
    }
}

impl StatStorage<RpgStatId> for RpgStatStorage {
    fn get_value(&self, key: RpgStatId) -> Option<f64> {
        match key {
            RpgStatId::VitalCapacity(vital) => self.vital_capacities.get(usize::from(vital)),
            RpgStatId::Proficiency(damage_type) => self.proficiency.get(usize::from(damage_type)),
            RpgStatId::Vs(damage_type) => self.vs.get(usize::from(damage_type)),
            RpgStatId::CritRate => Some(&self.crit_rate),
            RpgStatId::CritMultiplier => Some(&self.crit_mult),
        }
        .map(Stat::value)
    }

    fn get_stat_mut(&mut self, key: RpgStatId) -> Option<&mut Stat> {
        match key {
            RpgStatId::VitalCapacity(idx) => self.vital_capacities.get_mut(usize::from(idx)),
            RpgStatId::Proficiency(idx) => self.proficiency.get_mut(usize::from(idx)),
            RpgStatId::Vs(idx) => self.vs.get_mut(usize::from(idx)),
            RpgStatId::CritRate => Some(&mut self.crit_rate),
            RpgStatId::CritMultiplier => Some(&mut self.crit_mult),
        }
    }
}
