//! HTTP response writing and request-head reading.

use std::{
    fs::File,
    io::{Read as _, Write as _},
    net::TcpStream,
};

use crate::cache::Cache;

/// Streams one stored NAR, or answers the miss.
pub(super) fn serve_nar(
    stream: &mut TcpStream,
    cache: &Cache,
    hash: &str,
    nar_name: &str,
    head_only: bool,
) -> u16 {
    if !cache.fetch_artifact(hash) {
        return respond_bytes(
            stream,
            head_only,
            404,
            "text/plain; charset=utf-8",
            b"cache miss\n",
            cache,
        );
    }
    let path = cache.nar_file(hash, nar_name);
    let Ok(mut file) = File::open(&path) else {
        return respond_bytes(
            stream,
            head_only,
            404,
            "text/plain; charset=utf-8",
            b"not found\n",
            cache,
        );
    };
    let size = file.metadata().map_or_default(|metadata| metadata.len());
    write_head(stream, 200, "application/octet-stream", size, cache);
    if !head_only {
        let mut buffer = vec![0u8; 256 * 1024];
        loop {
            match file.read(&mut buffer) {
                Ok(0) | Err(_) => break,
                Ok(count) => {
                    if stream.write_all(&buffer[..count]).is_err() {
                        break;
                    }
                }
            }
        }
    }
    200
}

/// Redirects to `location`. Returns 302.
pub(super) fn respond_redirect(
    stream: &mut TcpStream,
    _head_only: bool,
    location: &str,
    cache: &Cache,
) -> u16 {
    let head = format!(
        "HTTP/1.0 302 Found\r\nServer: {}\r\nLocation: {location}\r\nContent-Length: 0\r\n\r\n",
        cache.config().server_version()
    );
    let _written = stream.write_all(head.as_bytes());
    302
}

/// Writes a complete small response. Returns its status.
pub(super) fn respond_bytes(
    stream: &mut TcpStream,
    head_only: bool,
    status: u16,
    content_type: &str,
    body: &[u8],
    cache: &Cache,
) -> u16 {
    write_head(
        stream,
        status,
        content_type,
        u64::try_from(body.len()).unwrap_or_default(),
        cache,
    );
    if !head_only {
        let _written = stream.write_all(body);
    }
    status
}

/// Writes status line and headers. A departed client ends quietly.
fn write_head(stream: &mut TcpStream, status: u16, content_type: &str, size: u64, cache: &Cache) {
    let reason = match status {
        200 => "OK",
        _ => "Not Found",
    };
    let head = format!(
        "HTTP/1.0 {status} {reason}\r\nServer: {}\r\nContent-Type: {content_type}\r\nContent-Length: {size}\r\n\r\n",
        cache.config().server_version()
    );
    let _written = stream.write_all(head.as_bytes());
}

/// The request head, up to its blank line or a sane bound.
pub(super) fn read_head(stream: &mut TcpStream) -> Option<String> {
    let mut buffer: Vec<u8> = Vec::new();
    let mut chunk = [0u8; 1024];
    loop {
        match stream.read(&mut chunk) {
            Ok(0) => break,
            Ok(count) => {
                buffer.extend_from_slice(&chunk[..count]);
                if buffer.windows(4).any(|window| window == b"\r\n\r\n")
                    || buffer.len() >= 16 * 1024
                {
                    break;
                }
            }
            Err(_) => return None,
        }
    }
    if buffer.is_empty() {
        return None;
    }
    Some(String::from_utf8_lossy(&buffer).into_owned())
}
