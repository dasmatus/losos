use super::*;

#[test]
fn clean_keeps_dns_names_once_in_lowercase() {
    assert_eq!(
        clean(vec![
            "Box.Example.".to_string(),
            "box.example".to_string(),
            "../etc/passwd".to_string(),
            "a b".to_string(),
            String::new(),
            "x.example".to_string(),
        ]),
        vec!["box.example".to_string(), "x.example".to_string()]
    );
}

#[test]
fn clean_caps_the_list() {
    let many = (0..200).map(|n| format!("n{n}.example"));
    assert_eq!(clean(many).len(), MAX_NAMES);
}

#[test]
fn an_answer_without_names_is_none() {
    assert_eq!(names_from_answer(None), None);
    assert_eq!(names_from_answer(Some("")), None);
    assert_eq!(names_from_answer(Some(r#"{"hidden":{}}"#)), None);
    assert_eq!(names_from_answer(Some(r#"{"names":[]}"#)), None);
    assert_eq!(
        names_from_answer(Some(r#"{"names":["B.example","a.example","bad name"]}"#)),
        Some(vec!["a.example".to_string(), "b.example".to_string()])
    );
}

#[tokio::test]
async fn the_ready_file_tells_passthrough_from_none() {
    let dir = std::env::temp_dir().join(format!("losos-tls-ready-{}", std::process::id()));
    tokio::fs::create_dir_all(&dir).await.unwrap();
    let file = dir.join("ready");
    let path = file.to_str().unwrap();
    assert_eq!(read_ready(Some(path)).await, None);
    assert_eq!(read_ready(None).await, None);
    tokio::fs::write(&file, "").await.unwrap();
    assert_eq!(read_ready(Some(path)).await, Some(Vec::new()));
    tokio::fs::write(&file, "box.example\nnot a name\n")
        .await
        .unwrap();
    assert_eq!(
        read_ready(Some(path)).await,
        Some(vec!["box.example".to_string()])
    );
}

#[tokio::test]
async fn names_are_written_only_when_an_answer_has_some() {
    let dir = std::env::temp_dir().join(format!("losos-tls-names-{}", std::process::id()));
    let _ = tokio::fs::remove_dir_all(&dir).await;
    let file = dir.join("sub/names");
    let path = file.to_str().unwrap();
    record_names(path, Some(r#"{"names":["b.example","a.example"]}"#))
        .await
        .unwrap();
    assert_eq!(
        tokio::fs::read_to_string(&file).await.unwrap(),
        "a.example\nb.example\n"
    );
    record_names(path, None).await.unwrap();
    record_names(path, Some("{}")).await.unwrap();
    assert_eq!(
        tokio::fs::read_to_string(&file).await.unwrap(),
        "a.example\nb.example\n"
    );
}
