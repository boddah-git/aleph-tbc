use crate::model::VitalType;

pub struct CappedVital {
    current: VitalType,
    max: VitalType,
}

impl CappedVital {
    pub fn new(max: VitalType) -> Self {
        Self { current: max, max }
    }

    pub fn get(&self) -> VitalType {
        self.current
    }

    pub fn max(&self) -> VitalType {
        self.max
    }

    pub fn add(&mut self, value: VitalType) -> VitalType {
        self.current = (self.current + value).clamp(0.0, self.max);
        self.current
    }

    pub fn sub(&mut self, value: VitalType) -> VitalType {
        self.current = (self.current - value).clamp(0.0, self.max);
        self.current
    }

    pub fn set(&mut self, value: VitalType) -> VitalType {
        self.current = value.clamp(0.0, self.max);
        self.current
    }
}
