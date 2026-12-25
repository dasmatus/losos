use super::{Agent, Exec};
use core::time::Duration;

#[test]
fn a_step_is_a_script_with_its_env_quoted() {
    let env = [("A".into(), "it's".into()), ("bad name".into(), "x".into())]
        .into_iter()
        .collect();
    let argv = ["bash".into(), "-e".into(), "/x/step 1.sh".into()];
    let script = Agent::step(
        &Exec::build()
            .argv(&argv)
            .env(&env)
            .cwd("/github/workspace")
            .timeout(Duration::from_secs(1))
            .done(),
    );
    assert_eq!(
        script,
        "cd -- '/github/workspace' || exit 1\nexport A='it'\\''s'\nexec 'bash' '-e' '/x/step 1.sh'\n"
    );
}
