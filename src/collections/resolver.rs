use crate::collections::{invocation::CollectionInvocation, models::CollectionCommand};

pub struct CollectionResolver;

impl CollectionResolver {
    pub fn resolve<'a>(
        invocation: &CollectionInvocation,
        collection: &'a super::models::Collection,
    ) -> anyhow::Result<&'a CollectionCommand> {
        collection
            .commands
            .get(&invocation.command)
            .ok_or_else(|| anyhow::anyhow!("Unknown command: {}", invocation.command))
    }
}
