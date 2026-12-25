use super::Shell;

#[test]
fn a_shell_is_one_of_ours_or_names_its_script() {
    let bash = Shell::named("").unwrap();
    assert_eq!(bash.extension, "sh");
    assert_eq!(
        bash.argv("/x/a b.sh"),
        [
            "bash",
            "--noprofile",
            "--norc",
            "-eo",
            "pipefail",
            "/x/a b.sh"
        ]
    );
    assert_eq!(Shell::named("python").unwrap().extension, "py");
    assert_eq!(
        Shell::named(" perl -w {0}").unwrap().argv("/x"),
        ["perl", "-w", "/x"]
    );
    assert_eq!(
        Shell::named("pwsh").unwrap_err(),
        "The pwsh shell is not on LosOS runners."
    );
    assert_eq!(
        Shell::named("perl").unwrap_err(),
        "perl: a custom shell names its script with {0}"
    );
}
