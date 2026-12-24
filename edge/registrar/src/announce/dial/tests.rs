use super::{Dialer, Nearby};
use std::net::SocketAddr;

#[test]
fn cleartext_goes_only_to_this_boxs_network() {
    for near in [
        "http://127.0.0.1:8443",
        "http://[::1]:8443",
        "http://192.168.1.3:8443",
        "http://10.0.0.2:8443",
        "http://[fd00::1]:8443",
        // A name is judged when it is dialled.
        "http://edge.local:8443",
    ] {
        assert!(Dialer::client(near).is_ok(), "{near}");
    }
    for far in [
        "http://203.0.113.9:8443",
        "http://[2001:db8::1]:8443",
        "http://[::ffff:203.0.113.9]:8443",
        "ftp://192.168.1.3",
        "register.example.test",
    ] {
        assert!(Dialer::client(far).is_err(), "{far}");
    }
    assert!(Dialer::client("https://203.0.113.9").is_ok());
}

#[test]
fn a_name_is_dialled_only_at_its_nearby_addresses() {
    let near: SocketAddr = "192.168.1.3:0".parse().unwrap();
    let far: SocketAddr = "203.0.113.9:0".parse().unwrap();
    assert_eq!(Nearby::keep("edge", vec![far, near]).unwrap(), [near]);
    let why = Nearby::keep("register.example.test", vec![far]).unwrap_err();
    assert!(why.to_string().contains("must be https://"), "{why}");
}

#[tokio::test]
async fn a_cleartext_registrar_cannot_send_the_token_on() {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    tokio::spawn(async move {
        let (mut socket, _) = listener.accept().await.unwrap();
        let mut request = [0u8; 1024];
        let _ = socket.read(&mut request).await;
        let answer = "HTTP/1.1 307 Temporary Redirect\r\nlocation: http://203.0.113.9/register\r\ncontent-length: 0\r\n\r\n";
        let _ = socket.write_all(answer.as_bytes()).await;
    });
    // By name, so the answer also came through the resolver.
    let base = format!("http://localhost:{port}");
    let client = Dialer::client(&base).unwrap();
    let answer = client.post(&base).body("token").send().await.unwrap();
    assert_eq!(answer.status(), 307);
}
