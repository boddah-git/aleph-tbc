use crate::model::Stat;

pub mod default;

pub trait StatStorage<K> {
    fn get_value(&self, key: K) -> f64;
    fn get_stat_mut(&mut self, key: K) -> &mut Stat;
}
