use super::CommandLine;

#[test]
fn no_word_can_leave_its_quotes() {
    let line = CommandLine {
        exe: "disko",
        args: &["--mode", "a b; reboot", "it's $(x)"],
    };
    assert_eq!(
        line.quoted(),
        r"'disko' '--mode' 'a b; reboot' 'it'\''s $(x)'"
    );
}

#[test]
fn a_failure_names_the_command() {
    let line = CommandLine {
        exe: "mount",
        args: &["/dev/vda1", "/mnt"],
    };
    assert_eq!(
        line.failed_live("exit status: 7", "see tty2"),
        "mount /dev/vda1 /mnt failed (exit status: 7); see tty2"
    );
    assert_eq!(
        line.failed_quiet("exit status: 32", "no such device\n"),
        "mount /dev/vda1 /mnt failed (exit status: 32):\nno such device\n"
    );
}
