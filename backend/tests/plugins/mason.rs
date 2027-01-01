//! Installing a language server through the real daemon, from a stand-in for
//! GitHub and npm that this test runs.

use super::*;
use base64::Engine;
use std::fmt::Display;

/// Mason's registry and npm on one port of the loopback.
struct Shop {
    origin: String,
}

impl Shop {
    fn open(package: &'static [u8], given: &'static [u8]) -> Shop {
        let listener = TcpListener::bind(("127.0.0.1", HeldPort::new().number())).unwrap();
        let origin = format!("http://{}", listener.local_addr().unwrap());
        let registry = Self::zipped(&Self::registry());
        let sums = format!(
            "{}  registry.json.zip\n",
            Self::hex(&ring::digest::digest(&ring::digest::SHA256, &registry))
        );
        let sum = ring::digest::digest(&ring::digest::SHA512, package);
        let sum = base64::engine::general_purpose::STANDARD.encode(sum);
        let about = json!({"dist": {
            "tarball": format!("{origin}/browser-basedpyright.tgz"),
            "integrity": format!("sha512-{sum}"),
        }});
        std::thread::spawn(move || {
            for stream in listener.incoming() {
                let mut stream = stream.unwrap();
                let mut head = [0u8; 4096];
                let read = stream.read(&mut head).unwrap();
                let asked = String::from_utf8_lossy(&head[..read]).into_owned();
                let releases = "/mason-org/mason-registry/releases";
                let path = asked.split(' ').nth(1).unwrap_or_default().to_string();
                let path = path.strip_prefix(releases).unwrap_or(&path);
                let (status, body) = match path {
                    "/latest" => (302, Vec::new()),
                    "/download/r1/checksums.txt" => (200, sums.clone().into_bytes()),
                    "/download/r1/registry.json.zip" => (200, registry.clone()),
                    "/browser-basedpyright/1.2.3" => (200, about.to_string().into_bytes()),
                    "/browser-basedpyright.tgz" => (200, given.to_vec()),
                    _ => (404, Vec::new()),
                };
                let to = format!("Location: {releases}/tag/r1\r\n");
                let to = if status == 302 { to } else { String::new() };
                let _ = write!(
                    stream,
                    "HTTP/1.1 {status} X\r\n{to}Content-Length: {}\r\nConnection: close\r\n\r\n",
                    body.len()
                );
                let _ = stream.write_all(&body);
            }
        });
        Shop { origin }
    }

    fn registry() -> String {
        json!([
            {"name": "basedpyright", "languages": ["Python"], "categories": ["LSP"],
             "source": {"id": "pkg:pypi/basedpyright@1.2.3"}},
            {"name": "gopls", "languages": ["Go"], "categories": ["LSP"],
             "source": {"id": "pkg:golang/golang.org/x/tools/gopls@v0.21.0"}},
        ])
        .to_string()
    }

    fn zipped(text: &str) -> Vec<u8> {
        let mut archive = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
        let options = zip::write::SimpleFileOptions::default();
        archive.start_file("registry.json", options).unwrap();
        archive.write_all(text.as_bytes()).unwrap();
        archive.finish().unwrap().into_inner()
    }

    fn hex(sum: &ring::digest::Digest) -> String {
        sum.as_ref().iter().fold(String::new(), |mut text, byte| {
            let _ = write!(text, "{byte:02x}");
            text
        })
    }

    /// A box that installs from here, and the folder it keeps servers in.
    fn serve(&self) -> (Daemon, TempDir) {
        let kept = TempDir::new().unwrap();
        let env = [
            ("LOSOS_MASON_DIR", kept.path().to_str().unwrap()),
            ("LOSOS_MASON_ORIGIN", self.origin.as_str()),
            ("LOSOS_NPM_ORIGIN", self.origin.as_str()),
        ];
        (Daemon::start_plugins(&["mason"], &env), kept)
    }
}

/// How basedpyright stands, once it is no longer on its way.
fn settled(d: &Daemon) -> Value {
    for _ in 0..300 {
        let all = d.person("bob", "GET", "/api/mason/servers").json();
        let servers = all["servers"].as_array().unwrap();
        let row = servers.iter().find(|row| row["name"] == "basedpyright");
        let row = row.unwrap().clone();
        if row["state"] != "running" {
            return row;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    panic!("basedpyright never settled");
}

fn install(d: &Daemon, name: impl Display) -> Answer {
    d.person("bob", "POST", &format!("/api/mason/servers/{name}/install"))
}

#[test]
fn a_server_is_fetched_checked_and_kept_for_the_browser() {
    let (d, kept) = Shop::open(b"a package", b"a package").serve();
    let asked = install(&d, "basedpyright");
    assert_eq!(
        (asked.status, asked.json()),
        (202, json!({"state": "running"}))
    );
    let row = settled(&d);
    assert_eq!(row["state"], "done", "{row}");
    assert_eq!(row["version"], "1.2.3");
    let servers = kept.path().join("servers");
    let index = std::fs::read(servers.join("index.json")).unwrap();
    let index: Value = serde_json::from_slice(&index).unwrap();
    assert_eq!(index["servers"][0]["file"], "basedpyright-1.2.3.tgz");
    let package = std::fs::read(servers.join("basedpyright-1.2.3.tgz")).unwrap();
    assert_eq!(package, b"a package");

    // A second person who asks gets the one that is there.
    assert_eq!(install(&d, "basedpyright").json()["state"], "done");
    // A program for Linux is listed, and no browser can run it.
    let all = d.person("bob", "GET", "/api/mason/servers").json();
    let rows = all["servers"].as_array().unwrap();
    let gopls = rows.iter().find(|row| row["name"] == "gopls").unwrap();
    assert_eq!(gopls["browser"], false);
    assert_eq!(install(&d, "gopls").status, 409);
}

#[test]
fn a_package_that_is_not_the_one_npm_names_is_not_kept() {
    let (d, kept) = Shop::open(b"a package", b"another one").serve();
    assert_eq!(install(&d, "basedpyright").status, 202);
    let row = settled(&d);
    assert_eq!(row["state"], "failed");
    let why = "The package browser-basedpyright 1.2.3 arrived damaged";
    assert_eq!(row["message"], why);
    let mut files = std::fs::read_dir(kept.path().join("servers")).unwrap();
    assert!(files.all(|file| file.unwrap().file_name() == "index.json"));
}

#[test]
fn nobody_signed_in_installs_nothing() {
    let (d, _kept) = Shop::open(b"", b"").serve();
    let asked = d.call("POST", "/api/mason/servers/basedpyright/install", &[], b"");
    assert_eq!(asked.status, 401);
}
