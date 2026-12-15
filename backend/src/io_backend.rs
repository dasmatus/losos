//! The real [`Losos`] implementation: files, environment, `systemd-run`.
//!
//! Every path is environment-overridable so the CLI can be driven against a
//! throwaway directory in tests without touching `/etc` or `/var`.
//!
//! Every file this module owns is written through [`atomic_write`] — a unique
//! temp file, fsynced, then renamed over the target. `state.json` and
//! `overrides.nix` both take that route: the appliance has no shell, so a
//! config truncated by a crash or by two concurrent writers would fail every
//! later rebuild with nobody able to log in and repair it.

use crate::losos::Losos;
use crate::model::State;
use crate::overrides::DEFAULT_OVERRIDES_NIX;
use crate::supervisor;
use anyhow::Context;
use std::io::Write;
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};

/// Where everything lives. Resolved once from the environment.
#[derive(Debug, Clone)]
pub struct Paths {
    /// `$LOSOS_STATE_DIR`, holding `state.json` and `rebuild.log`.
    pub state_dir: PathBuf,
    /// `$LOSOS_OVERRIDES` — replaced by `apply` / `factory-reset`, line-patched
    /// by `change --mode`. The only Nix file the control plane writes.
    pub overrides_file: PathBuf,
    /// `$LOSOS_FLAKE`, the flake reference rebuilds are made from.
    pub flake_ref: String,
    /// `$LOSOS_CONFIG_DIR`, the git repository the flake lives in
    /// (`crate::config_repo`). `overrides_file` is normally inside it.
    pub config_dir: PathBuf,
    /// `$LOSOS_OPTIONS_FILE`, the option document (`crate::options`).
    pub options_file: PathBuf,
}

pub(crate) fn env_or(key: &str, default: &str) -> String {
    std::env::var(key).unwrap_or_else(|_| default.to_string())
}

/// `N` bytes from the system's random source.
pub(crate) fn random_bytes<const N: usize>() -> anyhow::Result<[u8; N]> {
    ring::rand::generate(&ring::rand::SystemRandom::new())
        .map(|r| r.expose())
        .map_err(|_| anyhow::anyhow!("the system random source failed"))
}

/// Lowercase hex.
pub(crate) fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

impl Paths {
    /// Resolve from the environment, falling back to the appliance defaults.
    pub fn from_env() -> Self {
        Paths {
            state_dir: PathBuf::from(env_or("LOSOS_STATE_DIR", "/var/lib/losos")),
            overrides_file: PathBuf::from(env_or(
                "LOSOS_OVERRIDES",
                "/etc/nixos/modules/overrides.nix",
            )),
            flake_ref: env_or("LOSOS_FLAKE", "/etc/nixos#install"),
            config_dir: PathBuf::from(env_or(
                "LOSOS_CONFIG_DIR",
                crate::config_repo::DEFAULT_CONFIG_DIR,
            )),
            options_file: PathBuf::from(env_or(
                "LOSOS_OPTIONS_FILE",
                crate::options::DEFAULT_OPTIONS_FILE,
            )),
        }
    }

    pub fn state_file(&self) -> PathBuf {
        self.state_dir.join("state.json")
    }

    pub fn rebuild_log(&self) -> PathBuf {
        self.state_dir.join("rebuild.log")
    }

    /// The owner's own apps (`crate::user_apps`), beside the state.
    pub fn user_apps_file(&self) -> PathBuf {
        self.state_dir.join("user-apps.json")
    }

    /// One app's data. The id is checked (`user_apps::is_app_id`) before
    /// it gets here, so it is a file name.
    pub fn app_data_file(&self, id: &str) -> PathBuf {
        self.state_dir.join("user-apps").join(format!("{id}.json"))
    }

    /// One app's repository (`crate::app_repo`), bare, beside its data.
    /// The id is checked like [`Paths::app_data_file`]'s.
    pub fn app_repo_dir(&self, id: &str) -> PathBuf {
        self.state_dir.join("user-apps").join(format!("{id}.git"))
    }

    /// How the last configuration sync went (`crate::config_repo`).
    pub fn sync_report_file(&self) -> PathBuf {
        self.state_dir.join("config-sync.json")
    }

    /// How the last look at the published branch went (`cmd_config_update`).
    pub fn upstream_report_file(&self) -> PathBuf {
        self.state_dir.join("config-upstream.json")
    }

    /// How the last look at the mesh mirror went (`crate::autoprovision`).
    pub fn mesh_report_file(&self) -> PathBuf {
        self.state_dir.join("mesh-sync.json")
    }

    /// The git credential store for LosOS Repos, written from the bot token
    /// before each fetch or push. 0600, in the daemon's 0700 state directory.
    pub fn git_credentials_file(&self) -> PathBuf {
        self.state_dir.join("git-credentials")
    }

    /// The `Authorization` header curl reads for LosOS Repos's API, written
    /// from the bot token before each request so it is in no argv.
    pub fn git_header_file(&self) -> PathBuf {
        self.state_dir.join("git-auth")
    }

    /// Where an older build kept a LosOS Cloud app password for the pin
    /// picker; removed at start, since the picker asks over the socket now.
    pub fn retired_cloud_key_file(&self) -> PathBuf {
        self.state_dir.join("cloud-key")
    }

    /// The app store's aggregate (`/var/lib/losos/store/store.json` on a box).
    /// The Nix/quadlet worker reads it and one file per installed item.
    pub fn store_dir(&self) -> PathBuf {
        self.state_dir.join("store")
    }

    pub fn store_file(&self) -> PathBuf {
        self.store_dir().join("store.json")
    }

    /// The id comes from `store::validate_id` before it gets here, so it is
    /// one safe file name and cannot step out of `store/installed/`.
    pub fn store_installed_file(&self, id: &str) -> PathBuf {
        self.store_dir()
            .join("installed")
            .join(format!("{id}.json"))
    }
}

/// Distinguishes the temp files of concurrent writers within one process.
static TEMP_SEQ: AtomicU64 = AtomicU64::new(0);
/// Distinguishes rebuild jobs queued within the same second. Process-lifetime,
/// so it survives every clone of [`IoLosos`].
static JOB_SEQ: AtomicU64 = AtomicU64::new(0);

/// A temp path nobody else will pick: the pid separates processes, the counter
/// separates threads within one.
///
/// The old fixed `<name>.tmp` was the bug — two writers truncated and filled
/// the *same* temp file, then renamed it in turn, so the survivor could be a
/// blend of both payloads.
fn temp_path(path: &Path) -> PathBuf {
    let seq = TEMP_SEQ.fetch_add(1, Ordering::Relaxed);
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| "losos".to_string());
    path.with_file_name(format!(".{name}.{}.{seq}.tmp", std::process::id()))
}

/// Fill a fresh temp file and flush it to the disk itself.
///
/// `create_new` is what keeps `mode` honest: the file carries its permissions
/// from the moment it exists, instead of being created wide and narrowed after.
///
/// `owner`, when set, is applied through the open descriptor (`fchown`) before
/// the file is renamed into place. A path-based `chown` after the rename
/// follows symlinks, and in a directory someone else can write to that is a
/// way to make root hand them any file on the box.
fn fill_temp(tmp: &Path, content: &[u8], mode: u32, owner: Option<u32>) -> std::io::Result<()> {
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(mode)
        .open(tmp)?;
    if let Some(uid) = owner {
        std::os::unix::fs::fchown(&file, Some(uid), Some(uid))?;
    }
    file.write_all(content)?;
    // Without this the rename can land before the bytes do, and a power cut
    // between the two leaves a correctly named, empty config.
    file.sync_all()
}

/// Join `rel` onto `root` only when `rel` cannot walk out of `root`.
///
/// Absolute paths, `..`, `.` and other non-[`Component::Normal`] parts are
/// refused. The root is canonicalised, then the joined path is canonicalised
/// (when it already exists) and checked to stay under that root, before any
/// caller opens or creates it. The final name is not followed, so a write can
/// replace a last-component symlink instead of writing through it.
pub(crate) fn join_under(root: &Path, rel: impl AsRef<Path>) -> anyhow::Result<PathBuf> {
    let rel = rel.as_ref();
    let rel_text = rel
        .to_str()
        .ok_or_else(|| anyhow::anyhow!("path is not valid utf-8"))?;
    if rel_text.contains("..") {
        anyhow::bail!("refusing a path that leaves its directory");
    }
    if rel.is_absolute() {
        anyhow::bail!("path must be relative to the allowed directory");
    }
    if rel_text.is_empty()
        || rel_text
            .split(['/', '\\'])
            .any(|part| part.is_empty() || part == "." || part == "..")
    {
        anyhow::bail!("refusing a path that leaves its directory");
    }
    let rel = Path::new(rel_text);
    if rel.components().any(|c| !matches!(c, Component::Normal(_))) {
        anyhow::bail!("refusing a path that leaves its directory");
    }
    let root =
        std::fs::canonicalize(root).with_context(|| format!("resolving {}", root.display()))?;
    let mut at = root.clone();
    let mut parts = rel.components().peekable();
    while let Some(part) = parts.next() {
        let Component::Normal(seg) = part else {
            anyhow::bail!("refusing a path that leaves its directory");
        };
        at = at.join(seg);
        let last = parts.peek().is_none();
        if let Ok(real) = std::fs::canonicalize(&at) {
            if !real.starts_with(&root) {
                anyhow::bail!("refusing a path that leaves its directory");
            }
            if !last {
                at = real;
            }
        }
    }
    let file_path = std::fs::canonicalize(&at).unwrap_or_else(|_| at.clone());
    if !file_path.starts_with(&root) {
        anyhow::bail!("refusing a path that leaves its directory");
    }
    Ok(at)
}

fn confined_write_path(path: &Path) -> anyhow::Result<PathBuf> {
    let path_text = path
        .to_str()
        .ok_or_else(|| anyhow::anyhow!("path is not valid utf-8"))?;
    if path_text.contains("..") {
        anyhow::bail!("refusing a path that leaves its directory");
    }
    let path = PathBuf::from(path_text);
    let mut rel = PathBuf::new();
    let mut absolute = false;
    for c in path.components() {
        match c {
            Component::Prefix(_) | Component::RootDir => absolute = true,
            Component::Normal(n) => rel.push(n),
            Component::CurDir | Component::ParentDir => {
                anyhow::bail!("refusing a path that leaves its directory");
            }
        }
    }
    let root = if absolute {
        Path::new("/")
    } else {
        Path::new(".")
    };
    join_under(root, &rel)
}

/// Write `content` to `path` atomically, with `mode` on the resulting file and
/// `dir_mode` on any parent directory this call has to create.
pub(crate) fn write_atomically(
    path: &Path,
    content: &[u8],
    mode: u32,
    dir_mode: u32,
    owner: Option<u32>,
) -> anyhow::Result<()> {
    let path_text = path
        .to_str()
        .ok_or_else(|| anyhow::anyhow!("path is not valid utf-8"))?;
    if path_text.contains("..") {
        anyhow::bail!("refusing a path that leaves its directory");
    }
    let path = confined_write_path(Path::new(path_text))?;
    let dir = path
        .parent()
        .filter(|d| !d.as_os_str().is_empty())
        .ok_or_else(|| anyhow::anyhow!("path must name a file in a directory"))?;
    let root = std::fs::canonicalize(dir).unwrap_or_else(|_| dir.to_path_buf());
    let name = path
        .file_name()
        .ok_or_else(|| anyhow::anyhow!("path has no file name"))?;
    let path = root.join(name);
    // Canonicalise a real file, then require starts_with the parent. A last-
    // component symlink is left as the name so the rename replaces it.
    let file_path = match std::fs::symlink_metadata(&path) {
        Ok(m) if m.file_type().is_symlink() => path.clone(),
        Ok(_) => std::fs::canonicalize(&path).unwrap_or_else(|_| path.clone()),
        Err(_) => path.clone(),
    };
    if !file_path.starts_with(&root) {
        anyhow::bail!("refusing a path that leaves its directory");
    }
    let path = file_path;
    if let Some(dir) = path.parent().filter(|d| !d.as_os_str().is_empty()) {
        std::fs::DirBuilder::new()
            .recursive(true)
            .mode(dir_mode)
            .create(dir)
            .with_context(|| format!("creating {}", dir.display()))?;
    }

    let tmp = temp_path(&path);
    if let Err(e) = fill_temp(&tmp, content, mode, owner) {
        let _ = std::fs::remove_file(&tmp);
        return Err(anyhow::Error::new(e).context(format!("writing {}", tmp.display())));
    }
    if let Err(e) = std::fs::rename(&tmp, &path) {
        let _ = std::fs::remove_file(&tmp);
        return Err(anyhow::Error::new(e).context(format!(
            "renaming {} to {}",
            tmp.display(),
            path.display()
        )));
    }

    // The rename is only durable once the directory entry is on disk too. A
    // failure here means the new content is live but might not survive a power
    // cut — worth a line in the journal, not worth failing a completed write.
    if let Some(dir) = path.parent().filter(|d| !d.as_os_str().is_empty()) {
        match std::fs::File::open(dir).and_then(|d| d.sync_all()) {
            Ok(()) => {}
            Err(e) => {
                tracing::debug!(dir = %dir.display(), error = %e, "could not fsync directory")
            }
        }
    }
    Ok(())
}

/// Write `content` to `path` atomically: a unique temp file, fsynced, then
/// renamed over the target.
///
/// The rename is atomic on POSIX, so a reader either sees the whole old file or
/// the whole new one — never a truncated config, and never a blend of two
/// concurrent writers.
pub fn atomic_write(path: &Path, content: &[u8]) -> anyhow::Result<()> {
    write_atomically(path, content, 0o644, 0o755, None)
}

/// [`atomic_write`] for a secret: mode 0600 from creation, in a 0700 directory.
///
/// Used for the admin token, which is equivalent to root on this appliance.
/// Creating it world-readable and chmodding afterwards leaves a window in which
/// any local process can read it, and a token that was ever readable is a token
/// to rotate.
pub fn atomic_write_secret(path: &Path, content: &[u8]) -> anyhow::Result<()> {
    write_atomically(path, content, 0o600, 0o700, None)
}

/// The real [`crate::recovery::CodeStore`]: one 0600 file plus `/dev/urandom`.
///
/// Separate from [`IoLosos`] rather than folded into it because the recovery
/// code is the one secret here that must outlive a factory reset, so its path
/// comes from the unit's environment (`LOSOS_RECOVERY_FILE`) and not from
/// [`Paths`], whose entries all live under directories a reset clears.
#[derive(Debug, Clone)]
pub struct FileCodeStore {
    path: PathBuf,
}

impl FileCodeStore {
    /// The path `modules/recovery.nix` puts in the unit's environment, falling
    /// back to [`crate::recovery::DEFAULT_RECOVERY_FILE`].
    pub fn from_env() -> Self {
        Self {
            path: crate::recovery::code_file(),
        }
    }
}

/// Fetch a catalogue URL with one `curl` and hand back its body.
///
/// A subprocess rather than a client crate, for the reasons in the header of
/// `catalogue.rs` — chiefly that `nix/packages.nix` pins `cargoHash`, so a
/// new dependency needs a hash only a `nix build` can produce.
///
/// The flags are the interesting part, and each one closes something:
///
///   * `--proto =https` and `--proto-redir =https` — this may speak nothing
///     but HTTPS, and a redirect may not downgrade it. `search_url` only ever
///     builds an `https://` URL, so today these are belt and braces; they are
///     here so that stays true if the endpoint is ever made configurable.
///   * `--fail` — a non-2xx exits non-zero instead of handing back an error
///     page for `parse_results` to reject less legibly.
///   * `--max-time` — bounds how long "no network" takes to say so. Without it
///     a black-holed route holds the request until the browser gives up.
///   * `--max-filesize` — a catalogue that answers with something enormous is
///     not going to be rendered; refuse it rather than buffer it.
///   * no `--insecure`, ever. The appliance's own certificate is self-signed
///     (`modules/tls.nix`), which tempts that flag; this is an outbound call to
///     a public host and the system trust store is correct for it.
///
/// Nothing is passed through a shell: the argument vector goes to `execve`, so
/// the query needs no quoting to be safe. [`crate::catalogue::validate_query`]
/// still refuses control characters, so the property does not rest on that.
fn curl_get(url: &str) -> anyhow::Result<String> {
    // Bytes of response body accepted. The screen renders twenty rows.
    curl_get_bounded(url, 2 * 1024 * 1024, crate::catalogue::TIMEOUT_SECS)
}

/// [`curl_get`] with its two bounds given.
fn curl_get_bounded(url: &str, max_bytes: usize, timeout_secs: u32) -> anyhow::Result<String> {
    let out = std::process::Command::new("curl")
        .args(["--silent", "--show-error", "--fail", "--location"])
        .args(["--proto", "=https", "--proto-redir", "=https"])
        .args(["--max-time", &timeout_secs.to_string()])
        .args(["--max-filesize", &max_bytes.to_string()])
        .args(["--header", "Accept: application/json"])
        .arg(url)
        .output()
        // `curl` comes from the unit's `path` in modules/daemon.nix, which
        // *replaces* PATH. Name that here: the bare ENOENT names only
        // "curl" and sends the reader looking in the wrong file.
        .context("running curl (is it on lososd's unit path? see modules/daemon.nix)")?;

    if !out.status.success() {
        // curl's own diagnosis is the useful half and it goes to the
        // journal. The caller turns this into "the search did not come
        // back", because an HTTP client's stderr is not something to put
        // in front of the owner.
        let why = String::from_utf8_lossy(&out.stderr);
        anyhow::bail!("the catalogue search failed: {}", why.trim());
    }
    if out.stdout.len() > max_bytes {
        // --max-filesize only acts on a declared Content-Length, so a
        // chunked response can still overrun it.
        anyhow::bail!("the catalogue returned more than {max_bytes} bytes");
    }
    String::from_utf8(out.stdout).context("the catalogue returned a body that is not UTF-8")
}

/// Browse the LAN for `_losos-edge._tcp` once, through systemd-resolved.
///
/// `None` when the LAN could not be searched: resolved's socket would not
/// open (resolved down), or resolved refused or dropped the browse (one too
/// old to browse answers `MethodNotFound`). The caller reports that as
/// unsearched rather than empty. `Some` of what was found otherwise, which
/// is empty when nothing answered inside [`crate::edge::BROWSE_SETTLE`]: resolved sends no
/// reply at all until it sees an instance, and with MulticastDNS off on
/// every link it stays silent the same way, so silence reads as a LAN with
/// no edge on it.
///
/// The browse listens for the settle window and takes the instances still
/// present; each is then resolved on a connection of its own, inside the
/// [`crate::edge::BROWSE_TIMEOUT_SECS`] ceiling. Every read has a timeout, so
/// a resolved that accepts a call and never answers costs the scan the
/// ceiling and no more.
fn browse_lan() -> Option<Vec<crate::edge::Advert>> {
    browse_lan_at(
        Path::new(crate::edge::RESOLVE_SOCKET),
        crate::edge::BROWSE_SETTLE,
        std::time::Duration::from_secs(crate::edge::BROWSE_TIMEOUT_SECS),
    )
}

/// [`browse_lan`] against the socket at `socket`, listening for `settle` and
/// done within `ceiling`: the tests run it against a stand-in resolved with
/// windows short enough to wait for.
fn browse_lan_at(
    socket: &Path,
    settle: std::time::Duration,
    ceiling: std::time::Duration,
) -> Option<Vec<crate::edge::Advert>> {
    use crate::edge::{self, Present};

    let started = std::time::Instant::now();
    let settle = started + settle;
    let ceiling = started + ceiling;

    let mut browser = match VarlinkConn::open(socket, settle) {
        Ok(conn) => conn,
        Err(e) => {
            tracing::info!(error = %e, socket = %socket.display(), "systemd-resolved could not be reached; the LAN was not searched");
            return None;
        }
    };
    if let Err(e) = browser.send(
        "io.systemd.Resolve.BrowseServices",
        edge::browse_parameters(),
        true,
    ) {
        tracing::info!(error = %e, "the browse could not be sent to systemd-resolved; the LAN was not searched");
        return None;
    }
    let mut present = Present::new();
    loop {
        match browser.receive(settle) {
            // The settle window is over: what is present now is the answer.
            Ok(None) => break,
            Ok(Some(Ok(reply))) => {
                edge::apply_browse(&mut present, &reply.parameters);
                // A browse never ends by itself; a last reply means resolved
                // closed it, and what it reported so far still stands.
                if !reply.continues {
                    break;
                }
            }
            Ok(Some(Err(error))) => {
                tracing::info!(%error, "systemd-resolved refused the browse; the LAN was not searched");
                return None;
            }
            Err(e) => {
                tracing::info!(error = %e, "systemd-resolved dropped the browse; the LAN was not searched");
                return None;
            }
        }
    }
    // Closing the browse connection is what ends resolved's browser; the
    // lookups below do not need it.
    drop(browser);

    let mut adverts = Vec::new();
    for instance in edge::to_resolve(&present) {
        if std::time::Instant::now() >= ceiling {
            tracing::info!(name = %instance.name, "the browse ran out of time before this edge was resolved");
            break;
        }
        if let Some(advert) = resolve_instance(socket, &instance, ceiling) {
            adverts.push(advert);
        }
    }
    tracing::debug!(found = adverts.len(), "LAN browse for edges done");
    Some(adverts)
}

/// One `ResolveService` call, on a fresh connection: resolved refuses a
/// second call on a connection whose first is still running, and a call
/// that timed out would leave its late reply in the way of the next one.
fn resolve_instance(
    socket: &Path,
    instance: &crate::edge::Instance,
    deadline: std::time::Instant,
) -> Option<crate::edge::Advert> {
    let reply = VarlinkConn::open(socket, deadline).and_then(|mut conn| {
        conn.send(
            "io.systemd.Resolve.ResolveService",
            crate::edge::resolve_parameters(instance),
            false,
        )?;
        conn.receive(deadline)
    });
    match reply {
        Ok(Some(Ok(reply))) => {
            let advert = crate::edge::advert_from_resolved(&instance.name, &reply.parameters);
            if advert.is_none() {
                tracing::info!(name = %instance.name, parameters = %reply.parameters, "systemd-resolved's answer for this edge is not usable; skipped");
            }
            advert
        }
        // The usual case is NoSuchResourceRecord or QueryTimedOut: the
        // edge went away between the browse and the lookup.
        Ok(Some(Err(error))) => {
            tracing::debug!(name = %instance.name, %error, "this edge did not resolve");
            None
        }
        Ok(None) => {
            tracing::info!(name = %instance.name, "systemd-resolved did not resolve this edge in time");
            None
        }
        Err(e) => {
            tracing::info!(name = %instance.name, error = %e, "resolving this edge failed");
            None
        }
    }
}

/// One connection to systemd-resolved's Varlink socket
/// ([`crate::edge::RESOLVE_SOCKET`] outside the tests). The framing and the
/// meaning of a reply are in `edge.rs`, where they are tested; this is only
/// the socket.
struct VarlinkConn {
    reader: std::io::BufReader<std::os::unix::net::UnixStream>,
}

impl VarlinkConn {
    /// Connect, with writes bounded by `deadline` too: resolved reads a call
    /// at once, but a resolved that is wedged must not hold a scan on a full
    /// socket buffer.
    fn open(socket: &Path, deadline: std::time::Instant) -> std::io::Result<VarlinkConn> {
        let stream = std::os::unix::net::UnixStream::connect(socket)?;
        stream.set_write_timeout(Some(Self::left(deadline)?))?;
        Ok(VarlinkConn {
            reader: std::io::BufReader::new(stream),
        })
    }

    /// Time left until `deadline`, as a timeout the socket accepts: a zero
    /// timeout is an error to `set_read_timeout`, so a deadline already
    /// passed is a `TimedOut` here instead.
    fn left(deadline: std::time::Instant) -> std::io::Result<std::time::Duration> {
        let left = deadline.saturating_duration_since(std::time::Instant::now());
        if left.is_zero() {
            return Err(std::io::ErrorKind::TimedOut.into());
        }
        Ok(left)
    }

    fn send(
        &mut self,
        method: &str,
        parameters: serde_json::Value,
        more: bool,
    ) -> std::io::Result<()> {
        self.reader
            .get_mut()
            .write_all(&crate::edge::varlink_call(method, parameters, more))
    }

    /// The next message by `deadline`: `Ok(None)` when none came in time,
    /// `Ok(Some(Err))` for a Varlink error or a message that is not one, and
    /// `Err` when resolved hung up or the socket failed. A message cut off by
    /// the deadline is dropped with the connection, which every caller
    /// closes once its deadline has passed.
    fn receive(
        &mut self,
        deadline: std::time::Instant,
    ) -> std::io::Result<Option<Result<crate::edge::VarlinkReply, String>>> {
        use std::io::{BufRead, Read};
        let left = match Self::left(deadline) {
            Ok(left) => left,
            Err(_) => return Ok(None),
        };
        self.reader.get_ref().set_read_timeout(Some(left))?;
        let mut message = Vec::new();
        let read = (&mut self.reader)
            .take(crate::edge::VARLINK_MAX_MESSAGE)
            .read_until(0, &mut message);
        match read {
            // A timed-out read is EAGAIN on Linux; TimedOut is what the
            // standard library documents, so both mean "nothing in time".
            Err(e)
                if matches!(
                    e.kind(),
                    std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut
                ) =>
            {
                Ok(None)
            }
            Err(e) => Err(e),
            Ok(0) => Err(std::io::ErrorKind::UnexpectedEof.into()),
            Ok(_) if message.last() != Some(&0) => Err(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                "a Varlink message ended without its NUL, or ran past the size bound",
            )),
            Ok(_) => {
                message.pop();
                Ok(Some(crate::edge::parse_varlink_reply(&message)))
            }
        }
    }
}

/// One `/health` probe: how long it took and what version the body named.
struct EdgeProbe {
    latency_ms: u32,
    version: Option<String>,
}

/// Whether `url` is a live edge registrar: its `/health` answers 2xx inside
/// the probe budget. Plain curl, no `--proto` pin: a LAN edge is reached
/// over http by design (there is no CA for `.local`), and the probe carries
/// nothing but the request line. The Mesh pane draws a signal from the
/// time, and a version from the body when it is JSON.
fn edge_probe(url: &str) -> Option<EdgeProbe> {
    let start = std::time::Instant::now();
    let out = std::process::Command::new("curl")
        .args(["--silent", "--show-error", "--fail"])
        .args(["--max-time", &crate::edge::PROBE_TIMEOUT_SECS.to_string()])
        .args(["--max-redirs", "0"])
        .arg(format!("{url}/health"))
        .stdin(std::process::Stdio::null())
        .output();
    match out {
        Ok(out) if out.status.success() => {
            let latency_ms = start.elapsed().as_millis().min(u128::from(u32::MAX)) as u32;
            Some(EdgeProbe {
                latency_ms,
                version: crate::edge::parse_health_version(&String::from_utf8_lossy(&out.stdout)),
            })
        }
        Ok(_) => None,
        Err(e) => {
            tracing::info!(error = %e, "curl could not run (is it on lososd's unit path? see modules/daemon.nix)");
            None
        }
    }
}

/// The edge gateway checks' two requests over curl, with the probe's discipline:
/// no redirects, a deadline, and a size bound so a hostile edge cannot feed
/// the parser a gigabyte. The attestation runs the TPM, so it gets longer.
struct CurlWire;

impl CurlWire {
    fn run(args: &[&str], body: Option<&str>) -> Result<(u16, String), String> {
        use std::io::Write;
        let mut cmd = std::process::Command::new("curl");
        cmd.args(["--silent", "--show-error"])
            .args(["--max-redirs", "0"])
            .args(["--max-filesize", &crate::edge::GATEWAY_BODY_MAX.to_string()])
            .args(["--write-out", "\n%{http_code}"])
            .args(args)
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped())
            .stdin(if body.is_some() {
                std::process::Stdio::piped()
            } else {
                std::process::Stdio::null()
            });
        let mut child = cmd.spawn().map_err(|e| format!("curl: {e}"))?;
        if let (Some(body), Some(mut stdin)) = (body, child.stdin.take()) {
            stdin
                .write_all(body.as_bytes())
                .map_err(|e| format!("curl: {e}"))?;
        }
        let out = child.wait_with_output().map_err(|e| format!("curl: {e}"))?;
        if !out.status.success() {
            return Err(String::from_utf8_lossy(&out.stderr).trim().to_string());
        }
        let text = String::from_utf8_lossy(&out.stdout);
        let (body, code) = text.rsplit_once('\n').unwrap_or(("", &text));
        Ok((code.trim().parse().unwrap_or(0), body.to_string()))
    }
}

impl crate::edge::Wire for CurlWire {
    fn hello(&self, url: &str, nonce: &str) -> Result<Option<String>, String> {
        let deadline = crate::edge::PROBE_TIMEOUT_SECS.to_string();
        let target = format!("{url}/passport?nonce={nonce}");
        match Self::run(&["--max-time", &deadline, &target], None)? {
            (200, body) => Ok(Some(body)),
            // No passport: an edge that is not an open gateway, or one whose
            // owner has not claimed it yet.
            (404, _) => Ok(None),
            (code, _) => Err(format!("{target} answered {code}")),
        }
    }

    fn attest(&self, url: &str, body: &str, tls_key: &str) -> Result<String, String> {
        let target = format!("{url}/passport/attest");
        let pin = format!("sha256//{tls_key}");
        match Self::run(
            &[
                "--pinnedpubkey",
                &pin,
                "--max-time",
                "60",
                "--header",
                "content-type: application/json",
                "--data-binary",
                "@-",
                &target,
            ],
            Some(body),
        )? {
            (200, answer) => Ok(answer),
            (code, answer) => Err(format!("{target} answered {code}: {}", answer.trim())),
        }
    }
}

/// The anchors this box checks gateways against, from the three files
/// modules/daemon.nix names: the TPM makers' certificates, the published
/// gateway images and LosOS's payout addresses. `None`, and no edge is
/// asked anything, when any is missing or does not parse.
fn gateway_anchors() -> Option<crate::edge::Anchors> {
    let read = |var: &str| {
        let path = std::env::var(var).ok()?;
        std::fs::read_to_string(&path)
            .map_err(
                |e| tracing::warn!(path, error = %e, "a gateway anchor file could not be read"),
            )
            .ok()
    };
    let (roots, images, payouts) = (
        read("LOSOS_GATEWAY_TPM_ROOTS")?,
        read("LOSOS_GATEWAY_IMAGES")?,
        read("LOSOS_GATEWAY_PAYOUTS")?,
    );
    crate::edge::Anchors::from_texts(&roots, &images, &payouts)
        .map_err(
            |e| tracing::warn!(error = %e, "the gateway anchors do not parse; no edge is checked"),
        )
        .ok()
}

/// `/var/lib/losos/gateways.json`: the gateways this box disabled.
fn gateways_file() -> PathBuf {
    PathBuf::from(env_or("LOSOS_STATE_DIR", "/var/lib/losos")).join("gateways.json")
}

/// The checks' memory across scans, made on the first.
fn vetter() -> &'static Mutex<crate::edge::Vetter> {
    static VETTER: std::sync::OnceLock<Mutex<crate::edge::Vetter>> = std::sync::OnceLock::new();
    VETTER.get_or_init(|| {
        let ledger = match std::fs::read_to_string(gateways_file()) {
            Ok(text) => serde_json::from_str(&text).map_err(|e| e.to_string()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                Ok(crate::edge::Ledger::default())
            }
            Err(e) => Err(e.to_string()),
        };
        Mutex::new(match ledger {
            Ok(ledger) => crate::edge::Vetter::new(gateway_anchors(), ledger),
            // A list that cannot be read is not an empty one: trusting no
            // gateway beats trusting one this box once caught.
            Err(e) => {
                tracing::warn!(error = %e, "gateways.json cannot be read; no gateway is checked");
                crate::edge::Vetter::new(None, crate::edge::Ledger::default())
            }
        })
    })
}

/// `GET {url}/cluster/secondary`: what the edge says it is (a gateway or
/// not, its secondary cluster and its name in it), or `None` when it does
/// not say (an edge from before secondary clusters, or any failure). Same
/// curl discipline as the health probe.
fn edge_describe(url: &str) -> Option<crate::edge::Described> {
    let out = std::process::Command::new("curl")
        .args(["--silent", "--show-error", "--fail"])
        .args(["--max-time", &crate::edge::PROBE_TIMEOUT_SECS.to_string()])
        .args(["--max-redirs", "0"])
        .args(["--max-filesize", "65536"])
        .arg(format!("{url}/cluster/secondary"))
        .stdin(std::process::Stdio::null())
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    crate::edge::parse_described(&String::from_utf8_lossy(&out.stdout))
}

/// A fresh 32-byte nonce, hex, for one scan's challenges.
fn fresh_nonce() -> String {
    use ring::rand::SecureRandom;
    let mut bytes = [0u8; 32];
    if ring::rand::SystemRandom::new().fill(&mut bytes).is_err() {
        // A nonce that is not fresh would let a recorded answer pass: no
        // gateway is checked this round.
        tracing::warn!("the system random source failed; no gateway is checked this scan");
        return String::new();
    }
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// One complete scan: the LAN browse, the configured URL from
/// `$LOSOS_EDGE_URL`, a probe of every candidate, and the edge gateway checks
/// for the ones that answered.
fn scan_edge_now() -> crate::edge::EdgeStatus {
    let configured = std::env::var("LOSOS_EDGE_URL")
        .ok()
        .filter(|v| !v.trim().is_empty());
    let configured_tunnel = std::env::var("LOSOS_EDGE_TUNNEL")
        .ok()
        .filter(|v| !v.trim().is_empty());
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    let nonce = fresh_nonce();
    let mut vetter = vetter().lock().unwrap_or_else(|p| p.into_inner());
    let mut ledger_changed = false;
    let probes = std::sync::Mutex::new(std::collections::HashMap::<String, EdgeProbe>::new());
    let answered = |url: &str| match edge_probe(url) {
        Some(p) => {
            probes
                .lock()
                .unwrap_or_else(|p| p.into_inner())
                .insert(url.to_string(), p);
            true
        }
        None => false,
    };
    let mut status = crate::edge::assemble_with(
        browse_lan().as_deref(),
        configured.as_deref(),
        configured_tunnel.as_deref(),
        answered,
        edge_describe,
        |url| {
            if nonce.is_empty() {
                return None;
            }
            let (gateway, changed) =
                vetter.vet(url, &CurlWire, &nonce, now, &mut rand::rngs::OsRng);
            ledger_changed |= changed;
            if domain_check_on() {
                crate::edge::hold_to_domain(url, gateway, check_domain)
            } else {
                gateway
            }
        },
        now,
    );
    let probed = probes.into_inner().unwrap_or_else(|p| p.into_inner());
    for edge in &mut status.edges {
        if let Some(p) = probed.get(&edge.url) {
            edge.latency_ms = Some(p.latency_ms);
            edge.version = p.version.clone();
        }
    }
    if ledger_changed {
        let body = serde_json::to_vec_pretty(&vetter.ledger).unwrap_or_default();
        if let Err(e) = atomic_write(&gateways_file(), &body) {
            tracing::warn!(error = %e, "the disabled gateways could not be written down");
        }
    }
    status.mark_on_network(&own_networks(), resolve_host);
    status
}

/// Whether an official edge is held to its domain (`$LOSOS_EDGE_DOMAIN_CHECK`,
/// set by modules/daemon.nix from `losos.edgeGateway.trust.domain.enable`).
/// On unless it says `0`.
fn domain_check_on() -> bool {
    std::env::var("LOSOS_EDGE_DOMAIN_CHECK").map_or(true, |v| v.trim() != "0")
}

/// `delv <name> HTTPS`, validated by delv itself ([`crate::edge::parse_delv`]).
/// The resolver, the trust anchors and the anchors' root come from
/// `$LOSOS_EDGE_DNS_SERVER`, `$LOSOS_EDGE_DNS_ANCHORS` and
/// `$LOSOS_EDGE_DNS_ROOT` when set; otherwise the system's resolver and
/// delv's own root key. A delv that cannot run proves nothing.
pub fn check_domain(name: &str) -> crate::edge::DomainCheck {
    let env = |k: &str| std::env::var(k).ok().filter(|v| !v.trim().is_empty());
    let mut cmd = std::process::Command::new("delv");
    if let Some(server) = env("LOSOS_EDGE_DNS_SERVER") {
        cmd.arg(format!("@{}", server.trim()));
    }
    if let Some(anchors) = env("LOSOS_EDGE_DNS_ANCHORS") {
        cmd.args(["-a", anchors.trim()]);
    }
    if let Some(root) = env("LOSOS_EDGE_DNS_ROOT") {
        cmd.arg(format!("+root={}", root.trim()));
    }
    let out = cmd
        .args(["-q", name, "-t", "HTTPS"])
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .and_then(|mut child| {
            // delv has no timeout of its own; the scan must not hang on it.
            // Its few lines fit the pipes, so waiting before reading is safe.
            let deadline = std::time::Instant::now() + std::time::Duration::from_secs(15);
            while child.try_wait()?.is_none() {
                if std::time::Instant::now() >= deadline {
                    let _ = child.kill();
                    break;
                }
                std::thread::sleep(std::time::Duration::from_millis(100));
            }
            child.wait_with_output()
        });
    match out {
        Ok(o) => {
            // delv prints the verdict on stderr and the records on stdout.
            let mut text = String::from_utf8_lossy(&o.stderr).into_owned();
            text.push('\n');
            text.push_str(&String::from_utf8_lossy(&o.stdout));
            crate::edge::parse_delv(&text)
        }
        Err(e) => {
            tracing::warn!(name, error = %e, "delv could not run; the edge's domain is not checked");
            crate::edge::DomainCheck::default()
        }
    }
}

/// The prefixes on the box's own links, from the kernel's tables.
fn own_networks() -> Vec<crate::edge::Net> {
    let read = |p: &str| std::fs::read_to_string(p).unwrap_or_default();
    let mut nets = crate::edge::parse_proc_route(&read("/proc/net/route"));
    nets.extend(crate::edge::parse_if_inet6(&read("/proc/net/if_inet6")));
    nets
}

/// Every address `host` resolves to through the system resolver (mDNS
/// names included); nothing when it does not resolve.
fn resolve_host(host: &str) -> Vec<std::net::IpAddr> {
    use std::net::ToSocketAddrs;
    (host, 0)
        .to_socket_addrs()
        .map(|a| a.map(|s| s.ip()).collect())
        .unwrap_or_default()
}

/// Tell the tunnel units which edge the scan chose (modules/proxy.nix reads
/// `$LOSOS_EDGE_PATH_FILE`), and start, restart or stop them on a change.
///
/// Only when `LOSOS_EDGE_PATH_FILE` is set, which modules/daemon.nix does
/// with the edge gateway on: without it there are no units to drive. The
/// decision is [`crate::edge::drive`], from what the previous scan left on
/// disk; both files are on /run, so a boot starts clean and the units dial
/// the configured edge until the first scan. `systemctl` is asked not to
/// block: this runs on the scanner thread, and a unit that takes a while
/// to stop must not delay the next scan.
/// `$LOSOS_EDGE_PATH_FILE`, set by modules/daemon.nix with the edge gateway
/// on: the env file the tunnel units read the path from.
/// The ban list (`crate::edge::Bans`) at `$LOSOS_EDGE_BANS_FILE`. Absent or
/// unreadable is no bans: the file is the only thing that moves a box off an
/// edge that answers, and a bad one must not scatter boxes.
fn edge_bans() -> crate::edge::Bans {
    std::env::var("LOSOS_EDGE_BANS_FILE")
        .ok()
        .filter(|v| !v.is_empty())
        .and_then(|f| std::fs::read(f).ok())
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or_default()
}

fn edge_path_file() -> Option<PathBuf> {
    std::env::var("LOSOS_EDGE_PATH_FILE")
        .ok()
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
}

fn drive_edge_path(status: &crate::edge::EdgeStatus) {
    let Some(path_file) = edge_path_file() else {
        return;
    };
    let none_file = std::env::var("LOSOS_EDGE_NONE_FILE")
        .ok()
        .filter(|v| !v.is_empty())
        .map_or_else(|| path_file.with_file_name("edge-none"), PathBuf::from);
    let pin_dir = std::env::var("LOSOS_EDGE_PIN_DIR")
        .ok()
        .filter(|v| !v.is_empty());
    let configured_pin = std::env::var("LOSOS_EDGE_TUNNEL_PIN_FILE")
        .ok()
        .filter(|v| !v.is_empty());
    let configured_url = std::env::var("LOSOS_EDGE_URL")
        .ok()
        .map(|v| v.trim_end_matches('/').to_string())
        .filter(|v| !v.is_empty());

    let next = status.path.as_ref().map(|p| {
        // The pin lives with the edge it belongs to: the configured one at
        // losos.edgeGateway.tunnelPinFile, any other (a LAN gateway, or an
        // official peer the configured edge listed) under the pin dir by its
        // host, so a second edge never inherits the first's certificate.
        let pin = configured_pin.as_ref().map(|configured| {
            let own = p.source == crate::edge::Source::Configured
                && configured_url.as_deref() == Some(p.url.as_str());
            match &pin_dir {
                Some(dir) if !own => format!("{dir}/{}", crate::edge::pin_file_name(&p.url)),
                _ => configured.clone(),
            }
        });
        crate::edge::path_env(p, pin.as_deref())
    });
    let prev = std::fs::read_to_string(&path_file).ok();
    let had_none = none_file.exists();

    let action = crate::edge::drive(prev.as_deref(), had_none, next.as_deref());
    let written = match &next {
        Some(env) => {
            let mut ok = true;
            if had_none {
                if let Err(e) = std::fs::remove_file(&none_file) {
                    tracing::error!(error = %e, path = %none_file.display(), "could not clear the no-edge marker");
                    ok = false;
                }
            }
            if prev.as_deref() != Some(env.as_str()) {
                if let Err(e) = atomic_write(&path_file, env.as_bytes()) {
                    tracing::error!(error = %e, path = %path_file.display(), "could not write the edge path");
                    ok = false;
                }
            }
            ok
        }
        None => {
            let mut ok = true;
            if !had_none {
                if let Err(e) = atomic_write(&none_file, b"") {
                    tracing::error!(error = %e, path = %none_file.display(), "could not write the no-edge marker");
                    ok = false;
                }
            }
            if prev.is_some() {
                let _ = std::fs::remove_file(&path_file);
            }
            ok
        }
    };
    if !written {
        return;
    }
    let verb = match action {
        crate::edge::Drive::Restart => "restart",
        crate::edge::Drive::Stop => "stop",
        crate::edge::Drive::Nothing => return,
    };
    match &status.path {
        Some(p) => {
            tracing::info!(edge = %p.url, tunnel = %p.tunnel, source = ?p.source, "edge path: {verb} the tunnel units")
        }
        None => tracing::info!("no edge in reach: {verb} the tunnel units"),
    }
    let out = std::process::Command::new("systemctl")
        .args([verb, "--no-block"])
        .args(crate::edge::PATH_UNITS)
        .output();
    let done = match out {
        Ok(o) if o.status.success() => true,
        Ok(o) => {
            tracing::error!(
                stderr = %String::from_utf8_lossy(&o.stderr).trim(),
                "systemctl {verb} of the tunnel units failed"
            );
            false
        }
        Err(e) => {
            tracing::error!(error = %e, "could not run systemctl for the tunnel units");
            false
        }
    };
    // What is on disk says what the units were told. A systemctl that did
    // not finish (lososd stopped under it, say) leaves the file of a path
    // the units never took, and the next scan would find nothing to do:
    // take it back so that scan asks again.
    if !done {
        let undo = if next.is_some() {
            &path_file
        } else {
            &none_file
        };
        let _ = std::fs::remove_file(undo);
    }
    // Into another secondary cluster: the mesh join runs again against it,
    // and the agent follows (modules/cluster.nix). `try-restart` leaves a box
    // whose mesh is off alone.
    if crate::edge::moved_cluster(prev.as_deref(), next.as_deref()) {
        tracing::info!("the box moved to another secondary cluster: joining its mesh");
        let _ = std::process::Command::new("systemctl")
            .args(["try-restart", "--no-block"])
            .args(crate::edge::MESH_UNITS)
            .output();
    }
}

/// Mint the box's proxy token when the file is absent
/// (`LOSOS_PROXY_TOKEN_FILE`; 64 hex characters, 0600, atomically), so a stock box can enrol with a LAN
/// gateway that takes any box on first contact. A file that exists is never
/// touched, whatever it holds: an official edge was given that token out of
/// band, and replacing it would lock the box out of its own tenant row.
fn ensure_proxy_token() {
    let var = "LOSOS_PROXY_TOKEN_FILE";
    let Some(path) = std::env::var(var).ok().filter(|v| !v.is_empty()) else {
        return;
    };
    let path = Path::new(&path);
    if path.exists() {
        return;
    }
    let token = match random_bytes::<32>() {
        Ok(buf) => hex(&buf),
        Err(e) => {
            tracing::error!(error = %e, "could not read /dev/urandom to mint {var}");
            return;
        }
    };
    match atomic_write_secret(path, token.as_bytes()) {
        Ok(()) => tracing::info!(path = %path.display(), "minted the {var} secret"),
        Err(e) => tracing::error!(error = %e, path = %path.display(), "could not mint {var}"),
    }
}

/// Seconds without an edge before the box pauses sharing
/// (`$LOSOS_SHARING_PAUSE_AFTER_SECS`, `losos.edgeGateway.pauseSharingAfter`; 0 is
/// never).
fn sharing_pause_after() -> u64 {
    std::env::var("LOSOS_SHARING_PAUSE_AFTER_SECS")
        .ok()
        .and_then(|v| v.trim().parse().ok())
        .unwrap_or(crate::edge::PAUSE_AFTER_DEFAULT)
}

/// Keep the edge scan fresh: one pass now, then one every
/// [`crate::edge::SCAN_INTERVAL`] for the life of the daemon. After each
/// pass, pause or resume sharing on what it found
/// ([`crate::losos::sharing_tick`]), under the state lock like every other
/// writer of `state.json`.
///
/// A plain thread rather than a tokio task, like the rebuild watcher: the
/// scan is two subprocesses and a sleep, and the command core that reads the
/// result is synchronous.
pub fn start_edge_scanner(backend: &IoLosos) {
    let backend = backend.clone();
    let spawned = std::thread::Builder::new()
        .name("lososd-edge-scan".into())
        .spawn(move || {
            ensure_proxy_token();
            let pause_after = sharing_pause_after();
            let mut clock = crate::edge::OutageClock::default();
            // Sharing as kindashared counts only the local edge gateways.
            let mut local_clock = crate::edge::OutageClock::default();
            let mut look = crate::host_name::look::Look::from_env();
            loop {
                let status = backend.scan_edge();
                let now = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map_or(0, |d| d.as_secs());
                clock.observe(status.reachable, now);
                local_clock.observe(status.local_gateway(), now);
                match backend
                    .serialized(|l| crate::losos::sharing_tick(l, &clock, now, pause_after))
                {
                    Ok(crate::edge::SharingStep::Pause) => tracing::warn!(
                        pause_after,
                        "no edge answered for {pause_after} s: sharing is paused until one does"
                    ),
                    Ok(crate::edge::SharingStep::Resume) => {
                        tracing::info!("an edge answers again: sharing is back on");
                    }
                    Ok(_) => {}
                    Err(e) => tracing::warn!(error = ?e, "could not pause or resume sharing"),
                }
                match backend.serialized(|l| {
                    crate::losos::local_sharing_tick(l, &local_clock, now, pause_after)
                }) {
                    Ok(crate::edge::SharingStep::Pause) => tracing::warn!(
                        pause_after,
                        "no local edge gateway answered for {pause_after} s: sharing with this network is paused until one does"
                    ),
                    Ok(crate::edge::SharingStep::Resume) => {
                        tracing::info!("a local edge gateway answers again: sharing with this network is back on");
                    }
                    Ok(_) => {}
                    Err(e) => {
                        tracing::warn!(error = ?e, "could not pause or resume sharing with this network");
                    }
                }
                let seen = look.sight();
                match backend.serialized(|l| seen.settle(l)) {
                    Ok(Some(next)) => {
                        tracing::warn!(
                            running = %seen.running,
                            next = %next.0,
                            "another box holds this name: the box is renamed and rebuilt"
                        );
                        look.forget_refusal();
                    }
                    Ok(None) if seen.refused.is_some() && !seen.clashes() => look.forget_refusal(),
                    Ok(None) => {}
                    Err(e) => tracing::warn!(error = ?e, "could not draw a new name for the box"),
                }
                std::thread::sleep(crate::edge::SCAN_INTERVAL);
            }
        });
    if let Err(e) = spawned {
        tracing::error!(error = %e, "could not start the edge scanner; sharing stays gated on inline scans");
    }
}

/// Where the live custom domains go (`$LOSOS_PUBLIC_NAMES_FILE`). Its
/// directory is world-readable on purpose and outside the daemon's 0700
/// state directory: LosOS Login reads it (modules/identity.nix). The names
/// are public anyway; they are in public DNS.
pub const DEFAULT_PUBLIC_NAMES_FILE: &str = "/var/lib/losos-public-names/domains.json";

/// Where modules/public-tls.nix keeps the box's own certificates and writes
/// `ready` (the names it ends TLS for) and `probe.json` (its look at them
/// from outside) (`$LOSOS_PUBLIC_TLS_DIR`).
pub const DEFAULT_PUBLIC_TLS_DIR: &str = "/var/lib/losos-public-tls";

/// Where the relay pass goes for `losos-registrar announce --relay-pass-file`
/// (modules/proxy.nix). On `/run`: a pass is good for hours, so there is
/// nothing to keep across a reboot, and the next sync writes a fresh one.
pub const DEFAULT_RELAY_PASS_FILE: &str = "/run/losos/relay-pass";

/// How often the daemon asks the edge which custom domains are live, besides
/// every time the owner opens or changes them. A domain the edge turns live
/// on its own (the owner's DNS records appeared) reaches LosOS Cloud within
/// this, so it is short enough that an owner who just added the records is
/// not left at "Untrusted domain" for long, and long enough to be one small
/// request in a quiet hour.
pub const DOMAIN_SYNC_INTERVAL: std::time::Duration = std::time::Duration::from_secs(120);

/// Keep the live custom domains fresh for LosOS Cloud: ask the edge once now
/// and then every [`DOMAIN_SYNC_INTERVAL`]. Only an official edge is asked
/// (the same gate as the Network pane), and an answer that does not come
/// leaves the last one in place.
pub fn start_domain_sync(backend: &IoLosos) {
    let backend = backend.clone();
    let spawned = std::thread::Builder::new()
        .name("lososd-domain-sync".into())
        .spawn(move || {
            // Give the edge scanner its first pass, so the gate has a reading.
            std::thread::sleep(crate::edge::SCAN_INTERVAL);
            loop {
                let mut b = backend.clone();
                if let Err(e) = crate::losos::cmd_domains(&mut b) {
                    tracing::debug!(error = %e, "custom domains not refreshed");
                }
                std::thread::sleep(DOMAIN_SYNC_INTERVAL);
            }
        });
    if let Err(e) = spawned {
        tracing::error!(error = %e, "could not start the custom-domain sync; domains refresh only when the Network pane asks");
    }
}

/// Agree to the edge's escrow decisions that pay this box's owner
/// ([`crate::losos::cmd_escrow_pass`]): once the edge scanner has had its
/// first pass, then every [`crate::losos::ESCROW_PASS_EVERY`]. No state
/// lock: the pass writes nothing on the box.
pub fn start_escrow_signer(backend: &IoLosos) {
    let backend = backend.clone();
    let spawned = std::thread::Builder::new()
        .name("lososd-escrow".into())
        .spawn(move || {
            std::thread::sleep(crate::edge::SCAN_INTERVAL);
            loop {
                let mut b = backend.clone();
                match crate::losos::cmd_escrow_pass(&mut b) {
                    Ok(0) => {}
                    Ok(n) => tracing::info!(signed = n, "agreed to the edge's escrow decisions"),
                    Err(e) => tracing::debug!(error = ?e, "no escrow pass this time"),
                }
                std::thread::sleep(crate::losos::ESCROW_PASS_EVERY);
            }
        });
    if let Err(e) = spawned {
        tracing::error!(error = %e, "could not start the escrow signer; escrowed payments wait on the payer's deadline");
    }
}

/// Drive backups, restores and an erase (`crate::erase::tick`) on a short
/// cadence, under the state lock like every other writer of `state.json`.
pub fn start_erase_driver(backend: &IoLosos) {
    let backend = backend.clone();
    let spawned = std::thread::Builder::new()
        .name("lososd-erase".into())
        .spawn(move || loop {
            if let Err(e) = backend.serialized(crate::erase::tick) {
                tracing::warn!(error = ?e, "backup and erase step failed");
            }
            std::thread::sleep(crate::erase::TICK_EVERY);
        });
    if let Err(e) = spawned {
        tracing::error!(error = %e, "could not start the backup and erase driver");
    }
}

/// One request to the registrar's market, by `curl`.
///
/// The body — which carries the appliance's proxy token — goes to curl on
/// stdin (`--data-binary @-`), so the secret is never in an argument vector.
/// `--fail` is deliberately absent: the registrar's 4xx bodies are the
/// refusals the owner needs to read, and the status comes back via
/// `--write-out`. `--proto =https` and no `--insecure` for the reasons in
/// [`curl_get`], with more at stake here since this call authenticates.
fn curl_market(
    config: &crate::market::Config,
    op: &crate::market::Op,
    tls_key: &str,
) -> anyhow::Result<(u16, String)> {
    // A listing page is small, and most routes answer in seconds; an answer
    // from an AI model is longer and slower (`Op::max_reply_bytes`,
    // `Op::timeout_secs`, which say why).
    let max_bytes = op.max_reply_bytes();

    let (method, path) = op.route();
    let token = std::fs::read_to_string(&config.token_file)
        .with_context(|| format!("reading the proxy token {}", config.token_file))?;
    let body = op.body(&config.appliance_id, token.trim());

    let mut cmd = std::process::Command::new("curl");
    cmd.args(["--silent", "--show-error"])
        .args([
            "--proto",
            "=https",
            "--proto-redir",
            "=https",
            "--max-redirs",
            "0",
        ])
        .args(["--pinnedpubkey", &format!("sha256//{tls_key}")])
        .args(["--max-time", &op.timeout_secs().to_string()])
        .args(["--max-filesize", &max_bytes.to_string()])
        .args(["--header", "Accept: application/json"])
        .args(["--write-out", "\n%{http_code}"])
        .args(["--request", method]);
    if body.is_some() {
        cmd.args(["--header", "Content-Type: application/json"])
            .args(["--data-binary", "@-"]);
    }
    cmd.arg(format!("{}{path}", config.registrar_url))
        .stdin(if body.is_some() {
            std::process::Stdio::piped()
        } else {
            std::process::Stdio::null()
        })
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped());
    let mut child = cmd
        .spawn()
        .context("running curl (is it on lososd's unit path? see modules/daemon.nix)")?;
    if let (Some(body), Some(mut stdin)) = (body, child.stdin.take()) {
        stdin
            .write_all(body.as_bytes())
            .context("sending the market request to curl")?;
    }
    let out = child.wait_with_output().context("waiting for curl")?;
    if !out.status.success() {
        anyhow::bail!(
            "the market request failed: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        );
    }
    if out.stdout.len() > max_bytes + 8 {
        anyhow::bail!("the registrar returned more than {max_bytes} bytes");
    }
    let text = String::from_utf8(out.stdout).context("the registrar returned non-UTF-8")?;
    let (body, code) = text
        .rsplit_once('\n')
        .context("curl returned no status line")?;
    let status = code
        .trim()
        .parse::<u16>()
        .context("curl returned a status that is not a number")?;
    Ok((status, body.to_string()))
}

/// The first non-empty line of a subprocess's stderr, for a sentence.
fn first_line(stderr: &[u8]) -> String {
    String::from_utf8_lossy(stderr)
        .lines()
        .map(str::trim)
        .find(|l| !l.is_empty())
        .unwrap_or("")
        .to_string()
}

/// One request to LosOS Repos's API as its administrator, by `curl`.
///
/// The token goes into a 0600 file as a ready-made `Authorization` header
/// and curl reads it with `--header @file`, never in an argument vector; the
/// body goes to curl on stdin. Loopback and plain HTTP: the request never
/// leaves the box (`modules/repos.nix` binds LosOS Repos to 127.0.0.1).
///
/// A curl that could not connect is [`crate::config_repo::NotUp`], the
/// normal state of a box whose LosOS Repos is still starting. A reply, any
/// reply, is handed back with its status for [`crate::config_repo::classify`].
fn curl_git(
    paths: &Paths,
    repo: &crate::config_repo::RepoConfig,
    op: &crate::config_repo::GitOp,
) -> anyhow::Result<(u16, String)> {
    use crate::config_repo::NotUp;
    const MAX_BYTES: usize = 1024 * 1024;

    let token = read_bot_token(repo)?;
    let mut header = format!("Authorization: token {token}\n");
    if let Some(person) = op.acting_as() {
        header.push_str(&format!("X-Losos-As: {person}\n"));
    }
    atomic_write_secret(&paths.git_header_file(), header.as_bytes())
        .context("writing the LosOS Repos header file")?;
    let (method, path) = op.route();
    let body = op.body();

    let mut cmd = std::process::Command::new("curl");
    cmd.args(["--silent", "--show-error"])
        .args(["--max-time", "20"])
        .args(["--max-filesize", &MAX_BYTES.to_string()])
        .args(["--header", "Accept: application/json"])
        .arg("--header")
        .arg(format!("@{}", paths.git_header_file().display()))
        .args(["--write-out", "\n%{http_code}"])
        .args(["--request", method]);
    if body.is_some() {
        cmd.args(["--header", "Content-Type: application/json"])
            .args(["--data-binary", "@-"]);
    }
    cmd.arg(format!("{}{path}", repo.git_url))
        .stdin(if body.is_some() {
            std::process::Stdio::piped()
        } else {
            std::process::Stdio::null()
        })
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped());
    let mut child = cmd
        .spawn()
        .context("running curl (is it on lososd's unit path? see modules/daemon.nix)")?;
    if let (Some(body), Some(mut stdin)) = (body, child.stdin.take()) {
        stdin
            .write_all(body.as_bytes())
            .context("sending the LosOS Repos request to curl")?;
    }
    let out = child.wait_with_output().context("waiting for curl")?;
    if !out.status.success() {
        return Err(NotUp(format!(
            "LosOS Repos is not answering yet ({})",
            first_line(&out.stderr)
        ))
        .into());
    }
    let text = String::from_utf8(out.stdout).context("LosOS Repos returned non-UTF-8")?;
    let (body, code) = text
        .rsplit_once('\n')
        .context("curl returned no status line")?;
    let status = code
        .trim()
        .parse::<u16>()
        .context("curl returned a status that is not a number")?;
    Ok((status, body.to_string()))
}

/// LosOS Repos's admin token, or [`crate::config_repo::NotUp`] when
/// `losos-repos` has not written it yet.
fn read_bot_token(repo: &crate::config_repo::RepoConfig) -> anyhow::Result<String> {
    match std::fs::read_to_string(&repo.token_file) {
        Ok(t) if !t.trim().is_empty() => Ok(t.trim().to_string()),
        Ok(_) => Err(crate::config_repo::NotUp(
            "LosOS Repos has not finished its first start yet (the access token is empty)"
                .to_string(),
        )
        .into()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Err(crate::config_repo::NotUp(
            "LosOS Repos has not finished its first start yet (no access token at its path)"
                .to_string(),
        )
        .into()),
        Err(e) => Err(anyhow::Error::new(e).context(format!("reading {}", repo.token_file))),
    }
}

/// `git`, in the configuration repository, with the identity and the
/// settings every invocation here wants.
///
/// `HOME` is pointed at the state directory: the unit runs with
/// `ProtectHome=true`, so `/root` is unreadable and git would warn on every
/// call about a `.gitconfig` it cannot read. `GIT_TERMINAL_PROMPT=0` is what
/// keeps a push with no credentials from hanging on a prompt nobody will
/// answer. `with_auth` adds a credential store written from the bot token,
/// for the two commands that talk to LosOS Repos.
fn git(paths: &Paths, with_auth: bool, args: &[&str]) -> anyhow::Result<std::process::Output> {
    let mut cmd = std::process::Command::new("git");
    cmd.arg("-C")
        .arg(&paths.config_dir)
        .args([
            "-c",
            &format!("user.name={}", crate::config_repo::COMMITTER_NAME),
        ])
        .args([
            "-c",
            &format!("user.email={}", crate::config_repo::COMMITTER_EMAIL),
        ])
        .env("HOME", &paths.state_dir)
        .env("GIT_TERMINAL_PROMPT", "0")
        .env_remove("GIT_ASKPASS")
        .env_remove("SSH_ASKPASS");
    if with_auth {
        cmd.args(credential_args(paths)?);
    }
    cmd.args(args)
        .stdin(std::process::Stdio::null())
        .output()
        .context("running git (is it on lososd's unit path? see modules/daemon.nix)")
}

/// The `-c credential.helper=…` pair that lets git fetch from and push to
/// LosOS Repos with the bot token, writing the store it names. Nothing when
/// the configuration repository is not on LosOS Repos.
fn credential_args(paths: &Paths) -> anyhow::Result<Vec<String>> {
    let Some(repo) = crate::config_repo::RepoConfig::from_env().filter(|r| r.via_server()) else {
        return Ok(Vec::new());
    };
    let token = read_bot_token(&repo)?;
    let host = repo
        .git_url
        .split_once("://")
        .map_or(repo.git_url.as_str(), |(_, rest)| rest)
        .trim_end_matches('/');
    let scheme = repo
        .git_url
        .split_once("://")
        .map_or("http", |(scheme, _)| scheme);
    let line = format!(
        "{scheme}://{}:{token}@{host}\n",
        crate::config_repo::BOT_USER
    );
    let store = paths.git_credentials_file();
    atomic_write_secret(&store, line.as_bytes())
        .context("writing the LosOS Repos credential store")?;
    Ok(vec![
        "-c".to_string(),
        format!("credential.helper=store --file={}", store.display()),
    ])
}

/// `git` in one app's bare repository (`crate::app_repo`), with the same
/// identity, `HOME` and prompt settings as [`git`], `input` on its stdin.
fn app_git(
    paths: &Paths,
    id: &str,
    with_auth: bool,
    args: &[&str],
    input: Option<&[u8]>,
) -> anyhow::Result<std::process::Output> {
    let mut cmd = std::process::Command::new("git");
    cmd.arg("--git-dir")
        .arg(paths.app_repo_dir(id))
        .args([
            "-c",
            &format!("user.name={}", crate::config_repo::COMMITTER_NAME),
        ])
        .args([
            "-c",
            &format!("user.email={}", crate::config_repo::COMMITTER_EMAIL),
        ])
        .env("HOME", &paths.state_dir)
        .env("GIT_TERMINAL_PROMPT", "0")
        .env_remove("GIT_ASKPASS")
        .env_remove("SSH_ASKPASS")
        .env_remove("GIT_DIR")
        .env_remove("GIT_INDEX_FILE");
    if with_auth {
        cmd.args(credential_args(paths)?);
    }
    cmd.args(args)
        .stdin(if input.is_some() {
            std::process::Stdio::piped()
        } else {
            std::process::Stdio::null()
        })
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped());
    let mut child = cmd
        .spawn()
        .context("running git (is it on lososd's unit path? see modules/daemon.nix)")?;
    if let (Some(input), Some(mut stdin)) = (input, child.stdin.take()) {
        stdin.write_all(input).context("writing to git")?;
    }
    child.wait_with_output().context("waiting for git")
}

/// [`app_git`] that must succeed; the first stderr line is the error.
fn app_git_ok(
    paths: &Paths,
    id: &str,
    with_auth: bool,
    args: &[&str],
    input: Option<&[u8]>,
) -> anyhow::Result<String> {
    let out = app_git(paths, id, with_auth, args, input)?;
    if !out.status.success() {
        anyhow::bail!("git {}: {}", args.join(" "), first_line(&out.stderr));
    }
    Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
}

/// The ref a fetch of an app's repository leaves the remote branch in.
const APP_REMOTE_REF: &str = "refs/losos/remote";

/// `git` against a scratch index instead of the repository's own, so a
/// follow can assemble its tree without touching the working tree or what is
/// staged until it fast-forwards. Must succeed, like [`git_ok`].
fn git_scratch(paths: &Paths, index: &Path, args: &[&str]) -> anyhow::Result<String> {
    let out = std::process::Command::new("git")
        .arg("-C")
        .arg(&paths.config_dir)
        .args(args)
        .env("HOME", &paths.state_dir)
        .env("GIT_INDEX_FILE", index)
        .env("GIT_TERMINAL_PROMPT", "0")
        .stdin(std::process::Stdio::null())
        .output()
        .context("running git (is it on lososd's unit path? see modules/daemon.nix)")?;
    if !out.status.success() {
        anyhow::bail!("git {}: {}", args.join(" "), first_line(&out.stderr));
    }
    Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
}

/// Where a follow keeps the published commit it fetched, took, and the box
/// commit it made. Refs rather than files, so the commits they name stay in
/// the repository through `git gc`.
const FETCHED_REF: &str = "refs/losos/fetched";
const UPSTREAM_REF: &str = "refs/losos/upstream";
const FOLLOWED_REF: &str = "refs/losos/followed";
/// Where a fetch of the mesh mirror's branch is kept (crate::autoprovision).
const MIRROR_FETCHED_REF: &str = "refs/losos/provision-mirror";
/// The universal empty tree, for a mirror push onto a branch that does not
/// exist yet.
const EMPTY_TREE: &str = "4b825dc642cb6eb9a060e54bf8d69288fbee4904";

/// A ref's commit, `None` when the ref does not exist.
fn git_ref(paths: &Paths, name: &str) -> anyhow::Result<Option<String>> {
    let out = git(paths, false, &["rev-parse", "--verify", "-q", name])?;
    if !out.status.success() {
        return Ok(None);
    }
    Ok(Some(
        String::from_utf8_lossy(&out.stdout).trim().to_string(),
    ))
}

/// `git` that must succeed; the first stderr line is the error.
fn git_ok(paths: &Paths, with_auth: bool, args: &[&str]) -> anyhow::Result<String> {
    let out = git(paths, with_auth, args)?;
    if !out.status.success() {
        anyhow::bail!("git {}: {}", args.join(" "), first_line(&out.stderr));
    }
    Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
}

impl crate::recovery::CodeStore for FileCodeStore {
    fn read_code(&mut self) -> anyhow::Result<Option<String>> {
        match std::fs::read_to_string(&self.path) {
            Ok(s) => Ok(Some(s)),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
            // Must be an error rather than `None`: `ensure_code` mints over a
            // `None`, so reporting an EIO or an EACCES that way would destroy a
            // code the owner is still holding on paper. `tests/recovery.rs`
            // asserts the propagation.
            Err(e) => Err(anyhow::Error::new(e).context(format!(
                "reading the recovery code at {}",
                self.path.display()
            ))),
        }
    }

    fn write_code(&mut self, code: &str) -> anyhow::Result<()> {
        // Trailing newline so `cat` of the file in a rescue shell prints
        // cleanly; `is_well_formed` trims, so the round trip is exact.
        atomic_write_secret(&self.path, format!("{code}\n").as_bytes())
            .with_context(|| format!("writing the recovery code to {}", self.path.display()))
    }

    fn fresh_bytes(&mut self) -> anyhow::Result<[u8; 16]> {
        random_bytes()
    }
}

/// Read the persisted state.
///
/// A missing file means a fresh appliance. A *corrupt* file is read as the
/// defaults rather than raising: the admin UI going blank is a worse failure
/// than silently resetting to defaults, and the next write repairs the file.
///
/// With one exception: a corrupt or otherwise unreadable file reads as **claimed**. Unclaimed is the
/// state in which `POST /api/setup/claim` needs no token, so failing open
/// here would hand an owned box to the next LAN caller whenever its state
/// file was damaged. A genuinely fresh box has no file, not a corrupt one.
pub fn read_state(path: &Path) -> State {
    let bytes = match std::fs::read(path) {
        Ok(b) => b,
        // `read` reports NotFound for a dangling symlink too, so absence is
        // confirmed on the directory entry itself: only an entry that is really
        // missing is a fresh box, and an entry that exists (or cannot be
        // inspected) is not.
        Err(e)
            if e.kind() == std::io::ErrorKind::NotFound
                && matches!(
                    std::fs::symlink_metadata(path),
                    Err(ref m) if m.kind() == std::io::ErrorKind::NotFound
                ) =>
        {
            return State::default();
        }
        Err(e) => {
            // A path that became a directory, lost traversal permission or
            // hit an I/O error is not a fresh box: fail closed like corruption.
            tracing::warn!(path = %path.display(), error = %e, "state file unreadable; using defaults (claimed)");
            return State {
                claimed: true,
                ..State::default()
            };
        }
    };
    match serde_json::from_slice::<State>(&bytes) {
        Ok(s) => s,
        Err(e) => {
            tracing::warn!(path = %path.display(), error = %e, "unreadable state file; using defaults (claimed)");
            State {
                claimed: true,
                ..State::default()
            }
        }
    }
}

/// Persist the state atomically.
pub fn write_state(path: &Path, s: &State) -> anyhow::Result<()> {
    let bytes = serde_json::to_vec(s).context("encoding state")?;
    atomic_write(path, &bytes)
}

// ── Backups and erasing the box ─────────────────────────────────────────

/// Where the backup machinery keeps its files, from the environment
/// `modules/backup.nix` gives lososd, with the appliance defaults.
#[derive(Debug, Clone)]
pub struct BackupFiles {
    /// The bucket, as JSON, 0600, without its secret key: that is in the
    /// credential store as [`crate::backup::CREDENTIAL`], with the rest of
    /// what the units read.
    pub target: PathBuf,
    /// The scripts' working directory: the log, the report, the staged
    /// settings of a restore.
    pub dir: PathBuf,
    /// The repository password a backup uses: the recovery code.
    pub recovery_code: PathBuf,
    /// The code a restore was given, on `/run`.
    pub restore_code: PathBuf,
    pub backup_script: Option<String>,
    pub restore_script: Option<String>,
    pub grace_secs: u64,
    /// What `losos-factory-wipe.service` looks for at boot.
    pub wipe_marker: PathBuf,
    /// What an erase gave up outside the box; the wipe keeps it.
    pub erase_report: PathBuf,
}

impl BackupFiles {
    pub fn from_env() -> Self {
        let var = |k: &str| std::env::var(k).ok().filter(|v| !v.is_empty());
        BackupFiles {
            target: PathBuf::from(env_or(
                "LOSOS_BACKUP_TARGET_FILE",
                "/var/secrets/losos-backup.json",
            )),
            dir: PathBuf::from(env_or("LOSOS_BACKUP_DIR", "/var/lib/losos-backup")),
            recovery_code: crate::recovery::code_file(),
            restore_code: PathBuf::from(env_or(
                "LOSOS_RESTORE_CODE_FILE",
                "/run/losos/restore-code",
            )),
            backup_script: var("LOSOS_BACKUP_SCRIPT"),
            restore_script: var("LOSOS_RESTORE_SCRIPT"),
            grace_secs: var("LOSOS_ERASE_GRACE_SECS")
                .and_then(|v| v.parse().ok())
                .unwrap_or(900),
            wipe_marker: PathBuf::from(env_or("LOSOS_WIPE_MARKER", "/persist/.losos-factory-wipe")),
            erase_report: PathBuf::from(env_or(
                "LOSOS_ERASE_REPORT",
                "/var/lib/losos-erase/report.json",
            )),
        }
    }

    pub fn log(&self) -> PathBuf {
        self.dir.join("job.log")
    }

    /// Written by the backup script after a successful run.
    pub fn report(&self) -> PathBuf {
        self.dir.join("last.json")
    }

    /// Where the restore script leaves the `overrides.nix` it brought back.
    pub fn restored_overrides(&self) -> PathBuf {
        self.dir.join("restored-overrides.nix")
    }
}

/// Rewrite an older build's bucket file without its secret key, once the
/// keys are sealed in the credential store. Called at start as well, so the
/// plaintext goes on the first boot of a new build and not on the next visit
/// to the Backups pane.
pub fn scrub_backup_target(path: &Path, target: &crate::backup::Target) -> anyhow::Result<()> {
    let creds = crate::credentials::Credentials::from_env();
    if creds.registry()?.is_none() || creds.get(crate::backup::CREDENTIAL)?.is_none() {
        return Ok(());
    }
    let mut public = target.clone();
    public.secret_access_key.clear();
    atomic_write_secret(path, &serde_json::to_vec_pretty(&public)?)?;
    tracing::info!(path = %path.display(), "removed the plaintext secret key from the bucket file");
    Ok(())
}

/// [`scrub_backup_target`] for whatever bucket file is there.
pub fn scrub_backup_target_at_start() {
    let path = BackupFiles::from_env().target;
    let Ok(Some(text)) = read_if_present(&path, "reading the backup target") else {
        return;
    };
    let Ok(target) = serde_json::from_str::<crate::backup::Target>(&text) else {
        return;
    };
    if target.secret_access_key.is_empty() {
        return;
    }
    if let Err(e) = scrub_backup_target(&path, &target) {
        tracing::warn!(error = %e, "could not take the secret key out of the bucket file");
    }
}

/// The `systemd-run` arguments for one backup or restore job.
///
/// The bucket's keys arrive as the encrypted credential
/// [`crate::backup::CREDENTIAL`], which systemd opens into the unit's own
/// credential directory, and the password through `RESTIC_PASSWORD_FILE`:
/// neither is ever an argument here, so `ps` and the journal never show
/// them. The script carries its own PATH (it is a
/// `writeShellApplication`), so unlike a rebuild nothing of lososd's is
/// passed on.
pub fn backup_launch_args(
    files: &BackupFiles,
    kind: crate::backup::Kind,
    job: &str,
    script: &str,
) -> Vec<String> {
    let log = files.log().to_string_lossy().into_owned();
    let password = match kind {
        crate::backup::Kind::Backup => &files.recovery_code,
        crate::backup::Kind::Restore => &files.restore_code,
    };
    vec![
        format!("--unit={}", kind.unit(job)),
        format!("--description=losos {} {job}", kind.as_str()),
        format!(
            "--property=LoadCredentialEncrypted={}",
            crate::backup::CREDENTIAL
        ),
        format!("--property=StandardOutput=append:{log}"),
        format!("--property=StandardError=append:{log}"),
        format!("--setenv=LOSOS_BACKUP_DIR={}", files.dir.display()),
        format!("--setenv=RESTIC_PASSWORD_FILE={}", password.display()),
        script.to_string(),
    ]
}

/// `$LOSOS_APPS_DIR`, one directory per installed app.
fn apps_dir() -> PathBuf {
    PathBuf::from(env_or("LOSOS_APPS_DIR", "/var/lib/losos/apps"))
}

/// The `systemd-run` arguments for one app job. The job reads everything
/// else from the app's record, so nothing the owner typed is an argument.
/// `CollectMode` lets the next job for the same app reuse the unit name
/// after a failed one.
pub fn app_launch_args(
    release: &str,
    action: crate::apps::Action,
    log: &str,
    script: &str,
) -> Vec<String> {
    vec![
        format!("--unit={}", crate::apps::job_unit(release)),
        format!("--description=losos app {} {release}", action.as_str()),
        "--property=CollectMode=inactive-or-failed".to_string(),
        format!("--property=StandardOutput=append:{log}"),
        format!("--property=StandardError=append:{log}"),
        format!("--setenv=LOSOS_APPS_DIR={}", apps_dir().display()),
        script.to_string(),
        action.as_str().to_string(),
        release.to_string(),
    ]
}

/// Helm's own state, kept with lososd's: a repository index, a pulled chart.
fn helm_command() -> std::process::Command {
    let home = PathBuf::from(env_or("LOSOS_HELM_HOME", "/var/lib/losos/helm"));
    let mut cmd = std::process::Command::new("timeout");
    cmd.arg("120")
        .arg("helm")
        .env("HELM_CACHE_HOME", home.join("cache"))
        .env("HELM_CONFIG_HOME", home.join("config"))
        .env("HELM_DATA_HOME", home.join("data"));
    cmd
}

/// The last non-empty line a command wrote to stderr, for the journal.
fn last_line(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes)
        .lines()
        .rev()
        .find(|l| !l.trim().is_empty())
        .unwrap_or("")
        .trim()
        .to_string()
}

/// Pull the chart into a scratch directory and read its values and schema.
///
/// `helm pull` rather than a catalogue's copy of the values: the chart is
/// what gets installed, so its own `values.yaml` is what the form should
/// start from. The YAML becomes JSON through `yq`, the same tool the install
/// job's shaping uses, because this crate has no YAML parser and a new
/// dependency is a new `cargoHash` (see `crate::catalogue`).
fn fetch_chart_files(chart: &crate::apps::ChartRef) -> anyhow::Result<crate::apps::ChartFiles> {
    let seq = JOB_SEQ.fetch_add(1, Ordering::Relaxed);
    let tmp = std::env::temp_dir().join(format!("losos-chart-{}-{seq}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp);
    std::fs::create_dir_all(&tmp).context("making a scratch directory for the chart")?;
    let result = (|| {
        let (reference, repo) = chart.helm_ref();
        let mut cmd = helm_command();
        cmd.args(["pull", "--untar", "--untardir"])
            .arg(&tmp)
            .args(["--version", &chart.version]);
        if let Some(repo) = &repo {
            cmd.args(["--repo", repo]);
        }
        let out = cmd
            .arg("--")
            .arg(&reference)
            .output()
            .context("running helm pull")?;
        anyhow::ensure!(
            out.status.success(),
            "helm pull {reference} failed: {}",
            last_line(&out.stderr)
        );
        let dir = std::fs::read_dir(&tmp)?
            .filter_map(Result::ok)
            .map(|e| e.path())
            .find(|p| p.is_dir())
            .context("the chart archive held no chart")?;
        let values_path = dir.join("values.yaml");
        let values_yaml = match std::fs::read_to_string(&values_path) {
            Ok(text) => text,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
            Err(e) => return Err(e).context("reading the chart's values"),
        };
        anyhow::ensure!(
            values_yaml.len() <= crate::apps::MAX_VALUES_YAML_BYTES,
            "the chart's values.yaml is larger than this box will edit"
        );
        let values = if values_yaml.trim().is_empty() {
            serde_json::json!({})
        } else {
            let out = std::process::Command::new("yq")
                .args(["-o=json", "-I=0", "."])
                .arg(&values_path)
                .output()
                .context("running yq")?;
            anyhow::ensure!(
                out.status.success(),
                "yq could not read the chart's values: {}",
                last_line(&out.stderr)
            );
            match serde_json::from_slice::<serde_json::Value>(&out.stdout)? {
                serde_json::Value::Null => serde_json::json!({}),
                v => v,
            }
        };
        let schema = std::fs::read(dir.join("values.schema.json"))
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok());
        Ok(crate::apps::ChartFiles {
            values_yaml,
            values,
            schema,
        })
    })();
    let _ = std::fs::remove_dir_all(&tmp);
    result
}

/// Read a file; one that is not there reads as `None`, any other failure is
/// an error carrying `what`.
fn read_if_present(path: impl AsRef<Path>, what: &str) -> anyhow::Result<Option<String>> {
    match std::fs::read_to_string(path) {
        Ok(text) => Ok(Some(text)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(anyhow::Error::new(e).context(what.to_owned())),
    }
}

/// Remove a file; one that is not there is already removed.
fn remove_if_present(path: &Path) -> anyhow::Result<()> {
    match std::fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(anyhow::Error::new(e).context(format!("removing {}", path.display()))),
    }
}

/// The production backend.
///
/// Every clone shares one lock, and that lock is the whole serialisation story
/// for `state.json`. There used to be two: `dbus` and `http` each built their
/// own, so a D-Bus `Change` and a `POST /api/change` raced, and the rebuild
/// watcher recorded outcomes under no lock at all — which could drop a
/// finished rebuild, or clobber the record of the one that replaced it.
///
/// Cloning is cheap and carries no state: the paths are immutable and the lock
/// is shared, so a clone is a second handle to the same appliance.
#[derive(Debug, Clone)]
pub struct IoLosos {
    pub paths: Paths,
    state_lock: Arc<Mutex<()>>,
    /// The latest edge scan (`crate::edge`), shared by every clone. `None`
    /// until the scanner thread has run once; `GET /api/edge` then answers
    /// `discovery.state = searching` rather than blocking on a browse.
    edge: Arc<Mutex<Option<crate::edge::EdgeStatus>>>,
    /// True while `scan_edge` is in a browse. The Mesh pane's spinner
    /// reads this through `discovery.state`.
    scanning: Arc<AtomicBool>,
    /// Bumped when the cached scan or the in-flight flag changes, so
    /// `GET /api/edge/watch` can push the Mesh pane a new list.
    edge_watch: tokio::sync::watch::Sender<u64>,
}

impl IoLosos {
    /// A backend and a fresh lock. Call this **once** per process and clone the
    /// result; two separately constructed backends do not serialise each other.
    pub fn new(paths: Paths) -> Self {
        let (edge_watch, _) = tokio::sync::watch::channel(0);
        IoLosos {
            paths,
            state_lock: Arc::new(Mutex::new(())),
            edge: Arc::new(Mutex::new(None)),
            scanning: Arc::new(AtomicBool::new(false)),
            edge_watch,
        }
    }

    /// Tell watchers the list of edge gateways may have changed.
    fn notify_edge(&self) {
        self.edge_watch.send_modify(|n| *n = n.wrapping_add(1));
    }

    /// A receiver that fires whenever [`IoLosos::notify_edge`] runs.
    pub fn subscribe_edge(&self) -> tokio::sync::watch::Receiver<u64> {
        self.edge_watch.subscribe()
    }

    /// Look for an edge gateway now and remember the answer. What the scanner
    /// thread calls on its cadence, and what `edge_status` falls back to
    /// before the thread's first pass.
    pub fn scan_edge(&self) -> crate::edge::EdgeStatus {
        self.scanning.store(true, Ordering::Release);
        self.notify_edge();
        let status = self.scan_edge_inner();
        self.scanning.store(false, Ordering::Release);
        self.notify_edge();
        status
    }

    fn scan_edge_inner(&self) -> crate::edge::EdgeStatus {
        // An edgeless box (modules/edgeless.nix) looks for no edge: no
        // registrar probe, no LAN browse, and no path files for units it
        // does not run.
        if crate::edge::edgeless() {
            let status = crate::edge::edgeless_status();
            *self.edge.lock().unwrap_or_else(|p| p.into_inner()) = Some(status.clone());
            self.notify_edge();
            return status;
        }
        let mut status = scan_edge_now();
        self.route_edge(&mut status);
        tracing::debug!(
            reachable = status.reachable,
            edges = status.edges.len(),
            lan_searched = status.lan_searched,
            "edge scan"
        );
        *self.edge.lock().unwrap_or_else(|p| p.into_inner()) = Some(status.clone());
        drive_edge_path(&status);
        self.publish_managed();
        status
    }

    /// Where the box keeps the secondary cluster it belongs to
    /// (`crate::edge::choose_path`): one line, beside `state.json`.
    fn edge_cluster_file(&self) -> PathBuf {
        self.paths.state_dir.join("edge-cluster")
    }

    fn edge_cluster(&self) -> Option<String> {
        std::fs::read_to_string(self.edge_cluster_file())
            .ok()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
    }

    /// The registrar URL the owner last connected to (`POST /api/edge/path`).
    fn edge_prefer_file(&self) -> PathBuf {
        self.paths.state_dir.join("edge-prefer")
    }

    fn edge_prefer(&self) -> Option<String> {
        std::fs::read_to_string(self.edge_prefer_file())
            .ok()
            .map(|s| s.trim().trim_end_matches('/').to_string())
            .filter(|s| crate::edge::plain_http_url(s))
    }

    fn edge_hold_file(&self) -> PathBuf {
        self.paths.state_dir.join("edge-hold.env")
    }

    /// The path a live custom domain holds this box to. Taken the first time
    /// a scan sees live domains (the path in use then, which is the edge the
    /// domain was set up through), dropped once the box has none. Kept in
    /// the env file's own format beside `state.json`.
    fn edge_hold(&self, current_env: Option<&str>) -> Option<crate::edge::EdgePath> {
        let names =
            std::fs::read_to_string(env_or("LOSOS_PUBLIC_NAMES_FILE", DEFAULT_PUBLIC_NAMES_FILE))
                .ok()
                .and_then(|t| serde_json::from_str::<Vec<String>>(&t).ok())
                .unwrap_or_default();
        let file = self.edge_hold_file();
        if names.is_empty() {
            if let Err(e) = remove_if_present(&file) {
                tracing::warn!(error = %e, "could not drop the custom domain's hold on the edge");
            }
            return None;
        }
        if let Some(held) = std::fs::read_to_string(&file)
            .ok()
            .and_then(|env| crate::edge::path_from_env(&env))
        {
            return Some(held);
        }
        let env = current_env?;
        let held = crate::edge::path_from_env(env)?;
        tracing::info!(edge = %held.url, "a custom domain holds this box to the edge it uses");
        if let Err(e) = atomic_write(&file, env.as_bytes()) {
            tracing::warn!(error = %e, "could not write down the custom domain's edge");
        }
        Some(held)
    }

    /// Choose the path for this box: in its own cluster, staying on the
    /// gateway it uses now, or on the edge a custom domain holds it to. A
    /// box in no cluster yet settles in the one the rule picked, and that is
    /// written down so the next scan keeps it.
    fn route_edge(&self, status: &mut crate::edge::EdgeStatus) {
        let member_of = self.edge_cluster();
        let current_env = edge_path_file().and_then(|f| std::fs::read_to_string(f).ok());
        let current = self.edge_prefer().or_else(|| {
            current_env
                .as_deref()
                .and_then(|env| crate::edge::env_value(env, "LOSOS_EDGE_PATH_URL"))
                .map(str::to_string)
        });
        let hold = self.edge_hold(current_env.as_deref());
        let seed = std::env::var("LOSOS_APPLIANCE_ID").unwrap_or_default();
        let bans = edge_bans();
        status.route(&crate::edge::PathRule {
            member_of: member_of.as_deref(),
            current: current.as_deref(),
            hold: hold.as_ref(),
            seed: &seed,
            bans: Some(&bans),
        });
        if let Some(left) = &status.left_banned {
            tracing::warn!(edge = %left, to = ?status.path.as_ref().map(|p| &p.url), "the edge this box used is banned; it moves");
            // A hold a ban broke follows the box to its new edge.
            if hold.as_ref().is_some_and(|h| &h.url == left) {
                let next = status.path.as_ref().map(|p| crate::edge::path_env(p, None));
                let written = match next {
                    Some(env) => atomic_write(&self.edge_hold_file(), env.as_bytes()),
                    None => remove_if_present(&self.edge_hold_file()),
                };
                if let Err(e) = written {
                    tracing::warn!(error = %e, "could not move the custom domain's hold");
                }
            }
        }
        // Only a cluster a gateway named is written down. A gateway in none
        // counts as a cluster of its own named by its host, and a box pinned
        // to that name would lose it the moment the gateway joins a real one.
        let named = status
            .path
            .as_ref()
            .and_then(|p| p.cluster.as_ref())
            .filter(|c| status.cluster.as_ref() == Some(*c));
        if member_of.is_none() {
            if let Some(cluster) = named {
                tracing::info!(cluster = %cluster, "this box settles in a secondary cluster");
                if let Err(e) =
                    atomic_write(&self.edge_cluster_file(), format!("{cluster}\n").as_bytes())
                {
                    tracing::warn!(error = %e, "could not write down the box's secondary cluster");
                }
            }
        }
    }

    /// The owner moves the box to `cluster`, or lets it settle anew
    /// (`None`): written down, then the path is chosen again from the last
    /// scan and the tunnel units follow at once.
    pub fn set_edge_cluster(
        &self,
        cluster: Option<&str>,
    ) -> anyhow::Result<crate::edge::EdgeStatus> {
        match cluster {
            Some(c) => atomic_write(&self.edge_cluster_file(), format!("{c}\n").as_bytes())?,
            None => match std::fs::remove_file(self.edge_cluster_file()) {
                Ok(()) => {}
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
                Err(e) => return Err(e.into()),
            },
        }
        let mut status = self.edge_cached();
        self.route_edge(&mut status);
        *self.edge.lock().unwrap_or_else(|p| p.into_inner()) = Some(status.clone());
        drive_edge_path(&status);
        self.publish_managed();
        self.notify_edge();
        Ok(status)
    }

    /// The owner connects to the discovered gateway at `url`, or forgets
    /// that preference (`None`). A local gateway also becomes this box's
    /// cluster. The last scan is routed again and the tunnel units follow.
    pub fn set_edge_path(&self, url: Option<&str>) -> anyhow::Result<crate::edge::EdgeStatus> {
        match url {
            Some(u) => {
                let status = self.edge_cached();
                let edge = crate::edge::check_path_connect(&status, u)?;
                atomic_write(
                    &self.edge_prefer_file(),
                    format!("{}\n", edge.url).as_bytes(),
                )?;
                if edge.tier == crate::edge::Tier::Secondary {
                    let cluster = crate::edge::cluster_key(edge);
                    atomic_write(&self.edge_cluster_file(), format!("{cluster}\n").as_bytes())?;
                }
            }
            None => match std::fs::remove_file(self.edge_prefer_file()) {
                Ok(()) => {}
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
                Err(e) => return Err(e.into()),
            },
        }
        let mut status = self.edge_cached();
        self.route_edge(&mut status);
        *self.edge.lock().unwrap_or_else(|p| p.into_inner()) = Some(status.clone());
        drive_edge_path(&status);
        self.publish_managed();
        self.notify_edge();
        Ok(status)
    }

    /// Whether the company edge in use may manage this box now
    /// (`crate::edge::manager_active`): the owner switched it on for this
    /// very edge, and it is still the path.
    pub fn edge_manager_active(&self) -> bool {
        let managed_by = read_state(&self.paths.state_file()).managed_by;
        managed_by.is_some()
            && crate::edge::manager_active(managed_by.as_deref(), &self.edge_cached())
    }

    /// Tell `losos-registrar announce` whether to say on its heartbeats that
    /// the edge may manage this box (`$LOSOS_EDGE_MANAGED_FILE`, which
    /// modules/proxy.nix passes as `--managed-file`). The file only lets the
    /// edge show the box's settings; what the edge may do is decided here, on
    /// every call, by [`IoLosos::edge_manager_active`].
    pub fn publish_managed(&self) {
        let Some(file) = std::env::var("LOSOS_EDGE_MANAGED_FILE")
            .ok()
            .filter(|v| !v.is_empty())
        else {
            return;
        };
        let file = PathBuf::from(file);
        if self.edge_manager_active() {
            if !file.exists() {
                if let Err(e) = atomic_write(&file, b"1\n") {
                    tracing::error!(error = %e, path = %file.display(), "could not write the managed marker");
                }
            }
        } else if file.exists() {
            if let Err(e) = std::fs::remove_file(&file) {
                tracing::error!(error = %e, path = %file.display(), "could not clear the managed marker");
            }
        }
    }

    /// The cached scan, or unknown before the first. GET /api/edge must
    /// not wait for a browse: it reports searching until this is filled.
    fn edge_cached(&self) -> crate::edge::EdgeStatus {
        self.edge
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .clone()
            .unwrap_or_else(crate::edge::EdgeStatus::unknown)
    }

    /// Take the state lock.
    ///
    /// Poisoning is recovered from on purpose. The mutex guards no in-memory
    /// invariant — the state is a file, and a corrupt one already reads as the
    /// default — so honouring the poison would turn one panicked command into a
    /// permanently dead admin surface on a box with no shell to repair it.
    pub(crate) fn lock_state(&self) -> MutexGuard<'_, ()> {
        self.state_lock.lock().unwrap_or_else(|poisoned| {
            tracing::warn!("state lock was poisoned by a panicking command; recovering");
            poisoned.into_inner()
        })
    }

    /// Run one command with the state lock held from the first effect to the
    /// last.
    ///
    /// Per-effect locking would not do: a command is a read-modify-write spread
    /// over several trait calls (`load_state`, mutate, `save_state`,
    /// `spawn_rebuild`), and two of them interleaving is exactly the race this
    /// prevents.
    ///
    /// Not reentrant — never call it from inside `f`.
    pub fn serialized<T>(
        &self,
        f: impl FnOnce(&mut IoLosos) -> anyhow::Result<T>,
    ) -> anyhow::Result<T> {
        let _guard = self.lock_state();
        let mut backend = self.clone();
        f(&mut backend)
    }
}

impl Losos for IoLosos {
    fn load_state(&mut self) -> anyhow::Result<State> {
        Ok(read_state(&self.paths.state_file()))
    }

    fn edge_status(&mut self) -> anyhow::Result<crate::edge::EdgeStatus> {
        Ok(self.edge_cached())
    }

    fn edge_scanning(&self) -> bool {
        self.scanning.load(Ordering::Acquire)
    }

    fn set_edge_cluster(
        &mut self,
        cluster: Option<&str>,
    ) -> anyhow::Result<crate::edge::EdgeStatus> {
        IoLosos::set_edge_cluster(self, cluster)
    }

    fn set_edge_path(&mut self, url: Option<&str>) -> anyhow::Result<crate::edge::EdgeStatus> {
        IoLosos::set_edge_path(self, url)
    }

    fn edge_preferred(&self) -> Option<String> {
        self.edge_prefer()
    }

    fn public_tls(&mut self) -> anyhow::Result<crate::edge::PublicTls> {
        let dir = std::path::PathBuf::from(env_or("LOSOS_PUBLIC_TLS_DIR", DEFAULT_PUBLIC_TLS_DIR));
        let read = |name: &str| -> anyhow::Result<Option<String>> {
            let path = dir.join(name);
            match std::fs::read_to_string(&path) {
                Ok(body) => Ok(Some(body)),
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
                Err(e) => Err(e).with_context(|| format!("reading {}", path.display())),
            }
        };
        Ok(crate::edge::public_tls_from(
            read("ready")?.as_deref(),
            read("probe.json")?.as_deref(),
        ))
    }

    fn save_state(&mut self, s: &State) -> anyhow::Result<()> {
        write_state(&self.paths.state_file(), s)
    }

    fn write_overrides(&mut self, body: &str) -> anyhow::Result<()> {
        atomic_write(&self.paths.overrides_file, body.as_bytes())
    }

    fn read_overrides(&mut self) -> anyhow::Result<String> {
        match std::fs::read_to_string(&self.paths.overrides_file) {
            Ok(body) => Ok(body),
            // Absent means a fresh appliance, and the committed defaults are
            // the honest answer. A read *error* is not the same thing: reporting
            // defaults would have the settings page paint values the box is not
            // running, and the next Apply would write them over the real config.
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                Ok(DEFAULT_OVERRIDES_NIX.to_string())
            }
            Err(e) => Err(anyhow::Error::new(e)
                .context(format!("reading {}", self.paths.overrides_file.display()))),
        }
    }

    fn spawn_rebuild(&mut self, job: &str) -> anyhow::Result<()> {
        supervisor::spawn_rebuild(self, job)
    }

    fn rebuild_log_tail(&mut self) -> anyhow::Result<String> {
        Ok(supervisor::log_tail(&self.paths.rebuild_log()))
    }

    fn cloud_request(
        &mut self,
        request: &crate::pins::CloudRequest<'_>,
    ) -> anyhow::Result<(u16, Vec<u8>)> {
        use std::io::Read;
        use std::os::unix::net::UnixStream;
        use std::time::Duration;
        // A folder of a few hundred entries is well under this; anything
        // past it is not read.
        const MAX_BYTES: usize = 4 * 1024 * 1024;

        // LosOS Cloud's socket (modules/cloud.nix). It believes the person
        // a request names because only nginx and root can open it.
        let socket = std::env::var("LOSOS_CLOUD_SOCKET")
            .ok()
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "/run/losos-cloud/http.sock".to_string());
        let bytes = crate::pins::request_bytes(request);
        let mut stream = UnixStream::connect(&socket)
            .with_context(|| format!("connecting to LosOS Cloud at {socket}"))?;
        stream.set_read_timeout(Some(Duration::from_secs(15)))?;
        stream.set_write_timeout(Some(Duration::from_secs(5)))?;
        stream
            .write_all(&bytes)
            .context("sending the request to LosOS Cloud")?;
        let mut raw = Vec::new();
        stream
            .take(MAX_BYTES as u64)
            .read_to_end(&mut raw)
            .context("reading LosOS Cloud's answer")?;
        crate::pins::split_response(&raw).context("LosOS Cloud's answer is not HTTP")
    }

    fn load_user_apps(&mut self) -> anyhow::Result<crate::user_apps::UserApps> {
        Ok(
            read_if_present(self.paths.user_apps_file(), "reading the apps")?
                .and_then(|text| serde_json::from_str(&text).ok())
                .unwrap_or_default(),
        )
    }

    fn save_user_apps(&mut self, apps: &crate::user_apps::UserApps) -> anyhow::Result<()> {
        let bytes = serde_json::to_vec(apps).context("encoding the apps")?;
        atomic_write(&self.paths.user_apps_file(), &bytes)
    }

    fn load_app_data(&mut self, id: &str) -> anyhow::Result<crate::user_apps::AppData> {
        Ok(
            read_if_present(self.paths.app_data_file(id), "reading an app's data")?
                .and_then(|text| serde_json::from_str(&text).ok())
                .unwrap_or_default(),
        )
    }

    fn save_app_data(&mut self, id: &str, data: &crate::user_apps::AppData) -> anyhow::Result<()> {
        let bytes = serde_json::to_vec(data).context("encoding an app's data")?;
        atomic_write(&self.paths.app_data_file(id), &bytes)
    }

    fn remove_app_data(&mut self, id: &str) -> anyhow::Result<()> {
        remove_if_present(&self.paths.app_data_file(id))
    }

    fn load_store(&mut self) -> anyhow::Result<crate::store::State> {
        Ok(
            read_if_present(self.paths.store_file(), "reading the store")?
                .and_then(|text| serde_json::from_str(&text).ok())
                .unwrap_or_default(),
        )
    }

    fn save_store(&mut self, state: &crate::store::State) -> anyhow::Result<()> {
        let bytes = serde_json::to_vec(state).context("encoding the store")?;
        // Install values and share links are not public: 0600 in the
        // daemon's 0700 state directory, from the moment of creation.
        atomic_write_secret(&self.paths.store_file(), &bytes)
    }

    fn save_installed(&mut self, record: &crate::store::StoreInstalled) -> anyhow::Result<()> {
        crate::store::validate_id(&record.id).map_err(|e| anyhow::anyhow!("{e}"))?;
        let bytes = serde_json::to_vec(record).context("encoding an installed item")?;
        atomic_write_secret(&self.paths.store_installed_file(&record.id), &bytes)
    }

    fn remove_installed(&mut self, id: &str) -> anyhow::Result<()> {
        crate::store::validate_id(id).map_err(|e| anyhow::anyhow!("{e}"))?;
        remove_if_present(&self.paths.store_installed_file(id))
    }

    fn store_fetch(
        &mut self,
        url: &str,
        max_bytes: usize,
        timeout_secs: u32,
    ) -> anyhow::Result<String> {
        // Belt and braces: the pure layer builds only allowlisted URLs, and
        // curl gets the same check here so a future caller cannot turn this
        // effect into an SSRF primitive.
        crate::store::validate_fetch_url(url).map_err(|e| anyhow::anyhow!("{e}"))?;
        curl_get_bounded(url, max_bytes, timeout_secs)
    }

    fn store_token(&mut self) -> anyhow::Result<String> {
        Ok(hex(&random_bytes::<24>()?))
    }

    fn connection_gate(&mut self) -> losos_gate::Gate {
        crate::store::GateFile::read_gate()
    }

    fn app_repo_head(&mut self, id: &str) -> anyhow::Result<Option<String>> {
        if !self.paths.app_repo_dir(id).exists() {
            return Ok(None);
        }
        let branch = format!("refs/heads/{}", crate::app_repo::BRANCH);
        let out = app_git(
            &self.paths,
            id,
            false,
            &["rev-parse", "--verify", "-q", &branch],
            None,
        )?;
        if !out.status.success() {
            return Ok(None);
        }
        Ok(Some(
            String::from_utf8_lossy(&out.stdout).trim().to_string(),
        ))
    }

    fn app_repo_commit(
        &mut self,
        id: &str,
        files: &[(&str, String)],
        subject: &str,
        body: &str,
    ) -> anyhow::Result<Option<String>> {
        let dir = self.paths.app_repo_dir(id);
        if !dir.exists() {
            let parent = dir.parent().context("an app repository has a parent")?;
            std::fs::create_dir_all(parent).context("making the apps directory")?;
            let out = std::process::Command::new("git")
                .args(["init", "-q", "--bare", "-b", crate::app_repo::BRANCH])
                .arg(&dir)
                .env("HOME", &self.paths.state_dir)
                .stdin(std::process::Stdio::null())
                .output()
                .context("running git (is it on lososd's unit path? see modules/daemon.nix)")?;
            if !out.status.success() {
                anyhow::bail!("git init: {}", first_line(&out.stderr));
            }
        }
        // The tree, written straight into the object store: a bare
        // repository has no working tree to stage from. The head's other
        // entries (files and folders the owner added) are kept as they are.
        let head = self.app_repo_head(id)?;
        let mut listing = String::new();
        if let Some(head) = &head {
            let entries = app_git_ok(&self.paths, id, false, &["ls-tree", "-z", head], None)?;
            for entry in entries.split('\0').filter(|e| !e.is_empty()) {
                let name = entry.split_once('\t').map_or("", |(_, n)| n);
                if !files.iter().any(|(f, _)| *f == name) {
                    listing.push_str(entry);
                    listing.push('\0');
                }
            }
        }
        for (name, text) in files {
            let blob = app_git_ok(
                &self.paths,
                id,
                false,
                &["hash-object", "-w", "--stdin"],
                Some(text.as_bytes()),
            )?;
            listing.push_str(&format!("100644 blob {blob}\t{name}\0"));
        }
        let tree = app_git_ok(
            &self.paths,
            id,
            false,
            &["mktree", "-z"],
            Some(listing.as_bytes()),
        )?;
        if let Some(head) = &head {
            let head_tree = app_git_ok(
                &self.paths,
                id,
                false,
                &["rev-parse", &format!("{head}^{{tree}}")],
                None,
            )?;
            if head_tree == tree {
                return Ok(None);
            }
        }
        let mut args = vec!["commit-tree", tree.as_str()];
        if let Some(head) = &head {
            args.extend(["-p", head.as_str()]);
        }
        args.extend(["-m", subject]);
        if !body.is_empty() {
            args.extend(["-m", body]);
        }
        let sha = app_git_ok(&self.paths, id, false, &args, None)?;
        let branch = format!("refs/heads/{}", crate::app_repo::BRANCH);
        let old = head.unwrap_or_default();
        app_git_ok(
            &self.paths,
            id,
            false,
            &["update-ref", &branch, &sha, &old],
            None,
        )?;
        tracing::info!(app = id, sha = %sha, subject, "committed an app's version");
        Ok(Some(sha))
    }

    fn app_repo_fetch(&mut self, id: &str, url: &str) -> anyhow::Result<Option<String>> {
        let branch = format!("refs/heads/{}", crate::app_repo::BRANCH);
        let out = app_git(
            &self.paths,
            id,
            true,
            &["ls-remote", "--heads", url, &branch],
            None,
        )?;
        if !out.status.success() {
            return Err(crate::config_repo::NotUp(format!(
                "LosOS Repos could not be reached ({})",
                first_line(&out.stderr)
            ))
            .into());
        }
        if String::from_utf8_lossy(&out.stdout).trim().is_empty() {
            return Ok(None);
        }
        let refspec = format!("+{branch}:{APP_REMOTE_REF}");
        app_git_ok(
            &self.paths,
            id,
            true,
            &["fetch", "-q", "--no-tags", url, &refspec],
            None,
        )?;
        Ok(Some(app_git_ok(
            &self.paths,
            id,
            false,
            &["rev-parse", APP_REMOTE_REF],
            None,
        )?))
    }

    fn app_repo_is_ancestor(&mut self, id: &str, ancestor: &str, of: &str) -> anyhow::Result<bool> {
        let out = app_git(
            &self.paths,
            id,
            false,
            &["merge-base", "--is-ancestor", ancestor, of],
            None,
        )?;
        match out.status.code() {
            Some(0) => Ok(true),
            Some(1) => Ok(false),
            _ => anyhow::bail!(
                "git merge-base --is-ancestor {ancestor} {of}: {}",
                first_line(&out.stderr)
            ),
        }
    }

    fn app_repo_show(&mut self, id: &str, rev: &str, path: &str) -> anyhow::Result<Option<String>> {
        let spec = format!("{rev}:{path}");
        let there = app_git(&self.paths, id, false, &["cat-file", "-e", &spec], None)?;
        if !there.status.success() {
            return Ok(None);
        }
        let out = app_git(&self.paths, id, false, &["cat-file", "blob", &spec], None)?;
        if !out.status.success() {
            anyhow::bail!("git cat-file blob {spec}: {}", first_line(&out.stderr));
        }
        Ok(Some(String::from_utf8_lossy(&out.stdout).into_owned()))
    }

    fn app_repo_set_head(&mut self, id: &str, sha: &str) -> anyhow::Result<()> {
        let branch = format!("refs/heads/{}", crate::app_repo::BRANCH);
        app_git_ok(&self.paths, id, false, &["update-ref", &branch, sha], None)?;
        Ok(())
    }

    fn app_repo_push(&mut self, id: &str, url: &str) -> anyhow::Result<()> {
        let branch = format!("refs/heads/{}", crate::app_repo::BRANCH);
        let refspec = format!("{branch}:{branch}");
        app_git_ok(&self.paths, id, true, &["push", "-q", url, &refspec], None)?;
        Ok(())
    }

    fn app_repo_remove(&mut self, id: &str) -> anyhow::Result<()> {
        match std::fs::remove_dir_all(self.paths.app_repo_dir(id)) {
            Ok(()) => Ok(()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(e) => Err(anyhow::Error::new(e).context("deleting an app's repository")),
        }
    }

    // ── Online growth of /persist ───────────────────────────────────────
    fn vg_free(&mut self) -> anyhow::Result<crate::grow::VgFree> {
        // `vgs --units b --nosuffix --noheadings -o vg_free_count,vg_extent_size`
        // gives the two numbers with no locale formatting to reparse. The
        // extent count is already a count, so --units only affects the size.
        let out = std::process::Command::new("vgs")
            .args([
                "--noheadings",
                "--nosuffix",
                "--units",
                "b",
                "-o",
                "vg_free_count,vg_extent_size",
                crate::grow::VG,
            ])
            .output()
            .with_context(|| format!("running vgs against {}", crate::grow::VG))?;
        if !out.status.success() {
            anyhow::bail!(
                "vgs failed: {}",
                String::from_utf8_lossy(&out.stderr).trim()
            );
        }
        let text = String::from_utf8_lossy(&out.stdout);
        let mut fields = text.split_whitespace();
        let free_extents: u64 = fields
            .next()
            .and_then(|f| f.parse().ok())
            .with_context(|| format!("no free-extent count in vgs output: {text:?}"))?;
        let extent_bytes: u64 = fields
            .next()
            .and_then(|f| f.parse().ok())
            .with_context(|| format!("no extent size in vgs output: {text:?}"))?;
        Ok(crate::grow::VgFree {
            free_extents,
            extent_bytes,
        })
    }

    // ── Adding a disk (crate::add_disk) ─────────────────────────────────
    fn block_devices(&mut self) -> anyhow::Result<Vec<crate::add_disk::Probe>> {
        let out = command_out("lsblk", crate::add_disk::LSBLK_ARGS)?;
        crate::add_disk::parse_lsblk(&out).context("reading lsblk's answer")
    }

    fn disk_signatures(&mut self, path: &str) -> anyhow::Result<Vec<String>> {
        anyhow::ensure!(crate::add_disk::valid_path(path), "not a disk path: {path}");
        let out = command_out("wipefs", &["--no-act", "--json", path])?;
        crate::add_disk::parse_wipefs(&out).context("reading wipefs's answer")
    }

    fn system_disks(&mut self) -> anyhow::Result<crate::add_disk::System> {
        // The physical volumes of persist-vg, and whatever holds /boot: lsblk
        // names each one's whole disk (PKNAME), or the device itself when it
        // is a whole disk already.
        let pvs = command_out(
            "pvs",
            &[
                "--noheadings",
                "-o",
                "pv_name",
                "--select",
                &format!("vg_name={}", crate::grow::VG),
            ],
        )?;
        let mut parts: Vec<String> = pvs.split_whitespace().map(str::to_string).collect();
        if let Ok(boot) = command_out("findmnt", &["--noheadings", "--output", "SOURCE", "/boot"]) {
            parts.extend(boot.split_whitespace().map(str::to_string));
        }
        let devices = self.block_devices()?;
        let mut system = crate::add_disk::System::default();
        for part in parts {
            if let Some(disk) = devices.iter().find(|d| holds(d, &part)) {
                if !system.disks.contains(&disk.path) {
                    system.disks.push(disk.path.clone());
                    system.transports.push(disk.tran.clone());
                }
            }
        }
        anyhow::ensure!(
            !system.disks.is_empty(),
            "could not find the disk {} lives on",
            crate::grow::VG
        );
        Ok(system)
    }

    fn run_add_disk(&mut self, argv: &[String]) -> anyhow::Result<()> {
        let (cmd, args) = argv.split_first().context("an empty command")?;
        anyhow::ensure!(
            cmd == "pvcreate" || cmd == "vgextend",
            "add-disk runs only pvcreate and vgextend, not {cmd}"
        );
        let out = std::process::Command::new(cmd)
            .args(args)
            .stdin(std::process::Stdio::null())
            .output()
            .with_context(|| format!("running {}", argv.join(" ")))?;
        if !out.status.success() {
            anyhow::bail!(
                "{} failed: {}",
                argv.join(" "),
                String::from_utf8_lossy(&out.stderr).trim()
            );
        }
        Ok(())
    }

    fn luks_key_file(&mut self) -> anyhow::Result<Option<String>> {
        // `$LOSOS_LUKS_KEYFILE`, set by modules/daemon.nix in both unlock
        // modes (the TPM path keeps the keyfile inside /persist as its
        // recovery slot).
        //
        // Unset means "rely on the kernel keyring", where the volume key sits
        // after a TPM2 unlock. Where it is neither set nor in the keyring,
        // cryptsetup falls back to prompting on stdin
        // — and a daemon has none, so the resize dies with "Nothing to read on
        // input." *after* lvextend has already grown the logical volume. That
        // is not theoretical: it is how nix/tests/resize.nix failed first.
        Ok(std::env::var("LOSOS_LUKS_KEYFILE")
            .ok()
            .filter(|p| !p.is_empty()))
    }

    fn run_grow(&mut self, action: &crate::grow::GrowAction) -> anyhow::Result<()> {
        let argv = crate::grow::action_argv(action);
        let (cmd, args) = argv.split_first().expect("action_argv is never empty");
        let out = std::process::Command::new(cmd)
            .args(args)
            .output()
            .with_context(|| format!("running {}", argv.join(" ")))?;
        if !out.status.success() {
            anyhow::bail!(
                "{} failed: {}",
                argv.join(" "),
                String::from_utf8_lossy(&out.stderr).trim()
            );
        }
        Ok(())
    }

    fn persist_bytes(&mut self) -> anyhow::Result<u64> {
        // `df -B1`, not `df -h`: this number is compared before and after to
        // decide whether the grow did anything, so a value rounded to "1.6T"
        // would report no change for the first 50 GB of growth.
        //
        // A subprocess rather than statvfs(2) because the alternative is a new
        // crate dependency, and backend/Cargo.toml declares its whole set up
        // front specifically so Cargo.lock — and the cargoHash pinned in
        // nix/packages.nix — settles once. The other three steps here are
        // subprocesses anyway.
        df_persist("size")
    }

    fn persist_used_bytes(&mut self) -> anyhow::Result<u64> {
        df_persist("used")
    }

    fn recovery_code(&mut self) -> anyhow::Result<crate::recovery::Recovery> {
        crate::recovery::ensure_code(&mut FileCodeStore::from_env())
    }

    fn search_apps(&mut self, query: &str) -> anyhow::Result<Vec<crate::catalogue::App>> {
        let body = curl_get(&crate::catalogue::search_url(query))?;
        crate::catalogue::parse_results(&body)
    }

    fn apps_config(&mut self) -> Option<crate::apps::Config> {
        // The job is wired by modules/apps.nix only on a box that runs its
        // own cluster; without it there is nothing to install into.
        std::env::var_os("LOSOS_APPS_JOB")?;
        let ports = crate::apps::parse_port_range(&std::env::var("LOSOS_APPS_PORTS").ok()?)?;
        // modules/apps.nix sets it only on a box that runs its own cluster.
        let kube = std::env::var("LOSOS_APPS_KUBE").is_ok_and(|v| v == "1");
        let builtin = std::env::var("LOSOS_APPS_BUILTIN")
            .unwrap_or_default()
            .split(',')
            .map(str::trim)
            .filter(|n| !n.is_empty())
            .map(str::to_string)
            .collect();
        Some(crate::apps::Config {
            ports,
            kube,
            builtin,
        })
    }

    fn chart_files(
        &mut self,
        chart: &crate::apps::ChartRef,
    ) -> anyhow::Result<crate::apps::ChartFiles> {
        fetch_chart_files(chart)
    }

    fn load_app_records(&mut self) -> anyhow::Result<Vec<crate::apps::Record>> {
        let dir = apps_dir();
        let entries = match std::fs::read_dir(&dir) {
            Ok(entries) => entries,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(e) => return Err(e).with_context(|| format!("reading {}", dir.display())),
        };
        let mut records = Vec::new();
        for entry in entries.filter_map(Result::ok) {
            let path = entry.path().join("app.json");
            // A record that does not parse is skipped rather than fatal: one
            // bad file must not hide every other app from the page.
            match std::fs::read(&path).map(|b| serde_json::from_slice::<crate::apps::Record>(&b)) {
                Ok(Ok(r)) => records.push(r),
                Ok(Err(e)) => tracing::warn!(path = %path.display(), "unreadable app record: {e}"),
                Err(_) => {}
            }
        }
        records.sort_by(|a, b| a.release.cmp(&b.release));
        Ok(records)
    }

    fn save_app_source(
        &mut self,
        release: &str,
        compose: &str,
        files: &[(String, String)],
    ) -> anyhow::Result<()> {
        // Written beside the record, root's alone like it: the files can
        // carry the app's passwords. The job copies them into the app's
        // project, owned by the app's user. Staged under a temporary name
        // and swapped in whole, so a job never reads half of one install
        // and half of the next.
        let dir = apps_dir().join(release);
        std::fs::create_dir_all(&dir).context("creating the app's directory")?;
        let staged = dir.join("source.new");
        if staged.exists() {
            std::fs::remove_dir_all(&staged).context("clearing a staged source")?;
        }
        atomic_write_secret(&staged.join("compose.yaml"), compose.as_bytes())?;
        if !files.is_empty() {
            let files_dir = join_under(&staged, Path::new("files"))?;
            std::fs::create_dir_all(&files_dir).context("creating the app's files directory")?;
            for (path, text) in files {
                let dest = join_under(&files_dir, Path::new(path))?;
                atomic_write_secret(&dest, text.as_bytes())?;
            }
        }
        let live = dir.join("source");
        if live.exists() {
            std::fs::remove_dir_all(&live).context("clearing the old source")?;
        }
        std::fs::rename(&staged, &live).context("putting the source in place")?;
        Ok(())
    }

    fn save_app_record(&mut self, record: &crate::apps::Record) -> anyhow::Result<()> {
        let path = apps_dir().join(&record.release).join("app.json");
        let bytes = serde_json::to_vec_pretty(record).context("encoding the app record")?;
        // The values can carry passwords the owner typed into a property;
        // the record is root's alone.
        atomic_write_secret(&path, &bytes)
    }

    fn start_app_job(&mut self, release: &str, action: crate::apps::Action) -> anyhow::Result<()> {
        let script = std::env::var("LOSOS_APPS_JOB").context("this box has no app job")?;
        let dir = apps_dir().join(release);
        std::fs::create_dir_all(&dir).context("creating the app's directory")?;
        let log = dir.join("job.log");
        std::fs::write(&log, b"").context("starting the app's log")?;
        let log = log.to_string_lossy().into_owned();
        let status = std::process::Command::new("systemd-run")
            .args(app_launch_args(release, action, &log, &script))
            .status()
            .context("running systemd-run")?;
        anyhow::ensure!(status.success(), "systemd-run exited {status}");
        Ok(())
    }

    fn app_job_active(&mut self, release: &str) -> bool {
        supervisor::poll_named(&crate::apps::job_unit(release)) == supervisor::Poll::Wait
    }

    fn write_public_names(&mut self, names: &[String]) -> anyhow::Result<()> {
        let path =
            std::path::PathBuf::from(env_or("LOSOS_PUBLIC_NAMES_FILE", DEFAULT_PUBLIC_NAMES_FILE));
        let body = format!("{}\n", serde_json::to_string(names)?);
        // Unchanged is the common case (every sync, most page loads); leave
        // the file and its mtime alone then.
        if std::fs::read_to_string(&path).is_ok_and(|old| old == body) {
            return Ok(());
        }
        atomic_write(&path, body.as_bytes()).with_context(|| format!("writing {}", path.display()))
    }

    fn write_relay_pass(&mut self, pass: Option<&str>) -> anyhow::Result<()> {
        let path =
            std::path::PathBuf::from(env_or("LOSOS_RELAY_PASS_FILE", DEFAULT_RELAY_PASS_FILE));
        match pass {
            None => remove_if_present(&path),
            Some(pass) => {
                let body = format!("{pass}\n");
                if std::fs::read_to_string(&path).is_ok_and(|old| old == body) {
                    return Ok(());
                }
                atomic_write_secret(&path, body.as_bytes())
                    .with_context(|| format!("writing {}", path.display()))
            }
        }
    }

    fn escrow_keys(&mut self) -> anyhow::Result<Option<crate::escrow_key::Keys>> {
        let Some(path) = std::env::var_os("LOSOS_ESCROW_KEY_FILE") else {
            return Ok(None);
        };
        match std::fs::read_to_string(&path) {
            Ok(text) => crate::escrow_key::Keys::from_hex(&text).map(Some),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(anyhow::Error::new(e).context("reading the escrow key")),
        }
    }

    fn market_request(&mut self, op: &crate::market::Op) -> anyhow::Result<crate::market::Outcome> {
        let Some(config) = crate::market::Config::from_env() else {
            return Ok(crate::market::Outcome::Unavailable);
        };
        // Only the edge that proved itself, over the TLS key it signed.
        let Some(pin) = crate::edge::market_pin(&self.edge_cached(), &config.registrar_url) else {
            return Ok(crate::market::Outcome::Unavailable);
        };
        let (status, body) = curl_market(&config, op, &pin)?;
        op.classify(status, &body)
    }

    fn read_options_doc(&mut self) -> anyhow::Result<Option<crate::options::OptionsDoc>> {
        match std::fs::read_to_string(&self.paths.options_file) {
            Ok(text) => crate::options::parse(&text)
                .map(Some)
                .with_context(|| format!("reading {}", self.paths.options_file.display())),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(anyhow::Error::new(e)
                .context(format!("reading {}", self.paths.options_file.display()))),
        }
    }

    fn config_repo(&mut self) -> Option<crate::config_repo::RepoConfig> {
        crate::config_repo::RepoConfig::from_env()
    }

    fn config_head(&mut self) -> anyhow::Result<Option<crate::config_repo::Head>> {
        let out = git(&self.paths, false, &["rev-parse", "--verify", "-q", "HEAD"])?;
        if !out.status.success() {
            // Not a repository, or one with no commit yet: both are "none".
            return Ok(None);
        }
        let sha = String::from_utf8_lossy(&out.stdout).trim().to_string();
        let branch = git_ok(
            &self.paths,
            false,
            &["symbolic-ref", "--short", "-q", "HEAD"],
        )
        .unwrap_or_else(|_| "HEAD".to_string());
        Ok(Some(crate::config_repo::Head { sha, branch }))
    }

    fn config_commit(&mut self, subject: &str, body: &str) -> anyhow::Result<Option<String>> {
        git_ok(&self.paths, false, &["add", "-A"])?;
        let staged = git(&self.paths, false, &["diff", "--cached", "--quiet"])?;
        // Exit 0 is "nothing staged" — unless there is no HEAD yet, in which
        // case `diff --cached` compares against the empty tree and a fresh
        // repository with files reads as dirty, which is right.
        if staged.status.success() {
            return Ok(None);
        }
        let mut args = vec!["commit", "-q", "-m", subject];
        if !body.is_empty() {
            args.extend(["-m", body]);
        }
        git_ok(&self.paths, false, &args)?;
        let sha = git_ok(&self.paths, false, &["rev-parse", "HEAD"])?;
        tracing::info!(sha = %sha, subject, "committed to the configuration repository");
        Ok(Some(sha))
    }

    fn config_repair(&mut self) -> anyhow::Result<()> {
        // /etc/nixos stopped being a repository (an interrupted write can
        // corrupt .git beyond git's own repair): make a fresh one with the
        // files as they are, so the box keeps rebuilding and the mirror
        // follows again. History is new; a mirror with the old one reports
        // diverged, which the History pane explains.
        let out = git(&self.paths, false, &["init", "-q"])?;
        if !out.status.success() {
            anyhow::bail!("git init: {}", first_line(&out.stderr));
        }
        Ok(())
    }

    fn config_fetch(&mut self, url: &str, branch: &str) -> anyhow::Result<Option<String>> {
        let refspec = format!("refs/heads/{branch}");
        let out = git(&self.paths, true, &["ls-remote", "--heads", url, &refspec])?;
        if !out.status.success() {
            return Err(crate::config_repo::NotUp(format!(
                "LosOS Repos could not be reached ({})",
                first_line(&out.stderr)
            ))
            .into());
        }
        if String::from_utf8_lossy(&out.stdout).trim().is_empty() {
            return Ok(None);
        }
        git_ok(&self.paths, true, &["fetch", "-q", url, &refspec])?;
        Ok(Some(git_ok(
            &self.paths,
            false,
            &["rev-parse", "FETCH_HEAD"],
        )?))
    }

    fn config_is_ancestor(&mut self, ancestor: &str, of: &str) -> anyhow::Result<bool> {
        let out = git(
            &self.paths,
            false,
            &["merge-base", "--is-ancestor", ancestor, of],
        )?;
        match out.status.code() {
            Some(0) => Ok(true),
            Some(1) => Ok(false),
            _ => anyhow::bail!(
                "git merge-base --is-ancestor {ancestor} {of}: {}",
                first_line(&out.stderr)
            ),
        }
    }

    fn config_fast_forward(&mut self, to: &str) -> anyhow::Result<()> {
        git_ok(&self.paths, false, &["merge", "-q", "--ff-only", to])?;
        tracing::info!(sha = to, "fast-forwarded the configuration repository");
        Ok(())
    }

    fn config_push(&mut self, url: &str, branch: &str) -> anyhow::Result<()> {
        let refspec = format!("HEAD:refs/heads/{branch}");
        git_ok(&self.paths, true, &["push", "-q", url, &refspec])?;
        Ok(())
    }

    fn config_show(&mut self, rev: &str, path: &str) -> anyhow::Result<Option<String>> {
        let spec = format!("{rev}:{path}");
        let out = git(&self.paths, false, &["show", &spec])?;
        if out.status.success() {
            return Ok(Some(String::from_utf8_lossy(&out.stdout).into_owned()));
        }
        let why = first_line(&out.stderr);
        if why.contains("does not exist")
            || why.contains("existiert nicht")
            || why.contains("exists on disk, but not in")
        {
            return Ok(None);
        }
        anyhow::bail!("git show {spec}: {why}");
    }

    fn config_changed_paths(
        &mut self,
        from: &str,
        to: &str,
    ) -> anyhow::Result<crate::config_repo::Changes> {
        let out = git(
            &self.paths,
            false,
            &[
                "diff",
                "--raw",
                "--no-renames",
                "--no-abbrev",
                "-z",
                from,
                to,
            ],
        )?;
        if !out.status.success() {
            anyhow::bail!("git diff {from} {to}: {}", first_line(&out.stderr));
        }
        crate::config_repo::Changes::from_raw_z(&String::from_utf8_lossy(&out.stdout))
    }

    fn config_log(&mut self, n: usize) -> anyhow::Result<Vec<crate::config_repo::LogEntry>> {
        let count = format!("-n{n}");
        let out = git(
            &self.paths,
            false,
            &["log", &count, "--format=%H%x1f%cI%x1f%s"],
        )?;
        if !out.status.success() {
            // No commits yet, or not a repository: an empty history.
            return Ok(Vec::new());
        }
        Ok(String::from_utf8_lossy(&out.stdout)
            .lines()
            .filter_map(|l| {
                let mut parts = l.splitn(3, '\x1f');
                Some(crate::config_repo::LogEntry {
                    sha: parts.next()?.to_string(),
                    when: parts.next()?.to_string(),
                    subject: parts.next().unwrap_or("").to_string(),
                })
            })
            .collect())
    }

    fn git_request(&mut self, op: &crate::config_repo::GitOp) -> anyhow::Result<(u16, String)> {
        let repo = crate::config_repo::RepoConfig::from_env()
            .context("LOSOS_CONFIG_REPO is not set; see modules/config-repo.nix")?;
        curl_git(&self.paths, &repo, op)
    }

    fn load_sync_report(&mut self) -> anyhow::Result<Option<crate::config_repo::SyncReport>> {
        Ok(
            read_if_present(self.paths.sync_report_file(), "reading the sync report")?
                .and_then(|text| serde_json::from_str(&text).ok()),
        )
    }

    fn save_sync_report(&mut self, report: &crate::config_repo::SyncReport) -> anyhow::Result<()> {
        let text = serde_json::to_vec_pretty(report)?;
        atomic_write_secret(&self.paths.sync_report_file(), &text)
    }

    fn upstream(&mut self) -> Option<crate::config_repo::Upstream> {
        crate::config_repo::Upstream::from_env()
    }

    fn upstream_fetch(&mut self, up: &crate::config_repo::Upstream) -> anyhow::Result<String> {
        // Shallow and into a ref of its own: the box needs the newest tree,
        // never the project's history, and FETCH_HEAD is shared with the
        // LosOS Repos sync.
        let refspec = format!("+refs/heads/{}:{FETCHED_REF}", up.branch);
        let out = git(
            &self.paths,
            false,
            &[
                // A link that stalls gives up after a minute instead of
                // holding the nightly update, and the state lock, forever.
                "-c",
                "http.lowSpeedLimit=1000",
                "-c",
                "http.lowSpeedTime=60",
                "fetch",
                "-q",
                "--depth",
                "1",
                "--no-tags",
                &up.url,
                &refspec,
            ],
        )?;
        if !out.status.success() {
            return Err(crate::config_repo::NotUp(format!(
                "{} could not be fetched ({})",
                up.label(),
                first_line(&out.stderr)
            ))
            .into());
        }
        git_ok(&self.paths, false, &["rev-parse", FETCHED_REF])
    }

    fn upstream_mark(&mut self) -> anyhow::Result<Option<crate::config_repo::FollowMark>> {
        let upstream = git_ref(&self.paths, UPSTREAM_REF)?;
        let followed = git_ref(&self.paths, FOLLOWED_REF)?;
        Ok(upstream
            .zip(followed)
            .map(|(upstream, followed)| crate::config_repo::FollowMark { upstream, followed }))
    }

    fn upstream_base(&mut self, sha: &str) -> anyhow::Result<Option<i64>> {
        // A shallow fetch keeps the commit object itself, so its time and
        // message are here even though its parents are not.
        let out = git(
            &self.paths,
            false,
            &["log", "-1", "--no-walk", "--format=%ct%x00%B", sha, "--"],
        )?;
        if !out.status.success() {
            return Ok(None);
        }
        let text = String::from_utf8_lossy(&out.stdout);
        let Some((time, message)) = text.split_once('\0') else {
            return Ok(None);
        };
        Ok(time
            .trim()
            .parse()
            .ok()
            .map(|t| crate::config_repo::base_of(t, message)))
    }

    fn config_edited_outside(&mut self, base: Option<&str>) -> anyhow::Result<bool> {
        let base = match base {
            Some(b) => b.to_string(),
            // The installer's commit. A repository a clone pushed a second
            // root into has several; the oldest is the installer's.
            None => git_ok(&self.paths, false, &["rev-list", "--max-parents=0", "HEAD"])?
                .lines()
                .last()
                .unwrap_or_default()
                .to_string(),
        };
        let excludes: Vec<String> = crate::config_repo::BOX_FILES
            .iter()
            .map(|f| format!(":(exclude){f}"))
            .collect();
        let mut args = vec!["diff", "--quiet", base.as_str(), "HEAD", "--", "."];
        args.extend(excludes.iter().map(String::as_str));
        let out = git(&self.paths, false, &args)?;
        match out.status.code() {
            Some(0) => Ok(false),
            Some(1) => Ok(true),
            _ => anyhow::bail!("git diff {base} HEAD: {}", first_line(&out.stderr)),
        }
    }

    fn config_follow(
        &mut self,
        upstream: &str,
        subject: &str,
        body: &str,
    ) -> anyhow::Result<Option<String>> {
        let head = git_ok(&self.paths, false, &["rev-parse", "HEAD"])?;
        std::fs::create_dir_all(&self.paths.state_dir)
            .with_context(|| format!("creating {}", self.paths.state_dir.display()))?;
        let index = self.paths.state_dir.join("follow.index");
        let _ = std::fs::remove_file(&index);
        let tree = (|| -> anyhow::Result<String> {
            git_scratch(&self.paths, &index, &["read-tree", upstream])?;
            for file in crate::config_repo::BOX_FILES {
                // `<mode> blob <sha>\t<path>`, or nothing when the box has
                // no such file, in which case the published copy stays.
                let entry = git_ok(&self.paths, false, &["ls-tree", "HEAD", "--", file])?;
                let Some((meta, _)) = entry.split_once('\t') else {
                    continue;
                };
                let mut meta = meta.split_whitespace();
                let (Some(mode), Some(_), Some(blob)) = (meta.next(), meta.next(), meta.next())
                else {
                    anyhow::bail!("git ls-tree HEAD -- {file}: unexpected output {entry:?}");
                };
                let info = format!("{mode},{blob},{file}");
                git_scratch(
                    &self.paths,
                    &index,
                    &["update-index", "--add", "--cacheinfo", &info],
                )?;
            }
            git_scratch(&self.paths, &index, &["write-tree"])
        })();
        let _ = std::fs::remove_file(&index);
        let tree = tree?;

        let current = git_ok(&self.paths, false, &["rev-parse", "HEAD^{tree}"])?;
        let made = if tree == current {
            None
        } else {
            let commit = git_ok(
                &self.paths,
                false,
                &["commit-tree", &tree, "-p", &head, "-m", subject, "-m", body],
            )?;
            git_ok(&self.paths, false, &["merge", "-q", "--ff-only", &commit])?;
            tracing::info!(sha = %commit, upstream, "followed the published tree");
            Some(commit)
        };
        let followed = made.clone().unwrap_or(head);
        git_ok(&self.paths, false, &["update-ref", UPSTREAM_REF, upstream])?;
        git_ok(&self.paths, false, &["update-ref", FOLLOWED_REF, &followed])?;
        Ok(made)
    }

    fn load_upstream_report(&mut self) -> anyhow::Result<Option<crate::config_repo::SyncReport>> {
        Ok(read_if_present(
            self.paths.upstream_report_file(),
            "reading the update report",
        )?
        .and_then(|text| serde_json::from_str(&text).ok()))
    }

    fn save_upstream_report(
        &mut self,
        report: &crate::config_repo::SyncReport,
    ) -> anyhow::Result<()> {
        let text = serde_json::to_vec_pretty(report)?;
        atomic_write_secret(&self.paths.upstream_report_file(), &text)
    }

    fn mesh_mirror(&mut self) -> Option<crate::autoprovision::Mesh> {
        crate::autoprovision::Mesh::from_env()
    }

    fn mesh_fetch(&mut self, url: &str, branch: &str) -> anyhow::Result<Option<String>> {
        // Shallow and into a ref of its own, like the published tree: the
        // box carries what plan_mesh compares, never the mirror's history,
        // and fetching here leaves the LosOS Repos sync's refs alone.
        let refspec = format!("+refs/heads/{branch}:{MIRROR_FETCHED_REF}");
        let out = git(
            &self.paths,
            false,
            &[
                "ls-remote",
                "-q",
                "--heads",
                url,
                &format!("refs/heads/{branch}"),
            ],
        )?;
        if !out.status.success() {
            return Err(crate::config_repo::NotUp(format!(
                "the mesh mirror could not be reached ({})",
                first_line(&out.stderr)
            ))
            .into());
        }
        if String::from_utf8_lossy(&out.stdout).trim().is_empty() {
            return Ok(None);
        }
        git_ok(
            &self.paths,
            false,
            &["fetch", "-q", "--depth", "1", "--no-tags", url, &refspec],
        )?;
        Ok(Some(git_ok(
            &self.paths,
            false,
            &["rev-parse", MIRROR_FETCHED_REF],
        )?))
    }

    fn mesh_key(&mut self) -> anyhow::Result<Option<crate::mesh_sign::MeshKey>> {
        let Some(path) = std::env::var_os("LOSOS_MESH_KEY_FILE") else {
            return Ok(None);
        };
        match std::fs::read_to_string(&path) {
            Ok(text) => crate::mesh_sign::MeshKey::from_hex(&text).map(Some),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(anyhow::Error::new(e).context("reading the mesh signing key")),
        }
    }

    fn mesh_mark(&mut self) -> anyhow::Result<Option<crate::autoprovision::Mark>> {
        Ok(read_if_present(
            self.paths
                .mesh_report_file()
                .with_file_name("mesh-mark.json"),
            "reading the mesh mark",
        )?
        .and_then(|text| serde_json::from_str(&text).ok()))
    }

    fn save_mesh_mark(&mut self, mark: &crate::autoprovision::Mark) -> anyhow::Result<()> {
        let text = serde_json::to_vec_pretty(mark)?;
        atomic_write_secret(
            &self
                .paths
                .mesh_report_file()
                .with_file_name("mesh-mark.json"),
            &text,
        )
    }

    fn mesh_push(
        &mut self,
        url: &str,
        branch: &str,
        base: Option<&str>,
        commit: &crate::autoprovision::MeshCommit,
    ) -> anyhow::Result<String> {
        // One commit the box makes in its own object store and pushes: the
        // tree is the mirror head's (or nothing, seeding), with only
        // modules/overrides.nix and its signature replaced — a registration
        // record untouched, the branch fast-forward only.
        let empty = EMPTY_TREE;
        let base_tree = match base {
            Some(b) => format!("{b}^{{tree}}"),
            None => empty.to_string(),
        };
        std::fs::create_dir_all(&self.paths.state_dir)
            .with_context(|| format!("creating {}", self.paths.state_dir.display()))?;
        let index = self.paths.state_dir.join("mesh.push.index");
        let _ = std::fs::remove_file(&index);
        let staging = self.paths.state_dir.join("mesh-push-overrides.nix");
        let files = [
            (crate::autoprovision::OVERRIDES_PATH, commit.text.as_str()),
            (crate::mesh_sign::Seal::path(), commit.seal.as_str()),
        ];
        let tree = (|| -> anyhow::Result<String> {
            git_scratch(&self.paths, &index, &["read-tree", &base_tree])?;
            for (path, text) in files {
                atomic_write_secret(&staging, text.as_bytes())?;
                let blob = git_ok(
                    &self.paths,
                    false,
                    &["hash-object", "-w", "--", &staging.to_string_lossy()],
                )?;
                git_scratch(
                    &self.paths,
                    &index,
                    &[
                        "update-index",
                        "--add",
                        "--cacheinfo",
                        &format!("100644,{blob},{path}"),
                    ],
                )?;
            }
            git_scratch(&self.paths, &index, &["write-tree"])
        })();
        let _ = std::fs::remove_file(&index);
        let _ = std::fs::remove_file(&staging);
        let tree = tree?;
        let (subject, body) = (commit.subject.as_str(), commit.body.as_str());
        let sha = match base {
            Some(b) => git_ok(
                &self.paths,
                false,
                &["commit-tree", &tree, "-p", b, "-m", subject, "-m", body],
            )?,
            None => git_ok(
                &self.paths,
                false,
                &["commit-tree", &tree, "-m", subject, "-m", body],
            )?,
        };
        let refspec = format!("{sha}:refs/heads/{branch}");
        git_ok(&self.paths, false, &["push", "-q", url, &refspec])?;
        tracing::info!(sha = %sha, branch, "pushed to the mesh mirror");
        Ok(sha)
    }

    fn load_mesh_report(&mut self) -> anyhow::Result<Option<crate::config_repo::SyncReport>> {
        Ok(read_if_present(
            self.paths.mesh_report_file(),
            "reading the mesh sync report",
        )?
        .and_then(|text| serde_json::from_str(&text).ok()))
    }

    fn save_mesh_report(&mut self, report: &crate::config_repo::SyncReport) -> anyhow::Result<()> {
        let text = serde_json::to_vec_pretty(report)?;
        atomic_write_secret(&self.paths.mesh_report_file(), &text)
    }

    // ── Backups and erasing the box ─────────────────────────────────────
    fn backup_target(&mut self) -> anyhow::Result<Option<crate::backup::Target>> {
        let path = BackupFiles::from_env().target;
        // A file that no longer parses is no target: the owner sets it
        // again, rather than the pane failing to load.
        let Some(mut target) = read_if_present(&path, "reading the backup target")?
            .and_then(|text| serde_json::from_str::<crate::backup::Target>(&text).ok())
        else {
            return Ok(None);
        };
        // The secret key is sealed; the file only says which bucket. One
        // written by an older build still carries it: once the boot unit
        // has sealed the keys, the file loses its copy.
        if !target.secret_access_key.is_empty() {
            scrub_backup_target(&path, &target)?;
        } else {
            let creds = crate::credentials::Credentials::from_env();
            if let Some(env) = creds.get(crate::backup::CREDENTIAL)? {
                target.secret_access_key =
                    crate::backup::secret_from_env(&String::from_utf8_lossy(&env))
                        .unwrap_or_default();
            }
        }
        Ok(Some(target))
    }

    fn write_backup_target(
        &mut self,
        target: Option<&crate::backup::Target>,
    ) -> anyhow::Result<()> {
        let files = BackupFiles::from_env();
        match target {
            Some(t) => {
                let creds = crate::credentials::Credentials::from_env();
                creds
                    .put(crate::backup::CREDENTIAL, t.env_file().as_bytes())?
                    .map_err(anyhow::Error::new)?;
                let mut public = t.clone();
                public.secret_access_key.clear();
                atomic_write_secret(&files.target, &serde_json::to_vec_pretty(&public)?)
            }
            None => {
                crate::credentials::Credentials::from_env().remove(crate::backup::CREDENTIAL)?;
                remove_if_present(&files.target)
            }
        }
    }

    fn start_backup_job(&mut self, kind: crate::backup::Kind, job: &str) -> anyhow::Result<()> {
        let files = BackupFiles::from_env();
        let script = match kind {
            crate::backup::Kind::Backup => &files.backup_script,
            crate::backup::Kind::Restore => &files.restore_script,
        };
        let Some(script) = script else {
            anyhow::bail!("this build has no {} script", kind.as_str());
        };
        // A fresh log per job, so the tail the owner is shown is this run's.
        std::fs::create_dir_all(&files.dir).context("creating the backup directory")?;
        std::fs::write(files.log(), b"").context("starting the backup log")?;
        let status = std::process::Command::new("systemd-run")
            .args(backup_launch_args(&files, kind, job, script))
            .status()
            .context("running systemd-run")?;
        anyhow::ensure!(status.success(), "systemd-run exited {status}");
        Ok(())
    }

    fn poll_backup_job(&mut self, kind: crate::backup::Kind, job: &str) -> supervisor::Poll {
        supervisor::poll_named(&kind.unit(job))
    }

    fn stop_backup_job(&mut self, kind: crate::backup::Kind, job: &str) -> anyhow::Result<()> {
        let status = std::process::Command::new("systemctl")
            .args(["stop", "--no-block", &kind.unit(job)])
            .status()
            .context("running systemctl stop")?;
        anyhow::ensure!(status.success(), "systemctl stop exited {status}");
        Ok(())
    }

    fn backup_log_tail(&mut self) -> String {
        supervisor::log_tail(&BackupFiles::from_env().log())
    }

    fn backup_report(&mut self) -> anyhow::Result<Option<crate::backup::Report>> {
        Ok(read_if_present(
            BackupFiles::from_env().report(),
            "reading the backup report",
        )?
        .and_then(|text| crate::backup::parse_report(&text)))
    }

    fn write_restore_code(&mut self, code: Option<&str>) -> anyhow::Result<()> {
        let path = BackupFiles::from_env().restore_code;
        match code {
            Some(c) => atomic_write_secret(&path, c.as_bytes()),
            None => remove_if_present(&path),
        }
    }

    fn take_restored_overrides(&mut self) -> anyhow::Result<Option<String>> {
        let path = BackupFiles::from_env().restored_overrides();
        let text = read_if_present(&path, "reading the restored settings")?;
        if text.is_some() {
            remove_if_present(&path)?;
        }
        Ok(text)
    }

    fn now(&mut self) -> u64 {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_secs())
    }

    fn erase_grace_secs(&mut self) -> u64 {
        BackupFiles::from_env().grace_secs
    }

    fn wipe_and_reboot(&mut self) -> anyhow::Result<()> {
        let files = BackupFiles::from_env();
        // The marker is the whole instruction: whatever happens to this
        // process from here, the next boot wipes.
        atomic_write_secret(&files.wipe_marker, b"erase\n")?;
        let status = std::process::Command::new("systemctl")
            .args(["reboot", "--no-block"])
            .status()
            .context("running systemctl reboot")?;
        anyhow::ensure!(status.success(), "systemctl reboot exited {status}");
        Ok(())
    }

    fn write_erase_report(&mut self, report: &crate::erase::Outside) -> anyhow::Result<()> {
        atomic_write_secret(
            &BackupFiles::from_env().erase_report,
            &serde_json::to_vec_pretty(report)?,
        )
    }

    fn read_erase_report(&mut self) -> anyhow::Result<Option<crate::erase::Outside>> {
        Ok(read_if_present(
            BackupFiles::from_env().erase_report,
            "reading the erase report",
        )?
        .and_then(|text| serde_json::from_str(&text).ok()))
    }

    fn next_job_id(&mut self) -> anyhow::Result<String> {
        // The timestamp and the pid are both constant within one second of one
        // long-lived daemon, so they alone let two jobs collide — and a
        // collision means `systemd-run --unit=` fails with "Unit already
        // exists" *after* the command has already rewritten overrides.nix,
        // while `supervisor::finish` can no longer tell the two rebuilds apart.
        let seq = JOB_SEQ.fetch_add(1, Ordering::Relaxed);
        Ok(format!(
            "{}-{}-{}",
            chrono::Utc::now().format("%Y%m%d%H%M%S"),
            std::process::id(),
            seq
        ))
    }
}

/// One byte column of `df -B1 --output=<column> /persist`.
fn df_persist(column: &str) -> anyhow::Result<u64> {
    let out = std::process::Command::new("df")
        .args(["-B1", &format!("--output={column}"), "/persist"])
        .output()
        .context("running df against /persist")?;
    if !out.status.success() {
        anyhow::bail!("df failed: {}", String::from_utf8_lossy(&out.stderr).trim());
    }
    let text = String::from_utf8_lossy(&out.stdout);
    // Line 1 is the header; line 2 is the number.
    text.lines()
        .nth(1)
        .and_then(|l| l.trim().parse().ok())
        .with_context(|| format!("no {column} in df output: {text:?}"))
}

/// Run a read-only tool and return its stdout, failing on a non-zero exit.
fn command_out(cmd: &str, args: &[&str]) -> anyhow::Result<String> {
    let out = std::process::Command::new(cmd)
        .args(args)
        .stdin(std::process::Stdio::null())
        .output()
        .with_context(|| format!("running {cmd}"))?;
    if !out.status.success() {
        anyhow::bail!(
            "{cmd} failed: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        );
    }
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

/// Whether `dev` is `device` or holds it somewhere below (a partition, or a
/// mapping on one).
fn holds(dev: &crate::add_disk::Probe, device: &str) -> bool {
    dev.path == device || dev.children.iter().any(|c| holds(c, device))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Mode, Rebuild, RebuildState};

    fn tmpdir() -> PathBuf {
        let d = std::env::temp_dir().join(format!(
            "losos-io-test-{}-{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    // ── the LAN browse, against a stand-in resolved ────────────────────────

    /// How a stand-in resolved answers one `ResolveService` call: with this
    /// message, or not at all (the connection is held until lososd hangs up).
    type Answer = fn(&str) -> Option<&'static [u8]>;

    /// A stand-in for systemd-resolved's Varlink socket at a path of its
    /// own. `BrowseServices` is answered with `browse`, each message written
    /// in two halves so the reader has to put it back together, and the
    /// browse is then held open the way resolved holds it; `ResolveService`
    /// gets `resolve(name)`.
    fn fake_resolved(tag: &str, browse: &'static [&'static [u8]], resolve: Answer) -> PathBuf {
        use std::io::{BufRead, Read};
        // A socket path must fit sockaddr_un's 108 bytes, and CI's TMPDIR
        // (/home/runner/work/_temp) plus tmpdir()'s name does not, so the
        // socket goes under /tmp when there is one.
        let base = Path::new("/tmp");
        let base = if base.is_dir() {
            base.to_path_buf()
        } else {
            std::env::temp_dir()
        };
        let dir = base.join(format!("losos-rv-{}-{tag}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("io.systemd.Resolve");
        std::fs::remove_file(&path).ok();
        let listener = std::os::unix::net::UnixListener::bind(&path).unwrap();
        std::thread::spawn(move || {
            for conn in listener.incoming() {
                let Ok(mut conn) = conn else { return };
                std::thread::spawn(move || {
                    let mut reader = std::io::BufReader::new(conn.try_clone().unwrap());
                    let mut call = Vec::new();
                    reader.read_until(0, &mut call).unwrap();
                    call.pop();
                    let call: serde_json::Value = serde_json::from_slice(&call).unwrap();
                    let messages: Vec<&[u8]> = match call["method"].as_str().unwrap() {
                        "io.systemd.Resolve.BrowseServices" => {
                            assert_eq!(call["more"], true, "a browse needs more");
                            assert_eq!(call["parameters"]["type"], "_losos-edge._tcp");
                            browse.to_vec()
                        }
                        "io.systemd.Resolve.ResolveService" => {
                            resolve(call["parameters"]["name"].as_str().unwrap())
                                .into_iter()
                                .collect()
                        }
                        other => panic!("unexpected call {other}"),
                    };
                    for m in messages {
                        let (a, b) = m.split_at(m.len() / 2);
                        conn.write_all(a).unwrap();
                        std::thread::sleep(std::time::Duration::from_millis(20));
                        conn.write_all(b).unwrap();
                        conn.write_all(&[0]).unwrap();
                    }
                    // Hold the connection until lososd closes it.
                    let _ = reader.read_to_end(&mut Vec::new());
                });
            }
        });
        path
    }

    const EDGE_BROWSE: &[u8] = br#"{"parameters":{"browserServiceData":[{"updateFlag":"added","family":10,"name":"edge demo","type":"_losos-edge._tcp","domain":"local","ifindex":2},{"updateFlag":"added","family":2,"name":"edge demo","type":"_losos-edge._tcp","domain":"local","ifindex":2},{"updateFlag":"added","family":2,"name":"gone","type":"_losos-edge._tcp","domain":"local","ifindex":2},{"updateFlag":"added","family":2,"name":"ghost","type":"_losos-edge._tcp","domain":"local","ifindex":2}]},"continues":true}"#;
    const GONE_BROWSE: &[u8] = br#"{"parameters":{"browserServiceData":[{"updateFlag":"removed","family":2,"name":"gone","type":"_losos-edge._tcp","domain":"local","ifindex":2}]},"continues":true}"#;
    const EDGE_RESOLVED: &[u8] = br#"{"parameters":{"services":[{"priority":0,"weight":0,"port":8443,"hostname":"edge.local","addresses":[{"ifindex":2,"family":10,"address":[254,128,0,0,0,0,0,0,80,84,0,255,254,18,52,86]},{"ifindex":2,"family":2,"address":[192,168,100,1]}]}],"txt":["url=http://edge.local:8443","txtvers=1"],"canonical":{"name":"edge demo","type":"_losos-edge._tcp","domain":"local"},"flags":0}}"#;
    const NO_SUCH_RECORD: &[u8] = br#"{"error":"io.systemd.Resolve.NoSuchResourceRecord"}"#;

    const SETTLE: std::time::Duration = std::time::Duration::from_millis(400);
    const CEILING: std::time::Duration = std::time::Duration::from_secs(2);

    #[test]
    fn the_browse_finds_the_edges_still_there_and_resolves_each_once() {
        let socket = fake_resolved("found", &[EDGE_BROWSE, GONE_BROWSE], |name| match name {
            "edge demo" => Some(EDGE_RESOLVED),
            // Answered like a live edge, so resolving it by mistake would
            // show as a second advert.
            "gone" => Some(EDGE_RESOLVED),
            _ => Some(NO_SUCH_RECORD),
        });
        let adverts = browse_lan_at(&socket, SETTLE, CEILING).expect("the LAN was searched");
        assert_eq!(adverts.len(), 1, "{adverts:?}");
        assert_eq!(adverts[0].name, "edge demo");
        assert_eq!(adverts[0].address, "192.168.100.1");
        assert_eq!(adverts[0].registrar_url(), "http://edge.local:8443");
    }

    #[test]
    fn a_quiet_lan_is_searched_and_empty() {
        // resolved sends nothing until it sees an instance.
        let socket = fake_resolved("quiet", &[], |_| unreachable!());
        let started = std::time::Instant::now();
        assert_eq!(browse_lan_at(&socket, SETTLE, CEILING), Some(Vec::new()));
        assert!(started.elapsed() >= SETTLE);
        assert!(started.elapsed() < CEILING);
    }

    #[test]
    fn no_resolved_or_a_refused_browse_is_a_lan_not_searched() {
        let missing = tmpdir().join("no-resolved-here");
        assert_eq!(browse_lan_at(&missing, SETTLE, CEILING), None);
        let socket = fake_resolved(
            "refused",
            &[br#"{"error":"org.varlink.service.MethodNotFound","parameters":{"method":"io.systemd.Resolve.BrowseServices"}}"#],
            |_| unreachable!(),
        );
        assert_eq!(browse_lan_at(&socket, SETTLE, CEILING), None);
        let socket = fake_resolved("garbage", &[b"not varlink"], |_| unreachable!());
        assert_eq!(browse_lan_at(&socket, SETTLE, CEILING), None);
    }

    #[test]
    fn a_resolve_that_never_answers_costs_the_ceiling_and_no_more() {
        let socket = fake_resolved("stuck", &[EDGE_BROWSE], |_| None);
        let started = std::time::Instant::now();
        assert_eq!(browse_lan_at(&socket, SETTLE, CEILING), Some(Vec::new()));
        let took = started.elapsed();
        assert!(took >= CEILING, "{took:?}");
        assert!(
            took < CEILING + std::time::Duration::from_secs(1),
            "{took:?}"
        );
    }

    #[test]
    fn join_under_refuses_traversal_and_absolute_paths() {
        let dir = tmpdir();
        let root = std::fs::canonicalize(&dir).unwrap();
        for bad in [
            "../escaped.json",
            "/etc/passwd",
            "foo/../../etc/passwd",
            "foo/./bar",
            "foo/../bar",
            "",
        ] {
            assert!(
                join_under(&dir, Path::new(bad)).is_err(),
                "accepted {bad:?}"
            );
        }
        let nested = join_under(&dir, Path::new("nested/file.json")).unwrap();
        assert!(
            nested.starts_with(&root),
            "{} left {}",
            nested.display(),
            root.display()
        );
        atomic_write(&nested, b"ok").unwrap();
        assert_eq!(std::fs::read_to_string(&nested).unwrap(), "ok");
        assert!(atomic_write(&dir.join("..").join("escaped.json"), b"no").is_err());
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn atomic_write_creates_parents_and_leaves_no_temp_file() {
        let dir = tmpdir().join("nested/deeper");
        let target = dir.join("state.json");
        atomic_write(&target, b"hello").unwrap();
        assert_eq!(std::fs::read_to_string(&target).unwrap(), "hello");
        let strays: Vec<_> = std::fs::read_dir(&dir)
            .unwrap()
            .filter_map(Result::ok)
            .filter(|e| e.file_name().to_string_lossy().contains("tmp"))
            .collect();
        assert!(strays.is_empty(), "temp file left behind: {strays:?}");
        std::fs::remove_dir_all(tmpdir()).ok();
    }

    #[test]
    fn state_file_from_before_the_claim_flag_reads_as_claimed() {
        let p = tmpdir().join("pre-claim.json");
        std::fs::write(&p, br#"{"mode":"local","sharing":false}"#).unwrap();
        assert!(read_state(&p).claimed);
        std::fs::remove_file(&p).ok();
    }

    #[test]
    fn an_owned_file_is_owned_through_the_fd_and_never_follows_a_symlink() {
        use std::os::unix::fs::MetadataExt;
        let dir = tmpdir().join("stage");
        std::fs::create_dir_all(&dir).unwrap();
        let victim = dir.join("victim");
        std::fs::write(&victim, b"untouched").unwrap();
        let staged = dir.join(".losos-setpass");
        // What whoever can write the directory would plant: the name already
        // pointing at a file they must not get.
        std::os::unix::fs::symlink(&victim, &staged).unwrap();
        let uid = std::fs::metadata(&dir).unwrap().uid();
        write_atomically(&staged, b"pw", 0o600, 0o700, Some(uid)).unwrap();
        let meta = std::fs::symlink_metadata(&staged).unwrap();
        assert!(
            meta.file_type().is_file(),
            "the symlink was replaced, not followed"
        );
        assert_eq!(meta.uid(), uid);
        assert_eq!(meta.mode() & 0o777, 0o600);
        assert_eq!(std::fs::read(&staged).unwrap(), b"pw");
        assert_eq!(std::fs::read(&victim).unwrap(), b"untouched");
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn unreadable_state_path_reads_as_claimed() {
        // A directory where the file should be: read fails, but not NotFound.
        let p = tmpdir().join("state-is-a-dir.json");
        std::fs::create_dir_all(&p).unwrap();
        assert!(read_state(&p).claimed);
        std::fs::remove_dir_all(&p).ok();
    }

    #[test]
    fn dangling_state_symlink_reads_as_claimed() {
        let dir = tmpdir().join("dangling");
        std::fs::create_dir_all(&dir).unwrap();
        let p = dir.join("state.json");
        std::os::unix::fs::symlink(dir.join("nowhere.json"), &p).unwrap();
        assert!(read_state(&p).claimed);
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn explicit_unclaimed_on_disk_reads_as_claimed() {
        // Written by a build that serialised the old default on every save.
        let p = tmpdir().join("explicit-false.json");
        std::fs::write(&p, br#"{"mode":"local","sharing":false,"claimed":false}"#).unwrap();
        assert!(read_state(&p).claimed);
        std::fs::remove_file(&p).ok();
    }

    #[test]
    fn missing_state_file_reads_as_default() {
        let p = tmpdir().join("does-not-exist.json");
        assert_eq!(read_state(&p), State::default());
    }

    #[test]
    fn corrupt_state_file_reads_as_default_but_claimed() {
        let p = tmpdir().join("corrupt.json");
        std::fs::write(&p, b"{ this is not json").unwrap();
        assert_eq!(
            read_state(&p),
            State {
                claimed: true,
                ..State::default()
            }
        );
        std::fs::remove_file(&p).ok();
    }

    #[test]
    fn state_round_trips_through_the_file() {
        let p = tmpdir().join("round-trip.json");
        let s = State {
            mode: Mode::Mesh,
            sharing: true,
            rebuild: Some(Rebuild {
                job: "job-7".into(),
                state: RebuildState::Building,
                progress: 0,
                message: "rebuild started".into(),
            }),
            claimed: true,
            backup_job: None,
            erase: None,
            owner: Some("matus".into()),
            managed_by: Some("http://office.local:8443".into()),
            sharing_paused_at: Some(1_700_000_000),
            sharing_edge_seen: true,
            local_sharing_paused_at: Some(1_700_000_100),
            local_sharing_edge_seen: true,
            host_name_chosen: true,
        };
        write_state(&p, &s).unwrap();
        assert_eq!(read_state(&p), s);
        std::fs::remove_file(&p).ok();
    }
}
