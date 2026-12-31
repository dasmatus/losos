use losos_ai_guard::Writing;

use super::Question;

#[test]
fn a_question_answered_in_prose_carries_the_rule_on_wording() {
    for question in [Question::Describe, Question::Overview] {
        assert!(question.system().ends_with(Writing::rule()), "{question:?}");
    }
    assert!(!Question::Find.system().contains(Writing::rule()));
}
