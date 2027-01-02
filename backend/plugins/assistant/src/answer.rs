//! One ask answered: streamed from Ollama into the cache, the model
//! reasoning first where the owner allows it, asked again without when it runs away,
//! and the answer cut where it begins to repeat (`losos_ai_guard`).

use crate::model::{Ask, Kept};
use crate::{context, env_flag, model_name, save, stop_key, WRITE_EVERY_MS};
use alloc::string::{String, ToString};
use alloc::{format, vec::Vec};
use losos_ai_guard::{Chunk, Mode, Step, Turn};
use losos_handbook_core::Found;
use losos_plugin::{http, Cache, Clock};

impl Kept {
    /// Answer `ask` with the model at `url`, writing as it grows.
    ///
    /// # Errors
    /// What went wrong with the model, in a sentence for the page.
    pub fn answer(&mut self, ask: &Ask, url: &str) -> Result<(), String> {
        self.state_mut().set_status(losos_states::State::Running);
        let found = crate::handbook::Shelf::find(ask);
        self.state_mut()
            .set_pages(crate::handbook::Shelf::places(found.as_ref()));
        save(self);
        for &mode in Mode::order(env_flag("thinking") == Some(true)) {
            let mut turn = Turn::new(mode);
            let step = self.stream(ask, found.as_ref(), url, &mut turn)?;
            self.state_mut().set_thinking(false);
            if step == Step::Again {
                continue;
            }
            if self.stopped() {
                return Ok(());
            }
            self.state_mut().set_answer(turn.answer().to_string());
            self.state_mut().set_repeated(turn.repeated());
            if self.state().answer().is_empty() {
                return Err("the model gave no answer".into());
            }
            self.state_mut().set_status(losos_states::State::Done);
            return Ok(());
        }
        Err("the model gave no answer".into())
    }

    fn stopped(&self) -> bool {
        Cache::get(&stop_key(self.state().id())).is_some()
    }

    /// One request in `turn`'s mode, read until it is done, cut, or stopped
    /// by the person.
    fn stream(
        &mut self,
        ask: &Ask,
        found: Option<&Found>,
        url: &str,
        turn: &mut Turn,
    ) -> Result<Step, String> {
        let body = ask.chat(&model_name(), context(), turn.mode(), found);
        let reply = http::Request::post(&format!("{url}/api/chat"))
            .json(&body)
            // The whole job but ten seconds: the first token can be minutes
            // away on two old cores reading 2,500 tokens of material.
            .timeout_ms(1_790_000)
            .send()
            .map_err(|why| format!("the model did not answer: {why}"))?;
        if !(200..300).contains(&reply.status) {
            return Err(format!("the model answered {}", reply.status));
        }
        let mut pending: Vec<u8> = Vec::new();
        let mut written = Clock::monotonic_ms();
        loop {
            if self.stopped() {
                return Ok(Step::Done);
            }
            let Some(bytes) = reply
                .read(16 * 1024)
                .map_err(|why| format!("reading the answer: {why}"))?
            else {
                break;
            };
            pending.extend_from_slice(&bytes);
            while let Some(end) = pending.iter().position(|byte| *byte == b'\n') {
                let line: Vec<u8> = pending.drain(..=end).collect();
                let Some(chunk) = Chunk::parse(&String::from_utf8_lossy(&line)) else {
                    continue;
                };
                if let Some(why) = chunk.error() {
                    return Err(why.clone());
                }
                let step = turn.take(&chunk);
                self.state_mut().set_answer(turn.answer().to_string());
                self.state_mut().set_thinking(turn.thinking());
                if step != Step::More {
                    return Ok(step);
                }
            }
            if Clock::monotonic_ms().saturating_sub(written) >= WRITE_EVERY_MS {
                save(self);
                written = Clock::monotonic_ms();
            }
        }
        Err("the answer ended before the model said it was done".into())
    }
}
