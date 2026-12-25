//! The ports a Docker publishes: its containers' own, and those of the
//! Swarm services behind the routing mesh.

use crate::docker::Docker;
use crate::port::{Port, Ports, Protocol};
use crate::services::Services;
use crate::sockets::Sockets;
use serde_json::Value;
use std::io;

pub(crate) struct Published;

impl Published {
    /// Everything published now, by this Docker or by the Swarm it is in.
    pub(crate) fn now(
        docker: &Docker,
        sockets: &Sockets,
        services: &mut Services,
    ) -> io::Result<Ports> {
        let mut ports = Self::by_containers(&docker.get("/containers/json")?);
        for network in
            Self::ingress(&docker.get("/networks?filters=%7B%22scope%22%3A%5B%22swarm%22%5D%7D")?)
        {
            // A worker may not list services, but every box of a Swarm is
            // told who is behind the routing mesh.
            let seen = docker.get(&format!("/networks/{network}?verbose=true"))?;
            services.saw(Self::by_services(&seen, sockets));
        }
        ports.extend(services.now(sockets));
        Ok(ports)
    }

    /// What `docker ps` shows as published, except on the loopback address,
    /// which is a wish to stay on the box.
    fn by_containers(listed: &Value) -> Ports {
        let ports = listed.as_array().into_iter().flatten();
        let ports = ports.filter_map(|one| one["Ports"].as_array()).flatten();
        ports.filter_map(Self::by_container).collect()
    }

    fn by_container(port: &Value) -> Option<Port> {
        let address = port["IP"].as_str().unwrap_or_default();
        if address.starts_with("127.") || address == "::1" {
            return None;
        }
        Port::new(
            Protocol::parse(port["Type"].as_str()?)?,
            u16::try_from(port["PublicPort"].as_u64()?).ok()?,
        )
    }

    /// The routing mesh's network, which has any name.
    fn ingress(listed: &Value) -> Vec<String> {
        let networks = listed.as_array().into_iter().flatten();
        let ingress = networks.filter(|one| one["Ingress"] == true);
        ingress
            .filter_map(|one| one["Id"].as_str().map(str::to_owned))
            .collect()
    }

    /// Docker writes a service's port as `Target: 80, Publish: 8080` and
    /// leaves the protocol out, so what listens in its namespace says it.
    fn by_services(network: &Value, sockets: &Sockets) -> Vec<Port> {
        let services = network["Services"].as_object().into_iter().flatten();
        let lines = services
            .filter_map(|(_, one)| one["Ports"].as_array())
            .flatten();
        let numbers =
            lines.filter_map(|line| line.as_str()?.rsplit_once("Publish: ")?.1.parse().ok());
        numbers
            .flat_map(|number| Protocol::both().map(|protocol| Port::new(protocol, number)))
            .flatten()
            .filter(|port| sockets.has(*port))
            .collect()
    }
}

#[cfg(test)]
mod tests;
