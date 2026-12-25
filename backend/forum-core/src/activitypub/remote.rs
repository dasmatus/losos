use crate::error::{Error, Result};
use alloc::{
    format,
    string::{String, ToString},
};
use serde_json::Value;
use url::{Origin, Url};

/// What another server's documents say, read safely.
pub struct Remote;

impl Remote {
    /// The public key and the actor behind a signature's key id. The key
    /// must name itself and an owner on its own server, and the owner, read
    /// from its own address, must list that very key. `fetch` gets a document.
    /// # Errors
    /// When a document cannot be had, or does not say all of that.
    pub fn key_of(fetch: impl Fn(&str) -> Result<Value>, key_id: &str) -> Result<(String, Value)> {
        let doc = fetch(key_id)?;
        // The key is the document itself or sits inside an actor document.
        let key = doc.get("publicKey").unwrap_or(&doc);
        if key["id"].as_str() != Some(key_id) {
            return Err(Error::Invalid("the key document names another key".into()));
        }
        let owner = key["owner"]
            .as_str()
            .ok_or_else(|| Error::Invalid("the key has no owner".into()))?;
        let pem = key["publicKeyPem"]
            .as_str()
            .ok_or_else(|| Error::Invalid("no key at the key id".into()))?
            .to_string();
        if Remote::origin_of(owner)? != Remote::origin_of(key_id)? {
            return Err(Error::Invalid(
                "the key and its owner are on different servers".into(),
            ));
        }
        // The actor as its own address serves it, never as the key says.
        let actor = fetch(owner)?;
        if actor["id"].as_str() != Some(owner) {
            return Err(Error::Invalid("the key's owner is someone else".into()));
        }
        let listed = &actor["publicKey"];
        if listed["id"].as_str() != Some(key_id) || listed["publicKeyPem"].as_str() != Some(&pem) {
            return Err(Error::Invalid("the actor does not list this key".into()));
        }
        Ok((pem, actor))
    }

    /// The scheme, host and port of an address.
    fn origin_of(address: &str) -> Result<Origin> {
        Url::parse(address)
            .map(|url| url.origin())
            .map_err(|_| Error::Invalid("not an address".into()))
    }

    /// An actor document's own address, empty when it has none.
    #[must_use]
    pub fn id_of(actor: &Value) -> &str {
        actor["id"].as_str().unwrap_or_default()
    }

    /// The inbox to deliver to for an actor document: its shared inbox when it
    /// has one.
    #[must_use]
    pub fn inbox_of(actor: &Value) -> Option<String> {
        actor["endpoints"]["sharedInbox"]
            .as_str()
            .or_else(|| actor["inbox"].as_str())
            .map(str::to_string)
    }

    /// A fediverse handle for an actor document: `@name@host`.
    #[must_use]
    pub fn handle_of(actor: &Value) -> String {
        let host = actor["id"]
            .as_str()
            .and_then(|id| Url::parse(id).ok())
            .and_then(|url| url.host_str().map(str::to_string))
            .unwrap_or_default();
        let name = actor["preferredUsername"].as_str().unwrap_or("someone");
        let name: String = name
            .chars()
            .filter(|letter| letter.is_alphanumeric() || matches!(letter, '_' | '-' | '.'))
            .take(64)
            .collect();
        format!("@{name}@{host}")
    }

    /// The words of a reply from another server, as Markdown the Forum keeps:
    /// its HTML with the tags taken out (the Forum renders and sanitizes what
    /// it keeps itself), and `[link](url)` for its links.
    #[must_use]
    pub fn text_of(html: &str) -> String {
        let mut out = String::new();
        let mut rest = html;
        while let Some(open) = rest.find('<') {
            out.push_str(&rest[..open]);
            let Some(close) = rest[open..].find('>') else {
                rest = "";
                break;
            };
            let tag = &rest[open + 1..open + close].to_ascii_lowercase();
            if tag.starts_with("br") || tag.starts_with("/p") {
                out.push('\n');
                if tag.starts_with("/p") {
                    out.push('\n');
                }
            }
            rest = &rest[open + close + 1..];
        }
        out.push_str(rest);
        let out = out
            .replace("&lt;", "<")
            .replace("&gt;", ">")
            .replace("&quot;", "\"")
            .replace("&#39;", "'")
            .replace("&amp;", "&");
        // The Forum reads Markdown: a remote `<` must stay a character.
        out.replace('<', "&lt;").trim().to_string()
    }
}
