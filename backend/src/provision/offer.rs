//! Answering an edge's DISCOVER (`modules/netboot-offer.nix`): offer the image
//! this box has, and build a new one when its configuration tree moved on.
//! The settings go only to the edge this box already uses, and only when that
//! edge is on a private network.

use std::net::{IpAddr, Ipv4Addr, ToSocketAddrs as _, UdpSocket};
use std::os::fd::AsFd as _;
use std::path::{Path, PathBuf};

use anyhow::{bail, Context as _};
use losos_edge_core::PathEnv;
use losos_edge_graph::Who;
use losos_gateway_core::installs::{Discover, Image, Lease, Offer};
use losos_state_core::autoprovision::Own;
use serde_json::json;

use crate::edge_call::EdgeCall;
use crate::io_backend::env_or;
use crate::mesh_sign::MeshKey;

use super::image::OwnImage;

/// What the unit's environment names.
pub struct ImageOffer {
    /// The box's configuration repository.
    repo: PathBuf,
    image: OwnImage,
    edge: String,
    id: String,
    host_name: String,
    token: String,
    key: MeshKey,
}

impl ImageOffer {
    /// Read the packets on stdin, and answer when one is a DISCOVER.
    ///
    /// # Errors
    /// The edge did not take the offer, or the image did not build.
    pub fn answer_discover() -> anyhow::Result<()> {
        if !Self::heard(&UdpSocket::from(
            std::io::stdin().as_fd().try_clone_to_owned()?,
        ))? {
            return Ok(());
        }
        let Some(offer) = Self::read()? else {
            tracing::info!("this box uses no edge now, so it offers no image");
            return Ok(());
        };
        offer.answer()
    }

    /// Take every packet that waits. Whether one was a DISCOVER.
    pub(super) fn heard(socket: &UdpSocket) -> std::io::Result<bool> {
        socket.set_nonblocking(true)?;
        let mut packet = [0; 128];
        let mut heard = false;
        loop {
            match socket.recv_from(&mut packet) {
                Ok((size, _)) => heard |= Discover::is_in(&packet[..size]),
                Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => return Ok(heard),
                Err(error) => return Err(error),
            }
        }
    }

    /// The gateway of this box's own network that lososd noted, else the edge
    /// the box uses.
    fn edge() -> String {
        let line = |file: String, name: &str| {
            let text = std::fs::read_to_string(file).unwrap_or_default();
            let value = text.lines().find_map(|line| {
                let (key, value) = line.split_once('=')?;
                (key == name).then(|| value.trim().to_string())
            });
            value.filter(|value| !value.is_empty())
        };
        let note = env_or("LOSOS_SWARM_GATEWAY_NOTE", "/run/losos/swarm-gateway.env");
        let path = env_or("LOSOS_EDGE_PATH_FILE", "/run/losos/edge-path.env");
        line(note, "LOSOS_SWARM_GATEWAY_URL")
            .or_else(|| line(path, PathEnv::Url.as_str()))
            .unwrap_or_default()
    }

    /// `None` on a box that uses no edge, or never registered with one.
    fn read() -> anyhow::Result<Option<Self>> {
        let edge = Self::edge();
        let token = std::fs::read_to_string(env_or("LOSOS_NETBOOT_TOKEN_FILE", ""));
        let (false, Ok(token)) = (edge.is_empty(), token) else {
            return Ok(None);
        };
        let key = std::fs::read_to_string(env_or("LOSOS_MESH_KEY_FILE", ""))
            .context("reading the mesh signing key")?;
        let repo = PathBuf::from(env_or("LOSOS_NETBOOT_REPO", "/etc/nixos"));
        Ok(Some(Self {
            image: OwnImage::of(repo.clone()),
            repo,
            edge,
            id: env_or("LOSOS_NETBOOT_BOX", ""),
            host_name: env_or("LOSOS_NETBOOT_HOSTNAME", ""),
            token: token.trim().to_string(),
            key: MeshKey::from_hex(&key)?,
        }))
    }

    fn answer(&self) -> anyhow::Result<()> {
        let address = Self::own_address(&self.edge)?;
        let lease = self.lease()?;
        self.send(self.image.at(address), &lease)?;
        if !self.image.renew()? {
            return Ok(());
        }
        let image = self.image.at(address);
        anyhow::ensure!(image.is_some(), "the image that was built is not one");
        self.send(image, &lease)
    }

    /// This box's address on the edge's network. An edge that is not on a
    /// private network gets no settings.
    pub(super) fn own_address(edge: &str) -> anyhow::Result<Ipv4Addr> {
        let (scheme, rest) = edge.split_once("://").context("not an edge's address")?;
        let host = rest.split('/').next().unwrap_or(rest);
        let port = if scheme == "https" { 443 } else { 80 };
        let found = host
            .to_socket_addrs()
            .or_else(|_| (host, port).to_socket_addrs());
        let near = |ip: &Ipv4Addr| ip.is_private() || ip.is_link_local();
        for server in found.with_context(|| format!("looking up {host}"))? {
            let IpAddr::V4(ip) = server.ip() else {
                continue;
            };
            if near(&ip) {
                let socket = UdpSocket::bind("0.0.0.0:0")?;
                socket.connect(server)?;
                if let IpAddr::V4(own) = socket.local_addr()?.ip() {
                    return Ok(own);
                }
            }
        }
        bail!("{edge} is not an edge of this box's own network, so it gets no settings")
    }

    /// The settings every box shares, signed by this one.
    fn lease(&self) -> anyhow::Result<Lease> {
        let file = self.repo.join("modules/overrides.nix");
        let text = std::fs::read_to_string(&file)
            .with_context(|| format!("reading {}", file.display()))?;
        let shared = Own::leave_out(&text);
        let at = chrono::Utc::now().timestamp();
        Ok(Lease::build()
            .seal(self.key.seal(&shared, &self.id, at))
            .overrides(shared)
            .key(self.key.public())
            .done())
    }

    fn send(&self, image: Option<Image>, lease: &Lease) -> anyhow::Result<()> {
        let curl = env_or("LOSOS_CURL", "curl");
        let who = Who::new(&self.id, &self.token);
        let offer = Offer::build().image(image).lease(lease.clone()).done();
        let body = json!({ "hostname": self.host_name, "offer": offer });
        let (status, said) = EdgeCall::new(Path::new(&curl), &self.edge, who).run(
            "POST",
            "/netboot/offer",
            Some(body),
        )?;
        let said = String::from_utf8_lossy(&said);
        anyhow::ensure!(status == 200, "{} answered {status}: {said}", self.edge);
        Ok(())
    }
}
