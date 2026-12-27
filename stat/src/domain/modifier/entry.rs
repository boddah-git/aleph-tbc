use crate::model::modifier::ModifierDefinition;

pub struct ModifierEntry {
    pub(crate) definition: ModifierDefinition,
    pub(crate) stacks: usize,
}
