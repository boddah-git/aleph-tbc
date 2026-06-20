use getset::CopyGetters;
use serde::{Deserialize, Serialize};
use smallvec::SmallVec;

pub type VitalId = u8;
pub type Vital = f64;
pub const MAX_VITALS: usize = 16;

#[cfg(feature = "mutable")]
pub mod setters;

#[derive(Debug, Clone, Serialize, Deserialize, CopyGetters)]
pub struct Vitals {
    pub(crate) values: SmallVec<[Vital; MAX_VITALS]>,
    pub(crate) primary_vital: VitalId,

    #[get_copy = "pub"]
    pub(crate) size: u8
}

impl Vitals {
    pub fn new(values: &[Vital], primary_vital: VitalId, size: u8) -> Self {
        assert!(primary_vital < size);
        assert_eq!(values.len(), size as usize);

        Self { values: SmallVec::from_slice(values), primary_vital, size }
    }

    pub fn get(&self, vital: VitalId) -> Vital {
        assert!(vital < self.size);

        self.values[vital as usize]
    }

    pub fn is_alive(&self) -> bool {
        self.values[self.primary_vital as usize] > 0.0
    }

    pub fn is_depleted(&self, vital: VitalId) -> bool {
        self.values[vital as usize] == 0.0
    }
}