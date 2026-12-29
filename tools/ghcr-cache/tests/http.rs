//! End to end: a stub OCI registry, the real client, the real HTTP server.

use std::{
    io::{Read as _, Write as _},
    net::{TcpListener, TcpStream},
    path::PathBuf,
    sync::Arc,
    thread,
};

use ghcr_cache_core::Config;
use losos_ghcr_cache::{Cache, HttpServer, Listener};

const HASH: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const NAR_NAME: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb.nar.zst";
const NARINFO: &[u8] = b"StorePath: /nix/store/aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa-test-1.0\nURL: nar/bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb.nar.zst\nCompression: zstd\nFileHash: sha256:0mh9945v25wyc74xwa52x70z89svv6fnrdw93bgxrksc2i9rqpmy\nFileSize: 16\nNarHash: sha256:14w0n5610s0x2cw84hp3bhzj7wwy1z8x815mk5d23kqiji5j3zc5\nNarSize: 16\nSig: losos-1:AAAA\n";
const NARINFO_DIGEST: &str = "bb2def6193c0497c05e47df829d7835c91bd04e87aa7e27e153bf3df571de321";
const NAR: &[u8] = b"fake-nar-bytes16";
const NAR_DIGEST: &str = "56cc5b2e4b76d0cfe485d481d940517bfd4ad800eb76d2541ee7b5e13e8b341c";
const EMPTY_DIGEST: &str = "44136fa355b3678a1146ad16f7e8649e94fb4fc21fe77e8310c060f61caaff8a";

fn temp_cache(label: &str) -> PathBuf {
    let directory = std::env::temp_dir().join(format!("ghcr-cache-{label}-{}", std::process::id()));
    let _removed = std::fs::remove_dir_all(&directory);
    std::fs::create_dir_all(&directory).expect("temp cache dir");
    directory
}

fn respond(stream: &mut TcpStream, status: u16, content_type: &str, extra: &str, body: &[u8]) {
    let reason = match status {
        200 => "OK",
        401 => "Unauthorized",
        _ => "Not Found",
    };
    let head = format!(
        "HTTP/1.1 {status} {reason}\r\nContent-Type: {content_type}\r\n{extra}Content-Length: {}\r\nConnection: close\r\n\r\n",
        body.len()
    );
    let _written = stream.write_all(head.as_bytes());
    let _written = stream.write_all(body);
}

fn handle_registry(mut stream: TcpStream, authority: &str) {
    let mut buffer: Vec<u8> = Vec::new();
    let mut chunk = [0u8; 1024];
    loop {
        match stream.read(&mut chunk) {
            Ok(0) | Err(_) => return,
            Ok(count) => {
                buffer.extend_from_slice(&chunk[..count]);
                if buffer.windows(4).any(|window| window == b"\r\n\r\n") {
                    break;
                }
            }
        }
    }
    let head = String::from_utf8_lossy(&buffer).into_owned();
    let lowered = head.to_lowercase();
    let path = head
        .split_whitespace()
        .nth(1)
        .unwrap_or_default()
        .to_string();
    if path.starts_with("/token") {
        respond(
            &mut stream,
            200,
            "application/json",
            "",
            b"{\"token\":\"test-token\",\"expires_in\":300}",
        );
        return;
    }
    if path.contains("/manifests/") && !lowered.contains("authorization: bearer test-token") {
        let challenge = format!(
            "WWW-Authenticate: Bearer realm=\"http://{authority}/token\",service=\"test\",scope=\"repository:dasmatus/losos/nix-cache:pull\"\r\n"
        );
        respond(&mut stream, 401, "application/json", &challenge, b"{}");
        return;
    }
    if path.ends_with(&format!("/manifests/{HASH}")) {
        let manifest = format!(
            "{{\"schemaVersion\":2,\"mediaType\":\"application/vnd.oci.image.manifest.v1+json\",\"config\":{{\"mediaType\":\"application/vnd.oci.empty.v1+json\",\"digest\":\"sha256:{EMPTY_DIGEST}\",\"size\":2}},\"layers\":[{{\"mediaType\":\"application/vnd.oci.image.layer.v1.tar\",\"digest\":\"sha256:{NARINFO_DIGEST}\",\"size\":{},\"annotations\":{{\"org.opencontainers.image.title\":\"{HASH}.narinfo\"}}}},{{\"mediaType\":\"application/vnd.oci.image.layer.v1.tar\",\"digest\":\"sha256:{NAR_DIGEST}\",\"size\":{},\"annotations\":{{\"org.opencontainers.image.title\":\"{NAR_NAME}\"}}}}]}}",
            NARINFO.len(),
            NAR.len()
        );
        respond(
            &mut stream,
            200,
            "application/vnd.oci.image.manifest.v1+json",
            "",
            manifest.as_bytes(),
        );
        return;
    }
    if path.ends_with(&format!("/blobs/sha256:{NARINFO_DIGEST}")) {
        respond(&mut stream, 200, "application/octet-stream", "", NARINFO);
        return;
    }
    if path.ends_with(&format!("/blobs/sha256:{NAR_DIGEST}")) {
        respond(&mut stream, 200, "application/octet-stream", "", NAR);
        return;
    }
    respond(&mut stream, 404, "text/plain", "", b"not found");
}

fn request(port: u16, method: &str, target: &str) -> (String, Vec<u8>) {
    let mut stream = TcpStream::connect(("127.0.0.1", port)).expect("connect proxy");
    let query =
        format!("{method} {target} HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n");
    stream.write_all(query.as_bytes()).expect("send request");
    let mut raw: Vec<u8> = Vec::new();
    stream.read_to_end(&mut raw).expect("read response");
    let split = raw
        .windows(4)
        .position(|window| window == b"\r\n\r\n")
        .expect("header end");
    (
        String::from_utf8_lossy(&raw[..split]).into_owned(),
        raw[split + 4..].to_vec(),
    )
}

#[test]
fn pulls_through_the_registry_and_serves_nix_requests() {
    let registry = TcpListener::bind("127.0.0.1:0").expect("bind registry");
    let registry_port = registry.local_addr().expect("registry addr").port();
    thread::spawn(move || {
        let authority = registry.local_addr().expect("registry addr").to_string();
        for stream in registry.incoming().flatten() {
            let authority = authority.clone();
            thread::spawn(move || handle_registry(stream, &authority));
        }
    });

    let directory = temp_cache("http");
    let config = Config::from_pairs([
        (
            "LOSOS_GHCR_CACHE_DIR".to_string(),
            directory.to_string_lossy().into_owned(),
        ),
        (
            "LOSOS_GHCR_CACHE_REGISTRY_URL".to_string(),
            format!("http://127.0.0.1:{registry_port}"),
        ),
        (
            "LOSOS_GHCR_CACHE_PULL_TIMEOUT".to_string(),
            "15".to_string(),
        ),
    ]);
    let cache = Arc::new(Cache::new(config));
    let proxy = TcpListener::bind("127.0.0.1:0").expect("bind proxy");
    let proxy_port = proxy.local_addr().expect("proxy addr").port();
    let serving_cache = Arc::clone(&cache);
    thread::spawn(move || HttpServer::serve(&Listener::from_tcp(proxy), &serving_cache));

    let (head, body) = request(proxy_port, "GET", "/nix-cache-info");
    assert!(head.contains("200"), "{head}");
    assert!(String::from_utf8_lossy(&body).contains("StoreDir: /nix/store"));

    let (head, body) = request(proxy_port, "GET", "/stats");
    assert!(head.contains("200"), "{head}");
    assert!(head.contains("text/html"), "{head}");
    let page = String::from_utf8_lossy(&body);
    assert!(page.contains("LosOS GHCR cache"), "{page}");
    assert!(page.contains("Cached artifacts"), "{page}");
    assert!(page.contains("<script"), "{page}");
    assert!(page.contains("/stats.json"), "{page}");

    let (head, body) = request(proxy_port, "GET", "/stats.json");
    assert!(head.contains("200"), "{head}");
    assert!(head.contains("application/json"), "{head}");
    let json = String::from_utf8_lossy(&body);
    assert!(json.contains(""cached":"), "{json}");
    assert!(json.contains(""narinfo_hit":"), "{json}");

    let (head, body) = request(proxy_port, "GET", &format!("/{HASH}.narinfo"));
    assert!(head.contains("200"), "{head}");
    let text = String::from_utf8_lossy(&body).into_owned();
    assert!(
        text.contains(&format!("URL: nar/{HASH}/{NAR_NAME}")),
        "{text}"
    );

    let (head, body) = request(proxy_port, "GET", &format!("/nar/{HASH}/{NAR_NAME}"));
    assert!(head.contains("200"), "{head}");
    assert_eq!(body, NAR);

    let (head, body) = request(proxy_port, "HEAD", &format!("/nar/{HASH}/{NAR_NAME}"));
    assert!(head.contains("200"), "{head}");
    assert!(head.contains("Content-Length: 16"), "{head}");
    assert!(body.is_empty(), "HEAD returned a body");

    let (head, _body) = request(proxy_port, "GET", "/nope");
    assert!(head.contains("404"), "{head}");

    let _removed = std::fs::remove_dir_all(&directory);
}
