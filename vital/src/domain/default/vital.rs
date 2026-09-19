use std::cmp;

use crate::model::VitalValue;

#[derive(Debug, PartialEq, Eq, Clone, Copy, Hash)]
pub struct DefaultVital {
    current: VitalValue,
    max: VitalValue,
}

impl DefaultVital {
    pub fn new(max: VitalValue) -> Self {
        Self { current: max, max }
    }

    pub fn get(&self) -> VitalValue {
        self.current
    }

    pub fn max(&self) -> VitalValue {
        self.max
    }

    pub fn add(&mut self, value: VitalValue) -> VitalValue {
        self.current = cmp::min(self.current.saturating_add(value), self.max);
        self.current
    }

    pub fn sub(&mut self, value: VitalValue) -> VitalValue {
        self.current = self.current.saturating_sub(value);
        self.current
    }

    pub fn set(&mut self, value: VitalValue) -> VitalValue {
        self.current = cmp::min(value, self.max);
        self.current
    }
}
