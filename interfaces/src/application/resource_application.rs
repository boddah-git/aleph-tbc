pub enum ResourceAction<T> {
    Consume(T),
    Restore(T),
    Reset,
}

pub trait ResourceApplication {
    type Value;
}
