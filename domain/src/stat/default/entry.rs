use model::stat::modifier::ModifierDefinition;
use smallvec::SmallVec;

pub struct ModifierEntry<K> {
    pub(crate) definition: ModifierDefinition,
    pub(crate) stacks: usize,
    pub(crate) affected_stats: SmallVec<[K; 4]>,
}

impl<K> ModifierEntry<K> {
    pub fn new(
        definition: ModifierDefinition,
        stacks: usize,
        affected_stats: SmallVec<[K; 4]>,
    ) -> Self {
        Self {
            definition,
            stacks,
            affected_stats,
        }
    }
}
