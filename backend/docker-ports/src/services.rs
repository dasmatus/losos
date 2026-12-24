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
mod tests {
    use super::*;

    #[test]
    fn a_port_docker_forgets_for_a_moment_stays() {
        let (old, new) = (
            Port::parse("tcp/80").unwrap(),
            Port::parse("tcp/81").unwrap(),
        );
        let both = Sockets::of(&[("tcp/80", 0), ("tcp/81", 0)]);
        let mut services = Services::default();
        services.saw(vec![old]);
        assert_eq!(services.now(&both), [old]);
        services.saw(vec![new]);
        assert_eq!(services.now(&both), [old, new]);
        assert_eq!(services.now(&Sockets::of(&[("tcp/81", 0)])), [new]);
    }

    #[test]
    fn a_port_docker_forgets_for_good_goes() {
        let port = Port::parse("tcp/80").unwrap();
        let held = Sockets::of(&[("tcp/80", 0)]);
        let mut services = Services::default();
        services.saw(vec![port]);
        assert_eq!(
            (0..30).filter(|_| !services.now(&held).is_empty()).count(),
            14
        );
    }
}
