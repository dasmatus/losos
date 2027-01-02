//! The `org.losos1` D-Bus service.
//!
//! Each method returns the JSON document of the same-named `losos-ctl`
//! subcommand as a single string — no framing, no trailing newline (the CLI
//! adds that when printing). Rejected calls come back as
//! `org.losos1.Error.Failed` carrying the message.
//!
//! There is no authorization code here on purpose: access is decided by the
//! system-bus policy shipped in `modules/daemon.nix` (root always, plus the
//! `losos` group). Adding a second check here would let the two drift.

use crate::facade::{BUS_NAME, OBJECT_PATH};
use crate::io_backend::IoLosos;
use crate::losos::{
    cmd_apply, cmd_change, cmd_config, cmd_config_update, cmd_factory_reset, cmd_grow, cmd_options,
    cmd_recovery, cmd_set_password, cmd_settings, cmd_state, cmd_status, EdgeLink,
};
use crate::model::Mode;
use crate::overrides::Overrides;
use zbus::{connection::Connection, fdo, interface};

/// The exported object.
///
/// Its backend is a clone of the daemon's one [`IoLosos`], so the lock inside
/// serializes bus calls against HTTP calls and against the rebuild watchers.
/// Writes are already atomic at the filesystem level, but two concurrent
/// `apply`s could otherwise interleave their read-modify-write of the state
/// file.
pub struct Control {
    backend: IoLosos,
}

/// Run a command and turn its result into a D-Bus reply.
///
/// Any error becomes `org.losos1.Error.Failed`, which is what the facade
/// renders to the user. Unlike the HTTP surface this keeps the full context
/// chain: the bus is reachable only by root and the `losos` group.
fn reply(
    backend: &IoLosos,
    f: impl FnOnce(&mut IoLosos) -> anyhow::Result<serde_json::Value>,
) -> fdo::Result<String> {
    match backend.serialized(f) {
        Ok(v) => Ok(v.to_string()),
        Err(e) => Err(fdo::Error::Failed(format!("{e:#}"))),
    }
}

#[interface(name = "org.losos.Control1")]
impl Control {
    /// Current mode and sharing flag.
    fn state(&self) -> fdo::Result<String> {
        reply(&self.backend, cmd_state)
    }

    /// The user-tunable `losos.*` settings.
    fn settings(&self) -> fdo::Result<String> {
        reply(&self.backend, cmd_settings)
    }

    /// Rebuild progress.
    fn status(&self) -> fdo::Result<String> {
        reply(&self.backend, cmd_status)
    }

    /// What the last scan for an edge gateway found.
    fn edge(&self) -> fdo::Result<String> {
        reply(&self.backend, EdgeLink::document)
    }

    /// Switch sharing posture and rebuild.
    fn change(&self, mode: &str) -> fdo::Result<String> {
        let Some(mode) = Mode::parse(mode) else {
            return Err(fdo::Error::Failed(
                "mode must be 'local' or 'mesh'".to_string(),
            ));
        };
        reply(&self.backend, |b| cmd_change(b, mode))
    }

    /// Replace `overrides.nix` and rebuild.
    fn apply(&self, nix_code: &str) -> fdo::Result<String> {
        let code = Overrides::new(nix_code).check_apply();
        let code = code.map_err(|e| fdo::Error::Failed(e.to_string()))?;
        reply(&self.backend, |b| cmd_apply(b, code))
    }

    /// Soft factory reset.
    fn factory_reset(&self) -> fdo::Result<String> {
        reply(&self.backend, cmd_factory_reset)
    }

    /// Extend `/persist` into the volume group's free extents, online.
    ///
    /// Unlike `change` and `apply` this does not rebuild anything and returns
    /// only when the resize is done — it is three short-lived commands, not a
    /// supervised job, so there is no job id to hand back.
    fn grow(&self) -> fdo::Result<String> {
        reply(&self.backend, cmd_grow)
    }

    /// Replace the owner's password: the one LosOS Login checks, and their
    /// LosOS Repos account's.
    ///
    /// The password is a method argument rather than a command-line one on
    /// purpose: a D-Bus message body is delivered to this process and nowhere
    /// else, while `/proc/<pid>/cmdline` is world-readable. The facade CLI
    /// keeps that property by reading the password from stdin.
    ///
    /// Like `grow`, this is synchronous and rebuilds nothing, so there is no
    /// job id to hand back.
    fn set_password(&self, user: &str, password: &str) -> fdo::Result<String> {
        reply(&self.backend, |b| {
            use crate::losos::Losos;
            let mut out = cmd_set_password(b, user, password)?;
            let owner = if user == crate::setup::DEFAULT_ADMIN_USER {
                b.load_state()?.into_owner()
            } else {
                None
            };
            match owner {
                Some(owner) => {
                    let secret = crate::setup::validate_password(password)
                        .map_err(|e| anyhow::anyhow!(e))?;
                    crate::people::People::from_env().set_password(&owner, &secret)?;
                }
                None => out["changed"] = serde_json::Value::Bool(false),
            }
            Ok(out)
        })
    }

    /// The appliance recovery code, minted on the first call.
    ///
    /// A read with a side effect exactly once, which is why it is a method and
    /// not a property: zbus caches properties and emits change signals for
    /// them, and a changed-signal carrying this value would broadcast it to
    /// every bus client the policy admits rather than to the one that asked.
    fn recovery(&self) -> fdo::Result<String> {
        reply(&self.backend, cmd_recovery)
    }

    /// Every `losos.*` option the box declares, with what `overrides.nix`
    /// sets — the document the admin UI's Advanced pane is drawn from.
    fn options(&self) -> fdo::Result<String> {
        reply(&self.backend, cmd_options)
    }

    /// The configuration repository: where it is on LosOS Repos, the branch
    /// head, the last commits, how the last sync went.
    fn config(&self) -> fdo::Result<String> {
        reply(&self.backend, cmd_config)
    }

    /// Sync with LosOS Repos now, then the same document as `Config`.
    fn config_sync(&self) -> fdo::Result<String> {
        match self.backend.sync_config() {
            Ok(document) => Ok(document.to_string()),
            Err(e) => Err(fdo::Error::Failed(format!("{e:#}"))),
        }
    }

    /// Move /etc/nixos to the published branch's newest tree, keeping this
    /// box's own files, then the same document as `Config`. Run by
    /// `nixos-upgrade.service` before the nightly build (modules/updates.nix).
    fn config_update(&self) -> fdo::Result<String> {
        reply(&self.backend, cmd_config_update)
    }
}

/// Claim the well-known name and export the control object, with
/// replace-existing and do-not-queue: a restarted daemon must take the name
/// over at once rather than queue behind a stale owner.
/// # Errors
/// When the bus or the name cannot be had.
pub async fn serve(backend: IoLosos) -> anyhow::Result<Connection> {
    let control = Control { backend };

    let conn = zbus::connection::Builder::system()
        .map_err(|e| anyhow::anyhow!("cannot connect to the system bus: {e}"))?
        .serve_at(OBJECT_PATH, control)?
        .name(BUS_NAME)
        .map_err(|e| {
            anyhow::anyhow!(
                "could not acquire {BUS_NAME} on the system bus ({e}); \
                 does the dbus policy ship (services.dbus.packages)?"
            )
        })?
        .build()
        .await
        .map_err(|e| {
            anyhow::anyhow!(
                "could not acquire {BUS_NAME} on the system bus ({e}); \
                 does the dbus policy ship (services.dbus.packages)?"
            )
        })?;

    tracing::info!(bus = BUS_NAME, path = OBJECT_PATH, "D-Bus service exported");
    Ok(conn)
}
