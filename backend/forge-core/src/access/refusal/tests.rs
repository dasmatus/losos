use super::*;

#[test]
fn a_refusal_is_a_status_and_a_sentence() {
    let missing = Refusal::missing("wiki");
    assert_eq!(
        (missing.status, missing.message.as_str()),
        (404, "No such wiki.")
    );
    let taken = Refusal::taken("a token named \"laptop\"");
    assert_eq!(taken.status, 409);
    assert_eq!(taken.message, "There is already a token named \"laptop\".");
    assert_eq!(Refusal::bad("No.").status, 422);
    assert_eq!(Refusal::forbidden("No.").status, 403);
    assert_eq!(Refusal::sign_in("Sign in.").status, 401);
    assert_eq!(Refusal::broken().status, 500);
}
