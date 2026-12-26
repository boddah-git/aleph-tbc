use std::fmt::Error;

use spell::model::context::SpellContext;

use crate::model::TBCArena;

pub trait SpellExecution {
    fn cast(ctx: SpellContext) -> Result<(), Error>;
}
