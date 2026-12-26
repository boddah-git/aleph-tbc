use crate::model::VitalValue;

/// Values below this are treated as zero, so float residue can't keep a vital alive.
const EPSILON: VitalValue = 1e-9;

pub struct CappedVital {
    current: VitalValue,
    max: VitalValue,
}

impl CappedVital {
    pub fn new(max: VitalValue) -> Self {
        // `max` also turns NaN into 0, which keeps `clamp` from panicking.
        let max = max.max(0.0);
        Self { current: max, max }
    }

    pub fn get(&self) -> VitalValue {
        self.current
    }

    pub fn max(&self) -> VitalValue {
        self.max
    }

    pub fn add(&mut self, value: VitalValue) -> VitalValue {
        self.set(self.current + value)
    }

    pub fn sub(&mut self, value: VitalValue) -> VitalValue {
        self.set(self.current - value)
    }

    pub fn set(&mut self, value: VitalValue) -> VitalValue {
        if value.is_nan() {
            return self.current;
        }

        let clamped = value.clamp(0.0, self.max);
        self.current = if clamped < EPSILON { 0.0 } else { clamped };
        self.current
    }
}
