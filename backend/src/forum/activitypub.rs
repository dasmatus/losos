//! The blogs on the fediverse: every person with a blog is an ActivityPub
//! actor (`/blog/<name>`), found by WebFinger as `<name>@<public name>`,
//! with an outbox of their posts and an inbox that takes follows and
//! replies. A reply to a post lands in the Forum, in the post's topic under
//! Blog comments, so the conversation is one thread wherever it was
//! written.
//!
//! Requests both ways are signed the way Mastodon and the rest read
//! (draft-cavage HTTP Signatures, rsa-sha256 over `(request-target) host
//! date digest`). The other server's key is fetched from the address the
//! signature names, only over https, and only from a public address: the
//! box never lets a stranger make it call into its own LAN.
//!
//! The box speaks to other servers with curl, as lososd does for every
//! call it makes off the box; the address is pinned to the one checked with
//! `--resolve`, so a second DNS answer cannot move it.

use super::store::{Article, Error, Result};
use base64::Engine as _;
use rsa::pkcs1v15::{Signature, SigningKey, VerifyingKey};
use rsa::pkcs8::{
    DecodePrivateKey, DecodePublicKey, EncodePrivateKey, EncodePublicKey, LineEnding,
};
use rsa::sha2::{Digest, Sha256};
use rsa::signature::{SignatureEncoding, Signer, Verifier};
use rsa::{RsaPrivateKey, RsaPublicKey};
use serde_json::{json, Value};
use std::io::Write;
use std::net::{IpAddr, ToSocketAddrs};
use std::process::{Command, Stdio};
use std::time::Duration;

pub const ACTIVITY_JSON: &str = "application/activity+json";
pub const LD_JSON: &str = "application/ld+json; profile=\"https://www.w3.org/ns/activitystreams\"";
const PUBLIC: &str = "https://www.w3.org/ns/activitystreams#Public";
/// The largest document read from another server.
pub const MAX_DOCUMENT: usize = 256 * 1024;

/// Whether an `Accept` header asks for ActivityPub rather than a page.
#[must_use]
pub fn wants_activity(accept: &str) -> bool {
    accept.contains("application/activity+json") || accept.contains("application/ld+json")
}

/// A new key pair for a person, as PEM (public SPKI, private PKCS#8).
pub fn make_keys() -> Result<(String, String)> {
    let private = RsaPrivateKey::new(&mut rand::rngs::OsRng, 2048)
        .map_err(|e| Error::Store(format!("no key: {e}")))?;
    let public = RsaPublicKey::from(&private)
        .to_public_key_pem(LineEnding::LF)
        .map_err(|e| Error::Store(e.to_string()))?;
    let private = private
        .to_pkcs8_pem(LineEnding::LF)
        .map_err(|e| Error::Store(e.to_string()))?
        .to_string();
    Ok((public, private))
}

/// The addresses of one person's actor on `origin` (`https://name.example`).
pub struct Actor<'a> {
    pub origin: &'a str,
    pub name: &'a str,
}

impl Actor<'_> {
    #[must_use]
    pub fn id(&self) -> String {
        format!("{}/blog/{}", self.origin, self.name)
    }
    #[must_use]
    pub fn key_id(&self) -> String {
        format!("{}#main-key", self.id())
    }
    #[must_use]
    pub fn inbox(&self) -> String {
        format!("{}/inbox", self.id())
    }
    #[must_use]
    pub fn outbox(&self) -> String {
        format!("{}/outbox", self.id())
    }
    #[must_use]
    pub fn followers(&self) -> String {
        format!("{}/followers", self.id())
    }
    #[must_use]
    pub fn post(&self, slug: &str) -> String {
        format!("{}/{slug}", self.id())
    }

    /// The actor document.
    #[must_use]
    pub fn document(&self, display: &str, public_pem: &str) -> Value {
        json!({
            "@context": ["https://www.w3.org/ns/activitystreams", "https://w3id.org/security/v1"],
            "id": self.id(),
            "type": "Person",
            "preferredUsername": self.name,
            "name": display,
            "summary": "",
            "url": self.id(),
            "inbox": self.inbox(),
            "outbox": self.outbox(),
            "followers": self.followers(),
            "manuallyApprovesFollowers": false,
            "discoverable": true,
            "publicKey": {
                "id": self.key_id(),
                "owner": self.id(),
                "publicKeyPem": public_pem,
            },
        })
    }

    /// A blog post as an ActivityStreams Article.
    #[must_use]
    pub fn article(&self, a: &Article) -> Value {
        let mut object = json!({
            "id": self.post(&a.slug),
            "type": "Article",
            "attributedTo": self.id(),
            "name": a.title,
            "summary": a.summary,
            "content": a.html,
            "mediaType": "text/html",
            "url": self.post(&a.slug),
            "published": rfc3339(a.published),
            "to": [PUBLIC],
            "cc": [self.followers()],
        });
        if let Some(updated) = a.updated {
            object["updated"] = json!(rfc3339(updated));
        }
        object
    }

    /// `kind` (Create, Update) of a post, from this actor to the public.
    #[must_use]
    pub fn activity(&self, kind: &str, a: &Article) -> Value {
        let at = a.updated.unwrap_or(a.published);
        json!({
            "@context": "https://www.w3.org/ns/activitystreams",
            "id": format!("{}#{}-{}", self.post(&a.slug), kind.to_ascii_lowercase(), at),
            "type": kind,
            "actor": self.id(),
            "published": rfc3339(at),
            "to": [PUBLIC],
            "cc": [self.followers()],
            "object": self.article(a),
        })
    }

    /// A post taken down.
    #[must_use]
    pub fn delete(&self, slug: &str) -> Value {
        json!({
            "@context": "https://www.w3.org/ns/activitystreams",
            "id": format!("{}#delete-{}", self.post(slug), super::store::now()),
            "type": "Delete",
            "actor": self.id(),
            "to": [PUBLIC],
            "object": { "id": self.post(slug), "type": "Tombstone" },
        })
    }

    /// The answer to a Follow.
    #[must_use]
    pub fn accept(&self, follow: &Value) -> Value {
        json!({
            "@context": "https://www.w3.org/ns/activitystreams",
            "id": format!("{}#accept-{}", self.id(), super::store::now()),
            "type": "Accept",
            "actor": self.id(),
            "object": follow,
        })
    }

    /// The outbox: every post, newest first. A blog holds tens of posts,
    /// so one page is the whole collection.
    #[must_use]
    pub fn outbox_document(&self, articles: &[Article]) -> Value {
        let items: Vec<Value> = articles
            .iter()
            .map(|a| self.activity("Create", a))
            .collect();
        json!({
            "@context": "https://www.w3.org/ns/activitystreams",
            "id": self.outbox(),
            "type": "OrderedCollection",
            "totalItems": items.len(),
            "orderedItems": items,
        })
    }

    /// How many follow this blog; the list itself is theirs, not public.
    #[must_use]
    pub fn followers_document(&self, count: usize) -> Value {
        json!({
            "@context": "https://www.w3.org/ns/activitystreams",
            "id": self.followers(),
            "type": "OrderedCollection",
            "totalItems": count,
        })
    }
}

/// `GET /.well-known/webfinger?resource=acct:<name>@<host>`: the name in it
/// when it is one on `host`.
#[must_use]
pub fn webfinger_name<'a>(resource: &'a str, host: &str) -> Option<&'a str> {
    let acct = resource.strip_prefix("acct:")?;
    let (name, at) = acct.rsplit_once('@')?;
    (at.eq_ignore_ascii_case(host) && !name.is_empty()).then_some(name)
}

#[must_use]
pub fn webfinger(origin: &str, host: &str, name: &str) -> Value {
    let actor = Actor { origin, name };
    json!({
        "subject": format!("acct:{name}@{host}"),
        "aliases": [actor.id()],
        "links": [
            { "rel": "self", "type": ACTIVITY_JSON, "href": actor.id() },
            { "rel": "http://webfinger.net/rel/profile-page", "type": "text/html", "href": actor.id() },
        ],
    })
}

/// Seconds since 1970 as an RFC 3339 time in UTC.
#[must_use]
pub fn rfc3339(secs: i64) -> String {
    chrono::DateTime::from_timestamp(secs, 0)
        .unwrap_or_default()
        .format("%Y-%m-%dT%H:%M:%SZ")
        .to_string()
}

/// An HTTP date, as `Date:` carries it.
#[must_use]
pub fn http_date(secs: i64) -> String {
    chrono::DateTime::from_timestamp(secs, 0)
        .unwrap_or_default()
        .format("%a, %d %b %Y %H:%M:%S GMT")
        .to_string()
}

#[must_use]
pub fn digest(body: &[u8]) -> String {
    format!(
        "SHA-256={}",
        base64::engine::general_purpose::STANDARD.encode(Sha256::digest(body))
    )
}

/// The string a signature covers: one `name: value` line per header named,
/// `(request-target)` as `post /path`.
#[must_use]
pub fn signing_string(
    method: &str,
    path: &str,
    headers: &[(&str, String)],
    names: &[&str],
) -> String {
    names
        .iter()
        .map(|name| {
            if *name == "(request-target)" {
                format!("(request-target): {} {path}", method.to_ascii_lowercase())
            } else {
                let value = headers
                    .iter()
                    .find(|(k, _)| k.eq_ignore_ascii_case(name))
                    .map_or("", |(_, v)| v.as_str());
                format!("{name}: {value}")
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// The `Signature` header for a POST of `body` to `url`.
pub fn sign_post(
    private_pem: &str,
    key_id: &str,
    url: &str,
    body: &[u8],
    at: i64,
) -> Result<Vec<(String, String)>> {
    let parsed = url::Url::parse(url).map_err(|e| Error::Invalid(e.to_string()))?;
    let host = parsed.host_str().unwrap_or_default().to_string();
    let host = match parsed.port() {
        Some(p) => format!("{host}:{p}"),
        None => host,
    };
    let mut path = parsed.path().to_string();
    if let Some(q) = parsed.query() {
        path.push('?');
        path.push_str(q);
    }
    let headers = vec![
        ("host", host),
        ("date", http_date(at)),
        ("digest", digest(body)),
    ];
    let names = ["(request-target)", "host", "date", "digest"];
    let text = signing_string("post", &path, &headers, &names);
    let key =
        RsaPrivateKey::from_pkcs8_pem(private_pem).map_err(|e| Error::Store(e.to_string()))?;
    let signature = SigningKey::<Sha256>::new(key).sign(text.as_bytes());
    let signature = base64::engine::general_purpose::STANDARD.encode(signature.to_bytes());
    let mut out: Vec<(String, String)> = headers
        .into_iter()
        .map(|(k, v)| (k.to_string(), v))
        .collect();
    out.push((
        "signature".into(),
        format!(
            "keyId=\"{key_id}\",algorithm=\"rsa-sha256\",headers=\"{}\",signature=\"{signature}\"",
            names.join(" ")
        ),
    ));
    Ok(out)
}

/// A `Signature` header's parts.
#[derive(Debug, PartialEq, Eq)]
pub struct SignatureHeader {
    pub key_id: String,
    pub headers: Vec<String>,
    pub signature: Vec<u8>,
}

#[must_use]
pub fn parse_signature(header: &str) -> Option<SignatureHeader> {
    let mut key_id = None;
    let mut names = None;
    let mut signature = None;
    for part in header.split(',') {
        let (k, v) = part.trim().split_once('=')?;
        let v = v.trim().trim_matches('"');
        match k.trim() {
            "keyId" => key_id = Some(v.to_string()),
            "headers" => names = Some(v.split_whitespace().map(str::to_ascii_lowercase).collect()),
            "signature" => {
                signature = base64::engine::general_purpose::STANDARD.decode(v).ok();
            }
            _ => {}
        }
    }
    Some(SignatureHeader {
        key_id: key_id?,
        headers: names.unwrap_or_else(|| vec!["date".into()]),
        signature: signature?,
    })
}

/// Whether `sig` over the request is good under `public_pem`. The headers
/// it covers must include the target, the host, the date and the body's
/// digest, the date must be within an hour, and the digest must be the
/// body's.
pub fn verify(
    sig: &SignatureHeader,
    public_pem: &str,
    path: &str,
    headers: &[(&str, String)],
    body: &[u8],
    now: i64,
) -> Result<()> {
    for needed in ["(request-target)", "host", "date", "digest"] {
        if !sig.headers.iter().any(|h| h == needed) {
            return Err(Error::Invalid(format!(
                "the signature does not cover {needed}"
            )));
        }
    }
    let header = |name: &str| {
        headers
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(name))
            .map(|(_, v)| v.as_str())
    };
    if header("digest") != Some(digest(body).as_str()) {
        return Err(Error::Invalid("the digest is not the body's".into()));
    }
    let date = header("date")
        .and_then(|d| chrono::DateTime::parse_from_rfc2822(d).ok())
        .ok_or_else(|| Error::Invalid("no date".into()))?;
    if (date.timestamp() - now).abs() > 3600 {
        return Err(Error::Invalid("the date is too far from now".into()));
    }
    let names: Vec<&str> = sig.headers.iter().map(String::as_str).collect();
    let text = signing_string("post", path, headers, &names);
    let key = RsaPublicKey::from_public_key_pem(public_pem)
        .or_else(|_| <RsaPublicKey as rsa::pkcs1::DecodeRsaPublicKey>::from_pkcs1_pem(public_pem))
        .map_err(|e| Error::Invalid(format!("not a key: {e}")))?;
    let signature = Signature::try_from(sig.signature.as_slice())
        .map_err(|_| Error::Invalid("not a signature".into()))?;
    VerifyingKey::<Sha256>::new(key)
        .verify(text.as_bytes(), &signature)
        .map_err(|_| Error::Invalid("the signature does not match".into()))
}

// ── other servers ─────────────────────────────────────────────────────────

/// Whether an address is one the box may call on a stranger's word: not
/// loopback, the LAN, link-local, CGNAT, multicast or unspecified.
#[must_use]
pub fn public_ip(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => {
            let o = v4.octets();
            !(v4.is_loopback()
                || v4.is_private()
                || v4.is_link_local()
                || v4.is_broadcast()
                || v4.is_multicast()
                || v4.is_unspecified()
                || v4.is_documentation()
                || o[0] == 0
                || (o[0] == 100 && (64..128).contains(&o[1]))
                || (o[0] == 198 && (o[1] == 18 || o[1] == 19))
                || o[0] >= 240)
        }
        IpAddr::V6(v6) => {
            if let Some(v4) = v6.to_ipv4_mapped() {
                return public_ip(IpAddr::V4(v4));
            }
            let s = v6.segments();
            !(v6.is_loopback()
                || v6.is_unspecified()
                || v6.is_multicast()
                || (s[0] & 0xfe00) == 0xfc00
                || (s[0] & 0xffc0) == 0xfe80)
        }
    }
}

/// How the box reaches other servers. Tests replace it.
pub trait Net: Send + Sync {
    /// `GET url` asking for ActivityPub JSON.
    fn fetch(&self, url: &str) -> Result<Value>;
    /// `POST body` to `url` with `headers`; Ok when the server took it.
    fn post(&self, url: &str, headers: &[(String, String)], body: &[u8]) -> Result<()>;
}

/// curl, pinned to an address checked with [`public_ip`]. `allow_private`
/// is for the VM tests' own private network.
pub struct Curl {
    pub allow_private: bool,
    pub timeout: Duration,
}

impl Curl {
    fn target(&self, url: &str) -> Result<(String, Vec<String>)> {
        let parsed = url::Url::parse(url).map_err(|_| Error::Invalid("not an address".into()))?;
        if parsed.scheme() != "https" && !(self.allow_private && parsed.scheme() == "http") {
            return Err(Error::Invalid("only https addresses".into()));
        }
        let host = parsed
            .host_str()
            .ok_or_else(|| Error::Invalid("no host".into()))?
            .to_string();
        let port = parsed.port_or_known_default().unwrap_or(443);
        let ip = (host.trim_matches(['[', ']']), port)
            .to_socket_addrs()
            .map_err(|_| Error::Invalid(format!("{host} does not resolve")))?
            .map(|a| a.ip())
            .find(|ip| self.allow_private || public_ip(*ip))
            .ok_or_else(|| Error::Invalid(format!("{host} is not a public address")))?;
        let ip = match ip {
            IpAddr::V6(v6) => format!("[{v6}]"),
            IpAddr::V4(v4) => v4.to_string(),
        };
        let args = vec![
            "--silent".into(),
            "--show-error".into(),
            "--fail".into(),
            "--max-time".into(),
            self.timeout.as_secs().max(1).to_string(),
            "--max-filesize".into(),
            MAX_DOCUMENT.to_string(),
            "--proto".into(),
            if self.allow_private {
                "=https,http".into()
            } else {
                "=https".into()
            },
            "--max-redirs".into(),
            "0".into(),
            "--resolve".into(),
            format!("{host}:{port}:{ip}"),
        ];
        Ok((url.to_string(), args))
    }
}

impl Net for Curl {
    fn fetch(&self, url: &str) -> Result<Value> {
        let (url, mut args) = self.target(url)?;
        args.extend([
            "--header".into(),
            format!("Accept: {ACTIVITY_JSON}, {LD_JSON}"),
            "--header".into(),
            "User-Agent: LosOS".into(),
            "--".into(),
            url.clone(),
        ]);
        let out = Command::new("curl")
            .args(&args)
            .stdin(Stdio::null())
            .output()
            .map_err(|e| Error::Store(format!("curl: {e}")))?;
        if !out.status.success() {
            return Err(Error::Invalid(format!(
                "{url} did not answer: {}",
                String::from_utf8_lossy(&out.stderr).trim()
            )));
        }
        if out.stdout.len() > MAX_DOCUMENT {
            return Err(Error::Invalid(format!("{url} sent too much")));
        }
        serde_json::from_slice(&out.stdout)
            .map_err(|_| Error::Invalid(format!("{url} sent no JSON")))
    }

    fn post(&self, url: &str, headers: &[(String, String)], body: &[u8]) -> Result<()> {
        let (url, mut args) = self.target(url)?;
        for (k, v) in headers {
            if k.eq_ignore_ascii_case("host") {
                continue;
            }
            let v: String = v.chars().filter(|c| !c.is_control()).collect();
            args.extend(["--header".into(), format!("{k}: {v}")]);
        }
        args.extend([
            "--header".into(),
            format!("Content-Type: {ACTIVITY_JSON}"),
            "--header".into(),
            "User-Agent: LosOS".into(),
            "--output".into(),
            "/dev/null".into(),
            "--data-binary".into(),
            "@-".into(),
            "--".into(),
            url.clone(),
        ]);
        let mut child = Command::new("curl")
            .args(&args)
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|e| Error::Store(format!("curl: {e}")))?;
        if let Some(mut stdin) = child.stdin.take() {
            stdin
                .write_all(body)
                .map_err(|e| Error::Store(e.to_string()))?;
        }
        let out = child
            .wait_with_output()
            .map_err(|e| Error::Store(e.to_string()))?;
        if out.status.success() {
            Ok(())
        } else {
            Err(Error::Invalid(format!(
                "{url}: {}",
                String::from_utf8_lossy(&out.stderr).trim()
            )))
        }
    }
}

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

#[cfg(test)]
mod tests {
    use super::*;

    fn article() -> Article {
        Article {
            id: 1,
            author: "eva".into(),
            slug: "hello".into(),
            title: "Hello".into(),
            summary: "s".into(),
            body: "b".into(),
            html: "<p>b</p>".into(),
            published: 1_700_000_000,
            updated: None,
        }
    }

    #[test]
    fn actor_and_article_addresses() {
        let a = Actor {
            origin: "https://box.example",
            name: "eva",
        };
        let doc = a.document("Eva", "PEM");
        assert_eq!(doc["inbox"], "https://box.example/blog/eva/inbox");
        assert_eq!(
            doc["publicKey"]["id"],
            "https://box.example/blog/eva#main-key"
        );
        let create = a.activity("Create", &article());
        assert_eq!(create["object"]["id"], "https://box.example/blog/eva/hello");
        assert_eq!(create["object"]["published"], "2023-11-14T22:13:20Z");
        assert_eq!(a.outbox_document(&[article()])["totalItems"], 1);
    }

    #[test]
    fn webfinger_only_answers_for_this_host() {
        assert_eq!(
            webfinger_name("acct:eva@box.example", "box.example"),
            Some("eva")
        );
        assert_eq!(
            webfinger_name("acct:eva@other.example", "box.example"),
            None
        );
        assert_eq!(webfinger_name("eva@box.example", "box.example"), None);
        let w = webfinger("https://box.example", "box.example", "eva");
        assert_eq!(w["links"][0]["href"], "https://box.example/blog/eva");
    }

    #[test]
    fn a_signed_post_verifies_and_a_changed_one_does_not() {
        let (public, private) = make_keys().unwrap();
        let body = br#"{"type":"Follow"}"#;
        let now = 1_700_000_000;
        let signed = sign_post(
            &private,
            "https://a.example/u#k",
            "https://box.example/blog/eva/inbox",
            body,
            now,
        )
        .unwrap();
        let headers: Vec<(&str, String)> = signed
            .iter()
            .map(|(k, v)| (k.as_str(), v.clone()))
            .collect();
        let sig_header = &signed.iter().find(|(k, _)| k == "signature").unwrap().1;
        let sig = parse_signature(sig_header).unwrap();
        assert_eq!(sig.key_id, "https://a.example/u#k");
        verify(&sig, &public, "/blog/eva/inbox", &headers, body, now + 10).unwrap();
        assert!(verify(&sig, &public, "/blog/eva/inbox", &headers, b"{}", now).is_err());
        assert!(verify(&sig, &public, "/blog/jan/inbox", &headers, body, now).is_err());
        assert!(verify(&sig, &public, "/blog/eva/inbox", &headers, body, now + 7200).is_err());
    }

    #[test]
    fn strangers_cannot_point_the_box_at_its_lan() {
        for ip in [
            "127.0.0.1",
            "10.0.0.1",
            "192.168.1.1",
            "172.16.0.1",
            "169.254.1.1",
            "100.64.0.1",
            "::1",
            "fd00::1",
            "fe80::1",
            "::ffff:10.0.0.1",
            "0.0.0.0",
        ] {
            assert!(!public_ip(ip.parse().unwrap()), "{ip}");
        }
        for ip in ["1.1.1.1", "2a00:1450::1"] {
            assert!(public_ip(ip.parse().unwrap()), "{ip}");
        }
        let curl = Curl {
            allow_private: false,
            timeout: Duration::from_secs(1),
        };
        assert!(curl.target("http://example.com/").is_err());
        assert!(curl.target("https://127.0.0.1/").is_err());
    }

    #[test]
    fn remote_words_become_plain_text() {
        assert_eq!(
            text_of("<p>Hi <a href=\"x\">@eva</a></p><p>a &lt;b&gt; &amp; c<script>x</script></p>"),
            "Hi @eva\n\na &lt;b> & cx"
        );
        assert_eq!(
            handle_of(
                &json!({"id": "https://social.example/users/ana", "preferredUsername": "ana"})
            ),
            "@ana@social.example"
        );
    }
}
