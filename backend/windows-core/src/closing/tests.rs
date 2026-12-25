use alloc::string::ToString;
use alloc::vec;

use super::*;
use crate::{Groups, Learned};

#[test]
fn a_new_password_and_a_lost_share_are_both_closed() {
    let account = |name: &str| {
        Account::build()
            .name(name.to_string())
            .display_name(String::new())
            .groups(vec![])
            .disabled(false)
            .hash("$argon".to_string())
            .done()
    };
    let everyone = [account("eva")];
    let password = String::from_utf8(vec![b'o', b'n', b'e']).unwrap();
    let mut learned = Learned::default();
    learned.learn(&everyone[0], &password);
    let groups = Groups::new("owner", &[]);
    let ready = Ready::among(&everyone, &learned, groups);
    let holds = alloc::format!("losos-win-eva:1:X:{}:[U]:\n", ready[0].nt());

    let mut closing = Closing::default();
    assert_eq!(closing.passwords(&holds, &ready), holds);
    assert!(closing.is_done());
    assert_eq!(
        closing.passwords("losos-win-eva:1:X:OLD:[U]:\n", &ready),
        ""
    );
    let shares = "[eva]\npath = a\n[oma]\npath = b\n[global]\n";
    assert_eq!(
        closing.shares(shares, &ready),
        "[eva]\npath = a\n[global]\n"
    );

    let mut asked = vec![];
    closing.close(|share| {
        asked.push(share.to_string());
        share == "eva"
    });
    assert_eq!(asked, ["eva", "oma"]);
    assert!(!closing.is_done());
}
