//! The two lists the sidebar's pin picker offers, each one searchable so
//! the page can look things up by name. The pins themselves, and what makes
//! one, are the pins plugin's (`plugins/pins/`); what the picker offers is
//! still lososd's, because it speaks to LosOS Cloud and LosOS Repos in ways
//! only lososd may.
//!
//! - a folder of LosOS Cloud, or the files whose name matches, from
//!   anywhere in it;
//! - the owner's repositories on LosOS Repos.
//!
//! - **LosOS Repos** is asked as the bot administrator lososd already talks
//!   to it as (`crate::config_repo`), for the owner's repositories,
//!   private ones included.
//! - **LosOS Cloud** is asked over `WebDAV` on its socket, naming the owner
//!   in the sign-in header the way nginx does for a signed-in person
//!   (`modules/cloud.nix`): root can open the socket, and nothing else but
//!   nginx can.
//!
//! The request bytes and the reading of the answers are `documents-core`'s,
//! without std. The socket is [`crate::losos::Losos::cloud_request`].

use crate::losos::Losos;
use serde_json::{json, Value};

pub use losos_documents_core::pins::{
    Asked, CardAnswer, Client, CloudAnswer, CloudRequest, CloudWrite, DavPath, Entry, Invalid,
    PinLimit, RepoRows,
};

/// `GET /api/repos/repos[?q=...]`: every repository, or those whose name or
/// description holds the text.
pub(crate) fn cmd_git_repos<L: Losos>(l: &mut L, query: Option<&str>) -> anyhow::Result<Value> {
    use crate::config_repo::{classify, Answer, GitOp, NotUp};
    let query = Asked::query(query)?;
    let unavailable =
        |reason: &str| Ok(json!({ "available": false, "reason": reason, "repos": [] }));
    let Some(repo) = l.config_repo() else {
        return unavailable("noGit");
    };
    if !repo.via_server() {
        return unavailable("noGit");
    }
    let op = GitOp::ListRepos {
        login: crate::setup::DEFAULT_ADMIN_USER.to_string(),
    };
    let (status, body) = match l.git_request(&op) {
        Ok(answer) => answer,
        Err(e) if e.downcast_ref::<NotUp>().is_some() => return unavailable("notUp"),
        Err(e) => return Err(e),
    };
    match classify(status, &body) {
        Answer::Ok(doc) => {
            let repos = RepoRows::read(&doc, query.as_deref());
            Ok(json!({ "available": true, "repos": repos }))
        }
        // No account yet: the reconciler makes it within a minute of LosOS
        // Git coming up, so this is "not yet", not "none".
        Answer::Missing => unavailable("notUp"),
        other => anyhow::bail!("LosOS Repos refused the repository list: {other:?}"),
    }
}

/// `GET /api/cloud/files?path=/...`: one folder. With `q=...` instead, the
/// files and folders anywhere whose name holds the text (`path` is then
/// `/`, where the results are relative to).
pub(crate) fn cmd_cloud_files<L: Losos>(
    l: &mut L,
    path: &str,
    query: Option<&str>,
) -> anyhow::Result<Value> {
    let query = Asked::query(query)?;
    let path = if query.is_some() { "/" } else { path };
    Asked::path(path)?;
    let unavailable = |reason: &str| {
        Ok(json!({
            "available": false,
            "reason": reason,
            "path": path,
            "query": query,
            "entries": [],
        }))
    };
    let user = crate::setup::DEFAULT_ADMIN_USER;
    let request = match &query {
        Some(q) => CloudRequest::Search { user, query: q },
        None => CloudRequest::List { user, path },
    };
    let (status, body) = match l.cloud_request(&request) {
        Ok(answer) => answer,
        Err(e) => {
            tracing::info!(error = ?e, "LosOS Cloud could not be asked for a folder");
            return unavailable("notUp");
        }
    };
    match status {
        207 => {
            let text = String::from_utf8_lossy(&body);
            let mut entries = Entry::read(&text, user, path);
            let more = entries.len() > PinLimit::Entries.size();
            entries.truncate(PinLimit::Entries.size());
            Ok(json!({
                "available": true,
                "path": path,
                "query": query,
                "entries": entries,
                "more": more,
            }))
        }
        404 => Err(Invalid("That folder is not in LosOS Cloud any more.".to_string()).into()),
        _ => unavailable("notUp"),
    }
}

#[cfg(test)]
mod tests;
