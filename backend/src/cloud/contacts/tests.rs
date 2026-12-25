use super::*;

mod cards;
mod tags;

fn store() -> (tempfile::TempDir, Store) {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(dir.path()).unwrap();
    pim::init(&store).unwrap();
    (dir, store)
}

fn contact(name: &str, email: &str) -> Contact {
    Contact::default()
        .with_name(name.into())
        .with_emails(vec![crate::vcard::Labelled::new(
            email.into(),
            String::new(),
        )])
}
