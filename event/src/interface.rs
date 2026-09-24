pub trait EventBus {
    type Event;

    fn emit(&mut self, event: Self::Event);
    fn peek(&self) -> Option<&Self::Event>;
    fn acknowledge(&mut self);
    fn history(&self) -> impl Iterator<Item = &Self::Event>;
}
