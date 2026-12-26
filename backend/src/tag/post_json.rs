//! One JSON POST through curl. The body goes to curl on stdin, never as an
//! argument any process on the box could read in `/proc`, and the answer is
//! read up to a size its caller names.

use std::io::{Read, Write};
use std::process::{Child, Command, Stdio};

use serde_json::Value;

/// The request, before it is sent.
pub(super) struct PostJson {
    curl: Command,
    body: Vec<u8>,
}

impl PostJson {
    /// `body` for `url`, given up after `most_secs`.
    pub(super) fn new(url: &str, body: &Value, most_secs: u64) -> Self {
        let mut curl = Command::new("curl");
        curl.args(["-fsS", "--max-time", &most_secs.to_string()])
            .args(["-X", "POST", "-H", "Content-Type: application/json"])
            .args(["--data-binary", "@-", url]);
        PostJson {
            curl,
            body: body.to_string().into_bytes(),
        }
    }

    /// curl itself, for the options only one caller needs.
    pub(super) fn curl(&mut self) -> &mut Command {
        &mut self.curl
    }

    /// Start curl and hand it the body. curl reads all of it before it
    /// connects, so this cannot block on a full pipe the other way.
    pub(super) fn start(&mut self) -> Result<Child, String> {
        self.curl
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        let mut child = self.curl.spawn().map_err(|e| e.to_string())?;
        let taken = child
            .stdin
            .take()
            .map_or(Ok(()), |mut stdin| stdin.write_all(&self.body));
        if let Err(why) = taken {
            Self::stop(&mut child);
            return Err(format!("it did not take the request: {why}"));
        }
        Ok(child)
    }

    /// Send it and read the answer, refusing one of more than `most` bytes.
    pub(super) fn answer(&mut self, most: usize) -> Result<Vec<u8>, String> {
        let mut child = self.start()?;
        let mut answer = Vec::new();
        let room = u64::try_from(most).unwrap_or(u64::MAX).saturating_add(1);
        let read = child
            .stdout
            .take()
            .map_or(Ok(0), |out| out.take(room).read_to_end(&mut answer));
        if read.is_err() || answer.len() > most {
            Self::stop(&mut child);
            return Err(read.map_or_else(|e| e.to_string(), |_| "the answer is too long".into()));
        }
        Self::finished(child).map(|()| answer)
    }

    /// Wait for curl; what it said when it failed.
    pub(super) fn finished(mut child: Child) -> Result<(), String> {
        let mut said = String::new();
        if let Some(stderr) = child.stderr.take() {
            let _ = stderr.take(4096).read_to_string(&mut said);
        }
        let status = child.wait().map_err(|e| e.to_string())?;
        if status.success() {
            return Ok(());
        }
        let said: String = said.trim().chars().take(160).collect();
        Err(format!("{status}: {said}"))
    }

    /// End curl and collect it, so that no zombie is left.
    pub(super) fn stop(child: &mut Child) {
        let _ = child.kill();
        let _ = child.wait();
    }
}

#[cfg(test)]
pub(super) mod fake_http;

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    use crate::tag::post_json::fake_http::FakeHttp;
    use serde_json::json;

    /// The arguments a process shows every other one, once it runs: ask
    /// after its request arrived, since a new process shows none yet.
    pub(crate) fn arguments(child: &Child) -> String {
        let shown = std::fs::read(format!("/proc/{}/cmdline", child.id())).unwrap();
        String::from_utf8_lossy(&shown).replace('\0', " ")
    }

    #[test]
    fn the_body_reaches_the_server_and_no_argument() {
        let server = FakeHttp::holding("{}");
        let body = json!({ "messages": [{ "content": "the tax letter" }] });
        let mut child = PostJson::new(&server.url(), &body, 5).start().unwrap();
        assert!(server.next().contains("the tax letter"));
        let shown = arguments(&child);
        assert!(shown.contains("--data-binary @-"), "{shown}");
        assert!(!shown.contains("tax letter"), "{shown}");
        PostJson::stop(&mut child);
    }

    #[test]
    fn a_question_to_the_boxs_model_is_in_no_process_arguments() {
        let server = FakeHttp::holding("data: [DONE]\n\n");
        let model = crate::tag::unsloth::Unsloth::new(&server.url(), "m").unwrap();
        let secret = "my-letter-from-the-tax-office";
        std::thread::scope(|scope| {
            let messages = [json!({ "role": "user", "content": secret })];
            scope.spawn(move || model.chat_messages(&messages, &[], &|_| {}));
            while !server.next().contains(secret) {}
            let told = std::fs::read_dir("/proc")
                .unwrap()
                .filter_map(|entry| std::fs::read(entry.ok()?.path().join("cmdline")).ok())
                .any(|shown| String::from_utf8_lossy(&shown).contains(secret));
            assert!(!told);
        });
    }

    #[test]
    fn an_answer_past_its_size_is_refused() {
        let server = FakeHttp::answering(&"x".repeat(5000));
        let send = |most| PostJson::new(&server.url(), &json!({}), 5).answer(most);
        assert_eq!(send(5000).unwrap().len(), 5000);
        assert_eq!(send(4999), Err("the answer is too long".into()));
    }

    #[test]
    fn an_endless_answer_is_cut_off_at_once() {
        let server = FakeHttp::endless();
        let started = std::time::Instant::now();
        let answer = PostJson::new(&server.url(), &json!({}), 30).answer(100_000);
        assert_eq!(answer, Err("the answer is too long".into()));
        assert!(started.elapsed().as_secs() < 20);
    }
}
