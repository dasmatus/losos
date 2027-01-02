//! The fetcher's side of an import: everything git can fetch of a
//! repository on another site, as one git bundle.

use base64::Engine as _;
use losos_forge_core::import::{Site, Source, Token};
use losos_forge_core::outside::Answer;
use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

/// One such question.
#[derive(losos_fields::Fields)]
#[fields(new)]
pub(super) struct Code<'a> {
    git: &'a str,
    source: &'a Source,
    token: Option<&'a str>,
}

impl Code<'_> {
    /// Clone it into a folder of this process's own, then send the bundle.
    pub(super) fn send(&self, mut output: impl Write) -> std::io::Result<()> {
        let dir = tempfile::tempdir()?;
        let status = match self.fetch(dir.path()) {
            Ok(status) => status,
            Err(why) => return Self::head(&Answer::failed(why), &mut output),
        };
        Self::head(&Answer::of(status, Vec::new()), &mut output)?;
        if status != 200 {
            return Ok(());
        }
        let mut bundle = self
            .command(dir.path())
            .args(["bundle", "create", "--quiet", "-", "--all"])
            .stdout(Stdio::piped())
            .spawn()?;
        if let Some(mut bytes) = bundle.stdout.take() {
            std::io::copy(&mut bytes, &mut output)?;
        }
        bundle.wait()?;
        output.flush()
    }

    fn head(answer: &Answer, output: &mut impl Write) -> std::io::Result<()> {
        output.write_all(answer.head().as_bytes())?;
        output.write_all(b"\n")
    }

    /// 200, or 204 when the repository is empty.
    fn fetch(&self, dir: &Path) -> Result<u16, String> {
        self.run(dir, &["init", "--quiet", "--bare"])?;
        let url = self.source.clone_url();
        let everything = [
            "fetch",
            "--quiet",
            "--no-write-fetch-head",
            &url,
            "+refs/heads/*:refs/heads/*",
            "+refs/tags/*:refs/tags/*",
            "+refs/pull/*/head:refs/pull/*/head",
            "+refs/merge-requests/*/head:refs/merge-requests/*/head",
        ];
        self.run(dir, &everything)?;
        let refs = self.run(dir, &["for-each-ref", "--count=1"])?;
        Ok(if refs.is_empty() { 204 } else { 200 })
    }

    fn run(&self, dir: &Path, args: &[&str]) -> Result<String, String> {
        let out = self.command(dir).args(args).output();
        let out = out.map_err(|error| format!("could not run git: {error}"))?;
        if out.status.success() {
            return Ok(String::from_utf8_lossy(&out.stdout).into_owned());
        }
        let words = String::from_utf8_lossy(&out.stderr);
        let last = words.lines().last().unwrap_or("").trim();
        Err(format!(
            "git: {}",
            last.chars().take(200).collect::<String>()
        ))
    }

    /// git in `dir`. The token goes in the environment, which only this
    /// user can read, and to the source's host alone; git speaks nothing
    /// but https, whatever that host redirects to.
    fn command(&self, dir: &Path) -> Command {
        let mut command = Command::new(self.git);
        command
            .arg("--git-dir")
            .arg(dir)
            .stdin(Stdio::null())
            .env("HOME", dir)
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_ALLOW_PROTOCOL", "https")
            .env("GIT_TERMINAL_PROMPT", "0");
        // Little memory at once: the box may have only 4 GiB.
        let mut settings = vec![("pack.threads".to_owned(), "1".to_owned())];
        settings.push(("pack.windowMemory".into(), "64m".into()));
        if let Some(token) = self.token {
            let pair = Token::pair(self.source, token);
            let pair = base64::engine::general_purpose::STANDARD.encode(pair);
            let header = format!("Authorization: Basic {pair}");
            let scope = format!("http.https://{}/", self.source.host());
            settings.push((format!("{scope}.extraHeader"), header));
            // git would take the header along to another host.
            if self.source.site() != Site::Github {
                settings.push((format!("{scope}.followRedirects"), "false".into()));
            }
        }
        command.env("GIT_CONFIG_COUNT", settings.len().to_string());
        for (at, (key, value)) in settings.into_iter().enumerate() {
            command.env(format!("GIT_CONFIG_KEY_{at}"), key);
            command.env(format!("GIT_CONFIG_VALUE_{at}"), value);
        }
        command
    }
}
