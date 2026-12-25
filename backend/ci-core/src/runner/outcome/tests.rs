use super::*;

#[test]
fn outputs_come_from_the_steps_without_secrets() {
    let contexts = json!({ "steps": { "one": { "outputs": { "word": "a s3cret" } } } });
    let payload = json!({ "outputs": { "word": "${{ steps.one.outputs.word }}", "bad": "${{ (" } });
    let mut masks = Masks::default();
    masks.add("s3cret");
    let scope = Scope::new(contexts.as_object().unwrap());
    assert_eq!(
        Value::Object(Outcome::outputs_of(&payload, &scope, &masks)),
        json!({ "word": "a ***", "bad": "" })
    );
    assert_eq!(Outcome::state_of(true, true), State::Cancelled);
    assert_eq!(Outcome::state_of(false, true), State::Failure);
    assert_eq!(Outcome::state_of(false, false), State::Success);
}

#[test]
fn a_post_step_gets_its_state_back() {
    let post = Post {
        name: "Post a/b@v1".into(),
        argv: Vec::new(),
        env: BTreeMap::new(),
        condition: "failure()".into(),
        state: [("key".into(), json!(5))].into_iter().collect(),
    };
    assert_eq!(post.full_env()["STATE_key"], "5");
    let contexts = Map::new();
    assert!(!post.runs(&Scope::new(&contexts)));
}
