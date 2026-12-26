use losos_t3_core::{EnvAnswer, EnvAsk};

use super::edge::{Edge, Worker};
use crate::t3code::EnvError;

fn ask() -> EnvAsk {
    EnvAsk::ListDir {
        path: "/home/coder".into(),
    }
}

fn listed() -> EnvAnswer {
    EnvAnswer::Error {
        message: "listed /home/coder".into(),
    }
}

#[tokio::test]
async fn balancing_picks_the_less_busy_box_and_fails_over() {
    let edge = Edge::start(&[("busy", Worker::Env), ("calm", Worker::Env)]).await;
    edge.code().note("busy", Some(90));
    edge.code().note("calm", Some(10));
    let reply = edge
        .code()
        .env("busy", None, "", ask())
        .await
        .expect("answer");
    assert_eq!(reply.host(), "calm");
    assert_eq!(reply.answer(), &listed());
    assert_eq!((edge.sessions("busy"), edge.sessions("calm")), (0, 0));

    let failover = Edge::start(&[("stranger", Worker::Stranger), ("calm", Worker::Env)]).await;
    failover.code().note("stranger", Some(1));
    failover.code().note("calm", Some(100));
    let reply = failover
        .code()
        .env("stranger", None, "k", ask())
        .await
        .expect("answer");
    assert_eq!(reply.host(), "calm");
    assert_eq!(
        (failover.sessions("stranger"), failover.sessions("calm")),
        (0, 0)
    );
}

#[tokio::test]
async fn pinning_uses_the_named_box_and_refuses_unknown_ones() {
    let edge = Edge::start(&[("busy", Worker::Env), ("attic", Worker::Env)]).await;
    edge.code().note("busy", Some(0));
    edge.code().note("attic", Some(100));
    let reply = edge
        .code()
        .env("busy", Some("attic"), "", ask())
        .await
        .expect("answer");
    assert_eq!(reply.host(), "attic");
    assert_eq!(reply.answer(), &listed());
    assert_eq!((edge.sessions("busy"), edge.sessions("attic")), (0, 0));

    let refused = edge.code().env("busy", Some("other"), "", ask()).await;
    let wrong = matches!(&refused, Err(EnvError::UnknownBox(host)) if host == "other");
    assert!(wrong, "{refused:?}");
}

#[tokio::test]
async fn an_unlisted_caller_and_an_invalid_ask_are_refused() {
    let edge = Edge::start(&[("den", Worker::Env)]).await;
    let refused = edge.code().env("other", None, "", ask()).await;
    assert!(matches!(&refused, Err(EnvError::NotListed)), "{refused:?}");

    let bad = EnvAsk::ListDir {
        path: "relative".into(),
    };
    let refused = edge.code().env("den", None, "", bad).await;
    assert!(
        matches!(&refused, Err(EnvError::BadRequest(_))),
        "{refused:?}"
    );
}

#[tokio::test]
async fn a_frame_round_trips_over_loopback_with_worker_side_proof() {
    let edge = Edge::start(&[("den", Worker::Env)]).await;
    let reply = edge
        .code()
        .env("den", Some("den"), "", ask())
        .await
        .expect("answer");
    assert_eq!(reply.host(), "den");
    assert_eq!(reply.answer(), &listed());
}
