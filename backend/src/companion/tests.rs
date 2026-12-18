use super::*;
use serde_json::json;

fn active(client: &str) -> serde_json::Value {
    json!({
        "active": true,
        "client_id": client,
        "exp": 2_000,
        "iat": 1_000,
        "iss": "https://mattbox.local/auth",
        "scope": "openid profile offline_access",
        "sub": "591cb911-c903-418e-8695-1661716b8f70",
        "username": "matus",
    })
}

#[test]
fn a_full_table_loses_the_stale_then_the_soonest_not_everything() {
    let grant = |p: &str| Grant {
        person: p.into(),
        client: Client::Companion,
    };
    let now = Instant::now();
    // Full, with one expired entry: the expired one goes and every live
    // one stays.
    let mut kept = HashMap::new();
    for i in 0..MAX_KEPT - 1 {
        kept.insert(
            [u8::try_from(i).unwrap(); 32],
            (grant("matus"), now + KEEP + Duration::from_secs(i as u64)),
        );
    }
    kept.insert(
        [0xff; 32],
        (
            grant("stale"),
            now.checked_sub(Duration::from_secs(1)).unwrap(),
        ),
    );
    assert_eq!(kept.len(), MAX_KEPT);
    make_room(&mut kept, now);
    assert_eq!(kept.len(), MAX_KEPT - 1);
    assert!(!kept.contains_key(&[0xff; 32]));
    assert!(kept.contains_key(&[0; 32]) && kept.contains_key(&[254; 32]));
    // Nothing expired: the grant that would run out soonest goes, one
    // slot at a time, and the rest of the table is untouched.
    kept.insert(
        [0xff; 32],
        (grant("late"), now + KEEP + Duration::from_secs(1000)),
    );
    assert_eq!(kept.len(), MAX_KEPT);
    make_room(&mut kept, now);
    assert_eq!(kept.len(), MAX_KEPT - 1);
    assert!(!kept.contains_key(&[0; 32]), "the soonest was given up");
    assert!(kept.contains_key(&[1; 32]) && kept.contains_key(&[0xff; 32]));
}

#[test]
fn an_active_companion_token_names_its_person() {
    let (grant, left) = judge(&active("losos-companion"), 1_500).unwrap();
    assert_eq!(grant.person, "matus");
    assert_eq!(grant.client, Client::Companion);
    assert_eq!(left, 500);
}

#[test]
fn a_backups_token_says_it_is_the_backups() {
    let (grant, _) = judge(&active("losos-backups"), 1_500).unwrap();
    assert_eq!(grant.person, "matus");
    assert_eq!(grant.client, Client::Backups);
}

#[test]
fn a_terminal_token_is_the_person_who_approved_it() {
    let (grant, _) = judge(&active("losos-tui"), 1_500).unwrap();
    assert_eq!(grant.person, "matus");
    assert_eq!(grant.client, Client::Tui);
}

#[test]
fn another_clients_token_an_old_one_or_an_inactive_one_is_nobody() {
    assert_eq!(judge(&active("forgejo"), 1_500), None);
    assert_eq!(judge(&active("losos-companion"), 2_000), None);
    assert_eq!(judge(&json!({ "active": false }), 1_500), None);
    let mut odd = active("losos-companion");
    odd["username"] = json!("Matus Smith");
    assert_eq!(judge(&odd, 1_500), None);
    let mut nameless = active("losos-companion");
    nameless.as_object_mut().unwrap().remove("username");
    assert_eq!(judge(&nameless, 1_500), None);
}

#[test]
fn only_a_login_access_token_is_ever_asked_about() {
    assert!(Companion::is_login_token(
        "authelia_at_VxmzpW5WKS3iq-QTcc7P2MK.RgODOyLEyqXPaAgfh-odoi2"
    ));
    assert!(Companion::is_login_token(
        "losos_at_VxmzpW5WKS3iq-QTcc7P2MKRgODOyLEyqXPaAgfh-od"
    ));
    assert!(!Companion::is_login_token("authelia_rt_abc.def"));
    assert!(!Companion::is_login_token("losos_rt_abc"));
    assert!(!Companion::is_login_token("losos_pat_0a1b2c3d_x"));
    assert!(!Companion::is_login_token("authelia_at_a&token=b"));
    assert!(!valid_host("box.local\r\nX-Evil: 1"));
    assert!(valid_host("192.168.1.20"));
    assert!(valid_host("mattbox.local:8443"));
}

/// A LosOS Login that answers introspection from a table, counting the
/// questions, to see the minute's memory at work.
#[test]
fn an_answer_is_kept_and_asked_again_once_it_runs_out() {
    use std::io::{BufRead, Read};
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap().to_string();
    let asked = std::sync::Arc::new(Mutex::new(Vec::<String>::new()));
    let seen = asked.clone();
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let mut stream = stream.unwrap();
            let mut reader = BufReader::new(stream.try_clone().unwrap());
            let mut head = String::new();
            let mut length = 0;
            loop {
                let mut line = String::new();
                reader.read_line(&mut line).unwrap();
                if let Some(v) = line.to_ascii_lowercase().strip_prefix("content-length:") {
                    length = v.trim().parse().unwrap();
                }
                head.push_str(&line);
                if line == "\r\n" {
                    break;
                }
            }
            let mut body = vec![0; length];
            reader.read_exact(&mut body).unwrap();
            seen.lock()
                .unwrap()
                .push(format!("{head}{}", String::from_utf8(body).unwrap()));
            let exp = chrono::Utc::now().timestamp() + 3600;
            let answer = json!({
                "active": true, "client_id": "losos-companion",
                "exp": exp, "username": "matus",
            })
            .to_string();
            write!(
                    stream,
                    "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{answer}",
                    answer.len()
                )
                .unwrap();
        }
    });
    let c = Companion {
        login: addr,
        secret: Some("s3cret".into()),
        kept: Mutex::new(HashMap::new()),
    };
    let token = "authelia_at_abc.def";
    assert_eq!(c.check(token, "mattbox.local").unwrap().person, "matus");
    assert_eq!(c.check(token, "mattbox.local").unwrap().person, "matus");
    assert_eq!(asked.lock().unwrap().len(), 1, "the second call is kept");
    let first = asked.lock().unwrap()[0].clone();
    assert!(first.starts_with("POST /auth/api/oidc/introspection HTTP/1.1\r\n"));
    assert!(first.contains("X-Forwarded-Host: mattbox.local\r\n"));
    assert!(first.contains("X-Forwarded-Proto: https\r\n"));
    // lososd:s3cret
    assert!(first.contains("Authorization: Basic bG9zb3NkOnMzY3JldA==\r\n"));
    assert!(first.ends_with("token=authelia_at_abc.def&token_type_hint=access_token"));
    // Another address is another question: the token is bound to where
    // it was issued.
    c.check(token, "192.168.1.20").unwrap();
    assert_eq!(asked.lock().unwrap().len(), 2);
    // Run out the minute.
    for (_, until) in c.kept.lock().unwrap().values_mut() {
        *until = Instant::now();
    }
    c.check(token, "mattbox.local").unwrap();
    assert_eq!(asked.lock().unwrap().len(), 3);
}
