//! One name, one volume, though every box may make one.

use std::time::Duration;

use crate::placing::Places;
use crate::record::Record;

impl Places {
    /// Make the volume. Each box looks at the others once its own copies
    /// are there, so of two that make one name at least one sees the other
    /// and takes its own back: `None`, after a pause of random length.
    /// # Errors
    /// Those of [`Places::create`].
    pub async fn claim(
        &self,
        name: &str,
        blocks: u64,
        copies: usize,
    ) -> anyhow::Result<Option<Record>> {
        let made = self.create(name, blocks, copies).await?;
        let alone = match self.find(name).await {
            Ok((there, _)) => there.is_some_and(|there| there.id == made.id),
            Err(_) => false,
        };
        if alone {
            return Ok(Some(made));
        }
        tracing::info!("{name}: another box makes it too");
        self.drop_copies(&made).await;
        let first = made.id.bytes().next().map_or(0, u64::from);
        tokio::time::sleep(Duration::from_millis(first * 10)).await;
        Ok(None)
    }
}
