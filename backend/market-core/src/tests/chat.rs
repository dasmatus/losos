//! One request to a model: limits and patience.

use super::*;

#[test]
fn a_chat_is_held_to_the_edges_limits_before_it_leaves() {
    let ok = |a: ChatAsk| Op::LlmChat(a).validate();
    assert!(ok(ask(
        meter(),
        &[("system", "s"), ("user", "u"), ("assistant", "a")]
    ))
    .is_ok());
    assert_eq!(ok(ask(meter(), &[])), Err("send one to 256 messages"));
    let many: Vec<(&str, &str)> = vec![("user", "x"); Size::ChatMessages.value() + 1];
    assert!(ok(ask(meter(), &many)).is_err());
    let most: Vec<(&str, &str)> = vec![("user", "x"); Size::ChatMessages.value()];
    assert!(ok(ask(meter(), &most)).is_ok());
    assert_eq!(
        ok(ask(meter(), &[("tool", "x")])),
        Err("a message's role is system, user or assistant")
    );
    let long = "x".repeat(Size::PromptBytes.value() / 2 + 1);
    assert_eq!(
        ok(ask(meter(), &[("user", &long), ("user", &long)])),
        Err("the messages are too long")
    );
    let exact = "x".repeat(Size::PromptBytes.value());
    assert!(ok(ask(meter(), &[("user", &exact)])).is_ok());

    let with = |f: &dyn Fn(&mut ChatAsk)| {
        let mut a = ask(meter(), &[("user", "hi")]);
        f(&mut a);
        ok(a)
    };
    assert!(with(&|a| a.set_max_tokens(Some(1))).is_ok());
    assert!(with(&|a| a.set_max_tokens(Some(0))).is_err());
    assert!(with(&|a| a.set_max_tokens(Some(Amount::AnswerTokens.value() + 1))).is_err());
    assert!(with(&|a| a.set_temperature(Some(2.0))).is_ok());
    assert!(with(&|a| a.set_temperature(Some(2.1))).is_err());
    assert!(with(&|a| a.set_temperature(Some(-0.1))).is_err());
    assert!(with(&|a| a.set_temperature(Some(f64::NAN))).is_err());
    assert!(with(&|a| a.set_top_p(Some(1.0))).is_ok());
    assert!(with(&|a| a.set_top_p(Some(1.5))).is_err());
    assert!(with(&|a| a.set_stop(vec!["a".to_string(); 4])).is_ok());
    assert!(with(&|a| a.set_stop(vec!["a".to_string(); 5])).is_err());
    assert!(with(&|a| a.set_stop(vec![String::new()])).is_err());
    assert!(with(&|a| a.set_stop(vec!["a".repeat(65)])).is_err());
}

#[test]
fn a_model_answer_waits_minutes_and_everything_else_seconds() {
    let chat = Op::LlmChat(ask(meter(), &[("user", "hi")]));
    // Longer than the edge's own 16 minutes, so its reason arrives.
    assert!(chat.timeout_secs() > 16 * 60);
    assert!(chat.max_reply_bytes() > 4 * 1024 * 1024);
    assert_eq!(Op::Account.timeout_secs(), 25);
    assert!(
        Op::TapConfirm {
            meter: meter().to_string(),
            wallet: wallet().to_string(),
        }
        .timeout_secs()
            > 20
    );
    assert_eq!(Op::Account.max_reply_bytes(), 1024 * 1024);
}
