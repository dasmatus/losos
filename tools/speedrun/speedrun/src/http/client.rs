//! The client half: push, pull and clone against a speedrun server.

use std::collections::BTreeSet;
use std::fs;
use std::io::{BufWriter, Write};
use std::path::Path;

use speedrun_core::hash::ObjectId;
use speedrun_core::store::Store;
use speedrun_core::sync::{is_ancestor, plan_transfer, reachable_multi};
use tracing::info;

use crate::error::{Fail, Result};
use crate::repo::{ensure_snapshot, init_common, merge_into, write_ref, FsStore, MergeKind, Repo};

use super::pack::Carried;
use super::remote::{Method, Remote};
use super::scratch::Scratch;

impl Remote {
    pub(super) fn push(mut self, repo: &Repo, store: &mut FsStore, jobs: usize) -> Result<()> {
        let snap = ensure_snapshot(repo, store, jobs)?;
        let Some(head) = snap.head else {
            let why = "the current workspace has no snapshot yet (its worktree is empty)";
            return Err(Fail::new("speedrun::nothing-to-push", why));
        };
        let heads = self.heads()?;
        let ws = &repo.workspace;
        let old = heads.0.get(ws).copied();
        if old == Some(head) {
            out!("{ws} is up to date at {}", self.url);
            return Ok(());
        }
        if let Some(o) = old {
            if !(store.has(&o)? && is_ancestor(store, o, head)?) {
                return Err(Fail::new(
                    "speedrun::non-fast-forward",
                    format!("remote workspace '{ws}' has diverged from your snapshot"),
                )
                .help("run `speedrun sync pull <remote>` to merge first, then push again"));
            }
        }
        // What the server's heads reach and is here too is never sent.
        let mut known = Vec::new();
        for id in heads.0.values() {
            if store.has(id)? {
                known.push(*id);
            }
        }
        let have = if known.is_empty() {
            BTreeSet::new()
        } else {
            reachable_multi(store, &known)?
        };
        let plan = plan_transfer(store, head, &have)?;
        let body = Scratch::new("push");
        let bytes = {
            let mut w = BufWriter::with_capacity(1 << 16, fs::File::create(body.path())?);
            let old = old.map_or_else(|| "-".into(), |o| o.to_hex());
            writeln!(w, "update {ws} {old} {}\n", head.to_hex())?;
            let n = super::pack::Pack::write(store, &plan, &mut w)?;
            w.flush()?;
            n
        };
        let out = Scratch::new("answer");
        self.call(Method::Post, "receive", Some(body.path()), out.path())?;
        Self::check_answer(&out.text(), ws, &self.url)?;
        info!(workspace = %ws, objects = plan.len(), bytes, "push");
        out!(
            "pushed {ws} {} object(s), {bytes} byte(s) to {}",
            plan.len(),
            self.url
        );
        Ok(())
    }

    /// The server's "ok"/"ng" lines: an error unless `ws` is ok.
    fn check_answer(answer: &str, ws: &str, url: &str) -> Result<()> {
        let refused = |why: String| Fail::new("speedrun::push-refused", why);
        let ng = answer
            .lines()
            .filter_map(|l| l.strip_prefix("ng ")?.split_once(' '));
        if let Some((_, reason)) = ng.into_iter().next() {
            return Err(refused(reason.to_string()));
        }
        if !answer.lines().any(|l| l.strip_prefix("ok ") == Some(ws)) {
            let said: String = answer.trim().chars().take(400).collect();
            return Err(refused(format!("{url} did not take the push")).help(said));
        }
        Ok(())
    }

    pub(super) fn pull(mut self, repo: &Repo, store: &mut FsStore, jobs: usize) -> Result<()> {
        let snap = ensure_snapshot(repo, store, jobs)?;
        let heads = self.heads()?;
        let ws = &repo.workspace;
        let Some(remote_head) = heads.0.get(ws).copied() else {
            let why = format!("remote has no workspace '{ws}'");
            return Err(Fail::new("speedrun::no-remote-workspace", why));
        };
        if !store.has(&remote_head)? {
            let names = repo.workspace_names()?;
            let haves: Vec<ObjectId> = names
                .iter()
                .filter_map(|n| repo.workspace_head(n).ok().flatten())
                .collect();
            let got = self.fetch(store, &[remote_head], &haves)?;
            info!(workspace = %ws, objects = got.objects, bytes = got.bytes, "fetch");
            out!("fetched {} object(s), {} byte(s)", got.objects, got.bytes);
        }
        match merge_into(repo, store, &snap, remote_head, "the remote", jobs)? {
            MergeKind::AlreadyUpToDate => out!("already up to date"),
            MergeKind::FastForward => out!("fast-forward to {}", remote_head.short()),
            MergeKind::Merged(id) => out!("merged as {}", id.short()),
        }
        Ok(())
    }

    pub(super) fn clone_into(mut self, dst: &Path, jobs: usize) -> Result<()> {
        if fs::read_dir(dst).is_ok_and(|mut d| d.next().is_some()) {
            let why = format!("destination {} is not empty", dst.display());
            return Err(Fail::new("speedrun::destination-exists", why));
        }
        let heads = self.heads()?;
        fs::create_dir_all(dst)?;
        let common = dst.join(".speedrun");
        init_common(&common)?;
        let mut local = FsStore::new_known_empty(&common);
        let wants: Vec<ObjectId> = heads.0.values().copied().collect();
        let got = if wants.is_empty() {
            Carried::default()
        } else {
            self.fetch(&mut local, &wants, &[])?
        };
        let heads: Vec<(String, ObjectId)> = heads.0.into_iter().collect();
        for (name, head) in &heads {
            write_ref(&common.join("refs/workspaces").join(name), *head)?;
        }
        crate::sync::FreshClone { dst, jobs }.check_out(&mut FsStore::new(&common), &heads)?;
        info!(objects = got.objects, bytes = got.bytes, "clone");
        let (count, bytes, n) = (got.objects, got.bytes, heads.len());
        out!(
            "cloned {count} object(s), {bytes} byte(s), {n} workspace(s) into {}",
            dst.display()
        );
        Ok(())
    }
}
