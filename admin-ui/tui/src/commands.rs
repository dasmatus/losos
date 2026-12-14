//! The commands. `losos --help` lists them; docs/terminal-access.md and
//! docs/edge-terminal.md are the contract behind each one.

use std::collections::HashMap;
use std::io::{self, IsTerminal, Read, Write};
use std::process::{Command as Process, Stdio};
use std::sync::Arc;

use losos_access::{HostKey, SeededKey, Unlocked, UserKey};
use miette::{GraphicalReportHandler, GraphicalTheme};
use serde_json::{json, Value};

use crate::agents::companion::{self, Companion};
use crate::agents::{self, Desk, Found, Launch};
use crate::box_session::{refresh_lock, BoxLink};
use crate::cli::{
    self, AgentsCommand, CiCommand, Cli, CloudCommand, Command, CredentialsCommand, EdgeCommand,
    EscrowCommand, KeyCommand, OptionsCommand, ReposCommand, SecretCommand,
};
use crate::computer::{Computer, Service};
#[cfg(not(target_arch = "wasm32"))]
use crate::envelope::host_key_url;
use crate::envelope::{unreachable, Session, Transport};
use crate::http::{Http, Trust};
use crate::i18n::{self, Locale};
use crate::keychain::{Keychain, SecretTool};
use crate::oidc;
#[cfg(not(target_arch = "wasm32"))]
use crate::oidc::OauthError;
use crate::problem::{Problem, Result};
use crate::prompt::{read_hidden, read_piped};
use crate::theme::{detect_mode, detect_truecolor, Theme};
use crate::tr;
#[cfg(not(target_arch = "wasm32"))]
use crate::tui::app::App;
#[cfg(not(target_arch = "wasm32"))]
use crate::tui::login::{KeyChoice, Login, Picker, SignIn};
#[cfg(not(target_arch = "wasm32"))]
use crate::tui::panes::account_held;
#[cfg(not(target_arch = "wasm32"))]
use crate::tui::term;
use crate::vault::{
    group_fingerprint, normalize_url, same_fingerprint, HostKind, HostRecord, Vault,
};

/// What a command reads and writes, so the suite can run every command
/// without a terminal, a Secret Service or a network of its own.
pub struct Io {
    pub out: Box<dyn Write>,
    pub err: Box<dyn Write>,
    pub stdin: Box<dyn Read>,
    pub env: HashMap<String, String>,
    pub keychain: Arc<dyn Keychain + Send + Sync>,
    pub stdin_tty: bool,
    pub stdout_tty: bool,
    pub stderr_tty: bool,
}

impl Io {
    /// The process's own terminal, environment and Secret Service.
    pub fn real() -> Io {
        let env: HashMap<String, String> = std::env::vars().collect();
        let tool = env
            .get("LOSOS_SECRET_TOOL")
            .cloned()
            .unwrap_or_else(|| "secret-tool".into());
        Io {
            out: Box::new(io::stdout()),
            err: Box::new(io::stderr()),
            stdin: Box::new(io::stdin()),
            env,
            keychain: Arc::new(SecretTool::new(tool)),
            stdin_tty: io::stdin().is_terminal(),
            stdout_tty: io::stdout().is_terminal(),
            stderr_tty: io::stderr().is_terminal(),
        }
    }

    fn var(&self, name: &str) -> Option<String> {
        self.env.get(name).cloned()
    }

    fn line(&mut self, text: impl AsRef<str>) {
        let _ = writeln!(self.out, "{}", text.as_ref());
    }

    fn vault(&self) -> Vault {
        Vault::new(self.keychain.clone())
    }

    /// A value typed without echo, or piped in by a script.
    fn secret(&mut self, prompt: &str) -> Result<String> {
        if self.stdin_tty {
            read_hidden(prompt, &mut self.err)
        } else {
            read_piped(&mut self.stdin)
        }
    }

    /// The full-screen view needs a terminal on both ends.
    #[cfg(not(target_arch = "wasm32"))]
    fn terminal(&self) -> bool {
        self.stdin_tty && self.stdout_tty
    }

    /// This computer, for the commands that set it up.
    fn computer(&self) -> Computer {
        Computer {
            keychain: self.keychain.clone(),
            env: self.env.clone(),
        }
    }

    fn ci_mode(&self) -> bool {
        self.var("LOSOS_CI").as_deref() == Some("1")
    }
}

/// Run one command line (the program's name first). The exit status: 0, 1
/// for a failure, 2 for a refused host key or a usage error, 130 for a
/// cancel.
pub fn run(args: &[String], io: &mut Io) -> u8 {
    let lang = cli::lang_flag(args);
    let locale = Locale::detect(lang.as_deref(), |k| io.var(k));
    i18n::set_locale(locale);
    // This thread keeps its own locale too, so two runs in one process (the
    // tests) never read each other's.
    i18n::with_locale(locale, || run_in(args, io, locale))
}

fn run_in(args: &[String], io: &mut Io, locale: Locale) -> u8 {
    let cli = match cli::parse(args) {
        Ok(cli) => cli,
        Err(e) => {
            let text = if (e.use_stderr() && io.stderr_tty) || (!e.use_stderr() && io.stdout_tty) {
                e.render().ansi().to_string()
            } else {
                e.render().to_string()
            };
            let stream = if e.use_stderr() {
                &mut io.err
            } else {
                &mut io.out
            };
            let _ = write!(stream, "{text}");
            return u8::try_from(e.exit_code()).unwrap_or(2);
        }
    };
    crate::logging::init(cli.global.verbose, io.var("LOSOS_LOG"));
    tracing::debug!(locale = locale.code(), "losos {}", crate::VERSION);
    match dispatch(cli, io) {
        Ok(code) => code,
        Err(problem) => {
            report(io, &problem);
            problem.exit
        }
    }
}

/// A problem, as miette draws it.
pub fn report(io: &mut Io, problem: &Problem) {
    let theme = if io.stderr_tty && io.var("NO_COLOR").is_none() {
        GraphicalTheme::unicode()
    } else {
        GraphicalTheme::unicode_nocolor()
    };
    let handler = GraphicalReportHandler::new_themed(theme)
        .with_links(false)
        .with_width(100);
    let mut text = String::new();
    if handler.render_report(&mut text, problem).is_err() {
        text = format!("losos: {problem}\n");
    }
    let _ = write!(io.err, "{text}");
}

fn dispatch(cli: Cli, io: &mut Io) -> Result<u8> {
    let env = |k: &str| io.var(k);
    let theme = Theme::new(
        detect_mode(cli.global.theme.as_deref(), &env),
        detect_truecolor(&env),
    );
    let host = cli.global.host.clone();
    match cli.command {
        // The two commands CI runs never touch the keychain there.
        Some(Command::Call { method, path, json }) => {
            call(io, host.as_deref(), &method, &path, json.as_deref())
        }
        Some(Command::Edge { command }) => edge(io, host.as_deref(), command),
        // Builds the installer from source: no box, no keychain.
        Some(Command::Bfs {
            edge,
            flake,
            out_link,
            out_dir,
            no_container,
            dry_run,
        }) => crate::bfs::run(
            io,
            &crate::bfs::Request {
                edge,
                flake,
                out_link,
                out_dir,
                no_container,
                dry_run,
            },
        ),
        // An AI tool starts this; a missing keychain is a tool error, told
        // to the agent, not a reason not to start.
        Some(Command::Mcp) => mcp(io, host.as_deref()),
        Some(Command::Agents {
            command: Some(AgentsCommand::Hint),
        }) => agents_hint(io),
        Some(Command::Agents {
            command: Some(AgentsCommand::Call { method, path }),
        }) => agents_call(io, host.as_deref(), &method, &path),
        Some(Command::Agents {
            command: None | Some(AgentsCommand::List),
        }) => agents_list(io),
        command => {
            io.keychain.probe()?;
            match command {
                None => open(io, host.as_deref().or(cli.url.as_deref()), theme),
                Some(Command::Open { url }) => open(io, host.as_deref().or(url.as_deref()), theme),
                Some(Command::Login {
                    url,
                    key,
                    fingerprint,
                }) => login(io, &url, key.as_deref(), fingerprint.as_deref(), theme),
                Some(Command::Logout { url }) => logout(io, &url),
                Some(Command::Hosts) => hosts(io),
                Some(Command::Key { command }) => key(io, command),
                Some(Command::Ci {
                    command: CiCommand::Setup { edge, repo, print },
                }) => ci_setup(io, &edge, &repo, print),
                Some(Command::Cloud {
                    command: CloudCommand::Setup { device },
                }) => device_setup(io, host.as_deref(), Service::Cloud, device.as_deref()),
                Some(Command::Repos {
                    command: ReposCommand::Setup { device },
                }) => device_setup(io, host.as_deref(), Service::Repos, device.as_deref()),
                Some(Command::Repos {
                    command: ReposCommand::Credential { action },
                }) => repos_credential(io, &action),
                Some(Command::Credentials { command }) => credentials(io, host.as_deref(), command),
                Some(Command::Options { command }) => options(io, host.as_deref(), command),
                Some(Command::Agents {
                    command: Some(AgentsCommand::Install { tools, yes }),
                }) => agents_install(io, host.as_deref(), &tools, yes),
                Some(Command::Agents {
                    command: Some(AgentsCommand::Remove { tools, yes }),
                }) => agents_remove(io, &tools, yes),
                Some(
                    Command::Call { .. }
                    | Command::Edge { .. }
                    | Command::Bfs { .. }
                    | Command::Mcp
                    | Command::Agents {
                        command:
                            None
                            | Some(
                                AgentsCommand::List
                                | AgentsCommand::Hint
                                | AgentsCommand::Call { .. },
                            ),
                    },
                ) => unreachable!("handled above"),
            }
        }
    }
}

// ── Keys ─────────────────────────────────────────────────────────────────

fn parse_url(raw: &str) -> Result<String> {
    normalize_url(raw).map_err(|_| Problem::new("losos::url", tr!("tui.login.badUrl", url = raw)))
}

fn stored_keys(vault: &Vault) -> Result<Vec<UserKey>> {
    Ok(vault
        .list_keys()?
        .iter()
        .filter_map(|armored| UserKey::from_armored(armored).ok())
        .collect())
}

fn key_problem(e: losos_access::KeyError) -> Problem {
    Problem::new("losos::key", e.to_string())
}

fn import_key(io: &mut Io, armored: &str) -> Result<()> {
    let key = UserKey::from_armored(armored)?;
    let fingerprint = key.fingerprint().to_string();
    let label = format!(
        "losos gpg-key {}",
        key.user_ids()
            .first()
            .cloned()
            .unwrap_or_else(|| fingerprint.clone())
    );
    let secret = key.armored_secret().map_err(key_problem)?;
    io.vault().put_key(&fingerprint, &secret, &label)?;
    tracing::info!(%fingerprint, "stored the key");
    io.line(tr!(
        "tui.key.imported",
        fingerprint = group_fingerprint(&fingerprint)
    ));
    for id in key.user_ids() {
        io.line(format!("  {id}"));
    }
    if key.needs_passphrase() {
        io.line(tr!("tui.key.protected"));
    }
    Ok(())
}

fn export_from_gpg(io: &Io, id: &str) -> Result<String> {
    let gpg = io.var("LOSOS_GPG").unwrap_or_else(|| "gpg".into());
    let output = Process::new(&gpg)
        .args(["--export-secret-keys", "--armor", id])
        .env_clear()
        .envs(&io.env)
        .stdin(Stdio::inherit())
        .output()
        .map_err(|_| Problem::new("losos::gpg", tr!("tui.key.noGpg")))?;
    let stdout = String::from_utf8_lossy(&output.stdout).into_owned();
    if !output.status.success() || stdout.trim().is_empty() {
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
        let detail = if stderr.is_empty() {
            format!(
                "exit {}",
                output.status.code().map_or("?".into(), |c| c.to_string())
            )
        } else {
            stderr
        };
        return Err(Problem::new(
            "losos::gpg",
            tr!("tui.key.gpgFailed", id = id, detail = detail),
        ));
    }
    Ok(stdout)
}

fn key(io: &mut Io, command: KeyCommand) -> Result<u8> {
    let vault = io.vault();
    match command {
        KeyCommand::Import { file, gpg } => {
            let armored = match (gpg, file) {
                (Some(id), _) => export_from_gpg(io, &id)?,
                (None, Some(file)) => std::fs::read_to_string(&file).map_err(|_| {
                    Problem::new("losos::file", tr!("tui.key.unreadable", file = &file))
                })?,
                (None, None) => unreachable!("clap requires one"),
            };
            import_key(io, &armored)?;
        }
        KeyCommand::List => {
            let keys = stored_keys(&vault)?;
            if keys.is_empty() {
                io.line(tr!("tui.key.none"));
            }
            for k in keys {
                io.line(group_fingerprint(k.fingerprint()));
                for id in k.user_ids() {
                    io.line(format!("  {id}"));
                }
            }
        }
        KeyCommand::Remove { fingerprint } => {
            let keys = stored_keys(&vault)?;
            let Some(found) = keys
                .iter()
                .find(|k| same_fingerprint(k.fingerprint(), &fingerprint))
            else {
                return Err(Problem::new(
                    "losos::key",
                    tr!("tui.login.keyNotStored", fingerprint = &fingerprint),
                ));
            };
            let users: Vec<String> = vault
                .list_hosts()?
                .into_iter()
                .filter(|h| same_fingerprint(&h.key_fingerprint, found.fingerprint()))
                .map(|h| h.url)
                .collect();
            vault.remove_key(found.fingerprint())?;
            io.line(tr!(
                "tui.key.removed",
                fingerprint = group_fingerprint(found.fingerprint())
            ));
            if !users.is_empty() {
                io.line(tr!("tui.key.orphans", hosts = users.join(", ")));
            }
        }
    }
    Ok(0)
}

// ── Hosts ────────────────────────────────────────────────────────────────

/// What `/api/access/host-key` (a box) or `/operator/host-key` (an edge)
/// serves, and the certificate the host showed, when no authority vouched
/// for it.
#[cfg(not(target_arch = "wasm32"))]
struct Served {
    kind: HostKind,
    fingerprint: String,
    public_key: String,
    tls_pin: Option<String>,
    /// Where a box says it is reached through its edge.
    edge_url: Option<String>,
}

/// The edge address a box's host key answer names, when it is a web
/// address with TLS; anything else is not kept.
#[cfg(not(target_arch = "wasm32"))]
fn edge_url(kind: HostKind, doc: &Value) -> Option<String> {
    let raw = doc.get("edgeUrl").and_then(Value::as_str)?;
    (kind == HostKind::Box && raw.starts_with("https://"))
        .then(|| normalize_url(raw).ok())
        .flatten()
}

/// The certificate a box shows, learned from one plain GET before LosOS
/// Login starts. A box needs no GPG host key for the terminal any more.
#[cfg(not(target_arch = "wasm32"))]
fn probe_box(url: &str) -> Result<Option<String>> {
    let http = Http::new(Trust::FirstUse);
    let at = format!("{}/api/health", url.trim_end_matches('/'));
    http.get(&at, "application/json").map_err(|e| match e {
        crate::http::HttpError::Unreachable(detail)
        | crate::http::HttpError::NoConnection(detail) => Problem::new(
            "losos::unreachable",
            tr!("tui.login.unreachable", url = url, detail = detail),
        ),
        other => unreachable(url, other),
    })?;
    Ok(http.taken_certificate())
}

#[cfg(not(target_arch = "wasm32"))]
fn fetch_host_key(url: &str) -> Result<Option<Served>> {
    let http = Http::new(Trust::FirstUse);
    for kind in [HostKind::Edge] {
        let at = host_key_url(url, kind);
        tracing::info!(url = %at, "asking for the host key");
        let response = http.get(&at, "application/json").map_err(|e| match e {
            crate::http::HttpError::Unreachable(detail)
            | crate::http::HttpError::NoConnection(detail) => Problem::new(
                "losos::unreachable",
                tr!("tui.login.unreachable", url = url, detail = detail),
            ),
            other => unreachable(url, other),
        })?;
        if response.status != 200 {
            continue;
        }
        let Ok(doc) = serde_json::from_str::<Value>(&response.body) else {
            continue;
        };
        let Some(public_key) = doc.get("publicKey").and_then(Value::as_str) else {
            continue;
        };
        let key = SeededKey::from_armored(public_key).map_err(|e| {
            Problem::new(
                "losos::host_key",
                tr!("tui.login.noHostKey", url = url, detail = e.to_string()),
            )
        })?;
        // The served fingerprint must be the key's own; a mismatch is not a
        // host key.
        if let Some(said) = doc.get("fingerprint").and_then(Value::as_str) {
            if !same_fingerprint(said, &key.fingerprint) {
                return Err(Problem::new(
                    "losos::host_key",
                    tr!("tui.login.inconsistent"),
                ));
            }
        }
        let tls_pin = http.taken_certificate();
        if tls_pin.is_some() {
            tracing::info!("no authority vouches for the certificate; pinning it");
        }
        return Ok(Some(Served {
            kind,
            fingerprint: key.fingerprint,
            public_key: public_key.to_string(),
            tls_pin,
            edge_url: edge_url(kind, &doc),
        }));
    }
    Ok(None)
}

fn pick_host(vault: &Vault, wanted: Option<&str>, kind: Option<HostKind>) -> Result<HostRecord> {
    if let Some(wanted) = wanted {
        let url = parse_url(wanted)?;
        return vault
            .get_host(&url)?
            .ok_or_else(|| Problem::new("losos::host", tr!("tui.host.unknown", url = &url)));
    }
    let hosts: Vec<HostRecord> = vault
        .list_hosts()?
        .into_iter()
        .filter(|h| kind.is_none_or(|k| h.kind == k))
        .collect();
    match hosts.len() {
        0 => Err(Problem::new(
            "losos::host",
            tr!(if kind == Some(HostKind::Edge) {
                "tui.host.noEdge"
            } else {
                "tui.host.none"
            }),
        )),
        1 => Ok(hosts.into_iter().next().expect("one host")),
        _ => Err(Problem::new(
            "losos::host",
            tr!(
                "tui.host.several",
                hosts = hosts
                    .iter()
                    .map(|h| h.url.as_str())
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
        )
        .help(tr!("tui.help.opt.host"))),
    }
}

fn unlock(io: &mut Io, key: &UserKey) -> Result<Unlocked> {
    if !key.needs_passphrase() {
        return Ok(key.unlock("")?);
    }
    if let Some(passphrase) = io.var("LOSOS_PASSPHRASE") {
        return Ok(key.unlock(&passphrase)?);
    }
    if !io.stdin_tty {
        return Err(Problem::new("losos::key", tr!("tui.key.needsPassphrase")));
    }
    let grouped = group_fingerprint(key.fingerprint());
    let tail: String = grouped
        .chars()
        .skip(grouped.chars().count().saturating_sub(14))
        .collect();
    let passphrase = read_hidden(&tr!("tui.key.passphrase", fingerprint = tail), &mut io.err)?;
    Ok(key.unlock(&passphrase)?)
}

fn transport_for(io: &mut Io, host: &HostRecord) -> Result<Arc<dyn Transport>> {
    if host.kind == HostKind::Edge {
        return Ok(Arc::new(session_for(io, host)?));
    }
    if host.legacy_box() {
        return Err(
            Problem::new("losos::login", tr!("tui.login.legacy", url = &host.url))
                .help(tr!("tui.login.legacyHelp", url = &host.url)),
        );
    }
    if !host.login_session() {
        return Err(Problem::new(
            "losos::host",
            tr!("tui.host.unknown", url = &host.url),
        ));
    }
    Ok(Arc::new(BoxLink::new(
        io.keychain.clone(),
        &host.url,
        refresh_lock(&io.env, &host.url),
        losos_access::now_secs,
    )))
}

fn session_for(io: &mut Io, host: &HostRecord) -> Result<Session> {
    let armored = io.vault().get_key(&host.key_fingerprint)?.ok_or_else(|| {
        Problem::new(
            "losos::key",
            tr!(
                "tui.host.keyGone",
                fingerprint = group_fingerprint(&host.key_fingerprint)
            ),
        )
    })?;
    let key = UserKey::from_armored(&armored)?;
    let user = unlock(io, &key)?;
    let trust = host.tls_pin.clone().map_or(Trust::Public, Trust::Pinned);
    Session::new(host, user, Http::new(trust))
}

/// CI mode (`LOSOS_CI=1`): no Secret Service on a runner, so the key, token,
/// URL and pinned host key come from four variables `losos ci setup` put
/// into the repository's Actions settings. The keychain is not touched.
fn ci_session(io: &Io) -> Result<Session> {
    let need = |name: &str| -> Result<String> {
        io.var(name)
            .filter(|v| !v.trim().is_empty())
            .ok_or_else(|| Problem::new("losos::ci", tr!("tui.ci.missingVar", name = name)))
    };
    let url = parse_url(&need("LOSOS_EDGE_URL")?)?;
    let key = UserKey::from_armored(&need("LOSOS_CI_GPG_KEY")?)?;
    if key.needs_passphrase() {
        return Err(Problem::new("losos::ci", tr!("tui.ci.keyProtected")));
    }
    let public_key = need("LOSOS_EDGE_HOST_KEY")?;
    let host_key = SeededKey::from_armored(&public_key)
        .map_err(|_| Problem::new("losos::pin", tr!("tui.host.pinBroken")))?;
    let record = HostRecord {
        url,
        kind: HostKind::Edge,
        fingerprint: host_key.fingerprint.clone(),
        public_key,
        token: need("LOSOS_EDGE_TOKEN")?.trim().to_string(),
        key_fingerprint: key.fingerprint().to_string(),
        tls_pin: None,
        edge_url: None,
        access_token: None,
        refresh_token: None,
        expires_at: None,
    };
    Session::new(&record, key.unlock("")?, Http::new(Trust::Public))
}

fn is_token(token: &str) -> bool {
    let Some(rest) = token.strip_prefix("losos_pat_") else {
        return false;
    };
    let hex = |s: &str, n: usize| {
        s.len() == n && s.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
    };
    matches!(rest.split_once('_'), Some((id, secret)) if hex(id, 8) && hex(secret, 40))
}

/// A certificate's SHA-256, in groups of four.
#[cfg(not(target_arch = "wasm32"))]
fn group_pin(pin: &str) -> String {
    pin.to_ascii_uppercase()
        .as_bytes()
        .chunks(4)
        .map(|c| String::from_utf8_lossy(c).into_owned())
        .collect::<Vec<_>>()
        .join(" ")
}

#[cfg(not(target_arch = "wasm32"))]
fn same_pin(a: &str, b: &str) -> bool {
    let clean = |s: &str| {
        s.chars()
            .filter(|c| c.is_ascii_hexdigit())
            .collect::<String>()
            .to_ascii_lowercase()
    };
    let (a, b) = (clean(a), clean(b));
    !a.is_empty() && a == b
}

#[cfg(not(target_arch = "wasm32"))]
fn oauth_problem(url: &str, error: OauthError) -> Problem {
    match error {
        OauthError::Transport(e) => unreachable(url, e),
        OauthError::Refused(status) => Problem::new(
            "losos::login",
            tr!("tui.login.refusedStatus", status = status.to_string()),
        ),
        OauthError::NoRefresh => Problem::new("losos::login", tr!("tui.login.noRefresh")),
        OauthError::Denied => Problem::new("losos::login", tr!("tui.agents.loginDenied")),
        OauthError::Expired => Problem::new("losos::login", tr!("tui.agents.loginExpired"))
            .help(tr!("tui.login.endedHelp", url = url)),
        OauthError::Failed { status, detail } => Problem::new(
            "losos::login",
            tr!(
                "tui.agents.loginFailed",
                status = status.to_string(),
                detail = detail
            ),
        ),
        OauthError::BadJson(detail) => Problem::new("losos::login", detail),
        OauthError::Refresh => Problem::new("losos::login", tr!("tui.login.ended", url = url))
            .help(tr!("tui.login.endedHelp", url = url)),
    }
}

/// Compare a box's certificate with the one pinned before, then sign in
/// with LosOS Login's device code.
#[cfg(not(target_arch = "wasm32"))]
fn login_box(
    io: &mut Io,
    url: String,
    tls_pin: Option<String>,
    expected: Option<&str>,
    theme: Theme,
) -> Result<u8> {
    let vault = io.vault();
    let pinned = vault.get_host(&url)?;
    if let (Some(old), Some(new)) = (
        pinned.as_ref().and_then(|host| host.tls_pin.as_deref()),
        tls_pin.as_deref(),
    ) {
        if !same_pin(old, new) {
            let text = [
                String::new(),
                tr!("tui.login.certChanged1"),
                tr!("tui.login.certChanged2", url = &url),
                String::new(),
                format!("  {}  {}", tr!("tui.login.pinned"), colon_hex(old)),
                format!("  {}  {}", tr!("tui.login.served"), colon_hex(new)),
                String::new(),
                tr!("tui.login.changed3"),
                tr!("tui.login.changed4", url = &url),
                String::new(),
            ]
            .join("\n");
            let _ = writeln!(io.err, "{text}");
            return Err(
                Problem::new("losos::certificate_changed", tr!("tui.login.refused")).exit(2),
            );
        }
    }
    let already = pinned
        .as_ref()
        .and_then(|host| host.tls_pin.as_deref())
        .is_some_and(|old| tls_pin.as_deref().is_some_and(|new| same_pin(old, new)));
    if let Some(pin) = tls_pin.as_deref() {
        if !already {
            confirm_certificate(io, &url, pin, expected)?;
        }
    }
    let http = match &tls_pin {
        Some(pin) => Http::new(Trust::Pinned(pin.clone())),
        None => Http::new(Trust::Public),
    };
    let code = oidc::start(
        &http,
        &url,
        losos_access::TUI_CLIENT_ID,
        "openid profile offline_access",
    )
    .map_err(|e| oauth_problem(&url, e))?;
    let granted = if io.terminal() {
        let (tx, rx) = std::sync::mpsc::channel();
        let http = http.clone();
        let target = url.clone();
        let pending = code.clone();
        std::thread::spawn(move || {
            let _ = tx.send(oidc::finish(
                &http,
                &target,
                losos_access::TUI_CLIENT_ID,
                &pending,
                losos_access::now_secs,
            ));
        });
        let mut screen = SignIn::waiting(
            url.clone(),
            code.link().to_string(),
            code.user_code.clone(),
            rx,
        );
        term::run(&mut screen, theme)?;
        if screen.cancelled || screen.granted.is_none() {
            return Err(Problem::cancelled());
        }
        screen
            .granted
            .unwrap()
            .map_err(|e| oauth_problem(&url, e))?
    } else {
        io.line(tr!("tui.login.signIn", url = &url));
        io.line(format!("  {}", code.link()));
        io.line(tr!("tui.agents.signInCode", code = &code.user_code));
        oidc::finish(
            &http,
            &url,
            losos_access::TUI_CLIENT_ID,
            &code,
            losos_access::now_secs,
        )
        .map_err(|e| oauth_problem(&url, e))?
    };
    vault.put_host(&HostRecord {
        url: url.clone(),
        kind: HostKind::Box,
        fingerprint: String::new(),
        public_key: String::new(),
        token: String::new(),
        key_fingerprint: String::new(),
        tls_pin: tls_pin.clone(),
        edge_url: None,
        access_token: Some(granted.access_token),
        refresh_token: Some(granted.refresh_token),
        expires_at: Some(granted.expires_at),
    })?;
    let transport = transport_for(io, &vault.get_host(&url)?.expect("just stored"))?;
    match transport.get("/api/me") {
        Ok(me) => {
            let name = me.get("name").and_then(Value::as_str).unwrap_or("");
            let role = me.get("role").and_then(Value::as_str).unwrap_or("");
            if name.is_empty() {
                io.line(tr!("tui.login.boxDonePlain", url = &url));
            } else {
                io.line(tr!(
                    "tui.login.boxDone",
                    url = &url,
                    name = name,
                    role = role
                ));
            }
            if account_held(&me) {
                io.line(tr!("tui.login.held"));
            }
        }
        Err(_) => io.line(tr!("tui.login.boxDonePlain", url = &url)),
    }
    if let Some(pin) = &tls_pin {
        io.line(tr!("tui.login.certificatePinned", pin = group_pin(pin)));
    }
    Ok(0)
}

#[cfg(not(target_arch = "wasm32"))]
fn confirm_certificate(io: &mut Io, url: &str, pin: &str, expected: Option<&str>) -> Result<()> {
    let shown = colon_hex(pin);
    if let Some(expected) = expected {
        if !same_pin(expected, pin) {
            return Err(Problem::new(
                "losos::certificate",
                tr!("tui.login.certMismatch", pin = &shown),
            )
            .exit(2));
        }
        return Ok(());
    }
    if io.terminal() {
        io.line(tr!("tui.agents.certificate", url = url, pin = &shown));
        if !io.ask(&tr!("tui.login.askCertificate"))? {
            return Err(Problem::new(
                "losos::certificate",
                tr!("tui.agents.certificateRefused"),
            ));
        }
        return Ok(());
    }
    Err(Problem::new(
        "losos::certificate",
        tr!("tui.login.needsCertificate", pin = &shown),
    ))
}

#[cfg(not(target_arch = "wasm32"))]
fn login(
    io: &mut Io,
    raw: &str,
    wanted_key: Option<&str>,
    expected: Option<&str>,
    theme: Theme,
) -> Result<u8> {
    let url = parse_url(raw)?;
    let Some(served) = fetch_host_key(&url)? else {
        let tls_pin = probe_box(&url)?;
        return login_box(io, url, tls_pin, expected, theme);
    };
    let vault = io.vault();
    let pinned = vault.get_host(&url)?;
    if let Some(pinned) = &pinned {
        if !same_fingerprint(&pinned.fingerprint, &served.fingerprint) {
            let text = [
                String::new(),
                tr!("tui.login.changed1"),
                tr!("tui.login.changed2", url = &url),
                String::new(),
                format!(
                    "  {}  {}",
                    tr!("tui.login.pinned"),
                    group_fingerprint(&pinned.fingerprint)
                ),
                format!(
                    "  {}  {}",
                    tr!("tui.login.served"),
                    group_fingerprint(&served.fingerprint)
                ),
                String::new(),
                tr!("tui.login.changed3"),
                tr!("tui.login.changed4", url = &url),
                String::new(),
            ]
            .join("\n");
            let _ = writeln!(io.err, "{text}");
            return Err(Problem::new("losos::host_key_changed", tr!("tui.login.refused")).exit(2));
        }
    }

    let keys = stored_keys(&vault)?;
    if keys.is_empty() {
        return Err(Problem::new("losos::key", tr!("tui.login.noKeys")));
    }
    let mut key_fingerprint = match wanted_key {
        Some(wanted) => {
            let compact: String = wanted
                .chars()
                .filter(|c| !c.is_whitespace())
                .collect::<String>()
                .to_ascii_uppercase();
            let found = keys.iter().find(|k| {
                same_fingerprint(k.fingerprint(), wanted)
                    || (!compact.is_empty() && k.fingerprint().ends_with(&compact))
            });
            let Some(found) = found else {
                return Err(Problem::new(
                    "losos::key",
                    tr!("tui.login.keyNotStored", fingerprint = wanted),
                ));
            };
            Some(found.fingerprint().to_string())
        }
        None => None,
    };
    if let Some(expected) = expected {
        if !same_fingerprint(expected, &served.fingerprint) {
            return Err(Problem::new(
                "losos::host_key",
                tr!(
                    "tui.login.flagMismatch",
                    served = group_fingerprint(&served.fingerprint)
                ),
            )
            .exit(2));
        }
    }
    let confirmed = expected.is_some()
        || pinned
            .as_ref()
            .is_some_and(|p| same_fingerprint(&p.fingerprint, &served.fingerprint));

    let token = if io.terminal() {
        let choices = keys
            .iter()
            .map(|k| KeyChoice {
                fingerprint: k.fingerprint().to_string(),
                user_ids: k.user_ids().to_vec(),
            })
            .collect();
        let mut screen = Login::new(
            url.clone(),
            served.kind,
            served.fingerprint.clone(),
            choices,
            confirmed,
            key_fingerprint.clone(),
        );
        term::run(&mut screen, theme)?;
        let Some(Some(answer)) = screen.outcome else {
            return Err(Problem::cancelled());
        };
        key_fingerprint = Some(answer.key_fingerprint);
        answer.token
    } else {
        // A script: the fingerprint is confirmed on the command line, the
        // token comes on stdin, the key is named or is the only one.
        if !confirmed {
            return Err(Problem::new(
                "losos::host_key",
                tr!(
                    "tui.login.needsFingerprint",
                    served = group_fingerprint(&served.fingerprint)
                ),
            ));
        }
        let token = read_piped(&mut io.stdin)?;
        if key_fingerprint.is_none() {
            if keys.len() > 1 {
                return Err(Problem::new("losos::key", tr!("tui.login.whichKeyFlag")));
            }
            key_fingerprint = Some(keys[0].fingerprint().to_string());
        }
        token
    };
    let token = token.trim().to_string();
    if !is_token(&token) {
        return Err(Problem::new("losos::token", tr!("tui.login.badToken")));
    }
    vault.put_host(&HostRecord {
        url: url.clone(),
        kind: served.kind,
        fingerprint: served.fingerprint,
        public_key: served.public_key,
        token,
        key_fingerprint: key_fingerprint.expect("a key was chosen"),
        tls_pin: served.tls_pin.clone(),
        edge_url: served.edge_url.clone(),
        access_token: None,
        refresh_token: None,
        expires_at: None,
    })?;
    io.line(tr!("tui.login.done", url = &url, kind = served.kind.word()));
    if let Some(pin) = served.tls_pin {
        io.line(tr!("tui.login.certificatePinned", pin = group_pin(&pin)));
    }
    if let Some(edge) = served.edge_url {
        io.line(tr!("tui.login.edgeUrl", url = &edge));
    }
    Ok(0)
}

#[cfg(target_arch = "wasm32")]
fn login(
    _io: &mut Io,
    _raw: &str,
    _wanted_key: Option<&str>,
    _expected: Option<&str>,
    _theme: Theme,
) -> Result<u8> {
    Err(Problem::new(
        "losos::terminal",
        crate::tr!("tui.open.needsTerminal"),
    ))
}

fn logout(io: &mut Io, raw: &str) -> Result<u8> {
    let url = parse_url(raw)?;
    let vault = io.vault();
    let Some(host) = vault.get_host(&url)? else {
        return Err(Problem::new(
            "losos::host",
            tr!("tui.host.unknown", url = &url),
        ));
    };
    if host.login_session() {
        let http = companion::http_for(host.tls_pin.as_deref());
        let told = oidc::revoke(
            &http,
            &url,
            losos_access::TUI_CLIENT_ID,
            host.access_token.as_deref().unwrap_or(""),
            host.refresh_token.as_deref().unwrap_or(""),
        );
        vault.remove_host(&url)?;
        io.line(tr!(
            if told {
                "tui.logout.login"
            } else {
                "tui.logout.loginLocal"
            },
            url = &url
        ));
        return Ok(0);
    }
    let legacy = host.legacy_box();
    vault.remove_host(&url)?;
    io.line(tr!(
        if legacy {
            "tui.logout.legacy"
        } else {
            "tui.logout.done"
        },
        url = &url
    ));
    Ok(0)
}

fn hosts(io: &mut Io) -> Result<u8> {
    let hosts = io.vault().list_hosts()?;
    if hosts.is_empty() {
        io.line(tr!("tui.host.none"));
    }
    for h in hosts {
        io.line(format!("{}  {}", h.url, h.kind.word()));
        if h.login_session() {
            io.line(format!("  {}", tr!("tui.hosts.viaLogin")));
        } else if h.legacy_box() {
            io.line(format!("  {}", tr!("tui.hosts.legacy")));
        } else {
            io.line(format!(
                "  {}: {}",
                tr!("tui.login.hostKey"),
                group_fingerprint(&h.fingerprint)
            ));
            io.line(format!(
                "  {}: {}",
                tr!("tui.about.userKey"),
                group_fingerprint(&h.key_fingerprint)
            ));
        }
        if let Some(edge) = &h.edge_url {
            if h.kind == HostKind::Edge {
                io.line(format!("  {}: {edge}", tr!("tui.host.edgeUrl")));
            }
        }
    }
    Ok(0)
}

#[cfg(not(target_arch = "wasm32"))]
fn open(io: &mut Io, named: Option<&str>, theme: Theme) -> Result<u8> {
    if !io.terminal() {
        return Err(Problem::new(
            "losos::terminal",
            tr!("tui.open.needsTerminal"),
        ));
    }
    let vault = io.vault();
    let host = match named {
        Some(named) => pick_host(&vault, Some(named), None)?,
        None => {
            let mut hosts = vault.list_hosts()?;
            match hosts.len() {
                0 => return Err(Problem::new("losos::host", tr!("tui.host.none"))),
                1 => hosts.remove(0),
                _ => {
                    let mut picker = Picker::new(hosts.clone());
                    term::run(&mut picker, theme)?;
                    match picker.outcome {
                        Some(Some(i)) => hosts.remove(i),
                        _ => return Ok(0),
                    }
                }
            }
        }
    };
    let transport = transport_for(io, &host)?;
    let me = if host.kind == HostKind::Box {
        match transport.get("/api/me") {
            Ok(me) => Some(me),
            Err(e) if e.code == "losos::login" => return Err(e),
            Err(_) => None,
        }
    } else {
        None
    };
    if me.as_ref().is_some_and(account_held) {
        return Err(Problem::new("losos::login", tr!("tui.login.held")));
    }
    let mut app = App::new(host, transport).with_computer(io.computer());
    if let Some(me) = me.as_ref() {
        app = app.with_person(me);
    }
    app.boot();
    term::run(&mut app, theme)?;
    Ok(0)
}

// ── One call ─────────────────────────────────────────────────────────────

#[cfg(target_arch = "wasm32")]
fn open(_io: &mut Io, _named: Option<&str>, _theme: Theme) -> Result<u8> {
    Err(Problem::new(
        "losos::terminal",
        crate::tr!("tui.open.needsTerminal"),
    ))
}

fn call(
    io: &mut Io,
    host: Option<&str>,
    method: &str,
    path: &str,
    json: Option<&str>,
) -> Result<u8> {
    let body = match json {
        None => Value::Null,
        Some(raw) => serde_json::from_str(raw)
            .map_err(|_| Problem::new("losos::json", tr!("tui.call.badJson")))?,
    };
    let answer = if io.ci_mode() {
        ci_session(io)?.request(method, path, body)?
    } else {
        let host = pick_host(&io.vault(), host, None)?;
        transport_for(io, &host)?.request(method, path, body)?
    };
    let note = if answer.sealed {
        String::new()
    } else {
        format!(", {}", tr!("tui.call.notSealed"))
    };
    let _ = writeln!(io.err, "{}{note}", answer.status);
    io.line(show(&answer.body));
    Ok(if answer.ok() { 0 } else { 1 })
}

fn show(body: &Value) -> String {
    match body {
        Value::String(s) => s.clone(),
        other => serde_json::to_string_pretty(other).unwrap_or_default(),
    }
}

// ── The edge ─────────────────────────────────────────────────────────────

fn edge_session(io: &mut Io, host: Option<&str>) -> Result<Session> {
    if io.ci_mode() {
        return ci_session(io);
    }
    let record = pick_host(&io.vault(), host, Some(HostKind::Edge))?;
    if record.kind != HostKind::Edge {
        return Err(Problem::new(
            "losos::host",
            tr!("tui.edge.notEdge", url = &record.url),
        ));
    }
    session_for(io, &record)
}

fn edge(io: &mut Io, host: Option<&str>, command: EdgeCommand) -> Result<u8> {
    match command {
        EdgeCommand::Reconcile => {
            edge_session(io, host)?.post("/reconcile", Value::Null)?;
            io.line(tr!("tui.edge.reconciled"));
        }
        EdgeCommand::Secret {
            command: SecretCommand::List,
        } => {
            let list = edge_session(io, host)?.get("/secrets")?;
            for s in list.as_array().into_iter().flatten() {
                let name = s.get("name").and_then(Value::as_str).unwrap_or("");
                let sealed = s.get("sealed").and_then(Value::as_bool).unwrap_or(false);
                let when = match s.get("updated") {
                    Some(Value::Number(n)) => n
                        .as_f64()
                        .and_then(|secs| chrono::DateTime::from_timestamp(secs as i64, 0))
                        .map(|d| d.to_rfc3339_opts(chrono::SecondsFormat::Secs, true))
                        .unwrap_or_else(|| "-".into()),
                    Some(Value::String(s)) => s.clone(),
                    _ => "-".into(),
                };
                let state = tr!(if sealed {
                    "tui.edge.sealed"
                } else {
                    "tui.edge.notSealed"
                });
                io.line(format!("{name:<32} {state}  {when}"));
            }
        }
        EdgeCommand::Secret {
            command: SecretCommand::Set { name },
        } => {
            let session = edge_session(io, host)?;
            let value = io.secret(&tr!("tui.edge.valuePrompt", name = &name))?;
            if value.is_empty() {
                return Err(Problem::new("losos::secret", tr!("tui.edge.emptyValue")));
            }
            let answer = session.post("/secrets", json!({ "name": name, "value": value }))?;
            io.line(tr!("tui.edge.secretSet", name = &name));
            if !(answer.is_null() || answer.as_str() == Some("")) {
                io.line(show(&answer));
            }
        }
        EdgeCommand::Escrow {
            command: EscrowCommand::Releaser { make, replace },
        } => return releaser(io, host, make || replace, replace),
    }
    Ok(0)
}

/// Lamports as SOL with up to six decimals, without floating point.
pub fn format_sol(lamports: &str) -> String {
    let Ok(n) = lamports.trim().parse::<u64>() else {
        return format!("{lamports} lamports");
    };
    let unit = 1_000_000_000;
    let frac = format!("{:06}", (n % unit) / 1_000);
    let frac = frac.trim_end_matches('0');
    if frac.is_empty() {
        format!("{} SOL", n / unit)
    } else {
        format!("{}.{frac} SOL", n / unit)
    }
}

/// Wei as ETH with up to six decimals, without floating point.
pub fn format_eth(wei: &str) -> String {
    let Ok(n) = wei.trim().parse::<u128>() else {
        return format!("{wei} wei");
    };
    let unit = 10u128.pow(18);
    let whole = n / unit;
    let frac = format!("{:06}", (n % unit) / 10u128.pow(12));
    let frac = frac.trim_end_matches('0');
    if frac.is_empty() {
        format!("{whole} ETH")
    } else {
        format!("{whole}.{frac} ETH")
    }
}

/// The escrow's releaser: the edge makes the key, so only its address is
/// ever shown, here or anywhere.
fn releaser(io: &mut Io, host: Option<&str>, make: bool, replace: bool) -> Result<u8> {
    let session = edge_session(io, host)?;
    if make {
        let body = if replace {
            json!({ "replace": true })
        } else {
            Value::Null
        };
        let answer = session.post("/escrow/releaser", body)?;
        let address = answer.get("address").and_then(Value::as_str).unwrap_or("");
        io.line(tr!("tui.edge.releaserMade", address = address));
        io.line(tr!("tui.edge.releaserNext", address = address));
        if let Some(solana) = answer.get("solanaAddress").and_then(Value::as_str) {
            io.line(tr!("tui.edge.releaserSolanaNext", address = solana));
        }
        return Ok(0);
    }
    let report = session.get("/escrow/releaser")?;
    let Some(address) = report.get("address").and_then(Value::as_str) else {
        io.line(tr!("tui.edge.releaserNone"));
        return Ok(0);
    };
    io.line(tr!("tui.edge.releaserAddress", address = address));
    if let Some(solana) = report.get("solanaAddress").and_then(Value::as_str) {
        io.line(tr!("tui.edge.releaserSolanaAddress", address = solana));
    }
    for n in report
        .get("networks")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        let field = |k: &str| n.get(k).and_then(Value::as_str).unwrap_or("").to_string();
        let state = match n.get("error").and_then(Value::as_str) {
            Some(error) => error.to_string(),
            None => {
                let solana = n.get("balanceLamports").and_then(Value::as_str);
                let balance = match solana {
                    Some(lamports) => format_sol(lamports),
                    None => format_eth(
                        &n.get("balanceWei")
                            .and_then(Value::as_str)
                            .map_or("0".into(), str::to_string),
                    ),
                };
                let agrees = match (n.get("escrowAgrees").and_then(Value::as_bool), solana) {
                    (Some(true), _) => tr!("tui.edge.releaserAgrees"),
                    (None, Some(_)) => {
                        tr!("tui.edge.releaserNoConfig", escrow = field("escrow"))
                    }
                    (_, Some(_)) => {
                        tr!("tui.edge.releaserSolanaDisagrees", escrow = field("escrow"))
                    }
                    (_, None) => tr!("tui.edge.releaserDisagrees", escrow = field("escrow")),
                };
                format!("{balance}  {agrees}")
            }
        };
        io.line(format!("  {:<20} {state}", field("network")));
    }
    Ok(0)
}

// ── This computer ────────────────────────────────────────────────────────

/// `losos cloud setup` and `losos repos setup`.
fn device_setup(
    io: &mut Io,
    host: Option<&str>,
    service: Service,
    device: Option<&str>,
) -> Result<u8> {
    let record = pick_host(&io.vault(), host, Some(HostKind::Box))?;
    if record.kind != HostKind::Box {
        return Err(Problem::new(
            "losos::host",
            tr!("tui.computer.notBox", url = &record.url),
        ));
    }
    let session = transport_for(io, &record)?;
    let computer = io.computer();
    let device = computer.device_name(device);
    let password = io.secret(&tr!("tui.computer.passwordPrompt"))?;
    if password.is_empty() {
        return Err(Problem::new(
            "losos::password",
            tr!("tui.computer.emptyPassword"),
        ));
    }
    match service {
        Service::Cloud => {
            let done = computer.cloud_setup(&record, session.as_ref(), &password, &device)?;
            io.line(tr!("tui.computer.cloudDone", device = &device));
            io.line(tr!("tui.computer.cloudWhere", location = &done.location));
            if done.own_certificate {
                io.line(tr!("tui.computer.cloudCertificate"));
            }
            io.line(tr!("tui.computer.cloudRevoke", device = &device));
        }
        Service::Repos => {
            let done = computer.git_setup(&record, session.as_ref(), &password, &device)?;
            io.line(tr!("tui.computer.gitDone", device = &device));
            io.line(tr!(
                "tui.computer.gitWhere",
                location = format!("{}{}/<repository>.git", done.location, done.user)
            ));
            io.line(tr!("tui.computer.gitRevoke", device = &device));
        }
    }
    Ok(0)
}

// ── The box's credentials ────────────────────────────────────────────────

/// The Credentials pane, in a terminal: what each secret is, never its value.
fn credentials(io: &mut Io, host: Option<&str>, command: CredentialsCommand) -> Result<u8> {
    let record = pick_host(&io.vault(), host, Some(HostKind::Box))?;
    if record.kind != HostKind::Box {
        return Err(Problem::new(
            "losos::host",
            tr!("tui.credentials.notBox", url = &record.url),
        ));
    }
    let session = transport_for(io, &record)?;
    match command {
        CredentialsCommand::List => {
            let view = session.get("/api/credentials")?;
            for line in credential_lines(&view) {
                io.line(line);
            }
        }
        CredentialsCommand::Rotate { name } => {
            // The name goes into the path; anything but a credential's own
            // shape is refused here rather than sent.
            if name.is_empty()
                || !name
                    .bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
            {
                return Err(Problem::new(
                    "losos::credential",
                    tr!("tui.credentials.badName", name = &name),
                ));
            }
            let row = session.post(&format!("/api/credentials/{name}/rotate"), Value::Null)?;
            let units = strings(row.get("services"));
            if units.is_empty() {
                io.line(tr!("tui.credentials.rotated", name = &name));
            } else {
                io.line(tr!(
                    "tui.credentials.rotatedRestarted",
                    name = &name,
                    units = units.join(", ")
                ));
            }
        }
    }
    Ok(0)
}

fn strings(v: Option<&Value>) -> Vec<String> {
    v.and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|s| s.as_str().map(str::to_string))
        .collect()
}

/// `GET /api/credentials` as lines: what they are sealed to, then one row
/// per credential.
pub fn credential_lines(view: &Value) -> Vec<String> {
    let mut out = Vec::new();
    out.push(tr!(match view.get("key").and_then(Value::as_str) {
        Some("tpm2") => "tui.credentials.sealedTpm",
        _ => "tui.credentials.sealedHost",
    }));
    let list = view
        .get("credentials")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    if list.is_empty() {
        out.push(tr!("tui.credentials.none"));
        return out;
    }
    let width = list
        .iter()
        .filter_map(|c| c.get("name").and_then(Value::as_str))
        .map(str::len)
        .max()
        .unwrap_or(0);
    let mut rotatable = Vec::new();
    for c in &list {
        let name = c.get("name").and_then(Value::as_str).unwrap_or("");
        let flag = |k: &str| c.get(k).and_then(Value::as_bool).unwrap_or(false);
        let state = tr!(
            match (flag("set"), c.get("source").and_then(Value::as_str)) {
                (false, _) => "tui.credentials.notSet",
                (true, Some("owner")) => "tui.credentials.byOwner",
                (true, _) => "tui.credentials.byBox",
            }
        );
        let when = c
            .get("updated")
            .and_then(Value::as_i64)
            .and_then(|secs| chrono::DateTime::from_timestamp(secs, 0))
            .map(|d| d.format("%Y-%m-%d").to_string())
            .unwrap_or_else(|| "-".into());
        let mut row = format!("{name:<width$}  {state}  {when}");
        let services = strings(c.get("services"));
        if !services.is_empty() {
            row.push_str(&format!(
                "  {}",
                tr!("tui.credentials.readBy", units = services.join(", "))
            ));
        }
        if flag("adopted") {
            row.push_str(&format!("  ({})", tr!("tui.credentials.adopted")));
        }
        if flag("remade") {
            row.push_str(&format!("  ({})", tr!("tui.credentials.remade")));
        }
        out.push(row);
        if flag("rotate") {
            rotatable.push(name.to_string());
        }
    }
    if !rotatable.is_empty() {
        out.push(String::new());
        out.push(tr!(
            "tui.credentials.canRotate",
            names = rotatable.join(", ")
        ));
    }
    out
}

/// `losos repos credential <get|store|erase>`, as git runs it.
fn repos_credential(io: &mut Io, action: &str) -> Result<u8> {
    let input = read_piped(&mut io.stdin)?;
    let answer = io.computer().repos_credential(action, &input)?;
    let _ = write!(io.out, "{answer}");
    Ok(0)
}

// ── `losos options`: every `losos.*`, headless ────────────────────────────

/// `losos options`: read and change any `losos.*` through lososd, no Nix.
#[cfg(not(target_arch = "wasm32"))]
fn options(io: &mut Io, host: Option<&str>, command: Option<OptionsCommand>) -> Result<u8> {
    use crate::options_cli;

    let record = pick_host(&io.vault(), host, Some(HostKind::Box))?;
    if record.kind != HostKind::Box {
        return Err(Problem::new(
            "losos::host",
            tr!("tui.options.notBox", url = &record.url),
        ));
    }
    let session = transport_for(io, &record)?;
    let command = command.unwrap_or(OptionsCommand::List { filter: None });
    match command {
        OptionsCommand::List { filter } => {
            let view = session.get("/api/options")?;
            for line in options_cli::list_lines(&view, filter.as_deref()) {
                io.line(line);
            }
        }
        OptionsCommand::Get { name } => {
            let view = session.get("/api/options")?;
            match options_cli::get_lines(&view, &name) {
                Ok(lines) => {
                    for line in lines {
                        io.line(line);
                    }
                }
                Err(refusal) => return Err(refusal.problem()),
            }
        }
        OptionsCommand::Set { name, value, yes } => {
            let view = session.get("/api/options")?;
            let settings = read_settings(&session)?;
            let plan =
                options_cli::plan_set(&view, &settings, &name, &value).map_err(|r| r.problem())?;
            apply_change(io, &session, plan, yes)?;
        }
        OptionsCommand::Unset { name, yes } => {
            let view = session.get("/api/options")?;
            let settings = read_settings(&session)?;
            let plan = options_cli::plan_unset(&view, &settings, &name).map_err(|r| r.problem())?;
            apply_change(io, &session, plan, yes)?;
        }
    }
    Ok(0)
}

/// GET /api/settings, the twelve owned settings; no unwrapping.
#[cfg(not(target_arch = "wasm32"))]
fn read_settings(
    session: &std::sync::Arc<dyn crate::envelope::Transport>,
) -> Result<crate::tui::form::Settings> {
    let raw = session.get("/api/settings")?;
    serde_json::from_value(raw).map_err(|e| {
        Problem::new(
            "losos::settings",
            tr!("tui.options.badSettings", detail = e.to_string()),
        )
    })
}

/// POST /api/apply with the whole new `overrides.nix`, once confirmed.
#[cfg(not(target_arch = "wasm32"))]
fn apply_change(
    io: &mut Io,
    session: &std::sync::Arc<dyn crate::envelope::Transport>,
    change: crate::options_cli::Change,
    yes: bool,
) -> Result<()> {
    // Nothing to send: say so, exit 0.
    if change.unchanged() {
        io.line(tr!("tui.options.nothingChanged"));
        return Ok(());
    }
    if change.danger && !yes {
        let question = tr!("tui.options.dangerAsk", name = &change.name);
        if io.stdin_tty {
            if !io.ask(&question)? {
                return Err(Problem::cancelled());
            }
        } else {
            return Err(Problem::new(
                "losos::options",
                tr!("tui.options.dangerNeedsYes", name = &change.name),
            )
            .help(tr!("tui.options.dangerNeedsYesHelp")));
        }
    }
    let ack = session.post(
        "/api/apply",
        serde_json::Value::String(change.new_body.clone()),
    )?;
    let job = ack
        .get("job")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    io.line(tr!("tui.options.applied", job = job, name = &change.name));
    Ok(())
}

/// Under wasm32 there is no box session to drive.
#[cfg(target_arch = "wasm32")]
fn options(_io: &mut Io, _host: Option<&str>, _command: Option<OptionsCommand>) -> Result<u8> {
    Err(Problem::new(
        "losos::terminal",
        tr!("tui.open.needsTerminal"),
    ))
}

// ── CI setup ─────────────────────────────────────────────────────────────

struct Value4 {
    name: &'static str,
    value: String,
    secret: bool,
}

fn gh_command(io: &Io) -> String {
    io.var("LOSOS_GH").unwrap_or_else(|| "gh".into())
}

fn gh_available(io: &Io) -> bool {
    Process::new(gh_command(io))
        .args(["auth", "status"])
        .env_clear()
        .envs(&io.env)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|s| s.success())
}

fn gh_set(io: &Io, v: &Value4, repo: &str) -> i32 {
    let child = Process::new(gh_command(io))
        .args([
            if v.secret { "secret" } else { "variable" },
            "set",
            v.name,
            "--repo",
            repo,
        ])
        .env_clear()
        .envs(&io.env)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::inherit())
        .spawn();
    let Ok(mut child) = child else {
        return 127;
    };
    if let Some(mut stdin) = child.stdin.take() {
        let _ = stdin.write_all(v.value.as_bytes());
    }
    child.wait().ok().and_then(|s| s.code()).unwrap_or(1)
}

fn ci_setup(io: &mut Io, edge: &str, repo: &str, print: bool) -> Result<u8> {
    let vault = io.vault();
    let url = parse_url(edge)?;
    let host = vault
        .get_host(&url)?
        .ok_or_else(|| Problem::new("losos::ci", tr!("tui.ci.notLoggedIn", url = &url)))?;
    if host.kind != HostKind::Edge {
        return Err(Problem::new(
            "losos::host",
            tr!("tui.edge.notEdge", url = &url),
        ));
    }

    // A key for CI alone, never the owner's own, and never one the edge made.
    let user_id = format!("LosOS CI <{repo}>");
    let ci_key = HostKey::generate(&user_id).map_err(key_problem)?;
    let fingerprint = ci_key.fingerprint().to_string();
    let secret_armor = ci_key.armored_secret().map_err(key_problem)?;
    vault.put_key(
        &fingerprint,
        &secret_armor,
        &format!("losos gpg-key {user_id}"),
    )?;
    tracing::info!(%fingerprint, "made the CI key");

    io.line(tr!("tui.ci.generated", repo = repo));
    io.line(format!("  {}", group_fingerprint(&fingerprint)));
    io.line("");
    io.line(ci_key.armored_public().trim());
    io.line("");
    io.line(tr!("tui.ci.seed"));
    io.line("  losos.edgeGateway.access.gpgKeys");
    io.line(tr!("tui.ci.token"));
    io.line(format!(
        "  losos-registrar provision token create --edge {url} --name ci --key {fingerprint} --scope full"
    ));
    io.line("");

    let token = io.secret(&tr!("tui.ci.tokenPrompt"))?.trim().to_string();
    if !is_token(&token) {
        return Err(Problem::new("losos::token", tr!("tui.login.badToken")));
    }

    let values = [
        Value4 {
            name: "LOSOS_CI_GPG_KEY",
            value: secret_armor,
            secret: true,
        },
        Value4 {
            name: "LOSOS_EDGE_TOKEN",
            value: token,
            secret: true,
        },
        Value4 {
            name: "LOSOS_EDGE_URL",
            value: url.clone(),
            secret: false,
        },
        Value4 {
            name: "LOSOS_EDGE_HOST_KEY",
            value: host.public_key.clone(),
            secret: false,
        },
    ];
    if gh_available(io) {
        for v in &values {
            let code = gh_set(io, v, repo);
            if code != 0 {
                return Err(Problem::new(
                    "losos::gh",
                    tr!("tui.ci.ghFailed", name = v.name, code = code),
                ));
            }
            let said = if v.secret {
                "tui.ci.setSecret"
            } else {
                "tui.ci.setVariable"
            };
            io.line(tr!(said, name = v.name, repo = repo));
        }
    } else {
        io.line(tr!("tui.ci.noGh", repo = repo));
        for v in &values {
            let kind = tr!(if v.secret {
                "tui.ci.kindSecret"
            } else {
                "tui.ci.kindVariable"
            });
            io.line(format!("  {}  ({kind})", v.name));
        }
        if print {
            for v in &values {
                io.line("");
                io.line(format!("{}:", v.name));
                io.line(v.value.trim());
            }
        } else {
            io.line(tr!("tui.ci.printHint"));
        }
    }
    io.line(tr!(
        "tui.ci.rotate",
        fingerprint = group_fingerprint(&fingerprint)
    ));
    Ok(0)
}

// ── AI agent tools ───────────────────────────────────────────────────────

impl Io {
    /// A yes or no on stderr, answered by one line on stdin. Anything but
    /// a yes is a no, and so is the end of stdin.
    fn ask(&mut self, question: &str) -> Result<bool> {
        let _ = write!(self.err, "{question} [{}] ", tr!("tui.agents.yesNo"));
        let _ = self.err.flush();
        let line = self.read_line()?;
        if !self.stdin_tty {
            let _ = writeln!(self.err, "{line}");
        }
        let answer = line.trim().to_lowercase();
        Ok(!answer.is_empty()
            && (tr!("tui.agents.yesWords").split(',').any(|w| w == answer)
                || answer == "y"
                || answer == "yes"))
    }

    /// One line from stdin, a byte at a time so nothing after it is taken.
    fn read_line(&mut self) -> Result<String> {
        let mut bytes = Vec::new();
        let mut one = [0u8; 1];
        loop {
            match self.stdin.read(&mut one) {
                Ok(0) => break,
                Ok(_) if one[0] == b'\n' => break,
                Ok(_) => bytes.push(one[0]),
                Err(e) if e.kind() == io::ErrorKind::Interrupted => {}
                Err(e) => return Err(Problem::new("losos::stdin", e.to_string())),
            }
        }
        let text = String::from_utf8_lossy(&bytes);
        Ok(text.trim_end_matches('\r').to_string())
    }

    fn desk(&self) -> Desk {
        Desk {
            env: self.env.clone(),
        }
    }

    /// This program, by its full path, for the tools to start.
    fn own_path(&self) -> String {
        self.var("LOSOS_SELF").unwrap_or_else(|| {
            std::env::current_exe()
                .map(|p| p.display().to_string())
                .unwrap_or_else(|_| "losos".into())
        })
    }
}

fn kind_word(kind: agents::Kind) -> String {
    tr!(match kind {
        agents::Kind::Cli => "tui.agents.kindCli",
        agents::Kind::App => "tui.agents.kindApp",
    })
}

/// The tools named on the command line, or every one found.
fn pick_tools(desk: &Desk, named: &[String]) -> Result<Vec<Found>> {
    let found = agents::detect(desk)?;
    if named.is_empty() {
        return Ok(found);
    }
    let mut picked = Vec::new();
    for name in named {
        let Some(tool) = agents::tool(name) else {
            return Err(
                Problem::new("losos::agents", tr!("tui.agents.unknownTool", tool = name)).help(
                    tr!(
                        "tui.agents.knownTools",
                        tools = agents::TOOLS
                            .iter()
                            .map(|t| t.id)
                            .collect::<Vec<_>>()
                            .join(", ")
                    ),
                ),
            );
        };
        if picked.iter().any(|f: &Found| f.tool.id == tool.id) {
            continue;
        }
        // Named, it is taken even where it was not found: an app put
        // somewhere LosOS does not look still reads its usual settings.
        picked.push(match found.iter().find(|f| f.tool.id == tool.id) {
            Some(f) => f.clone(),
            None => Found {
                tool,
                program: tool.programs.iter().find_map(|p| desk.which(p)),
                installed: false,
            },
        });
    }
    Ok(picked)
}

fn agents_list(io: &mut Io) -> Result<u8> {
    let found = agents::detect(&io.desk())?;
    if found.is_empty() {
        io.line(tr!("tui.agents.noneFound"));
        io.line(tr!(
            "tui.agents.looksFor",
            tools = agents::TOOLS
                .iter()
                .map(|t| t.name)
                .collect::<Vec<_>>()
                .join(", ")
        ));
        return Ok(0);
    }
    io.line(tr!("tui.agents.found"));
    let width = found.iter().map(|f| f.tool.name.len()).max().unwrap_or(0);
    for f in &found {
        let state = if f.installed {
            tr!("tui.agents.stateIn")
        } else if f.can_install() {
            tr!("tui.agents.stateOut")
        } else {
            tr!(
                "tui.agents.stateNoProgram",
                program = f.tool.programs.first().copied().unwrap_or("")
            )
        };
        io.line(format!(
            "  {:<width$}  {:<14}  {:<8}  {state}",
            f.tool.name,
            f.tool.id,
            kind_word(f.tool.kind),
        ));
    }
    let companions = companion::list(io.keychain.as_ref()).unwrap_or_default();
    for c in &companions {
        io.line(tr!("tui.agents.companionFor", url = &c.url));
    }
    if found.iter().any(|f| !f.installed && f.can_install()) {
        io.line(tr!("tui.agents.installHint"));
    }
    Ok(0)
}

fn agents_hint(io: &mut Io) -> Result<u8> {
    let found = agents::detect(&io.desk())?;
    if found.is_empty() || found.iter().any(|f| f.installed) {
        return Ok(0);
    }
    io.line(tr!(
        "tui.agents.hint",
        tools = found
            .iter()
            .map(|f| f.tool.name)
            .collect::<Vec<_>>()
            .join(", ")
    ));
    Ok(0)
}

/// The box the companion reads: its URL and the certificate it is held to.
struct Target {
    url: String,
    tls_pin: Option<String>,
}

/// The box `--host` names, or the only one this computer is logged in to.
/// The companion needs no login of the terminal client's own: a box it has
/// none for is reached by its certificate, shown to the person and kept
/// from then on, as `losos login` keeps it.
fn companion_target(io: &mut Io, host: Option<&str>, yes: bool) -> Result<Target> {
    let vault = io.vault();
    let known = match host {
        Some(wanted) => vault.get_host(&parse_url(wanted)?)?,
        None => Some(pick_host(&vault, None, Some(HostKind::Box))?),
    };
    if let Some(record) = known {
        if record.kind != HostKind::Box {
            return Err(Problem::new(
                "losos::host",
                tr!("tui.agents.notBox", url = &record.url),
            ));
        }
        return Ok(Target {
            url: record.url,
            tls_pin: record.tls_pin,
        });
    }
    let url = parse_url(host.unwrap_or_default())?;
    let http = Http::new(Trust::FirstUse);
    http.get(&format!("{url}/auth/api/health"), "application/json")
        .map_err(|e| unreachable(&url, e))?;
    let tls_pin = http.taken_certificate();
    if let Some(pin) = &tls_pin {
        io.line(tr!(
            "tui.agents.certificate",
            url = &url,
            pin = &colon_hex(pin)
        ));
        if !yes && !io.ask(&tr!("tui.agents.askCertificate"))? {
            return Err(Problem::new(
                "losos::host",
                tr!("tui.agents.certificateRefused"),
            ));
        }
    }
    Ok(Target { url, tls_pin })
}

/// `ab12…` as a browser's certificate viewer shows it: `AB:12:…`.
fn colon_hex(hex: &str) -> String {
    hex.as_bytes()
        .chunks(2)
        .map(|pair| String::from_utf8_lossy(pair).to_uppercase())
        .collect::<Vec<_>>()
        .join(":")
}

/// The companion for `host`: the one kept, when the box still takes it,
/// else a new sign-in to LosOS Login, approved in a browser.
fn companion_for(io: &mut Io, host: &Target) -> Result<Companion> {
    if let Some(kept) = companion::get(io.keychain.as_ref(), &host.url)? {
        if kept.tls_pin == host.tls_pin && link(io, &host.url)?.get("/api/me").is_ok() {
            io.line(tr!("tui.agents.reusing", url = &host.url));
            return Ok(kept);
        }
    }
    let http = companion::http_for(host.tls_pin.as_deref());
    let code = companion::start(&http, &host.url)?;
    io.line(tr!("tui.agents.signIn", url = &host.url));
    io.line(format!("  {}", code.link()));
    io.line(tr!("tui.agents.signInCode", code = &code.user_code));
    let made = companion::finish(
        &http,
        &host.url,
        host.tls_pin.as_deref(),
        &code,
        losos_access::now_secs,
    )?;
    companion::put(io.keychain.as_ref(), &made)?;
    io.line(tr!("tui.agents.signedIn", url = &host.url));
    Ok(made)
}

/// The calls the companion makes to `url`, with its kept sign-in.
fn link(io: &Io, url: &str) -> Result<companion::Link> {
    Ok(companion::Link::new(
        io.keychain.clone(),
        url,
        io.desk().companion_dir()?.join("refresh.lock"),
        losos_access::now_secs,
    ))
}

fn agents_install(io: &mut Io, host: Option<&str>, named: &[String], yes: bool) -> Result<u8> {
    let desk = io.desk();
    let found = pick_tools(&desk, named)?;
    if found.is_empty() {
        io.line(tr!("tui.agents.noneFound"));
        return Ok(0);
    }
    let mut chosen = Vec::new();
    for f in found {
        if !f.can_install() {
            io.line(tr!(
                "tui.agents.skipNoProgram",
                tool = f.tool.name,
                program = f.tool.programs.first().copied().unwrap_or("")
            ));
            continue;
        }
        let question = tr!(
            if f.installed {
                "tui.agents.askAgain"
            } else {
                "tui.agents.ask"
            },
            tool = f.tool.name
        );
        if yes || io.ask(&question)? {
            chosen.push(f);
        }
    }
    if chosen.is_empty() {
        io.line(tr!("tui.agents.nothingChanged"));
        return Ok(0);
    }
    let target = companion_target(io, host, yes)?;
    companion_for(io, &target)?;
    let launch = Launch::for_host(&io.own_path(), &target.url);
    let mut failed = 0;
    for f in &chosen {
        match agents::install(&desk, f, &launch) {
            Ok(done) => {
                io.line(tr!("tui.agents.installed", tool = f.tool.name));
                for path in &done.backups {
                    io.line(tr!(
                        "tui.agents.backedUp",
                        path = path.display().to_string()
                    ));
                }
            }
            Err(problem) => {
                failed += 1;
                report(io, &problem);
            }
        }
    }
    io.line(tr!("tui.agents.restart"));
    io.line(tr!("tui.agents.removeHint"));
    Ok(u8::from(failed > 0))
}

fn agents_remove(io: &mut Io, named: &[String], yes: bool) -> Result<u8> {
    let desk = io.desk();
    let found: Vec<Found> = pick_tools(&desk, named)?
        .into_iter()
        .filter(|f| f.installed || !named.is_empty())
        .collect();
    let mut failed = 0;
    let mut removed = 0;
    for f in &found {
        if !yes && !io.ask(&tr!("tui.agents.askRemove", tool = f.tool.name))? {
            continue;
        }
        match agents::remove(&desk, f) {
            Ok(done) => {
                removed += 1;
                io.line(tr!("tui.agents.removed", tool = f.tool.name));
                for path in &done.backups {
                    io.line(tr!(
                        "tui.agents.backedUp",
                        path = path.display().to_string()
                    ));
                }
            }
            Err(problem) => {
                failed += 1;
                report(io, &problem);
            }
        }
    }
    if removed == 0 && failed == 0 {
        io.line(tr!("tui.agents.nothingChanged"));
    }
    // With the companion in no tool, its sign-in has no use left.
    if !agents::detect(&desk)?.iter().any(|f| f.installed) {
        for c in &companion::list(io.keychain.as_ref())? {
            let ended = companion::sign_out(c);
            companion::forget(io.keychain.as_ref(), &c.url)?;
            io.line(tr!(
                if ended {
                    "tui.agents.forgot"
                } else {
                    "tui.agents.forgotOffline"
                },
                url = &c.url
            ));
        }
    }
    Ok(u8::from(failed > 0))
}

/// The companion kept for `host`, or the only one kept.
fn kept_companion(keychain: &dyn Keychain, host: Option<&str>) -> Result<Companion> {
    let wanted = host.map(parse_url).transpose()?;
    let all = companion::list(keychain)?;
    let chosen = match &wanted {
        Some(url) => all.into_iter().find(|c| &c.url == url),
        None if all.len() == 1 => all.into_iter().next(),
        None => None,
    };
    chosen.ok_or_else(|| {
        Problem::new(
            "losos::agents",
            tr!(
                "tui.agents.noCompanion",
                url = wanted.as_deref().unwrap_or("?")
            ),
        )
        .help(tr!("tui.agents.noCompanionHelp"))
    })
}

/// `losos agents call`: one call as the companion makes it, as `losos
/// call` makes one with the owner's key.
fn agents_call(io: &mut Io, host: Option<&str>, method: &str, path: &str) -> Result<u8> {
    let url = kept_companion(io.keychain.as_ref(), host)?.url;
    let answer = link(io, &url)?.request(method, path, Value::Null)?;
    let _ = writeln!(io.err, "{}", answer.status);
    io.line(show(&answer.body));
    Ok(if answer.ok() { 0 } else { 1 })
}

/// Where the session bus is when nothing says: `$XDG_RUNTIME_DIR/bus`, or
/// `/run/user/<uid>/bus`, where systemd puts it.
#[cfg(unix)]
fn session_bus(env: &HashMap<String, String>) -> Option<String> {
    use std::os::unix::fs::MetadataExt;
    let dir = match env.get("XDG_RUNTIME_DIR").filter(|d| !d.is_empty()) {
        Some(dir) => std::path::PathBuf::from(dir),
        None => {
            let uid = std::fs::metadata("/proc/self").ok()?.uid();
            std::path::PathBuf::from(format!("/run/user/{uid}"))
        }
    };
    let bus = dir.join("bus");
    bus.exists().then(|| format!("unix:path={}", bus.display()))
}

/// The session bus is a unix-socket address; the wasm32/browser leg has no
/// D-Bus session. Window-side ownership lives outside the tui crate.
#[cfg(not(unix))]
fn session_bus(env: &HashMap<String, String>) -> Option<String> {
    let _ = env;
    None
}

/// `losos mcp`: serve the companion's tools on stdin and stdout.
fn mcp(io: &mut Io, host: Option<&str>) -> Result<u8> {
    // An AI tool may start the server with a few variables only (Codex
    // passes HOME, PATH and little else), and none of them says where the
    // session bus is, which the keychain is reached over. It is where
    // systemd puts it, then. Nothing else runs yet to see the change.
    if io.var("DBUS_SESSION_BUS_ADDRESS").is_none() {
        if let Some(bus) = session_bus(&io.env) {
            tracing::debug!(%bus, "no session bus in the environment");
            std::env::set_var("DBUS_SESSION_BUS_ADDRESS", &bus);
            io.env.insert("DBUS_SESSION_BUS_ADDRESS".into(), bus);
        }
    }
    let keychain = io.keychain.clone();
    let host = host.map(str::to_string);
    let lock = io.desk().companion_dir()?.join("refresh.lock");
    let connect = move || -> Result<Box<dyn Transport>> {
        let url = kept_companion(keychain.as_ref(), host.as_deref())?.url;
        Ok(Box::new(companion::Link::new(
            keychain.clone(),
            &url,
            lock.clone(),
            losos_access::now_secs,
        )))
    };
    let mut server = agents::mcp::Server::new(Box::new(connect));
    let input = io::BufReader::new(&mut io.stdin);
    server
        .serve(input, &mut io.out)
        .map_err(|e| Problem::new("losos::mcp", e.to_string()))?;
    Ok(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn eth_is_exact() {
        assert_eq!(format_eth("0"), "0 ETH");
        assert_eq!(format_eth("1000000000000000000"), "1 ETH");
        assert_eq!(format_eth("1234567890000000000"), "1.234567 ETH");
        assert_eq!(format_eth("500000000000000"), "0.0005 ETH");
        assert_eq!(format_eth("x"), "x wei");
        assert_eq!(format_sol("0"), "0 SOL");
        assert_eq!(format_sol("1000000000"), "1 SOL");
        assert_eq!(format_sol("2039280"), "0.002039 SOL");
        assert_eq!(format_sol("x"), "x lamports");
    }

    #[test]
    fn tokens_have_one_shape() {
        let good = format!("losos_pat_{}_{}", "0123abcd", "a".repeat(40));
        assert!(is_token(&good));
        assert!(!is_token(&good.to_uppercase()));
        assert!(!is_token(&format!("losos_pat_0123abcd_{}", "a".repeat(39))));
        assert!(!is_token("losos_pat_"));
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn a_pin_reads_in_groups() {
        assert_eq!(group_pin("abcdef0123"), "ABCD EF01 23");
    }
}
