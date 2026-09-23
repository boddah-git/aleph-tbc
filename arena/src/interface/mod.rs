use std::fmt::Error;

use spell::model::context::SpellContext;

use crate::model::Arena;

pub trait SpellExecution {
    fn cast(ctx: SpellContext, arena: Arena) -> Result<(), Error>;
}
