use super::*;
use losos_states::State;

impl Db {
    pub(crate) fn memory() -> losos_db::Result<Self> {
        Self::with(Connection::open_in_memory()?)
    }

    /// Forget a box's key: the owner checked the new one some other way.
    pub(crate) fn unpin(&self, name: &str) -> losos_db::Result<()> {
        self.c()
            .execute("DELETE FROM pins WHERE name = ?1", [name])?;
        Ok(())
    }
}

#[test]
fn a_pinned_key_does_not_change_quietly() {
    let db = Db::memory().unwrap();
    assert_eq!(db.pin("boxb", "k1").unwrap(), Pin::New);
    assert_eq!(db.pin("boxb", "k1").unwrap(), Pin::Same);
    assert_eq!(db.pin("boxb", "k2").unwrap(), Pin::Changed("k1".into()));
    assert_eq!(db.pinned("boxb").as_deref(), Some("k1"));
    db.unpin("boxb").unwrap();
    assert_eq!(db.pin("boxb", "k2").unwrap(), Pin::New);
}

#[test]
fn an_offer_sent_twice_keeps_the_answer() {
    let db = Db::memory().unwrap();
    let mut s = Incoming {
        id: "s1".into(),
        remote: "boxa".into(),
        owner_remote: "alice@boxa".into(),
        owner_name: "Alice".into(),
        recipient: "bob".into(),
        name: "notes.md".into(),
        file_id: 4,
        folder: false,
        size: 10,
        perm: Perm::Edit,
        state: State::Pending,
        created: 1,
        unsynced: false,
    };
    db.offer(&s).unwrap();
    db.set_in_state("boxa", "s1", State::Accepted).unwrap();
    s.perm = Perm::Read;
    db.offer(&s).unwrap();
    let got = db.incoming_for("bob");
    assert_eq!(got.len(), 1);
    assert_eq!(got[0].state, State::Accepted);
    assert_eq!(got[0].perm, Perm::Read);
    // Another box cannot answer for boxa's share.
    assert!(!db.set_in_state("boxc", "s1", State::Declined).unwrap());
}

#[test]
fn outgoing_round_trip() {
    let db = Db::memory().unwrap();
    let s = Outgoing {
        id: "x".into(),
        owner: "alice".into(),
        owner_address: "alice@boxa".into(),
        owner_name: "Alice".into(),
        file_id: 4,
        name: "n.md".into(),
        folder: false,
        recipient: "bob@boxb".into(),
        remote: "boxb".into(),
        perm: Perm::Edit,
        state: OutState::Unsent,
        created: 5,
    };
    db.add_outgoing(&s).unwrap();
    assert_eq!(db.outgoing("x"), Some(s.clone()));
    assert_eq!(db.unsent_remotes(), vec!["boxb".to_string()]);
    db.set_out_state("x", OutState::Pending).unwrap();
    assert_eq!(
        db.unsent_to("boxb"),
        [] as [crate::cloud::mesh::db::Outgoing; 0]
    );
    assert_eq!(db.outgoing_of("alice")[0].state, OutState::Pending);
}
