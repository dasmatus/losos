use super::Terminal;
use alloc::vec;

#[test]
fn output_loses_colours_and_redrawn_bars() {
    let raw = "Script started on 2026-10-29 [COMMAND=\"x\"]\n\
               \x1b[1mbold\x1b[0m line\n\
               copying 10%\rcopying 50%\rcopying 100%\n\
               tail\r\n\
               \nScript done on 2026-10-29\n";
    assert_eq!(
        Terminal::lines(raw),
        vec!["bold line", "copying 100%", "tail"]
    );
}

#[test]
fn a_redrawn_line_keeps_its_last_text_and_a_note_none() {
    assert_eq!(Terminal::last_drawn("1%\r2%\r"), "2%");
    assert_eq!(Terminal::last_drawn("Script done on now"), "");
    assert_eq!(Terminal::last_drawn("\r"), "");
}
