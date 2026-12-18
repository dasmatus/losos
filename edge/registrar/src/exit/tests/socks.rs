use super::*;

async fn login(addr: SocketAddr, user: &str, pass: &str) -> (TcpStream, u8) {
    let mut c = TcpStream::connect(addr).await.unwrap();
    c.write_all(&[5, 1, 2]).await.unwrap();
    let mut m = [0u8; 2];
    c.read_exact(&mut m).await.unwrap();
    assert_eq!(m, [5, 2]);
    let mut req = vec![1, u8::try_from(user.len()).unwrap()];
    req.extend_from_slice(user.as_bytes());
    req.push(u8::try_from(pass.len()).unwrap());
    req.extend_from_slice(pass.as_bytes());
    c.write_all(&req).await.unwrap();
    let mut s = [0u8; 2];
    c.read_exact(&mut s).await.unwrap();
    (c, s[1])
}

async fn connect(c: &mut TcpStream, to: SocketAddr) -> u8 {
    let IpAddr::V4(ip) = to.ip() else { panic!() };
    let mut req = vec![5, 1, 0, 1];
    req.extend_from_slice(&ip.octets());
    req.extend_from_slice(&to.port().to_be_bytes());
    c.write_all(&req).await.unwrap();
    let mut r = [0u8; 10];
    c.read_exact(&mut r).await.unwrap();
    r[1]
}

/// The SOCKS5 exit end to end on loopback: a wrong password is turned
/// away, the right one reaches the destination, and a destination the
/// rule refuses is refused.
#[tokio::test]
async fn socks_lets_an_enrolled_peer_out() {
    let dir = scratch();
    let exit = Exit::new(opts(&dir));
    let enrolled = exit.enrol("desk-a", key_a(), None).await.unwrap();
    let peers = dir.join(PEERS_FILE);

    let site = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let site_addr = site.local_addr().unwrap();
    tokio::spawn(async move {
        let (mut s, _) = site.accept().await.unwrap();
        let mut b = [0u8; 4];
        s.read_exact(&mut b).await.unwrap();
        s.write_all(&b.to_ascii_uppercase()).await.unwrap();
    });

    let socks = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let socks_addr = socks.local_addr().unwrap();
    let peers2 = peers.clone();
    tokio::spawn(async move {
        loop {
            let (c, _) = socks.accept().await.unwrap();
            let p = peers2.clone();
            tokio::spawn(async move {
                let only_the_site = move |ip: IpAddr| ip == site_addr.ip();
                let _ = serve_one(c, &p, &only_the_site).await;
            });
        }
    });

    let (_, status) = login(socks_addr, "desk-a", "wrong").await;
    assert_eq!(status, 1);

    let (mut c, status) = login(socks_addr, "desk-a", &enrolled.socks_password).await;
    assert_eq!(status, 0);
    assert_eq!(connect(&mut c, "127.0.0.2:9".parse().unwrap()).await, 2);

    let (mut c, _) = login(socks_addr, "desk-a", &enrolled.socks_password).await;
    assert_eq!(connect(&mut c, site_addr).await, 0);
    c.write_all(b"ping").await.unwrap();
    let mut got = [0u8; 4];
    c.read_exact(&mut got).await.unwrap();
    assert_eq!(&got, b"PING");

    // Gone from the exit, gone from the SOCKS door.
    exit.leave("desk-a").await.unwrap();
    let (_, status) = login(socks_addr, "desk-a", &enrolled.socks_password).await;
    assert_eq!(status, 1);
}
