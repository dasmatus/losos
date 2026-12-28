use super::DriveList;

#[test]
fn an_unreadable_answer_is_cut_at_200_characters() {
    assert_eq!(
        DriveList::unreadable(&"é".repeat(300)),
        alloc::format!("could not parse lsblk output: {}", "é".repeat(200))
    );
    assert_eq!(
        DriveList::unreadable("[]"),
        "could not parse lsblk output: []"
    );
}

#[test]
fn a_failure_carries_what_lsblk_said() {
    assert_eq!(
        DriveList::failed("exit status: 1", "no /sys\n"),
        "lsblk failed (exit status: 1): no /sys\n"
    );
}

#[test]
fn the_choice_gets_every_column_it_reads() {
    assert_eq!(
        DriveList::args().join(" "),
        "--json --bytes -o NAME,SIZE,RM,TYPE,MOUNTPOINTS,PKNAME"
    );
}
