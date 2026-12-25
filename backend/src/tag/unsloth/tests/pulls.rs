use super::*;

/// A fake Ollama on loopback: answers each request from `routes`
/// (path -> JSON) and records the paths it was asked.
fn fake_ollama(
    routes: Vec<(&'static str, String)>,
) -> (String, std::sync::Arc<std::sync::Mutex<Vec<String>>>) {
    use std::io::{Read, Write};
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    let seen = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let log = seen.clone();
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut s) = stream else { break };
            let mut buf = [0u8; 8192];
            let n = s.read(&mut buf).unwrap_or(0);
            let head = String::from_utf8_lossy(&buf[..n]).to_string();
            let path = head.split_whitespace().nth(1).unwrap_or("").to_string();
            log.lock().unwrap().push(path.clone());
            let body = routes
                .iter()
                .find(|(p, _)| *p == path)
                .map_or("{}".to_string(), |(_, b)| b.clone());
            let _ = write!(s, "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len());
        }
    });
    (base, seen)
}

/// Serialises tests that read or write `LOSOS_AI_*`; test threads
/// share one process environment.
fn env_lock() -> std::fs::File {
    let file = std::env::temp_dir().join(format!("losos-ai-env-{}", std::process::id()));
    let held = std::fs::File::create(file).expect("a lock file");
    held.lock().expect("the lock");
    held
}

fn restore_env(key: &str, old: Option<String>) {
    match old {
        Some(v) => std::env::set_var(key, v),
        None => std::env::remove_var(key),
    }
}

fn wait_for_pulls(seen: &std::sync::Mutex<Vec<String>>, n: usize) {
    for _ in 0..200 {
        if pulls(seen) >= n {
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
}

#[test]
fn a_held_model_is_not_pulled() {
    let (base, seen) = fake_ollama(vec![(
        "/api/tags",
        r#"{"models":[{"name":"gemma3:1b"}]}"#.into(),
    )]);
    let held = Unsloth::new(&base, "gemma3:1b").unwrap();
    held.ensure_model(&|_| {}).unwrap();
    std::thread::sleep(std::time::Duration::from_millis(100));
    assert_eq!(pulls(&seen), 0);
}

#[test]
fn a_missing_model_is_pulled_in_the_background_and_the_ask_told_to_wait() {
    let _env = env_lock();
    let (base, seen) = fake_ollama(vec![
        ("/api/tags", r#"{"models":[]}"#.into()),
        ("/api/pull", r#"{"status":"success"}"#.into()),
    ]);
    let missing = Unsloth::new(&base, "qwen3.5:2b").unwrap();
    let said = std::cell::RefCell::new(Vec::new());
    let err = missing
        .ensure_model(&|s| said.borrow_mut().push(s.to_string()))
        .unwrap_err();
    assert!(err.contains("fetching qwen3.5:2b"), "{err}");
    assert_eq!(said.borrow().len(), 1);
    wait_for_pulls(&seen, 1);
    assert_eq!(pulls(&seen), 1);
}

#[test]
fn a_failed_pull_is_tried_again_on_a_later_ask() {
    let _env = env_lock();
    let (base, seen) = fake_ollama(vec![
        ("/api/tags", r#"{"models":[]}"#.into()),
        (
            "/api/pull",
            r#"{"error":"pull model manifest: file does not exist"}"#.into(),
        ),
    ]);
    let u = Unsloth::new(&base, "nope:1b").unwrap();
    assert!(u.ensure_model(&|_| {}).is_err());
    wait_for_pulls(&seen, 1);
    std::thread::sleep(std::time::Duration::from_millis(100));
    assert!(u.ensure_model(&|_| {}).is_err());
    wait_for_pulls(&seen, 2);
    assert_eq!(pulls(&seen), 2);
}

#[test]
fn a_blocked_master_switch_starts_no_pull() {
    let _env = env_lock();
    let old_disable = std::env::var("LOSOS_AI_DISABLE").ok();
    let old_tag = std::env::var("LOSOS_AI_TAG").ok();
    std::env::set_var("LOSOS_AI_DISABLE", "1");
    std::env::remove_var("LOSOS_AI_TAG");

    let (base, seen) = fake_ollama(vec![
        ("/api/tags", r#"{"models":[]}"#.into()),
        ("/api/pull", r#"{"status":"success"}"#.into()),
    ]);
    let missing = Unsloth::new(&base, "qwen3.5:2b").unwrap();
    let err = missing.ensure_model(&|_| {}).unwrap_err();
    assert!(err.contains("AI is switched off"), "{err}");
    std::thread::sleep(std::time::Duration::from_millis(200));
    assert_eq!(pulls(&seen), 0);
    // `start_pull` checks too, so no thread can pull while blocked.
    assert!(!missing.start_pull());
    std::thread::sleep(std::time::Duration::from_millis(200));
    assert_eq!(pulls(&seen), 0);

    restore_env("LOSOS_AI_DISABLE", old_disable);
    restore_env("LOSOS_AI_TAG", old_tag);
}

#[test]
fn a_blocked_tag_toggle_starts_no_pull() {
    let _env = env_lock();
    let old_disable = std::env::var("LOSOS_AI_DISABLE").ok();
    let old_tag = std::env::var("LOSOS_AI_TAG").ok();
    std::env::set_var("LOSOS_AI_DISABLE", "0");
    std::env::set_var("LOSOS_AI_TAG", "0");

    let (base, seen) = fake_ollama(vec![
        ("/api/tags", r#"{"models":[]}"#.into()),
        ("/api/pull", r#"{"status":"success"}"#.into()),
    ]);
    let missing = Unsloth::new(&base, "qwen3.5:2b").unwrap();
    let err = missing.ensure_model(&|_| {}).unwrap_err();
    assert!(err.contains("AI is switched off"), "{err}");
    std::thread::sleep(std::time::Duration::from_millis(200));
    assert_eq!(pulls(&seen), 0);
    assert!(!missing.start_pull());

    restore_env("LOSOS_AI_DISABLE", old_disable);
    restore_env("LOSOS_AI_TAG", old_tag);
}

#[test]
fn capabilities_come_from_ollama() {
    let (base, _) = fake_ollama(vec![(
        "/api/show",
        r#"{"capabilities":["completion","tools","thinking"]}"#.into(),
    )]);
    let u = Unsloth::new(&base, "qwen3.5:0.8b").unwrap();
    assert_eq!(u.capabilities(), Capabilities::new(true, true));
    assert!(u.supports_tools());
    let (base, _) = fake_ollama(vec![(
        "/api/show",
        r#"{"capabilities":["completion"]}"#.into(),
    )]);
    let u = Unsloth::new(&base, "gemma3:1b").unwrap();
    assert!(!u.supports_tools());
}

#[test]
fn a_stream_with_such_an_index_ends_the_request() {
    let delta = json!({ "choices": [{ "delta": { "tool_calls": [{ "index": 1_000_000 }] } }] });
    let server = FakeHttp::answering(&format!("data: {delta}\n\ndata: [DONE]\n\n"));
    let model = Unsloth::new(&server.url(), "m").unwrap();
    let messages = [json!({ "role": "user", "content": "hi" })];
    let refused = model.chat_messages(&messages, &[], &|_| {}).unwrap_err();
    assert!(refused.contains("too many tools"), "{refused}");
}
