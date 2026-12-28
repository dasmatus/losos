//! The flags about T3 Code, and the secret a box hands its worker.

use std::path::Path;

use super::{serve_args, serve_opts};
use losos_registrar::opts::{parse, Mode};

#[test]
fn t3_code_is_off_without_its_socket_and_needs_boxes_with_it() {
    assert_eq!(*serve_opts(&["--t3code-boxes", "den"]).t3code(), None);
    assert!(parse(serve_args(&["--t3code-socket", "/run/door.sock"])).is_err());

    let on = ["--t3code-socket", "/run/door.sock", "--t3code-boxes"];
    let told = serve_opts(&[&on[..], &["den,attic"]].concat());
    let told = told.t3code().as_ref().expect("on");
    assert_eq!(told.socket(), Path::new("/run/door.sock"));
    assert_eq!(told.boxes(), ["den", "attic"]);
    assert_eq!(told.ports(), (26000, 26999));
    assert_eq!(told.status_file(), None);

    for bad in ["", "den,", "den,den", "den:llm", "a/b"] {
        let args = serve_args(&[&on[..], &[bad]].concat());
        assert!(parse(args).is_err(), "{bad:?} was taken");
    }
}

#[test]
fn its_ports_are_enough_and_nobody_elses() {
    let with = |ports: &str| {
        let on = ["--t3code-socket", "/s", "--t3code-boxes", "den,attic"];
        let args = [&on[..], &["--t3code-port-range", ports]].concat();
        parse(serve_args(&args))
    };
    assert!(with("26100-26101").is_ok());
    assert!(with("26100-26100").is_err());
    let tunnel = serve_opts(&[]).port_range();
    let Err(why) = with(&format!("{}-{}", tunnel.1, tunnel.1 + 9)) else {
        panic!("a port of the tunnel's was taken");
    };
    assert!(why.to_string().contains("--t3code-port-range"), "{why}");
}

#[test]
fn a_box_makes_the_workers_secret_from_its_token_file() {
    let secret = |path: &Path| {
        let file = path.to_string_lossy().into_owned();
        let args = ["t3code-secret", "--token-file", &file];
        match parse(args.map(str::to_string).to_vec()) {
            Ok(Mode::T3Secret(opts)) => opts.secret(),
            _ => panic!("not the subcommand"),
        }
    };
    let name = format!("losos-t3code-token-{}", std::process::id());
    let file = std::env::temp_dir().join(name);
    std::fs::write(&file, "a token\n").expect("write");
    let made = secret(&file).expect("a secret");
    std::fs::write(&file, " \n").expect("write");
    let empty = secret(&file);
    std::fs::remove_file(&file).expect("clean up");
    let same = losos_registrar::t3code::Secret::of_token("a token").expect("a secret");
    assert_eq!(made.hex(), same.hex());
    assert!(empty.is_err());
    assert!(secret(&file).is_err());
}
