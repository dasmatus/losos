use super::*;
use alloc::string::ToString;
use core::cell::RefCell;

fn asking(names: &[&str]) -> Reply {
    let calls = names.iter().map(|name| {
        ToolCall::build()
            .id((*name).into())
            .name((*name).into())
            .arguments("{}".into())
            .done()
    });
    Reply::default()
        .with_thinking("hm".into())
        .with_tool_calls(calls.collect())
}

#[test]
fn results_go_back_after_the_call_that_asked_for_them() {
    let rounds = ToolLoop {
        most_rounds: 4,
        tools: &[json!({})],
        say: &|_| {},
    };
    let run_tool = |call: &ToolCall| match call.name().as_str() {
        "long" => Ok("x".repeat(7_999)),
        "good" => Ok("pong".into()),
        _ => Err("no".to_string()),
    };
    let seen = RefCell::new(Vec::new());
    let reply = rounds.run(
        ToolLoop::opening("rules", "hi", &[]),
        run_tool,
        |messages, _, _| {
            seen.borrow_mut().push(messages.to_vec());
            Ok(match messages.len() {
                2 => asking(&["bad", "good"]),
                5 => asking(&["long", "good"]),
                _ => Reply::default().with_answer("done".into()),
            })
        },
    );
    let reply = reply.unwrap();
    assert_eq!((&**reply.answer(), &**reply.thinking()), ("done", "hmhm"));
    assert!(reply.used_tools() && reply.tool_calls().is_empty());
    let last = seen.borrow().last().unwrap().clone();
    assert_eq!(last[2]["tool_calls"][1]["function"]["name"], "good");
    assert_eq!(last[3]["content"], "the tool bad could not run: no");
    assert_eq!(last[4]["content"], "pong");
    // One round's answers share a budget of 8,000 characters.
    assert_eq!(last[7]["content"], "p");
}

#[test]
fn the_last_round_has_no_tools() {
    let said = RefCell::new(Vec::new());
    let offered = RefCell::new(Vec::new());
    let rounds = ToolLoop {
        most_rounds: 2,
        tools: &[json!({})],
        say: &|step| said.borrow_mut().push(step.to_string()),
    };
    let reply = rounds.run(
        Vec::new(),
        |_| Ok(String::new()),
        |_, tools, _| {
            offered.borrow_mut().push(tools.len());
            Ok(asking(&["again"]))
        },
    );
    assert_eq!(*reply.unwrap().tool_calls(), [] as [ToolCall; 0]);
    assert_eq!(*offered.borrow(), [1, 1, 0]);
    assert_eq!(*said.borrow(), ["is finishing without more tools"]);
}

#[test]
fn the_rules_are_a_message_of_their_own() {
    let messages = ToolLoop::opening("You are LosOS Tag.\n", "Question: yo", &[json!({})]);
    assert_eq!(messages[0]["role"], "system");
    let rules = messages[0]["content"].as_str().unwrap();
    assert!(rules.starts_with("You are LosOS Tag.\nCall a tool"));
    assert_eq!(
        messages[1],
        json!({ "role": "user", "content": "Question: yo" })
    );
    let without = ToolLoop::opening("You are LosOS Tag.\n", "yo", &[]);
    assert!(!without[0]["content"]
        .as_str()
        .unwrap()
        .contains("Call a tool"));
}
