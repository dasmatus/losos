use super::*;

#[test]
fn a_mark_names_a_worktree_a_computer_and_a_branch_git_takes() {
    let mark = |name: &str, computer: &str, branch: &str| Mark {
        name: name.into(),
        computer: computer.into(),
        branch: branch.into(),
    };
    assert_eq!(
        mark(" fix ", " ", "main").checked(),
        Ok(("fix".into(), String::new()))
    );
    assert_eq!(
        mark(" ", "", "main").checked(),
        Err("Name the worktree.".into())
    );
    assert_eq!(
        mark("w", &"x".repeat(101), "main").checked(),
        Err("That computer name is too long.".into())
    );
    assert!(mark("w", "laptop", "a..b").checked().is_err());
}
