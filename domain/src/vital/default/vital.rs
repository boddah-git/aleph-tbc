use std::cmp;

type Vital = u32;

#[derive(Debug, PartialEq, Eq, Clone, Copy, Hash)]
pub struct DefaultVital {
    current: Vital,
    max: Vital
}

impl DefaultVital {
    pub fn new(max: Vital) -> Self {
        Self { current: max, max }
    }

    pub fn get(&self) -> Vital {
        self.current
    }

    pub fn max(&self) -> Vital {
        self.max
    }

    pub fn add(&mut self, value: Vital) -> Vital {
        self.current = cmp::min(self.current.saturating_add(value), self.max);
        self.current
    }

    pub fn sub(&mut self, value: Vital) -> Vital {
        self.current = self.current.saturating_sub(value);
        self.current
    }

    pub fn set(&mut self, value: Vital) -> Vital {
        self.current = cmp::min(value, self.max);
        self.current
    }
}