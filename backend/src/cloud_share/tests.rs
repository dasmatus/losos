use super::*;
use crate::fake::FakeLosos;
use crate::people::{ADMINS, LOCKED, TWO_FACTOR};

fn basic(name: &str, password: &str) -> String {
    format!(
        "Basic {}",
        crate::signin::base64(format!("{name}:{password}").as_bytes())
    )
}

fn people() -> (assert_fs::TempDir, People) {
    let dir = assert_fs::TempDir::new().unwrap();
    let p = People::new(dir.path().join("users.yml"), None);
    p.add(
        "matus",
        "Matus",
        "",
        &Secret::new("Owner-Long-Password-1"),
        &[ADMINS, OWNER],
    )
    .unwrap();
    p.add(
        "eva",
        "Eva",
        "",
        &Secret::new("Eva-Long-Password-3"),
        &["losos-viewers"],
    )
    .unwrap();
    (dir, p)
}

#[test]
fn base64_round_trips_with_and_without_padding() {
    for text in ["", "a", "ab", "abc", "matus:pass word:with colon"] {
        let encoded = crate::signin::base64(text.as_bytes());
        assert_eq!(
            base64_decode(&encoded).unwrap(),
            text.as_bytes(),
            "{text:?}"
        );
    }
    assert_eq!(base64_decode("YQ"), None);
    assert_eq!(base64_decode("Y=Q="), None);
    assert_eq!(base64_decode("YQ*="), None);
}

#[test]
fn only_basic_with_a_sign_in_name_is_read() {
    assert_eq!(
        basic_credentials(&basic("eva", "a:b")),
        Some(("eva".into(), "a:b".into()))
    );
    assert_eq!(basic_credentials(&basic("Eva", "x")), None);
    assert_eq!(basic_credentials(&basic("notshared", "x")), None);
    assert_eq!(basic_credentials(&basic("eva", "")), None);
    assert_eq!(basic_credentials("Bearer abc"), None);
    assert_eq!(basic_credentials("Basic !!!!"), None);
}

#[test]
fn app_passwords_are_recognised_by_shape() {
    assert!(is_app_password(&"aB3".repeat(24)));
    assert!(is_app_password("abcde-FGHIJ-12345-klmno-PQRST"));
    assert!(!is_app_password("Eva-Long-Password-3"));
    assert!(!is_app_password(&"a".repeat(71)));
    assert!(!is_app_password("abcde-FGHIJ-12345-klmno"));
}

#[test]
fn the_owner_is_vouched_for_without_a_trip_to_losos_cloud() {
    let (_d, p) = people();
    let share = Share::default();
    let mut b = FakeLosos::default();
    let now = Instant::now();
    let auth = basic("matus", "Owner-Long-Password-1");
    match share.answer(&p, &mut b, Some(&auth), now) {
        Answer::Person(person) => assert_eq!(person.name, "matus"),
        Answer::Nobody => panic!("the share answered nobody"),
    }
    assert!(b.cloud_calls.is_empty(), "{:?}", b.cloud_calls);
}

#[test]
fn anyone_else_arrives_in_losos_cloud_once() {
    let (_d, p) = people();
    let share = Share::default();
    let mut b = FakeLosos::default();
    b.cloud_answers.push_back((303, Vec::new()));
    let now = Instant::now();
    let auth = basic("eva", "Eva-Long-Password-3");
    assert!(matches!(
        share.answer(&p, &mut b, Some(&auth), now),
        Answer::Person(_)
    ));
    assert!(matches!(
        share.answer(&p, &mut b, Some(&auth), now),
        Answer::Person(_)
    ));
    assert_eq!(b.cloud_calls, ["arrive eva"]);
}

#[test]
fn everything_else_goes_on_to_losos_cloud_as_it_came() {
    let (_d, p) = people();
    let share = Share::default();
    let mut b = FakeLosos::default();
    let now = Instant::now();
    for auth in [
        None,
        Some(basic("eva", "wrong password")),
        Some(basic("nobody", "Eva-Long-Password-3")),
        Some(basic("eva", &"aB3".repeat(24))),
        Some("Bearer token".to_string()),
    ] {
        assert_eq!(
            share.answer(&p, &mut b, auth.as_deref(), now),
            Answer::Nobody,
            "{auth:?}"
        );
    }
}

#[test]
fn a_password_alone_does_not_open_the_share_past_a_second_step_or_a_hold() {
    let (_d, p) = people();
    let share = Share::default();
    let mut b = FakeLosos::default();
    let now = Instant::now();
    // A password made here, not written in: CodeQL reads a literal
    // that reaches the hash as a hard-coded secret.
    let mut rng = rand::thread_rng();
    let password: String = [b'A'..=b'Z', b'a'..=b'z', b'0'..=b'9', b'!'..=b'/']
        .iter()
        .cycle()
        .take(16)
        .map(|range| char::from(rand::Rng::gen_range(&mut rng, range.clone())))
        .collect();
    p.set_password("eva", &Secret::new(&password)).unwrap();
    let auth = basic("eva", &password);
    let mark = |marks: Vec<&'static str>| {
        p.set_marks(&[("eva".to_string(), marks)].into_iter().collect())
            .unwrap();
    };
    for marks in [vec![TWO_FACTOR], vec![LOCKED], vec![TWO_FACTOR, LOCKED]] {
        mark(marks.clone());
        assert_eq!(
            share.answer(&p, &mut b, Some(&auth), now),
            Answer::Nobody,
            "{marks:?}"
        );
    }
    assert!(b.cloud_calls.is_empty(), "{:?}", b.cloud_calls);
    mark(Vec::new());
    b.cloud_answers.push_back((303, Vec::new()));
    assert!(matches!(
        share.answer(&p, &mut b, Some(&auth), now),
        Answer::Person(_)
    ));
}

#[test]
fn a_remembered_password_stops_working_when_it_is_changed() {
    let (_d, p) = people();
    let share = Share::default();
    let mut b = FakeLosos::default();
    let now = Instant::now();
    let auth = basic("matus", "Owner-Long-Password-1");
    assert!(matches!(
        share.answer(&p, &mut b, Some(&auth), now),
        Answer::Person(_)
    ));
    p.set_password("matus", &Secret::new("Owner-New-Password-2"))
        .unwrap();
    assert_eq!(share.answer(&p, &mut b, Some(&auth), now), Answer::Nobody);
    let new = basic("matus", "Owner-New-Password-2");
    assert!(matches!(
        share.answer(&p, &mut b, Some(&new), now),
        Answer::Person(_)
    ));
}

#[test]
fn a_name_guessed_at_is_not_checked_until_its_window_ends() {
    let (_d, p) = people();
    let share = Share::default();
    let mut b = FakeLosos::default();
    let now = Instant::now();
    for _ in 0..12 {
        share.answer(&p, &mut b, Some(&basic("matus", "guess")), now);
    }
    let right = basic("matus", "Owner-Long-Password-1");
    assert_eq!(share.answer(&p, &mut b, Some(&right), now), Answer::Nobody);
    let later = now + Duration::from_secs(600);
    assert!(matches!(
        share.answer(&p, &mut b, Some(&right), later),
        Answer::Person(_)
    ));
}
