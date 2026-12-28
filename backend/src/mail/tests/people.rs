//! The people a mailbox knows.

use super::super::*;
use super::{config, tempdir, Fake};

#[test]
fn neighbours_are_the_people_who_can_sign_in() {
    let dir = tempdir();
    let mail = Mail::new(Some(config(&dir)), Box::new(Fake::default()));
    let listed = |name: &str, disabled| {
        crate::people::Listed::build()
            .name(name.into())
            .display_name(name.into())
            .email(String::new())
            .groups(vec![])
            .disabled(disabled)
            .done()
    };
    let n = mail.neighbours(&[listed("eva", false), listed("bob", true)]);
    assert_eq!(n.len(), 1);
    assert_eq!(*n[0].address(), "eva@mattbox.home.arpa");
}
