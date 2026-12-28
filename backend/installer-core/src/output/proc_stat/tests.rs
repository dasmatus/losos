use super::ProcStat;
use alloc::borrow::ToOwned;

#[test]
fn proc_files_read_as_numbers() {
    assert_eq!(
        ProcStat::cpu_times("cpu  100 0 100 700 100 0 0 0 0 0\ncpu0 1 2 3\n"),
        Some((200, 1000))
    );
    let stat = "1234 (nix (worker)) R 1 1 1 0 -1 4194560 100 0 0 0 250 50 0 0 20 0 4 0 100 \
                9000000 51200 18446744073709551615";
    assert_eq!(
        ProcStat::process(stat),
        Some(("nix (worker)".to_owned(), 300, 51200))
    );
}
