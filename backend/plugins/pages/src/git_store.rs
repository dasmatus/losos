//! The pages in their Git repository.

use super::one_line;
use crate::model::{Author, Commit, Store, Write};
use alloc::string::{String, ToString};
use alloc::{format, vec::Vec};
use losos_plugin::{exec, fs, Config, Fs};

/// The repository and the admin UI's directory, from the manifest's config.
pub struct GitStore {
    repo: String,
    ui: String,
}

impl GitStore {
    pub(crate) fn from_config() -> Self {
        GitStore {
            repo: Config::get_or("repo", "/var/lib/losos/pages"),
            ui: Config::get_or("ui", ""),
        }
    }

    fn git(&self, args: &[&str]) -> anyhow::Result<exec::Output> {
        let out = exec::Command::new("git")
            .arg("-C")
            .arg(self.repo.clone())
            .args([
                "-c",
                "user.name=LosOS",
                "-c",
                "user.email=pages@losos.invalid",
                "-c",
                "commit.gpgsign=false",
                "-c",
                "init.defaultBranch=main",
            ])
            .args(args.iter().copied())
            .env("HOME", &self.repo)
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_TERMINAL_PROMPT", "0")
            .output()?;
        Ok(out)
    }

    fn git_ok(&self, args: &[&str]) -> anyhow::Result<exec::Output> {
        let out = self.git(args)?;
        if !out.success() {
            anyhow::bail!(
                "git {}: {}",
                args.first().unwrap_or(&""),
                out.stderr_last_line()
            );
        }
        Ok(out)
    }

    /// Whether anything was ever saved. The host refuses a path below a
    /// root that is not a directory yet, so the root is asked first.
    fn started(&self) -> anyhow::Result<bool> {
        Ok(Fs::exists(&self.repo)? && Fs::exists(&Fs::join(&self.repo, ".git"))?)
    }

    /// Makes the repository the first time anything is saved.
    fn ensure_repo(&self) -> anyhow::Result<()> {
        if self.started()? {
            return Ok(());
        }
        if !Fs::exists(&self.repo)? {
            Fs::create_dir(&self.repo, Some(0o700))?;
        }
        self.git_ok(&["init", "-q"])?;
        Fs::write(
            &Fs::join(&self.repo, "README.md"),
            crate::model::README.as_bytes(),
            fs::WriteOptions::secret(),
        )?;
        self.git_ok(&["add", "README.md"])?;
        self.git_ok(&["commit", "-q", "-m", "Start the pages' repository"])?;
        Ok(())
    }

    fn path(&self, file: &str) -> String {
        format!("{}/{file}", self.repo)
    }
}

impl Store for GitStore {
    fn registry(&mut self) -> anyhow::Result<String> {
        if self.ui.is_empty() {
            anyhow::bail!("no admin UI directory to read blocks.json from");
        }
        Ok(Fs::read_string(&format!("{}/pages/blocks.json", self.ui))?)
    }

    fn default_source(&mut self, id: &str) -> anyhow::Result<Option<String>> {
        if self.ui.is_empty() {
            return Ok(None);
        }
        Ok(Fs::read_string_optional(&format!(
            "{}/pages/{id}.mdx",
            self.ui
        ))?)
    }

    fn read(&mut self, file: &str) -> anyhow::Result<Option<String>> {
        if !Fs::exists(&self.repo)? {
            return Ok(None);
        }
        Ok(Fs::read_string_optional(&self.path(file))?)
    }

    fn commit(&mut self, writes: &[Write], author: &Author, message: &str) -> anyhow::Result<()> {
        self.ensure_repo()?;
        for (file, content) in writes {
            match content {
                Some(text) => Fs::write(
                    &self.path(file),
                    text.as_bytes(),
                    fs::WriteOptions::secret(),
                )?,
                None => Fs::remove_if_present(&self.path(file))?,
            }
        }
        self.git_ok(&["add", "-A", "--", "."])?;
        // Nothing staged (a save of the same text): no commit.
        if self.git(&["diff", "--cached", "--quiet"])?.success() {
            return Ok(());
        }
        let who = format!(
            "{} <{}@losos.invalid>",
            one_line(author.name()),
            one_line(author.login())
        );
        self.git_ok(&["commit", "-q", "--author", &who, "-m", message])?;
        Ok(())
    }

    fn history(&mut self, file: &str, max: usize) -> anyhow::Result<Vec<Commit>> {
        if !self.started()? {
            return Ok(Vec::new());
        }
        let n = format!("-n{max}");
        let out = self.git(&["log", &n, "--format=%H%x1f%cI%x1f%an%x1f%s", "--", file])?;
        if !out.success() {
            return Ok(Vec::new());
        }
        Ok(out
            .stdout_string()
            .lines()
            .filter_map(|line| {
                let mut f = line.split('\u{1f}');
                Some(
                    Commit::build()
                        .id(f.next()?.to_string())
                        .at(f.next()?.to_string())
                        .by(f.next()?.to_string())
                        .message(f.next()?.to_string())
                        .done(),
                )
            })
            .collect())
    }

    fn now(&mut self) -> u64 {
        losos_plugin::Clock::now()
    }
}
