use crate::model::Stat;

pub mod rpg;

pub trait StatStorage<K> {
    fn get_value(&self, key: K) -> Option<f64>;
    fn get_stat_mut(&mut self, key: K) -> Option<&mut Stat>;
}
