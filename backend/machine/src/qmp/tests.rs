use super::Qmp;
use tokio::io::{AsyncBufReadExt as _, AsyncWriteExt as _, BufReader};

#[tokio::test]
async fn a_running_guest_is_well_and_an_event_does_not_confuse_it() {
    let socket = std::env::temp_dir().join(format!("losos-qmp-{}", std::process::id()));
    let _ = std::fs::remove_file(&socket);
    let listener = tokio::net::UnixListener::bind(&socket).expect("a socket");
    tokio::spawn(async move {
        let (stream, _) = listener.accept().await.expect("a caller");
        let (read, mut write) = stream.into_split();
        let mut lines = BufReader::new(read).lines();
        write.write_all(b"{\"QMP\":{}}\n").await.expect("hello");
        lines.next_line().await.expect("capabilities");
        let two = b"{\"event\":\"RESUME\"}\n{\"return\":{}}\n";
        write.write_all(two).await.expect("ready");
        let asked = lines.next_line().await.expect("a line").expect("asked");
        assert!(asked.contains("query-status"), "{asked}");
        let state = b"{\"return\":{\"running\":true}}\n";
        write.write_all(state).await.expect("the state");
    });
    Qmp::running(&socket).await.expect("running");
    std::fs::remove_file(&socket).expect("cleaned up");
    Qmp::running(&socket).await.expect_err("no machine");
}
