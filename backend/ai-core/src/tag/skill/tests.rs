use super::*;

#[test]
fn skills_never_raise_a_clearance() {
    let skill = Skill {
        slug: "mine".into(),
        display: "Mine".into(),
        prompt: "x".repeat(Limit::SkillChars.count() + 1),
        owner: "eva".into(),
        builtin: false,
    };
    assert!(skill.checked().is_err());
    let good = Skill {
        prompt: "short".into(),
        ..skill
    };
    assert!(good.checked().is_ok());
    let bad = Skill {
        slug: "mine!".into(),
        ..good
    };
    assert!(bad.checked().is_err());
}
