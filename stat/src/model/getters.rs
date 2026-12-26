use crate::model::Stat;

impl Stat {
    pub fn is_nullified(&self) -> bool {
        self.nullified_count > 0
    }

    pub(crate) fn clamp(&self, value: f64) -> f64 {
        value.clamp(
            self.min_value.unwrap_or(f64::NEG_INFINITY),
            self.max_value.unwrap_or(f64::INFINITY),
        )
    }

    /// The current value: `(base + sum) * product`, or zero if nullified,
    /// clamped to the stat's bounds.
    pub fn value(&self) -> f64 {
        let raw = if self.is_nullified() {
            0.0
        } else {
            (self.base + self.sum) * self.product
        };

        self.clamp(raw)
    }
}
