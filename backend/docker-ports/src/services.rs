//! The ports of Swarm services, remembered for a moment. While a service
//! changes its ports, Docker names its old ones or its new ones, by chance.

use crate::port::Port;
use crate::sockets::Sockets;
use std::collections::BTreeMap;

/// Each port and how many more reports it is good for.
#[derive(Debug, Default)]
pub(crate) struct Services(BTreeMap<Port, u8>);

impl Services {
    pub(crate) fn saw(&mut self, ports: Vec<Port>) {
        self.0.extend(ports.into_iter().map(|port| (port, 15)));
    }

    /// What services publish now. A port nobody listens on is gone at once.
    pub(crate) fn now(&mut self, sockets: &Sockets) -> Vec<Port> {
        self.0.retain(|port, left| {
            *left = left.saturating_sub(1);
            *left > 0 && sockets.has(*port)
        });
        self.0.keys().copied().collect()
    }
}

#[cfg(test)]
mod tests;
