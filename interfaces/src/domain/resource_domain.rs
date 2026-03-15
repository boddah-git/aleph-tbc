use model::combatant::Combatant;

pub trait ResourceDomain {
    type Value;

    fn consume(&self, target: &mut Combatant, value: Self::Value) -> Self::Value;
    fn restore(&self, target: &mut Combatant, value: Self::Value) -> Self::Value;
    fn reset(&self, target: &mut Combatant) -> Self::Value;
}
