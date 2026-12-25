//! The Swarm's join exchange: boxes paired over hivemind join one Swarm with
//! no token pasted and no edge. Each pass writes this box's [`Offer`], signed
//! with its mesh key, into a hivemind folder of its own, reads every other
//! box's, keeps the fresh ones a trusted key signed, and acts on them.

use super::mesh::Mesh;
use super::{Account, Daemon, Engine, Step, Swarm};
use crate::autoprovision::{Mesh as Mirror, MIRROR_BOX_ENV, MIRROR_KEYS_ENV};
use crate::mesh_folder::MeshFolder;
use crate::mesh_sign::MeshKey;
use anyhow::Context as _;

mod heard;
mod node;
mod rescue;
mod unfinished;

pub(in crate::docker) use unfinished::Unfinished;

/// One box's side of the exchange: its folder, name, key and engine.
pub struct HiveSwarm {
    folder: MeshFolder,
    box_name: String,
    key: MeshKey,
    trusted: Vec<String>,
    engine: Daemon,
    unfinished: Unfinished,
}

impl HiveSwarm {
    /// The variable modules/cluster.nix sets to hivemind's control socket
    /// when the box joins the Swarm over hivemind.
    fn socket_var() -> &'static str {
        "LOSOS_SWARM_HIVEMIND"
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
            unfinished: Unfinished::default(),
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
        let step = self.step(&mine, &swarm, &heard, now)?;
        if let (Step::Stay, Swarm::Other { word }) = (&step, &swarm) {
            return Ok(format!("not in the Swarm yet, Docker says {word}"));
        }
        self.act(&step, heard.len())
    }

    /// Do what the plan says, and say what was done.
    fn act(&self, step: &Step, heard: usize) -> anyhow::Result<String> {
        let advertise = Mesh::detect_advertise_addr().context("no LAN address to advertise")?;
        match step {
            Step::Stay | Step::Wait { .. } => {}
            Step::Init => self.engine.swarm_init(&advertise)?,
            Step::Join {
                managers, token, ..
            } => self.join(managers, token, &advertise)?,
            Step::Move {
                managers, token, ..
            } => {
                self.engine.leave_mesh()?;
                self.join(managers, token, &advertise)?;
            }
        }
        Ok(step.said(heard, &advertise))
    }

    /// Join, and take note when Docker answers with an error.
    fn join(&self, managers: &[String], token: &str, advertise: &str) -> anyhow::Result<()> {
        self.engine
            .swarm_join_token(managers, token, advertise)
            .inspect_err(|_| self.unfinished.join_failed())
    }
}
