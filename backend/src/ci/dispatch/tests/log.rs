//! A log read back a piece at a time.

use super::*;

#[test]
fn a_long_log_comes_in_whole_letters_and_all_of_it() {
    let (ci, _mesh, _forge, dir) = setup(false);
    let long = format!("a{}", "ž€😀\u{1b}[2K\n".repeat(150_000));
    let path = ci.log_path(7);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, &long).unwrap();
    let mut read = String::new();
    let mut pieces = 0;
    loop {
        let piece = ci.read_log(7, read.len() as u64);
        if piece.is_empty() {
            break;
        }
        assert!(serde_json::to_string(&piece).unwrap().len() < 8 << 20);
        read.push_str(&piece);
        pieces += 1;
    }
    assert_eq!(read.len(), long.len());
    assert!(read == long && pieces > 1);
    let _ = std::fs::remove_dir_all(dir);
}
