//! Reading a subscribed calendar's feed (`webcal://`, `https://`).
//!
//! LosOS Cloud has no network on a box (`PrivateNetwork=` in
//! `modules/cloud.nix`), so it never dials a feed itself. A fetcher does:
//! `losos-cloud webcal-fetch`, one process per feed read, started by a
//! socket systemd holds (`losos-webcal.socket`, `Accept=yes`). The fetcher
//! runs under its own sandbox with the network but no files, and systemd's
//! address filter keeps it off loopback, link-local and the private ranges
//! (RFC 1918, carrier-grade NAT, IPv6 unique local), so a feed address
//! cannot reach the box's own services, or anything else on its network,
//! whatever its name resolves to. It reads one request line from the socket and answers with one header line
//! and the body ([`Request`], [`Answer`]); [`fetch`] is the cloud's side.
//!
//! The fetch itself is curl ([`curl`]): http and https only, redirects
//! too, within [`Limit`]. The rules are in `losos_cloud_core::webcal`.

use losos_cloud_core::webcal::{Curl, Feed, Limit};
use std::io::{BufRead, Read, Write};
use std::path::Path;

pub use losos_cloud_core::webcal::{Answer, Request};

/// A feed address as it is kept, or why it is not.
pub(crate) fn normalize(raw: &str) -> Result<String, String> {
    Feed::normalize(raw)
}

/// Read a feed with curl. `curl` is its path (tests point it elsewhere).
pub(crate) fn curl(curl: &str, req: &Request) -> Answer {
    let url = match normalize(req.url()) {
        Ok(u) => u,
        Err(e) => return Answer::failed(e),
    };
    let mut last = Answer::default();
    for address in Feed::attempts(&url) {
        let out = match std::process::Command::new(curl)
            .args(Curl::arguments(req, &address))
            .stdin(std::process::Stdio::null())
            .output()
        {
            Ok(o) => o,
            Err(e) => return Answer::failed(format!("could not run curl: {e}")),
        };
        let code = out.status.code().unwrap_or(-1);
        last = Curl::answer(code, &out.stdout, &String::from_utf8_lossy(&out.stderr));
        if !Curl::may_try_next(code) {
            break;
        }
    }
    last
}

/// The fetcher's side: one request line in, an answer out, then exit.
/// # Errors
/// When the work it names fails; the error says why.
pub fn serve_one(curl_path: &str, input: impl Read, mut output: impl Write) -> std::io::Result<()> {
    let mut line = String::new();
    std::io::BufReader::new(input.take(Request::longest_line() as u64)).read_line(&mut line)?;
    let answer = Request::read(&line).map_or_else(
        || Answer::failed("the request was not understood".into()),
        |req| curl(curl_path, &req),
    );
    output.write_all(answer.head().as_bytes())?;
    output.write_all(b"\n")?;
    output.write_all(answer.body())?;
    output.flush()
}

/// The cloud's side: ask the fetcher at `socket`, or, with none (a
/// developer's machine), run curl here.
pub(crate) fn fetch(socket: Option<&Path>, req: &Request) -> Answer {
    let Some(socket) = socket else {
        return curl("curl", req);
    };
    let attempt = || -> std::io::Result<Answer> {
        let mut s = std::os::unix::net::UnixStream::connect(socket)?;
        let patience = Limit::Seconds.value() as u64 * 2 + 10;
        s.set_read_timeout(Some(std::time::Duration::from_secs(patience)))?;
        s.write_all(req.line().as_bytes())?;
        let mut raw = Vec::new();
        s.take(Answer::longest() as u64).read_to_end(&mut raw)?;
        Answer::read(&raw).ok_or_else(|| {
            std::io::Error::new(std::io::ErrorKind::InvalidData, "a reply that is not JSON")
        })
    };
    attempt().unwrap_or_else(|e| {
        Answer::failed(format!("the box's calendar reader did not answer: {e}"))
    })
}

#[cfg(test)]
mod tests;
