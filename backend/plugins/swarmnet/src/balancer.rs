//! What Docker asks IPVS for, as nftables rules.
//!
//! A new connection to a service's address, or one Docker marked because it
//! came in on a published port, goes to the service's tasks in turn. The
//! answer comes back through the same sandbox, so it leaves masqueraded.

use crate::network::{Network, Service};
use std::fmt::Write;

/// The rules of one network's load balancing sandbox.
#[derive(Debug, Clone, Copy)]
pub struct Balancer<'a>(pub &'a Network);

impl Balancer<'_> {
    /// The table for `nft -f`, replacing the one that is there.
    #[must_use]
    pub fn render(self) -> String {
        let mut rules = String::new();
        for service in &self.0.services {
            if let Some(target) = Self::target(service) {
                let _ = writeln!(rules, "    {} dnat to {target}", self.matching(service));
            }
        }
        format!(
            "table ip losos_lb\n\
             delete table ip losos_lb\n\
             table ip losos_lb {{\n\
             \x20 chain pre {{\n\
             \x20   type nat hook prerouting priority -110;\n\
             {rules}\
             \x20 }}\n\
             \x20 chain post {{\n\
             \x20   type nat hook postrouting priority 90;\n\
             \x20   oifname \"eth0\" ct status dnat masquerade\n\
             \x20 }}\n\
             }}\n"
        )
    }

    /// Published ports arrive marked by Docker; the rest by address.
    fn matching(self, service: &Service) -> String {
        if self.0.ingress {
            format!("meta mark {}", service.mark)
        } else {
            format!("ip daddr {}", service.vip)
        }
    }

    /// The tasks in turn, or nothing when none runs.
    fn target(service: &Service) -> Option<String> {
        match service.tasks.as_slice() {
            [] => None,
            [only] => Some(only.to_string()),
            many => {
                let turns: Vec<String> = many
                    .iter()
                    .enumerate()
                    .map(|(turn, task)| format!("{turn} : {task}"))
                    .collect();
                Some(format!(
                    "numgen inc mod {} map {{ {} }}",
                    many.len(),
                    turns.join(", ")
                ))
            }
        }
    }
}

#[cfg(test)]
#[path = "balancer_tests.rs"]
mod tests;
