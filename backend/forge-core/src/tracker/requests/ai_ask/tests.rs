use super::*;
use crate::tracker::sample::Sample;
use alloc::string::ToString;
use alloc::vec;

fn ask(task: &str) -> AiAsk {
    AiAsk { task: task.into() }
}

#[test]
fn a_models_list_is_read_line_by_line() {
    let text = "Here you go:\n- Find the log.\n* Read the error\n3. Fix it\n\nThat is all.";
    assert_eq!(
        AiAsk::steps(text),
        ["Find the log", "Read the error", "Fix it"]
    );
    assert_eq!(AiAsk::steps(&"- Do it\n".repeat(9)).len(), 8);
    assert_eq!(AiAsk::steps("- .\n12\n"), vec![""; 0]);
}

#[test]
fn only_a_breakdown_has_steps() {
    assert_eq!(
        ask("breakdown").answer("- One.\n").to_string(),
        r#"{"text":"- One.","items":["One"]}"#
    );
    assert_eq!(
        ask("summary").answer("- One.\n")["items"],
        json!(Vec::<String>::new())
    );
}

#[test]
fn a_summary_reads_the_last_twenty_comments_in_order() {
    let mut ticket = Sample::ticket(4);
    ticket.set_title("Disk".into());
    ticket.set_body("x".repeat(2500));
    let comments: Vec<Comment> = (1..=21)
        .map(|id| Sample::comment(id, &format!("said {id}")))
        .collect();
    let prompt = ask("summary").prompt(&ticket, &comments).unwrap();
    assert!(prompt.user.starts_with(&format!(
        "Issue: Disk\n\n{}\n\neva: said 2\n",
        "x".repeat(2000)
    )));
    assert!(prompt.user.ends_with("\neva: said 20\n\neva: said 21\n"));
    assert_eq!(prompt.max_tokens, 160);
}

#[test]
fn a_breakdown_is_asked_of_the_issue_alone() {
    let mut ticket = Sample::ticket(4);
    ticket.set_title("Disk".into());
    ticket.set_body("Full.".into());
    let prompt = ask("breakdown").prompt(&ticket, &[]).unwrap();
    assert_eq!(
        (prompt.user.as_str(), prompt.max_tokens),
        ("Task: Disk\n\nFull.", 200)
    );
    assert_eq!(
        ask("poem").prompt(&ticket, &[]),
        Err(Refusal::bad("\"poem\" is not breakdown or summary."))
    );
}
