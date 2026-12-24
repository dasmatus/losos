//! The Swarm's join exchange over hivemind: boxes paired over hivemind find
//! each other's Swarm and join it, with no token pasted and no edge. Each pass writes this box's [`Offer`], signed with its mesh key, into a
//! hivemind folder of its own, reads every other box's, keeps the fresh
//! ones signed by a trusted key, and does what [`Offer::plan`] says.

use super::mesh::Mesh;
use super::offer::{Offer, Step};
use super::{Account, Daemon, Engine, Swarm};
use crate::autoprovision::{Mesh as Mirror, MIRROR_BOX_ENV, MIRROR_KEYS_ENV};
use crate::mesh_folder::MeshFolder;
use crate::mesh_sign::{MeshKey, Seal};
use anyhow::Context as _;

mod node;

/// One box's side of the exchange: its folder, name, key and engine.
pub struct HiveSwarm {
    folder: MeshFolder,
    box_name: String,
    key: MeshKey,
    trusted: Vec<String>,
    engine: Daemon,
}

impl HiveSwarm {
    /// The variable modules/cluster.nix sets to hivemind's control socket
    /// when the box joins the Swarm over hivemind.
    fn socket_var() -> &'static str {
        "LOSOS_SWARM_HIVEMIND"
    }

    /// How long an offer counts after it was signed: boxes write theirs
    /// every pass, so an older one is from a box that went away.
    fn fresh_secs() -> i64 {
        180
    }

    /// How often a pass runs.
    fn every() -> std::time::Duration {
        std::time::Duration::from_secs(20)
    }

    /// The exchange as the environment sets it, `None` when it is off.
    ///
    /// # Errors
    /// The exchange is on but the mesh key cannot be read.
    pub fn from_env() -> anyhow::Result<Option<Self>> {
        let Some(socket) = std::env::var_os(Self::socket_var()) else {
            return Ok(None);
        };
        let key_file = std::env::var_os("LOSOS_MESH_KEY_FILE")
            .context("the Swarm exchange needs the mesh key (LOSOS_MESH_KEY_FILE)")?;
        let key = MeshKey::from_hex(&std::fs::read_to_string(key_file)?)?;
        let mut trusted = Mirror::keys_from(std::env::var(MIRROR_KEYS_ENV).ok().as_deref());
        trusted.push(key.public());
        Ok(Some(Self {
            folder: MeshFolder::named(socket, "losos swarm folder v1", "losos swarm key v1"),
            box_name: std::env::var(MIRROR_BOX_ENV).unwrap_or_else(|_| "mesh-box".into()),
            key,
            trusted,
            engine: Daemon::of(Account::Mesh),
        }))
    }

    /// Run passes on a thread of their own for the life of the daemon.
    pub fn start() {
        let exchange = match Self::from_env() {
            Ok(Some(exchange)) => exchange,
            Ok(None) => return,
            Err(e) => {
                tracing::warn!(error = ?e, "the Swarm exchange over hivemind cannot start");
                return;
            }
        };
        let spawned = std::thread::Builder::new()
            .name("lososd-swarm".into())
            .spawn(move || exchange.run());
        if let Err(e) = spawned {
            tracing::error!(error = ?e, "could not start the Swarm exchange thread");
        }
    }

    fn run(&self) {
        let mut last = String::new();
        loop {
            let said = match self.pass(Self::now()) {
                Ok(said) => said,
                Err(e) => format!("the Swarm exchange failed: {e:#}"),
            };
            if said != last {
                tracing::info!("swarm: {said}");
                last = said;
            }
            std::thread::sleep(Self::every());
        }
    }

    fn now() -> i64 {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |since| {
                i64::try_from(since.as_secs()).unwrap_or(i64::MAX)
            })
    }

    /// One pass: write this box's offer, read the others', act.
    ///
    /// # Errors
    /// The engine or hivemind does not answer, or a join is refused.
    pub fn pass(&self, now: i64) -> anyhow::Result<String> {
        let swarm = self.engine.swarm()?;
        // Share first: a write to a folder hivemind was not told is shared
        // makes it a person's hive, and every later share is refused.
        let boxes = self.folder.boxes()?;
        if matches!(swarm, Swarm::Manager { .. }) {
            if let Err(e) = self.engine.prune_ghosts() {
                tracing::warn!(error = ?e, "swarm: a dead entry could not be cleared");
            }
        }
        let mine = self.own_offer(&swarm);
        let text = mine.text()?;
        let path = format!("{}/swarm", self.box_name);
        self.folder.write(&path, &text)?;
        let seal = self.key.seal(&text, &self.box_name, now);
        self.folder.write(&format!("{path}.sig"), &seal)?;
        let heard = self.heard(now, boxes)?;
        self.tend_nodes(&swarm, &mine, &heard);
        let step = Offer::plan(&self.box_name, &mine, &swarm, &heard);
        self.act(step, heard.len())
    }

    /// Do what the plan says, and say what was done.
    fn act(&self, step: Step, heard: usize) -> anyhow::Result<String> {
        let advertise = Mesh::detect_advertise_addr().context("no LAN address to advertise")?;
        let (managers, token, as_manager, moved) = match step {
            Step::Stay => return Ok(format!("in the Swarm ({heard} boxes heard)")),
            Step::Wait { starter } => {
                return Ok(format!("waiting for {starter} to start the Swarm"))
            }
            Step::Init => {
                self.engine.swarm_init(&advertise)?;
                return Ok(format!("started a Swarm, advertising {advertise}"));
            }
            Step::Join {
                managers,
                token,
                as_manager,
            } => (managers, token, as_manager, false),
            Step::Move {
                managers,
                token,
                as_manager,
            } => (managers, token, as_manager, true),
        };
        if moved {
            self.engine.swarm_leave()?;
        }
        self.engine
            .swarm_join_token(&managers, &token, &advertise)?;
        let role = if as_manager { "manager" } else { "worker" };
        let left = if moved {
            "left its own empty Swarm and "
        } else {
            ""
        };
        Ok(format!(
            "{left}joined the Swarm at {} as a {role}",
            managers.join(",")
        ))
    }

    /// Every other box's offer that is signed by a trusted key, names the
    /// box it sits under, and was signed in the last few minutes.
    fn heard(&self, now: i64, boxes: Vec<String>) -> anyhow::Result<Vec<(String, Offer)>> {
        let mut heard = Vec::new();
        for name in boxes {
            if name == self.box_name {
                continue;
            }
            let path = format!("{name}/swarm");
            let Some(text) = self.folder.read(&path)? else {
                continue;
            };
            let seal = self.folder.read(&format!("{path}.sig"))?;
            let Ok(signed) = Seal::verify(seal.as_deref(), &text, &self.trusted) else {
                tracing::debug!(box_name = %name, "swarm: an offer that does not verify");
                continue;
            };
            let fresh =
                signed.check_time(now, None).is_ok() && signed.at >= now - Self::fresh_secs();
            if signed.box_name != name || !fresh {
                continue;
            }
            if let Some(offer) = Offer::parse(&text) {
                heard.push((name, offer));
            }
        }
        Ok(heard)
    }
}
