//! An address nobody answers at holds up none of the others.

use std::future::{pending, ready};
use std::time::Duration;

use tokio::net::TcpListener;

use super::{io, Dialling, Error, Future};

/// One address, as the network treats it.
#[derive(Clone, Copy)]
enum Address {
    Dropped,
    Refused,
    Answers(u8),
}

impl Address {
    async fn dial(self) -> io::Result<u8> {
        match self {
            Self::Dropped => pending().await,
            Self::Refused => Err(io::ErrorKind::ConnectionRefused.into()),
            Self::Answers(who) => ready(Ok(who)).await,
        }
    }
}

struct Soon;

impl Soon {
    async fn wait<Work: Future>(work: Work) -> Work::Output {
        let done = tokio::time::timeout(Duration::from_secs(5), work).await;
        done.expect("in time")
    }
}

#[tokio::test]
async fn an_address_that_is_dropped_holds_up_no_other() {
    let all = [Address::Dropped, Address::Refused, Address::Answers(7)];
    let first = Soon::wait(Dialling::first(all.into_iter().map(Address::dial))).await;
    assert_eq!(first.expect("the third answers"), 7);
}

#[tokio::test]
async fn a_box_that_refuses_everywhere_or_has_no_address_is_an_error() {
    let all = [Address::Refused, Address::Refused];
    let refused = Soon::wait(Dialling::first(all.into_iter().map(Address::dial))).await;
    assert!(refused.is_err());
    let none = [Address::Dropped; 0];
    let nowhere = Soon::wait(Dialling::first(none.into_iter().map(Address::dial))).await;
    assert!(nowhere.is_err());
}

#[test]
fn the_port_comes_from_the_url_or_its_scheme() {
    let places = [
        ("ws://a.local:2334/volume", Some("a.local:2334")),
        ("ws://[::1]:2334/link", Some("[::1]:2334")),
        ("wss://a.local/pair", Some("a.local:443")),
        ("ws://a.local", Some("a.local:80")),
        ("/pair", None),
    ];
    for (url, place) in places {
        assert_eq!(Dialling::new(url).place().as_deref(), place, "{url}");
    }
}

#[tokio::test]
async fn a_box_that_is_not_there_is_out_of_reach() {
    let gone = TcpListener::bind("127.0.0.1:0").await.expect("bind");
    let url = format!("ws://{}/link", gone.local_addr().expect("address"));
    drop(gone);
    let dialled = Soon::wait(Dialling::new(&url).connect()).await;
    assert!(matches!(dialled, Err(Error::Malformed)));
}
