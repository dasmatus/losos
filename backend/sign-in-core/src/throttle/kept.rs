use super::Throttle;

impl Throttle {
    /// How many keys are kept.
    pub(crate) fn kept(&self) -> usize {
        self.records.len()
    }
}
