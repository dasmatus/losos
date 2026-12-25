use super::*;

#[test]
fn a_terminal_runs_losos_at_the_box() {
    let command = Terminal("konsole", &["-e"]).command(Path::new("/x/losos"), "https://a");
    let args: Vec<_> = command.get_args().collect();
    assert_eq!(command.get_program(), "konsole");
    assert_eq!(args, ["-e", "/x/losos", "--host", "https://a"]);
}
