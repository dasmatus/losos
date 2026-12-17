//! A repository that asks for it gets a review from the box: the people,
//! the setting, the pull request and the first review.

use super::*;
use serde_json::Value;

/// The box with its stand-in model, the scratch folder and the two people.
pub(crate) struct Bot {
    pub(crate) s: Server,
    pub(crate) dir: PathBuf,
    pub(crate) asked: Arc<Mutex<Vec<Value>>>,
    pub(crate) owner: String,
    pub(crate) jana_token: String,
    pub(crate) jana: String,
}

impl Bot {
    /// A box with the owner's repository `app`, Jana a collaborator on it.
    fn start() -> Self {
        let dir = scratch("review");
        let asked = Arc::new(Mutex::new(Vec::new()));
        let ollama = stand_in(asked.clone());
        let s = start(&dir, Some(&format!("http://127.0.0.1:{ollama}")));
        let owner = format!("token {}", account(&s, "notshared", true));
        let jana_token = account(&s, "jana", false);
        let jana = format!("token {jana_token}");
        let bot = Bot {
            s,
            dir,
            asked,
            owner,
            jana_token,
            jana,
        };
        let (status, body) = http(
            bot.s.port,
            "POST",
            "/api/v1/user/repos",
            Some(&bot.owner),
            Some(r#"{"name":"app","private":true,"auto_init":true}"#),
        );
        assert_eq!(status, 201, "{body}");
        let off = json(&body)["ai_review"].clone();
        assert_eq!(off, false, "off until someone turns it on");
        let write = Some(r#"{"permission":"write"}"#);
        let (status, _) = bot.api("PUT", "/collaborators/jana", &bot.owner, write);
        assert!(status == 204 || status == 200, "{status}");
        bot
    }

    /// A call to the repository's API, its answer as JSON.
    pub(crate) fn api(
        &self,
        method: &str,
        path: &str,
        auth: &str,
        body: Option<&str>,
    ) -> (u16, Value) {
        let (status, text) = http(
            self.s.port,
            method,
            &format!("/api/v1/repos/notshared/app{path}"),
            Some(auth),
            body,
        );
        (status, json(&text))
    }

    /// The reviewer's reviews of pull request `number`, once there are `reviews`.
    pub(crate) fn wait_done(&self, number: i64, reviews: usize) -> Vec<Value> {
        let deadline = Instant::now() + Duration::from_secs(30);
        loop {
            let path = format!("/pulls/{number}/reviews");
            let (_, doc) = self.api("GET", &path, &self.jana, None);
            let by_bot = doc
                .as_array()
                .map(|all| {
                    all.iter()
                        .filter(|review| review["user"]["login"] == "losos-reviewer")
                        .cloned()
                        .collect::<Vec<_>>()
                })
                .unwrap_or_default();
            if by_bot.len() >= reviews {
                return by_bot;
            }
            assert!(Instant::now() < deadline, "no review came: {doc}");
            std::thread::sleep(Duration::from_millis(100));
        }
    }

    /// Only the repository's administrators turn it on.
    fn turn_on(&self) {
        let on = Some(r#"{"enabled":true}"#);
        let (status, _) = self.api("PUT", "/ai-review", &self.jana, on);
        assert_eq!(status, 403);
        let (status, setting) = self.api("PUT", "/ai-review", &self.owner, on);
        assert_eq!(status, 200, "{setting}");
        assert_eq!(setting["enabled"], true);
        assert_eq!(setting["available"], true);
        assert_eq!(setting["model"], "qwen2.5-coder:1.5b");
        let (_, setting) = self.api("GET", "/ai-review", &self.jana, None);
        assert_eq!(setting["canChange"], false);
    }

    /// Jana pushes a branch and opens a pull request: its number, its head
    /// and her clone.
    fn open(&self) -> (i64, String, PathBuf) {
        let url = format!(
            "http://jana:{}@127.0.0.1:{}/notshared/app.git",
            self.jana_token, self.s.port
        );
        git(&self.dir, &["clone", "-q", &url, "work"]);
        let work = self.dir.join("work");
        git(&work, &["checkout", "-q", "-b", "backup"]);
        std::fs::write(work.join("backup.py"), BACKUP).unwrap();
        std::fs::write(work.join("BACKUP.md"), "Runs every night.\n").unwrap();
        git(&work, &["add", "."]);
        git(&work, &["commit", "-qm", "Back up the data folder"]);
        git(&work, &["push", "-q", "-u", "origin", "backup"]);
        let (status, pr) = self.api(
            "POST",
            "/pulls",
            &self.jana,
            Some(r#"{"title":"Back up the data folder","head":"backup","base":"main"}"#),
        );
        assert_eq!(status, 201, "{pr}");
        let head = pr["head"]["sha"].as_str().unwrap().to_string();
        (pr["number"].as_i64().unwrap(), head, work)
    }

    /// The first review: an overview, and it never approves.
    fn first_review(&self, number: i64) {
        let reviews = self.wait_done(number, 1);
        let review = &reviews[0];
        assert_eq!(review["state"], "commented", "it never approves");
        let is_bot = review["user"]["is_bot"].clone();
        assert_eq!(is_bot, true, "the pages mark it as the bot");
        assert_eq!(review["user"]["full_name"], "LosOS Reviewer");
        let body = review["body"].as_str().unwrap();
        assert!(body.starts_with("## Pull request overview"), "{body}");
        let said = [
            "Adds a nightly backup of the data folder and documents it.",
            "looked at 2 of 2 changed files and left 2 comments",
            "| `backup.py` | Adds a backup that copies",
        ];
        for sentence in said {
            assert!(body.contains(sentence), "{body}");
        }
        assert!(body.contains("Reviewed on this box by qwen2.5-coder:1.5b"));
    }
}

#[test]
fn a_repository_that_asks_for_it_gets_a_review_from_the_box() {
    let bot = Bot::start();
    bot.turn_on();
    let (number, head, work) = bot.open();
    bot.first_review(number);
    let first = bot.line_comments(number);
    bot.checks(number, &head);
    bot.answered(number, first);
    bot.again(number, &work);
    bot.turned_off(number, &work);
}
