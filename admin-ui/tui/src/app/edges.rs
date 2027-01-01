//! The edge in place of its boxes: which edge here serves the boxes the app
//! knows, and which of them an account is on (`losos.edgeGateway.signIn`).

use std::time::Duration;

use serde::{Deserialize, Serialize};

use super::Client;
use crate::discover::{Browse, Edge, Found};
use crate::envelope::unreachable;
use crate::http::{Http, Trust};
use crate::problem::Result;
use crate::vault::HostRecord;

/// An edge with a sign-in address, and the boxes it answers for.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, losos_fields::Fields)]
#[fields(get)]
pub struct EdgeBoxes {
    name: String,
    url: String,
    /// Of the boxes asked about, by name; never one the app had not met.
    boxes: Vec<String>,
}

#[derive(Deserialize, Serialize)]
struct Names {
    names: Vec<String>,
}

#[derive(Deserialize)]
struct Sent {
    name: String,
}

impl Client {
    /// The edges on this network that take people to one of the boxes found
    /// here or saved, `saved` being those the app keeps itself. The one with
    /// the most boxes first.
    /// # Errors
    /// When the keychain cannot be read.
    pub fn edges(&self, window_ms: u64, saved: &[String]) -> Result<Vec<EdgeBoxes>> {
        let window = Duration::from_millis(window_ms.clamp(500, 5_000));
        let (edges, found) = std::thread::scope(|scope| {
            let edges = scope.spawn(|| Browse::edges(window));
            let found = Browse::browse(window);
            (edges.join().unwrap_or_default(), found)
        });
        self.serving(&edges, &found, saved)
    }

    /// The box `edge` takes `name` to, by its name; `None` when it has none
    /// now. The caller opens it only if it knew that box before, and checks
    /// its certificate as ever.
    /// # Errors
    /// When the edge does not answer.
    pub fn sent_by(&self, edge: &str, name: &str) -> Result<Option<String>> {
        let body = serde_json::json!({ "name": name }).to_string();
        let sent: Option<Sent> = Self::ask(edge, "/sign-in/find", &body)?;
        Ok(sent.map(|sent| sent.name))
    }

    fn serving(&self, edges: &[Edge], found: &[Found], saved: &[String]) -> Result<Vec<EdgeBoxes>> {
        let kept = self.vault().list_hosts()?;
        let urls = kept.into_iter().map(HostRecord::into_url);
        let urls = urls
            .chain(found.iter().map(|one| one.url().clone()))
            .chain(saved.iter().cloned());
        let mut names: Vec<String> = urls.filter_map(|url| Self::label(&url)).collect();
        names.sort();
        names.dedup();
        let mut serving: Vec<EdgeBoxes> = std::thread::scope(|scope| {
            let asked: Vec<_> = edges
                .iter()
                .map(|edge| scope.spawn(|| Self::served(edge, &names)))
                .collect();
            asked
                .into_iter()
                .filter_map(|edge| edge.join().ok().flatten())
                .collect()
        });
        serving.sort_by_key(|edge| std::cmp::Reverse(edge.boxes.len()));
        Ok(serving)
    }

    /// `edge` with its boxes among `names`; `None` when it has none of them
    /// or no sign-in address.
    fn served(edge: &Edge, names: &[String]) -> Option<EdgeBoxes> {
        if names.is_empty() {
            return None;
        }
        let body = serde_json::json!({ "names": names }).to_string();
        let answer: Names = Self::ask(edge.url(), "/sign-in/boxes", &body).ok()??;
        let boxes: Vec<String> = names
            .iter()
            .filter(|name| answer.names.contains(name))
            .cloned()
            .collect();
        (!boxes.is_empty()).then(|| EdgeBoxes {
            name: edge.name().clone(),
            url: edge.url().clone(),
            boxes,
        })
    }

    /// The edge's answer, or `None` for a refusal.
    fn ask<T: serde::de::DeserializeOwned>(
        edge: &str,
        path: &str,
        body: &str,
    ) -> Result<Option<T>> {
        let json = "application/json";
        let answer = Http::new(Trust::FirstUse)
            .post(&format!("{edge}{path}"), json, json, body)
            .map_err(|error| unreachable(edge, error))?;
        Ok((answer.status() == 200)
            .then(|| serde_json::from_str(answer.body()).ok())
            .flatten())
    }

    /// `mattbox` for `https://mattbox.local`, which is all an edge is told.
    fn label(url: &str) -> Option<String> {
        let label = url.strip_prefix("https://")?.strip_suffix(".local")?;
        (!label.contains(['.', '/', ':'])).then(|| label.to_string())
    }
}

#[cfg(test)]
mod tests;
