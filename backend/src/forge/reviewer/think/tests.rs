use super::super::model::Ollama;
use losos_forge_core::reviewer::model::Config;
use std::fmt::Write as _;
use std::io::Write;
use std::os::unix::fs::PermissionsExt;

/// A `curl` that answers each request with the next of `replies`, a
/// streamed reply each, and keeps the bodies it was sent.
struct Stand {
    dir: tempfile::TempDir,
}

impl Stand {
    fn new(replies: &[&[&str]]) -> Stand {
        let dir = tempfile::tempdir().expect("a temporary directory");
        let mut script = String::from("#!/bin/sh\nn=$(ls \"$(dirname \"$0\")\"/body-* 2>/dev/null | wc -l)\ncat > \"$(dirname \"$0\")/body-$n\"\ncase $n in\n");
        for (index, lines) in replies.iter().enumerate() {
            let _ = write!(
                script,
                "{index}) cat <<'EOF'
{}
EOF
;;
",
                lines.join(
                    "
"
                )
            );
        }
        script.push_str("esac\n");
        let path = dir.path().join("curl");
        let mut file = std::fs::File::create(&path).expect("the stand-in");
        file.write_all(script.as_bytes()).expect("written");
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755))
            .expect("executable");
        Stand { dir }
    }

    fn config(&self) -> Ollama {
        self.config_thinking(true)
    }

    fn config_thinking(&self, thinking: bool) -> Ollama {
        Ollama::new(
            Config::build()
                .url("http://127.0.0.1:11434".into())
                .model("qwen3.5:0.8b".into())
                .context(12288)
                .curl(self.dir.path().join("curl").to_string_lossy().into_owned())
                .thinking(thinking)
                .done(),
        )
    }

    fn body(&self, index: usize) -> serde_json::Value {
        let text =
            std::fs::read_to_string(self.dir.path().join(format!("body-{index}"))).expect("a body");
        serde_json::from_str(&text).expect("JSON")
    }
}

fn thought(text: &str) -> String {
    serde_json::json!({ "message": { "content": "", "thinking": text }, "done": false }).to_string()
}

fn said(text: &str, done: bool) -> String {
    serde_json::json!({ "message": { "content": text }, "done": done }).to_string()
}

#[test]
fn the_model_thinks_first_and_its_answer_is_kept() {
    let lines = [
        thought("Two steps. "),
        said("- Dig the bed\n- Sow the seeds", false),
        said("", true),
    ];
    let refs: Vec<&str> = lines.iter().map(String::as_str).collect();
    let stand = Stand::new(&[&refs]);
    let answer = stand
        .config()
        .answer("sys", "Task: plant", 200)
        .expect("an answer");
    assert_eq!(answer, "- Dig the bed\n- Sow the seeds");
    let body = stand.body(0);
    assert_eq!(body["think"], true);
    assert_eq!(body["stream"], true);
    assert_eq!(body["options"]["presence_penalty"], 1.5);
}

#[test]
fn reasoning_that_loops_is_asked_again_without_it_and_a_repeat_is_cut() {
    let loop_line = thought("I should list the steps for the task now. ");
    let first = [loop_line.as_str(), loop_line.as_str(), loop_line.as_str()];
    let answer_lines = [
        said("I'm ready to answer with a few short steps. ", false),
        said("I'm ready to answer with a few short steps. ", false),
        said("", true),
    ];
    let second: Vec<&str> = answer_lines.iter().map(String::as_str).collect();
    let stand = Stand::new(&[&first, &second]);
    let answer = stand
        .config()
        .answer("sys", "Task: plant", 200)
        .expect("an answer");
    assert_eq!(answer, "I'm ready to answer with a few short steps.");
    assert_eq!(stand.body(0)["think"], true);
    assert_eq!(stand.body(1)["think"], false);
}

#[test]
fn no_answer_at_all_is_an_error() {
    let lines = [said("", true)];
    let refs: Vec<&str> = lines.iter().map(String::as_str).collect();
    let stand = Stand::new(&[&refs, &refs]);
    assert!(stand.config().answer("sys", "Task: plant", 200).is_err());
}

#[test]
fn with_thinking_off_the_model_answers_at_once() {
    let lines = [said("- Dig the bed", false), said("", true)];
    let refs: Vec<&str> = lines.iter().map(String::as_str).collect();
    let stand = Stand::new(&[&refs]);
    let answer = stand
        .config_thinking(false)
        .answer("sys", "Task: plant", 200)
        .expect("an answer");
    assert_eq!(answer, "- Dig the bed");
    assert_eq!(stand.body(0)["think"], false);
}
