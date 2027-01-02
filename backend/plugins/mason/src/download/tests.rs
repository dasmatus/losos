use super::*;

#[test]
fn a_file_is_checked_against_the_line_with_its_name() {
    let sum = "2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824";
    let sums = format!(
        "{}  registry.json\n{sum}  registry.json.zip\n",
        "0".repeat(64)
    );
    assert!(Download::is_listed(
        sums.as_bytes(),
        "registry.json.zip",
        b"hello"
    ));
    assert!(!Download::is_listed(
        sums.as_bytes(),
        "registry.json",
        b"hello"
    ));
    assert!(!Download::is_listed(
        sums.as_bytes(),
        "registry.json.zip",
        b"hello!"
    ));
}

#[test]
fn a_package_is_checked_against_npm_s_sum() {
    let sum = "sha512-m3HSJL1i83hdltRq0+o9czGb+8KJDKra4t/3JRlnPKcjI8PZm6XBHXx6zG4UuMXaDEZjR1wuXDre9G9zvN7AQw==";
    assert!(Download::is_whole(sum, b"hello"));
    assert!(Download::is_whole(&format!("sha1-x {sum}"), b"hello"));
    assert!(!Download::is_whole(sum, b"hello!"));
    assert!(!Download::is_whole(
        "sha1-qvTGHdzF6KLavt4PO0gs2a6pQ00=",
        b"hello"
    ));
}
