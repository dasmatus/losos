//! A box that offers a service before the edge knows it: a machine's port,
//! which the edge hears of only once someone rents it.

use super::{ask, client_file, echo, edge, free_port, server_file, tunnel, write_json, Dir};

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_service_the_edge_learns_later_is_reached_over_the_live_link() {
    let dir = Dir::new("late");
    let (remote, pin) = edge(&dir.0);
    let (web, machine) = (echo("web:").await, echo("vm:").await);
    let (web_port, machine_port) = (free_port().await, free_port().await);
    let known = ("box", "t1", web_port);
    write_json(&dir.0.join("server.json"), &server_file(&[known]));
    let offered = [("box", "t1", web), ("box:vm-0", "t1", machine)];
    write_json(
        &dir.0.join("client.json"),
        &client_file(remote, &pin, &offered),
    );
    tokio::spawn(tunnel::run_client(dir.0.join("client.json")));
    assert_eq!(ask(web_port, b"1").await, b"web:1");

    let rented = ("box:vm-0", "t1", machine_port);
    write_json(&dir.0.join("server.json"), &server_file(&[known, rented]));
    assert_eq!(ask(machine_port, b"2").await, b"vm:2");
    assert_eq!(ask(web_port, b"3").await, b"web:3");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_link_does_not_take_a_service_back_after_its_token_changed() {
    let dir = Dir::new("revoked");
    let (remote, pin) = edge(&dir.0);
    let (web, machine) = (echo("web:").await, echo("vm:").await);
    let (web_port, machine_port) = (free_port().await, free_port().await);
    let (known, rented) = (("box", "t1", web_port), ("box:vm-0", "t1", machine_port));
    write_json(&dir.0.join("server.json"), &server_file(&[known, rented]));
    let offered = [("box", "t1", web), ("box:vm-0", "t1", machine)];
    write_json(
        &dir.0.join("client.json"),
        &client_file(remote, &pin, &offered),
    );
    tokio::spawn(tunnel::run_client(dir.0.join("client.json")));
    assert_eq!(ask(machine_port, b"1").await, b"vm:1");

    let moved = free_port().await;
    let revoked = ("box:vm-0", "t2", moved);
    write_json(&dir.0.join("server.json"), &server_file(&[known, revoked]));
    // Two looks at the file and at the late services.
    tokio::time::sleep(std::time::Duration::from_secs(3)).await;
    let answer = tokio::net::TcpStream::connect(moved).await;
    assert!(answer.is_err(), "the old token still serves");
    assert_eq!(ask(web_port, b"3").await, b"web:3");
}
