//! `review-diff`: the diff on stdin reviewed by the box's code model, as
//! LosOS Reviewer would review a pull request.

use losos_ctl::forge::reviewer::model::Ollama;
use losos_forge_core::reviewer::patch::File;
use losos_forge_core::reviewer::review::{Ask, Review};
use std::path::PathBuf;

/// The model, writing down what it was asked and what it said.
pub(crate) struct Recording {
    model: Ollama,
    log: Option<std::sync::Mutex<std::fs::File>>,
}

impl Ask for Recording {
    type Error = anyhow::Error;

    fn ask(&self, system: &str, user: &str, max_tokens: u32) -> anyhow::Result<String> {
        let started = std::time::Instant::now();
        let reply = self.model.reply(system, user, max_tokens, false)?;
        if let Some(log) = &self.log {
            use std::io::Write;
            let line = serde_json::json!({
                "system": system, "user": user, "answer": reply.text(),
                "promptTokens": reply.prompt_tokens(), "answerTokens": reply.answer_tokens(),
                "seconds": started.elapsed().as_secs_f64(),
            });
            writeln!(
                log.lock()
                    .unwrap_or_else(std::sync::PoisonError::into_inner),
                "{line}"
            )?;
        }
        Ok(reply.text().clone())
    }
}

impl Recording {
    /// Review the diff on stdin and print the review; with `record`, every
    /// question and answer as JSON lines too.
    pub(crate) fn review(title: &str, record: Option<PathBuf>) -> anyhow::Result<()> {
        let model = Ollama::from_env()
            .ok_or_else(|| anyhow::anyhow!("set LOSOS_REVIEWER_URL and LOSOS_REVIEWER_MODEL"))?;
        let mut diff = String::new();
        std::io::Read::read_to_string(&mut std::io::stdin(), &mut diff)?;
        let ask = Recording {
            log: record
                .map(|p| std::fs::File::create(p).map(std::sync::Mutex::new))
                .transpose()?,
            model: model.clone(),
        };
        let out = Review::run(&ask, title, &File::all(&diff), &mut |done, total| {
            eprintln!("reviewed {done} of {total} files");
            true
        })?;
        println!("{}\n", out.body(model.config().model(), false));
        for c in out.comments() {
            let from = if c.from_check() { "check" } else { "model" };
            println!("--- {}:{} ({from})\n{}\n", c.path(), c.line(), c.body());
        }
        Ok(())
    }
}
