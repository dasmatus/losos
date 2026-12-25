//! Which box holds which addresses.

use super::Boxes;

impl Boxes {
    pub(super) fn claim(
        &mut self,
        id: &str,
        conn: &quinn::Connection,
        range: (u16, u16),
    ) -> Option<u16> {
        if let Some(old) = self.by_id.remove(id) {
            old.close(2u32.into(), b"replaced");
        }
        let port = (range.0..=range.1).find(|p| !self.ports.contains(p))?;
        self.ports.insert(port);
        self.by_id.insert(id.to_string(), conn.clone());
        Some(port)
    }

    pub(super) fn release(&mut self, id: &str, conn: &quinn::Connection, port: u16) {
        self.ports.remove(&port);
        if self
            .by_id
            .get(id)
            .is_some_and(|c| c.stable_id() == conn.stable_id())
        {
            self.by_id.remove(id);
        }
    }
}
