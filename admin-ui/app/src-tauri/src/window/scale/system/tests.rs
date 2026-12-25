use super::*;

#[test]
fn windows_text_size_is_read_in_percent() {
    let answer = "\r\nHKEY_CURRENT_USER\\Software\\Microsoft\\Accessibility\r\n    \
                      TextScaleFactor    REG_DWORD    0x96\r\n\r\n";
    assert_eq!(Scale::registry(answer), Some(1.5));
    assert_eq!(
        Scale::registry("ERROR: The system was unable to find"),
        None
    );
}
