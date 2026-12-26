use spell::model::context::SpellContext;

pub trait SpellExecution {
    type Error: std::error::Error;

    fn cast(&mut self, context: SpellContext) -> Result<(), Self::Error>;
}
