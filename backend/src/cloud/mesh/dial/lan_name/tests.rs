use tokio::net::{TcpListener, UnixListener};

use super::*;

/// A name service that gives `answer` to one question and returns it.
async fn ask(answer: &'static str) -> (Result<Vec<SocketAddr>>, String) {
    let folder = tempfile::tempdir().unwrap();
    let names = LanName {
        socket: folder.path().join("resolve"),
    };
    let listener = UnixListener::bind(&names.socket).unwrap();
    let service = tokio::spawn(async move {
        let (stream, _) = listener.accept().await.unwrap();
        let mut stream = BufReader::new(stream);
        let mut question = Vec::new();
        stream.read_until(0, &mut question).await.unwrap();
        stream.write_all(answer.as_bytes()).await.unwrap();
        String::from_utf8(question).unwrap()
    });
    let found = names.addresses("labbox.local", 443).await;
    (found, service.await.unwrap())
}

#[tokio::test]
async fn asks_for_ipv4_and_reads_the_address() {
    let (found, question) = ask(concat!(
        r#"{"parameters":{"addresses":[{"ifindex":3,"family":2,"address":[192,168,77,1]}],"#,
        r#""name":"labbox.local","flags":1}}"#,
        "\0"
    ))
    .await;
    assert_eq!(found.unwrap(), ["192.168.77.1:443".parse().unwrap()]);
    assert!(question.contains(r#""family":2"#), "{question}");
    assert!(question.contains(r#""name":"labbox.local""#), "{question}");
}

#[tokio::test]
async fn a_name_nobody_has_finds_nothing() {
    let (found, _) = ask(concat!(
        r#"{"error":"io.systemd.Resolve.NoNameServers","parameters":{}}"#,
        "\0"
    ))
    .await;
    assert_eq!(found.unwrap(), []);
}

#[tokio::test]
async fn an_answer_cut_short_is_an_error() {
    let (found, _) = ask(r#"{"parameters":{"#).await;
    assert!(found.is_err());
}

#[tokio::test]
async fn without_the_service_the_system_lookup_is_used() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    let names = LanName {
        socket: "/nowhere/resolve".into(),
    };
    assert!(names.connect("127.0.0.1", port).await.is_ok());
    assert!(LanName::is_local("Labbox.local."));
    assert!(!LanName::is_local("local.example"));
}
