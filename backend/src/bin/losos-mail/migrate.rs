//! The one-time move of a Stalwart 0.15 store's mail into the new server.

use super::{free_port, read_secret, Server};
use losos_ctl::mail::Refused;
use losos_ctl::mail::{Admin, Loopback, Request, Transport};
use losos_ctl::mail_setup::{self, Account, Calls, Domain, Legacy};
use serde_json::Value;
use std::path::PathBuf;
use std::process::Command;

#[derive(losos_fields::Fields)]
#[fields(build)]
pub(crate) struct Migration {
    legacy_stalwart: PathBuf,
    legacy_config: PathBuf,
    legacy_store: PathBuf,
    addr: String,
    domain: String,
    vandelay: PathBuf,
    work: PathBuf,
    secret_file: PathBuf,
}

impl Migration {
    /// One JSON call to a server: `GET` or `POST` with a body.
    fn call(
        addr: &str,
        method: &'static str,
        path: &str,
        user: &str,
        secret: &str,
        body: Option<&Value>,
    ) -> Result<Value, String> {
        let resp = Loopback::new(addr.to_string())
            .send(
                &Request::build()
                    .method(method)
                    .path(path.into())
                    .user(user.into())
                    .secret(secret.into())
                    .body(body.map(|b| serde_json::to_vec(b).unwrap_or_default()))
                    .content_type(None)
                    .done(),
            )
            .map_err(Refused::into_message)?;
        if resp.status() != 200 {
            return Err(format!(
                "{path} answered {}: {}",
                resp.status(),
                String::from_utf8_lossy(resp.body())
            ));
        }
        serde_json::from_slice(resp.body()).map_err(|e| format!("{path}: not JSON: {e}"))
    }

    fn vandelay(&self, secret: &str, args: &[&str]) -> Result<(), String> {
        let status = Command::new(&self.vandelay)
            .args(args)
            // The secret never goes on the command line, where `ps` shows it.
            .env("VANDELAY_PASSWORD", secret)
            .env("HOME", &self.work)
            .status()
            .map_err(|e| format!("{}: {e}", self.vandelay.display()))?;
        if status.success() {
            Ok(())
        } else {
            Err(format!("vandelay {} failed: {status}", args[0]))
        }
    }

    /// One person's mail: their account on the new server, then a copy out
    /// of the old one and into it through an archive that is then deleted.
    fn copy_person(
        &self,
        secret: &str,
        legacy: &str,
        domain_id: &str,
        name: &str,
        shown: &str,
    ) -> Result<(), String> {
        let address = format!("{name}@{}", self.domain);
        let made = Self::call(
            &self.addr,
            "POST",
            "/jmap/",
            Admin::Master.name(),
            secret,
            Some(&Calls::envelope(vec![Account::call(
                domain_id, name, shown,
            )])),
        )?;
        Account::made(&made)?;

        let archive = self.work.join(format!("{name}.sqlite"));
        let archive = archive.to_string_lossy();
        tracing::info!(%name, "copying their mail");
        self.vandelay(
            secret,
            &[
                "import",
                "jmap",
                "--url",
                &format!("http://{legacy}"),
                "--auth-basic",
                &format!("{name}%{}", Admin::Master.name()),
                "--account-name",
                name,
                "--objects",
                Legacy::copied(),
                &archive,
            ],
        )?;
        self.vandelay(
            secret,
            &[
                "export",
                "--url",
                &format!("http://{}", self.addr),
                "--auth-basic",
                &Admin::as_person(&address),
                "--account-name",
                &address,
                "--objects",
                Legacy::copied(),
                &archive,
            ],
        )?;
        let _ = std::fs::remove_file(&*archive);
        Ok(())
    }

    /// Copy every person's mail out of a Stalwart 0.15 store, once.
    pub(crate) fn run(&self) -> Result<(), String> {
        if !self.legacy_store.exists() {
            tracing::info!("no Stalwart 0.15 store; nothing to copy");
            return Ok(());
        }
        let secret = read_secret(&self.secret_file)?;
        std::fs::create_dir_all(&self.work).map_err(|e| format!("{}: {e}", self.work.display()))?;

        let port = free_port()?;
        let legacy = format!("127.0.0.1:{port}");
        tracing::info!(%legacy, "starting the Stalwart 0.15 server to copy from");
        let child = Command::new(&self.legacy_stalwart)
            .arg(format!("--config={}", self.legacy_config.display()))
            .env("LOSOS_MAIL_LEGACY_BIND", &legacy)
            .spawn()
            .map_err(|e| format!("{}: {e}", self.legacy_stalwart.display()))?;
        let mut old = Server {
            child,
            what: "the Stalwart 0.15 server",
        };
        old.wait(&legacy)?;

        let listed = Self::call(
            &legacy,
            "GET",
            "/api/principal?types=individual&limit=0",
            Admin::Legacy.name(),
            &secret,
            None,
        )?;
        let people = mail_setup::legacy_people(&listed);
        tracing::info!(count = people.len(), "people with mail to copy");

        let domains = Self::call(
            &self.addr,
            "POST",
            "/jmap/",
            Admin::Master.name(),
            &secret,
            Some(&Calls::envelope(vec![Domain::list_call()])),
        )?;
        let domain_id = Domain::id(&domains, &self.domain)?;

        for (name, shown) in &people {
            self.copy_person(&secret, &legacy, &domain_id, name, shown)?;
        }
        drop(old);

        // Kept, not deleted: the owner's mail as it was, until they let it go.
        let kept = self.legacy_store.with_file_name(format!(
            "{}-0.15",
            self.legacy_store
                .file_name()
                .map_or_default(|n| n.to_string_lossy().into_owned())
        ));
        std::fs::rename(&self.legacy_store, &kept)
            .map_err(|e| format!("{}: {e}", self.legacy_store.display()))?;
        let _ = std::fs::remove_dir(&self.work);
        tracing::info!(kept = %kept.display(), "every mailbox is across; the old store is kept");
        Ok(())
    }
}
