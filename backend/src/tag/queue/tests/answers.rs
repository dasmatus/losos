use super::*;

impl Post for Trace {
    fn post(&self, _room: &str, _assistant: &str, answer: &str) -> Result<(), String> {
        self.push(format!("post: {answer}"));
        Ok(())
    }

    fn began(&self, _room: &str, _assistant: &str, step: &str) -> Result<Option<String>, String> {
        self.push(format!("began: {step}"));
        Ok(Some("$line".into()))
    }

    fn step(
        &self,
        _room: &str,
        _assistant: &str,
        _message: &str,
        step: &str,
    ) -> Result<(), String> {
        self.push(format!("step: {step}"));
        Ok(())
    }

    fn finish(
        &self,
        room: &str,
        assistant: &str,
        text: &str,
        message: Option<&str>,
        _thinking: &str,
        _tool_calls: &[crate::chat::AgentToolCall],
    ) -> Result<(), String> {
        match message {
            Some(_) => {
                self.push(format!("finish: {text}"));
                Ok(())
            }
            None => self.post(room, assistant, text),
        }
    }
}

#[test]
fn a_failed_ask_does_not_leave_a_thinking_line_hanging() {
    let tag = tag();
    let job = tag
        .enqueue(
            Fresh::ask("eva", "tag-losos-tag", Origin::Mention, "What is due?")
                .with_room(Some("!room:b".into())),
        )
        .unwrap();
    let trace = Arc::new(Trace::default());
    let post: Arc<dyn Post> = trace.clone();
    take(&tag, &post, &Runner::default(), &job).unwrap_err();
    let said = trace
        .0
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .clone();
    assert_eq!(said.first().map(String::as_str), Some("began: is thinking"));
    assert!(
        said.last()
            .is_some_and(|l| l.starts_with("finish: could not answer: ")),
        "{said:?}"
    );
}

#[test]
fn a_turn_says_what_it_is_doing() {
    // No model and no material: the turn still says it is writing
    // before it fails, which is the line the room keeps seeing.
    let tag = tag();
    let job = tag
        .enqueue(Fresh::ask(
            "eva",
            "tag-losos-tag",
            Origin::Mention,
            "What is due?",
        ))
        .unwrap();
    let said = std::sync::Mutex::new(Vec::new());
    let config = Runner::default();
    let _ = turn(&tag, &config, &job, &|step| {
        said.lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(step.to_string());
    });
    assert_eq!(
        *said.lock().unwrap_or_else(PoisonError::into_inner),
        vec!["is writing"]
    );
}

#[test]
fn a_builtin_turn_keeps_completed_tool_calls() {
    let got = turn_result(
        &crate::tag::unsloth::Reply::build()
            .answer("done".into())
            .thinking("checked the booking".into())
            .tool_calls(vec![crate::tag::unsloth::ToolCall::build()
                .id("call-1".into())
                .name("search_cloud".into())
                .arguments(r#"{"query":"ferry"}"#.into())
                .done()])
            .used_tools(true)
            .done(),
    );
    assert_eq!(
        got,
        TurnResult::build()
            .answer("done".into())
            .thinking("checked the booking".into())
            .tool_calls(vec![crate::chat::AgentToolCall::build()
                .id("call-1".into())
                .name("search_cloud".into())
                .arguments(r#"{"query":"ferry"}"#.into())
                .done()])
            .made_from(MadeFrom::Guarded)
            .links(String::new())
            .done()
    );
}

#[test]
fn a_post_that_cannot_edit_still_posts_the_answer() {
    let post = Record::default();
    post.finish("!room:b", "tag-losos-tag", "done", None, "", &[])
        .unwrap();
    assert_eq!(
        post.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone(),
        vec![Recorded(
            "!room:b".into(),
            "tag-losos-tag".into(),
            "done".into()
        )]
    );
}

#[test]
fn the_handoff_reaches_the_named_assistant_once() {
    let tag = tag();
    // A second assistant beside the built-in one, through the routes'
    // own path.
    let gardener = crate::tag::Assistant::build()
        .slug("gardener".into())
        .display("Gardener".into())
        .prompt(String::new())
        .clearance(crate::tag::State::default_clearance())
        .owner("eva".into())
        .enabled(true)
        .minted(false)
        .mcps(Vec::new())
        .model(String::new())
        .color(String::new())
        .icon(String::new())
        .done();
    tag.put_assistant("eva", true, gardener).unwrap();
    let joined = serde_json::json!({
        "state_key": "@tag-gardener:box.local", "content": { "membership": "join" },
    });
    tag.rooms().seen("!room:box.local", &joined);

    // LosOS's own answer names the gardener: one ask follows, one
    // handoff deeper.
    let mut answer = Fresh::ask("eva", "tag-losos-tag", Origin::Mention, "what is the plan?");
    answer.set_room(Some("!room:box.local".to_string()));
    answer.set_answer("ask @gardener about the plants".into());
    archive_and_handoff(&tag, &answer);

    let state = tag.state();
    let follow = state
        .jobs()
        .iter()
        .find(|j| *j.assistant() == "tag-gardener")
        .expect("the gardener's own ask");
    assert_eq!(
        (follow.handoffs(), follow.person().clone()),
        (1, "eva".to_string())
    );

    // Three handoffs spent: nothing follows.
    let mut third = Fresh::ask("eva", "tag-gardener", Origin::Mention, "hello");
    third.set_room(Some("!room:box.local".to_string()));
    third.set_handoffs(3);
    archive_and_handoff(&tag, &third);
    let state = tag.state();
    assert!(!state.jobs().iter().any(|j| j.handoffs() == 4));
}

/// What the runner does after a done ask: the archive, and the handoff.
fn archive_and_handoff(tag: &Arc<Tag>, job: &Job) {
    tag.update_jobs(|jobs| jobs.push(job.clone()));
    tag.archive(job.id().clone(), job, job.answer());
    tag.answered(job, job.answer(), MadeFrom::Guarded);
}
