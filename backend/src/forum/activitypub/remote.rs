use super::*;

/// What another server's documents say, read safely.
pub struct Remote;

impl Remote {
    /// The public key and the actor behind a signature's key id.
    pub fn key_of(net: &dyn Net, key_id: &str) -> Result<(String, Value)> {
        let doc = net.fetch(key_id)?;
        // A key id is either the actor with its key inside, or the key with
        // its owner named.
        let (pem, owner) = if let Some(key) = doc.get("publicKey") {
            (
                key["publicKeyPem"].as_str(),
                doc["id"].as_str().map(str::to_string),
            )
        } else {
            (
                doc["publicKeyPem"].as_str(),
                doc["owner"].as_str().map(str::to_string),
            )
        };
        let pem = pem
            .ok_or_else(|| Error::Invalid("no key at the key id".into()))?
            .to_string();
        let owner = owner.ok_or_else(|| Error::Invalid("the key has no owner".into()))?;
        let actor = if doc.get("publicKey").is_some() {
            doc
        } else {
            net.fetch(&owner)?
        };
        if actor["id"].as_str() != Some(owner.as_str()) {
            return Err(Error::Invalid("the key's owner is someone else".into()));
        }
        if actor["publicKey"]["publicKeyPem"].as_str() != Some(pem.as_str()) {
            return Err(Error::Invalid("the actor does not list this key".into()));
        }
        Ok((pem, actor))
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
            .and_then(|id| url::Url::parse(id).ok())
            .and_then(|u| u.host_str().map(str::to_string))
            .unwrap_or_default();
        let name = actor["preferredUsername"].as_str().unwrap_or("someone");
        let name: String = name
            .chars()
            .filter(|c| c.is_alphanumeric() || matches!(c, '_' | '-' | '.'))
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
