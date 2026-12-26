use super::*;
use std::net::Ipv4Addr;
use std::time::Duration;

fn datagram(first: u8, arrived: Instant) -> Datagram {
    let anywhere = SocketAddr::new(Ipv4Addr::LOCALHOST.into(), 1);
    Datagram::build()
        .data(vec![first, 1, 0, 0])
        .source(anywhere)
        .destination(anywhere)
        .arrived(arrived)
        .done()
}

/// Someone joins while the box is twenty seconds of video behind.
#[tokio::test]
async fn a_newcomer_is_heard_at_once_behind_old_video() {
    let (queue, mut datagrams) = mpsc::channel(4096);
    let now = Instant::now();
    let before = now.checked_sub(Duration::from_secs(20)).unwrap();
    for _ in 0..4_000 {
        queue.try_send(datagram(144, before)).unwrap();
    }
    queue.try_send(datagram(0, before)).unwrap();
    queue.try_send(datagram(144, now)).unwrap();
    let check = Listener::next(&mut datagrams).await.unwrap();
    assert_eq!(check.data()[0], 0);
    let fresh = Listener::next(&mut datagrams).await.unwrap();
    assert_eq!(fresh.data()[0], 144);
    drop(queue);
    assert!(Listener::next(&mut datagrams).await.is_none());
}
