use std::sync::{Arc, Mutex};
use std::time::Duration;

use axum::extract::State;
use axum::http::{header, Uri};
use axum::response::{IntoResponse, Response};
use axum::Router;
use losos_edge_graph::Who;
use reqwest::StatusCode;
use serde_json::json;

use super::{AnswerLimit, Answered, EdgeClient, Limit, Unanswered};

/// Something at the edge's address: every POST is answered by `says`, and
/// its path is kept.
struct Front {
    base: String,
    asked: Arc<Mutex<Vec<String>>>,
}

type Says = fn(&str) -> Response;

impl Front {
    async fn start(says: Says) -> Front {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let base = format!("http://{}", listener.local_addr().unwrap());
        let asked = Arc::<Mutex<Vec<String>>>::default();
        let routes = Router::new()
            .fallback(Front::answer)
            .with_state((says, Arc::clone(&asked)));
        tokio::spawn(async move { axum::serve(listener, routes).await });
        Front { base, asked }
    }

    async fn answer(
        State((says, asked)): State<(Says, Arc<Mutex<Vec<String>>>)>,
        uri: Uri,
    ) -> Response {
        asked.lock().unwrap().push(uri.path().to_string());
        let answer = says(uri.path());
        if answer.status() == StatusCode::REQUEST_TIMEOUT {
            tokio::time::sleep(Duration::from_secs(30)).await;
        }
        answer
    }

    /// An edge from before GraphQL.
    fn old(path: &str) -> Response {
        match path {
            "/register" => r#"{"tunnel_port":7001}"#.into_response(),
            _ => StatusCode::NOT_FOUND.into_response(),
        }
    }

    fn client() -> EdgeClient {
        let http = reqwest::Client::builder().timeout(Duration::from_millis(300));
        EdgeClient::new(http.build().unwrap())
    }

    async fn register(&self, client: &EdgeClient) -> Result<Answered, Unanswered> {
        let body = json!({ "appliance_id": "mattbox", "token": "secret", "hostname": "a.example" });
        let who = Who {
            appliance_id: "mattbox",
            token: "secret",
        };
        client.post(&self.base, "/register", &body, who).await
    }

    fn asked(&self) -> Vec<String> {
        std::mem::take(&mut *self.asked.lock().unwrap())
    }
}

#[tokio::test]
async fn an_edge_without_graphql_is_not_asked_again_for_an_hour() {
    let edge = Front::start(Front::old).await;
    let client = Front::client();
    for expected in [vec!["/graphql", "/register"], vec!["/register"]] {
        let answered = edge.register(&client).await.unwrap();
        assert_eq!(answered.status, StatusCode::OK);
        assert_eq!(answered.body, r#"{"tunnel_port":7001}"#);
        assert_eq!(edge.asked(), expected);
    }

    tokio::time::pause();
    tokio::time::advance(Duration::from_secs(Limit::LookAgainSecs as u64)).await;
    tokio::time::resume();
    edge.register(&client).await.unwrap();
    assert_eq!(edge.asked(), ["/graphql", "/register"]);

    // What is known of one edge says nothing of another.
    let other = Front::start(Front::old).await;
    other.register(&client).await.unwrap();
    assert_eq!(other.asked(), ["/graphql", "/register"]);
}

#[tokio::test]
async fn a_graphql_that_hangs_or_fails_is_never_followed_by_the_old_route() {
    let hangs = Front::start(|_| StatusCode::REQUEST_TIMEOUT.into_response()).await;
    let fault = hangs.register(&Front::client()).await.unwrap_err();
    assert!(
        matches!(&fault, Unanswered::Http(e) if e.is_timeout()),
        "{fault}"
    );
    assert_eq!(hangs.asked(), ["/graphql"]);

    let down: [(Says, u16); 3] = [
        (|_| StatusCode::BAD_GATEWAY.into_response(), 502),
        (|_| StatusCode::SERVICE_UNAVAILABLE.into_response(), 503),
        (|_| StatusCode::GATEWAY_TIMEOUT.into_response(), 504),
    ];
    for (says, status) in down {
        let edge = Front::start(says).await;
        let answered = edge.register(&Front::client()).await.unwrap();
        assert_eq!(answered.status.as_u16(), status);
        assert_eq!(edge.asked(), ["/graphql"]);
    }
}

#[tokio::test]
async fn an_unreachable_edge_is_a_transport_fault() {
    let edge = Front {
        base: "http://127.0.0.1:9".to_string(),
        asked: Arc::default(),
    };
    let fault = edge.register(&Front::client()).await.unwrap_err();
    assert!(
        matches!(&fault, Unanswered::Http(e) if e.is_connect()),
        "{fault}"
    );
}

#[tokio::test]
async fn a_page_in_between_is_no_success() {
    let page = Front::start(|_| "<html>sign in</html>".into_response()).await;
    let fault = page.register(&Front::client()).await.unwrap_err();
    assert!(matches!(fault, Unanswered::NotJson), "{fault}");
    assert_eq!(page.asked(), ["/graphql"]);

    let empty = Front::start(|_| StatusCode::NO_CONTENT.into_response()).await;
    let fault = empty.register(&Front::client()).await.unwrap_err();
    assert!(matches!(fault, Unanswered::NotJson), "{fault}");
    assert_eq!(empty.asked(), ["/graphql"]);

    let half = Front::start(|path| match path {
        "/graphql" => StatusCode::NOT_FOUND.into_response(),
        _ => "<html>sign in</html>".into_response(),
    })
    .await;
    let fault = half.register(&Front::client()).await.unwrap_err();
    assert!(matches!(fault, Unanswered::NotJson), "{fault}");
}

#[tokio::test]
async fn a_redirect_to_another_page_is_no_answer() {
    let moves: [Says; 2] = [
        |path| match path {
            "/portal" => StatusCode::NOT_FOUND.into_response(),
            _ => (StatusCode::FOUND, [(header::LOCATION, "/portal")]).into_response(),
        },
        |path| match path {
            "/portal" => "{}".into_response(),
            _ => (
                StatusCode::TEMPORARY_REDIRECT,
                [(header::LOCATION, "/portal")],
            )
                .into_response(),
        },
    ];
    for says in moves {
        let edge = Front::start(says).await;
        let fault = edge.register(&Front::client()).await.unwrap_err();
        assert!(matches!(fault, Unanswered::Elsewhere(_)), "{fault}");
        assert_eq!(edge.asked(), ["/graphql", "/portal"]);
    }
}

#[tokio::test]
async fn an_endless_answer_is_cut_off() {
    let edge = Front::start(|path| match path {
        "/graphql" => StatusCode::NOT_FOUND.into_response(),
        _ => "1"
            .repeat(AnswerLimit::Heartbeat as usize + 1)
            .into_response(),
    })
    .await;
    let http = reqwest::Client::new();
    let fault = edge.register(&EdgeClient::new(http)).await.unwrap_err();
    assert!(matches!(fault, Unanswered::Unread(_)), "{fault}");
}
