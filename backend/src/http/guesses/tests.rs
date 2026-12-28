use std::time::{Duration, Instant};

use serde_json::{json, Value};

use super::Guesses;
use crate::directory::Directory;
use crate::http::routes_store::graph::test_box::TestBox;
use crate::people::{People, ADMINS, OWNER};
use crate::ring_crypto::RingCrypto;
use crate::schizo::Schizo;
use crate::setup::Secret;
use losos_sign_in_core::token::Token;

/// A box with one person, its owner, and secrets made for this run.
struct Signed {
    here: TestBox,
    password: String,
}

impl Signed {
    fn fresh() -> String {
        Token::fresh(&RingCrypto).unwrap().expose().to_string()
    }

    fn start(name: &str) -> Signed {
        let state = json!({ "mode": "local", "sharing": false, "owner": "eva" });
        let here = TestBox::start(name, &state, |_| ());
        let password = Signed::fresh();
        People::new(here.dir().join("users.yml"), None)
            .add("eva", "Eva", "", &Secret::new(&password), &[ADMINS, OWNER])
            .unwrap();
        Signed { here, password }
    }

    /// Many tries an hour ago: the next is let through, one more is not.
    fn spent(&self, guesses: &Guesses) {
        let earlier = Instant::now().checked_sub(Duration::from_secs(3600));
        for _ in 0..40 {
            let counts = &self.here.api().guesses;
            counts.record_failure(&guesses.key(), earlier.unwrap());
        }
    }

    async fn post(&self, who: (&str, &str), path: &str, body: &Value) -> (u16, Value) {
        let headers = [(who.0.to_string(), who.1.to_string())];
        self.here.send(&headers, path, body).await
    }

    async fn windows(&self, password: &str) -> u16 {
        let body = json!({ "password": password });
        let eva = ("Remote-User", "eva");
        self.post(eva, "/api/windows", &body).await.0
    }
}

#[actix_web::test]
async fn a_signed_in_persons_tries_are_counted() {
    let signed = Signed::start("tries-password");
    signed.spent(&Guesses::Password("eva"));
    assert_eq!(signed.windows(&Signed::fresh()).await, 403);
    assert_eq!(signed.windows(&Signed::fresh()).await, 429);
    assert_eq!(signed.windows(&signed.password).await, 429);
}

#[actix_web::test]
async fn the_right_password_starts_the_count_over() {
    let signed = Signed::start("tries-over");
    signed.spent(&Guesses::Password("eva"));
    assert_eq!(signed.windows(&signed.password).await, 200);
    assert_eq!(signed.windows(&Signed::fresh()).await, 403);
    assert_eq!(signed.windows(&Signed::fresh()).await, 403);
}

#[actix_web::test]
async fn a_code_for_schizo_mode_counts_as_a_try() {
    let signed = Signed::start("tries-schizo");
    let eva = ("Remote-User", "eva");
    // Already on, so a call has nothing else to start.
    Schizo::new(signed.here.dir().join("schizo.json"))
        .set(true, false, None, |_| false, 1)
        .unwrap();
    signed.spent(&Guesses::Password("eva"));
    for expected in [200, 429] {
        let body = json!({ "on": true, "full": true, "duress": Signed::fresh() });
        let (status, _) = signed.post(eva, "/api/schizo", &body).await;
        assert_eq!(status, expected);
    }
    let off = json!({ "on": false, "full": false });
    assert_eq!(signed.post(eva, "/api/schizo", &off).await.0, 200);
}

#[actix_web::test]
async fn a_joined_computers_reports_are_counted() {
    let signed = Signed::start("tries-code");
    let dir = signed.here.dir();
    let now = i64::try_from(crate::login::now()).unwrap();
    let (token, computer) = Directory::new(dir.join("directory.json"))
        .join("laptop", Some("eva"), now)
        .unwrap();
    let right = Signed::fresh();
    Schizo::new(dir.join("schizo.json"))
        .set(true, true, Some(&Secret::new(&right)), |_| false, 1)
        .unwrap();
    let bearer = format!("Bearer {token}");
    let tries = [
        (right.clone(), 200, json!(true)),
        (Signed::fresh(), 200, json!(false)),
        (right, 429, Value::Null),
    ];
    for (code, expected, wipe) in tries {
        if wipe == false {
            signed.spent(&Guesses::Code(computer.id()));
        }
        let (status, answer) = signed
            .post(
                ("Authorization", bearer.as_str()),
                "/api/login-devices/self/duress",
                &json!({ "code": code }),
            )
            .await;
        assert_eq!((status, &answer["wipe"]), (expected, &wipe));
    }
}

#[actix_web::test]
async fn a_body_without_a_password_is_no_try() {
    let signed = Signed::start("tries-shape");
    signed.spent(&Guesses::Password("eva"));
    let eva = ("Remote-User", "eva");
    for wrong in [json!({}), json!([]), json!({ "password": 7 })] {
        let (status, answer) = signed.post(eva, "/api/windows", &wrong).await;
        assert_eq!(status, 400, "{answer}");
    }
    assert_eq!(signed.windows(&signed.password).await, 200);
}
