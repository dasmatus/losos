//! Who finds what: the reader's own rights first, then the areas' grades.

use super::super::fixtures::Garden;
use super::*;
use alloc::collections::BTreeSet;
use alloc::vec;

fn file(path: &str) -> (String, Vec<String>) {
    (path.into(), Vec::new())
}

fn repo(owner: &str, repo: &str, path: &str) -> RepoHit {
    RepoHit {
        owner: owner.into(),
        repo: repo.into(),
        path: path.into(),
        snippet: Vec::new(),
    }
}

fn paths(hits: &[SearchHit]) -> Vec<&str> {
    hits.iter().map(|hit| hit.path.as_str()).collect()
}

/// Eva as the box's owner and an administrator: everything of hers reads,
/// so only the grades cut.
fn owner_eva() -> Reader {
    Reader {
        name: "eva".into(),
        admin: true,
        owner: true,
        rooms: BTreeSet::new(),
    }
}

#[test]
fn unified_search_keeps_the_clearance_and_drops_the_rest() {
    let mut state = State::seeded();
    let wallet = Garden::area("git", "eva/wallet", Visibility::Private);
    state.put_area("eva", true, wallet).unwrap();
    let found = Found {
        files: vec![file("garden/plan.md")],
        repos: vec![repo("eva", "wallet", "spend.rs")],
        ..Found::default()
    };
    // The internal tag reads the cloud file, never the private repo.
    let hits = state.search(&owner_eva(), Visibility::Internal, found.clone(), 20);
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].source, "cloud");
    let hits = state.search(&owner_eva(), Visibility::Private, found.clone(), 20);
    assert_eq!(paths(&hits), ["garden/plan.md", "eva/wallet:spend.rs"]);
    let hits = state.search(&owner_eva(), Visibility::Private, found, 1);
    assert_eq!(hits.len(), 1);
    // An ask's mail and rooms' hits grade the same way, when they are in an
    // area at all.
    let mail = Found {
        mail: vec![file("eva/mail")],
        ..Found::default()
    };
    let hits = state.search(&owner_eva(), Visibility::Public, mail, 20);
    assert_eq!(hits.len(), 1);
}

#[test]
fn unified_search_reads_only_what_the_person_could_open() {
    let guest = Reader {
        name: "jan".into(),
        rooms: BTreeSet::from(["!lobby:b".into()]),
        ..Reader::default()
    };
    let found = Found {
        files: vec![file("tax.pdf")],
        repos: vec![
            repo("matus", "wallet", "spend.rs"),
            repo("jan", "notes", "todo.md"),
        ],
        rooms: vec![
            ("!owners:b".into(), vec!["pin 1234".into()]),
            ("!lobby:b".into(), vec!["hello".into()]),
        ],
        ..Found::default()
    };
    let hits = State::seeded().search(&guest, Visibility::Private, found, 20);
    // Not the owner's files, not another person's repository, not a room
    // Jan never joined.
    assert_eq!(paths(&hits), ["jan/notes:todo.md", "!lobby:b"]);
}

#[test]
fn a_private_clearance_never_opens_another_persons_private_area() {
    let mut state = State::seeded();
    // Matus grades his own repository private; Jan, an administrator who
    // set his own clearance to private, still does not read it.
    let wallet = Area {
        owner: "matus".into(),
        ..Garden::area("git", "matus/wallet", Visibility::Private)
    };
    state.put_area("matus", false, wallet).unwrap();
    state.put_clearance("jan", Visibility::Private);
    let jan = Reader {
        name: "jan".into(),
        admin: true,
        ..Reader::default()
    };
    let found = Found {
        repos: vec![repo("matus", "wallet", "spend.rs")],
        ..Found::default()
    };
    let clearance = state.clearance_of(None, "jan");
    let hits = state.search(&jan, clearance, found, 20);
    assert_eq!(hits, [] as [SearchHit; 0]);
}
