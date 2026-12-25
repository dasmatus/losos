use super::*;
use losos_people_core::person::Listed;

#[test]
fn an_address_is_the_sign_in_name_at_the_domain() {
    let domain = MailDomain::new(" MattBox.home.arpa\n");
    assert_eq!(domain.address("eva"), "eva@mattbox.home.arpa");
}

#[test]
fn everyone_gets_an_address_and_a_vouched_person_keeps_theirs() {
    let (_d, p) = people();
    let s = a_password();
    p.add("matus", "", "matus@box.local", &s, &[ADMINS, OWNER])
        .unwrap();
    p.add("eva", "", "typed@example.org", &s, &[]).unwrap();
    p.vouch("oma", "Oma", "oma@kitchen.home.arpa", &[], 3, None)
        .unwrap();
    let domain = MailDomain::new("mattbox.home.arpa");
    assert!(p.give_addresses(&domain).unwrap());
    let emails: Vec<String> = p
        .list()
        .unwrap()
        .into_iter()
        .map(Listed::into_email)
        .collect();
    assert_eq!(
        emails,
        [
            "eva@mattbox.home.arpa",
            "matus@mattbox.home.arpa",
            "oma@kitchen.home.arpa"
        ]
    );
    assert!(!p.give_addresses(&domain).unwrap(), "nothing left to write");
    assert!(p.give_addresses(&MailDomain::new("example.org")).unwrap());
    assert_eq!(*p.list().unwrap()[0].email(), "eva@example.org");
}
