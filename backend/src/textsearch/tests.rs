use super::*;

fn s(v: &[&str]) -> Vec<String> {
    v.iter().map(|x| (*x).to_string()).collect()
}

#[test]
fn terms_keep_words_with_letters_or_digits() {
    assert_eq!(Marks::terms("  tax  -- 2025 "), s(&["tax", "2025"]));
    assert_eq!(Marks::terms("-- .."), [] as [std::string::String; 0]);
}

#[test]
fn queries_are_checked() {
    assert_eq!(validate_query(" tax ").as_deref(), Ok("tax"));
    assert!(validate_query("--").is_err());
    assert!(validate_query("a\u{7}b").is_err());
    assert!(validate_query(&"x".repeat(129)).is_err());
}

#[test]
fn marked_snippets_split_into_runs() {
    assert_eq!(
        Marks::split_marked("pay the \u{2}tax\u{3} by May"),
        s(&["pay the ", "tax", " by May"])
    );
    assert_eq!(Marks::split_marked("\u{2}Tax\u{3}"), s(&["", "Tax"]));
    assert_eq!(Marks::split_marked("no match"), s(&["no match"]));
}

#[test]
fn mark_finds_every_term_without_case() {
    assert_eq!(
        mark("let TAX = tax_rate * 2;", &s(&["tax"]), 80),
        s(&["let ", "TAX", " = ", "tax", "_rate * 2;"])
    );
    assert_eq!(
        mark("Daň z príjmu", &s(&["daň", "príj"]), 80),
        s(&["", "Daň", " z ", "príj", "mu"])
    );
}

#[test]
fn mark_cuts_long_lines_around_the_match() {
    let line = format!("{}needle{}", "a".repeat(200), "b".repeat(200));
    let runs = mark(&line, &s(&["needle"]), 40);
    assert_eq!(runs.len(), 3);
    assert!(runs[0].starts_with('…'));
    assert_eq!(runs[1], "needle");
    assert!(runs[2].ends_with('…'));
    assert!(runs.concat().chars().count() <= 42);
}

#[test]
fn capped_commands_stop_at_the_deadline() {
    let deadline = Instant::now() + Duration::from_millis(100);
    let ran = run_capped(Command::new("sleep").arg("5"), 10, deadline).unwrap();
    assert!(ran.is_none());
    let (status, out) = run_capped(
        Command::new("printf").arg("abcdef"),
        3,
        Instant::now() + Duration::from_secs(5),
    )
    .unwrap()
    .unwrap();
    assert!(status.success());
    assert_eq!(out, b"abc");
}

#[test]
fn one_query_is_served_and_asked() {
    let mut out = Vec::new();
    serve_one(
        &b"{\"q\":\" tax  rate \",\"limit\":99}\n"[..],
        &mut out,
        |t, limit| {
            assert_eq!(t, ["tax", "rate"]);
            assert_eq!(limit, MAX_HITS);
            Ok(Answer {
                hits: vec![CloudHit {
                    path: "a.txt".into(),
                    snippet: s(&["", "tax"]),
                }],
                partial: true,
            })
        },
    )
    .unwrap();
    let back: Answer<CloudHit> = serde_json::from_slice(&out).unwrap();
    assert!(back.partial);
    assert_eq!(back.hits[0].path, "a.txt");

    let mut out = Vec::new();
    serve_one(
        &b"{\"q\":\"--\",\"limit\":1}\n"[..],
        &mut out,
        |_, _| -> anyhow::Result<Answer<CloudHit>> {
            unreachable!("an invalid query is not searched")
        },
    )
    .unwrap();
    assert!(String::from_utf8(out).unwrap().contains("\"error\""));
}
