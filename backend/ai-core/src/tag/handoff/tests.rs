use super::super::fixtures::Garden;
use super::*;
use serde_json::json;

fn garden() -> (State, Members) {
    let mut state = State::seeded();
    state.assistants_mut().push(Garden::gardener());
    let mut members = Members::default();
    let joined = json!({
        "state_key": "@tag-gardener:b", "content": { "membership": "join" },
    });
    members.seen("!a", &joined);
    (state, members)
}

fn handed_on(state: &State, members: &Members, handoffs: u8) -> Option<Job> {
    let mut job = Garden::ask(1, "tag-losos-tag", "what is the plan?");
    job.set_room(Some("!a".into()));
    job.set_handoffs(handoffs);
    Answered {
        job: &job,
        answer: "ask @gardener",
        made_from: MadeFrom::Public,
    }
    .handed_on(state, members, 1_010_000, || Garden::stamp(9))
}

#[test]
fn the_named_assistant_of_the_room_takes_the_next_turn() {
    let (state, members) = garden();
    let follow = handed_on(&state, &members, 0).unwrap();
    assert_eq!((follow.handoffs(), &**follow.person()), (1, "eva"));
    assert_eq!(*follow.assistant(), "tag-gardener");
    assert_eq!(*follow.question(), "ask @gardener");
    assert_eq!(follow.question_from(), Some(MadeFrom::Public));
    // Three handoffs spent, or an assistant that is not in the room.
    assert_eq!(handed_on(&state, &members, 3), None);
    assert_eq!(handed_on(&state, &Members::default(), 0), None);
}

#[test]
fn a_room_takes_two_handoffs_a_minute() {
    let (mut state, members) = garden();
    let follow = handed_on(&state, &members, 0).unwrap();
    state.jobs_mut().push(follow.clone());
    assert!(handed_on(&state, &members, 0).is_some());
    state.jobs_mut().push(follow);
    assert_eq!(handed_on(&state, &members, 0), None);
    state.jobs_mut()[0].set_created_ms(950_000);
    assert!(handed_on(&state, &members, 0).is_some());
}

#[test]
fn an_answer_is_heard_in_its_room_under_the_assistants_name() {
    let (state, _) = garden();
    let mut job = Garden::ask(1, "tag-gardener", "when?");
    let event = |job: &Job| {
        Answered {
            job,
            answer: "at noon",
            made_from: MadeFrom::Guarded,
        }
        .event(&state)
    };
    assert_eq!(event(&job), None);
    job.set_room(Some("!a".into()));
    let heard = event(&job).unwrap();
    assert_eq!(
        (&**heard.sender(), &**heard.sender_name()),
        ("@tag-gardener", "Gardener")
    );
    assert_eq!(*heard.id(), format!("answer-{}", job.id()));
}
