//! Ports of T3 Code and of `opencode serve`, carried to the other end.

use std::fs;
use std::io::{BufRead as _, BufReader, Read as _, Write as _};
use std::net::{Ipv4Addr, SocketAddr, TcpListener, TcpStream};
use std::thread;

use super::stage::Stage;

/// Answer every connection with what it said, in capitals.
fn shout(address: Ipv4Addr, port: u16) -> u16 {
    let listener = TcpListener::bind((address, port)).unwrap();
    let port = listener.local_addr().unwrap().port();
    thread::spawn(move || {
        for stream in listener.incoming() {
            let mut stream = stream.unwrap();
            thread::spawn(move || {
                let mut words = Vec::new();
                stream.read_to_end(&mut words).unwrap();
                stream.write_all(&words.to_ascii_uppercase()).unwrap();
            });
        }
    });
    port
}

fn ask(address: Ipv4Addr, port: u16, words: &[u8]) -> std::io::Result<Vec<u8>> {
    let address = SocketAddr::new(address.into(), port);
    let mut stream = TcpStream::connect(address)?;
    stream.write_all(words)?;
    stream.shutdown(std::net::Shutdown::Write)?;
    let mut answer = Vec::new();
    stream.read_to_end(&mut answer)?;
    Ok(answer)
}

/// This test is T3 Code: the shim's parent, with a server for its agents.
#[test]
fn an_agent_reaches_the_server_it_was_told_of() {
    let stage = Stage::new();
    let (at_start, later) = (shout(Ipv4Addr::LOCALHOST, 0), shout(Ipv4Addr::LOCALHOST, 0));
    let mut shim = stage.shim(
        "claude",
        &[
            "echo ready; read n; echo heard; read n; exit 0",
            &format!("--mcp-config={{\"url\":\"http://127.0.0.1:{at_start}/mcp\"}}"),
        ],
    );
    let mut shim = shim.spawn().unwrap();
    let mut output = BufReader::new(shim.stdout.take().unwrap()).lines();
    assert_eq!(output.next().unwrap().unwrap(), "ready");
    let answer = ask(Stage::loopback(), at_start, b"from the box").unwrap();
    assert_eq!(answer, b"FROM THE BOX");
    assert!(ask(Stage::loopback(), later, b"").is_err());
    let mut input = shim.stdin.take().unwrap();
    writeln!(input, "{{\"url\":\"http://127.0.0.1:{later}/mcp\"}}").unwrap();
    // The agent may connect as soon as it has read of it.
    assert_eq!(output.next().unwrap().unwrap(), "heard");
    let long = vec![b'a'; 2_000_000];
    let answer = ask(Stage::loopback(), later, &long).unwrap();
    assert_eq!(answer.len(), long.len());
    assert!(answer.iter().all(|byte| *byte == b'A'));
    drop(input);
    assert!(shim.wait().unwrap().success());
}

#[test]
fn nothing_but_t3_codes_own_ports_is_carried() {
    let stage = Stage::new();
    // The worker's port: open on this computer, but not T3 Code's.
    let port = stage.address().port();
    let script = format!("echo ready; read n # http://127.0.0.1:{port}/");
    let mut shim = stage.claude(&script).spawn().unwrap();
    let mut output = BufReader::new(shim.stdout.take().unwrap());
    output.read_line(&mut String::new()).unwrap();
    assert!(ask(Stage::loopback(), port, b"").is_err());
    drop(shim.stdin.take());
    shim.wait().unwrap();
}

#[test]
fn opencode_is_reached_on_its_port() {
    let stage = Stage::with("the token", |folder| {
        let script = "#!/bin/sh\necho opencode server listening\nexec sleep 60\n";
        fs::write(folder.join("agents/opencode"), script).unwrap();
    });
    // Its server is this test's own, on the loopback address of the box.
    let port = shout(Stage::loopback(), 0);
    let word = format!("--port={port}");
    let mut shim = stage.shim("opencode", &["serve", "--hostname=127.0.0.1", &word]);
    let mut shim = shim.current_dir("/").spawn().unwrap();
    let mut output = BufReader::new(shim.stdout.take().unwrap()).lines();
    let line = output.next().unwrap().unwrap();
    assert_eq!(line, "opencode server listening");
    // A request that names a project waits until the box has it.
    fs::write(stage.on_edge("note"), "1").unwrap();
    let folder = stage.on_edge("");
    let folder = folder.to_str().unwrap().trim_end_matches('/');
    let request = format!("POST /session HTTP/1.1\r\nx-opencode-directory: {folder}\r\n\r\n");
    let answer = ask(Ipv4Addr::LOCALHOST, port, request.as_bytes()).unwrap();
    assert_eq!(answer, request.to_ascii_uppercase().as_bytes());
    assert!(stage.on_worker("note").exists());
    assert_eq!(stage.door().keys(), ["opencode"]);
    shim.kill().unwrap();
    shim.wait().unwrap();
}
