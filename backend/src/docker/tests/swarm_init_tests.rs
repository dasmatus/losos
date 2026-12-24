use super::fake;
use crate::docker::Engine;

#[test]
fn init_advertises_and_creates_the_encrypted_overlay() {
    let (_dir, daemon, rx) = fake(vec![(200, r#"{"ID":"c1"}"#), (201, r#"{"Id":"net1"}"#)]);
    daemon.swarm_init("192.168.1.2").unwrap();
    let (line, body) = rx.recv().unwrap();
    assert_eq!(line, "POST /swarm/init HTTP/1.0");
    let sent: serde_json::Value = serde_json::from_str(&body).unwrap();
    assert_eq!(sent["ListenAddr"], "0.0.0.0:2377");
    assert_eq!(sent["AdvertiseAddr"], "192.168.1.2");
    let (line, body) = rx.recv().unwrap();
    assert_eq!(line, "POST /networks/create HTTP/1.0");
    let network: serde_json::Value = serde_json::from_str(&body).unwrap();
    assert_eq!(network["Name"], "losos-mesh");
    assert_eq!(network["Driver"], "overlay");
    assert_eq!(network["Attachable"], true);
    assert_eq!(network["CheckDuplicate"], true);
    assert_eq!(network["Options"]["encrypted"], "true");
}

#[test]
fn init_accepts_an_existing_overlay() {
    let (_dir, daemon, _rx) = fake(vec![
        (200, r#"{"ID":"c1"}"#),
        (
            409,
            r#"{"message":"network with name losos-mesh already exists"}"#,
        ),
    ]);
    daemon.swarm_init("192.168.1.2").unwrap();
}

#[test]
fn init_reports_a_network_creation_failure() {
    let (_dir, daemon, _rx) = fake(vec![
        (200, r#"{"ID":"c1"}"#),
        (500, r#"{"message":"overlay driver refused"}"#),
    ]);
    let error = daemon.swarm_init("192.168.1.2").unwrap_err().to_string();
    assert!(error.contains("POST /networks/create"), "{error}");
    assert!(error.contains("overlay driver refused"), "{error}");
}

#[test]
fn a_join_needs_a_host_port_manager_and_a_token() {
    let joined = crate::docker::mesh::Mesh::validate_join(" 192.168.1.2:2377 ", " tok ").unwrap();
    assert_eq!(joined, ("192.168.1.2:2377".to_string(), "tok".to_string()));
    for bad in ["", "192.168.1.2", "host:port", ":2377"] {
        assert!(
            crate::docker::mesh::Mesh::validate_join(bad, "tok").is_err(),
            "{bad}"
        );
    }
    assert!(crate::docker::mesh::Mesh::validate_join("192.168.1.2:2377", "  ").is_err());
}
