use crate::vitals::{Vital, VitalId, Vitals};

impl Vitals {
    pub fn sub(&mut self, vital: VitalId, delta: Vital) -> Vital {
        assert!(vital < self.size);

        let current_val = self.values[vital as usize];
        self.values[vital as usize] = (current_val - delta).max(0.0);
        self.values[vital as usize]
    }

    pub fn add(&mut self, vital: VitalId, delta: Vital) -> Vital {
        assert!(vital < self.size);

        self.values[vital as usize] += delta;
        self.values[vital as usize]
    }

    pub fn set(&mut self, vital: VitalId, value: Vital) -> Vital {
        assert!(vital < self.size);

        self.values[vital as usize] = value;
        self.values[vital as usize]

    }
}