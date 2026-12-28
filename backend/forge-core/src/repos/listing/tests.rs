use super::*;
use crate::records::Repo;
use crate::repos::sample::Sample;

struct Shelf;

impl Shelf {
    fn repo(id: i64, name: &str, visibility: Visibility) -> Repo {
        Sample::repo("matus", name)
            .with_id(id)
            .with_visibility(visibility)
            .with_updated(alloc::format!("2026-01-{id:02}"))
    }
}

#[test]
fn a_persons_list_holds_each_repository_once() {
    let own = Shelf::repo(1, "garden", Visibility::Public);
    let shared = Shelf::repo(2, "kitchen", Visibility::Private);
    let hidden = Shelf::repo(3, "diary", Visibility::Private);
    let open = Shelf::repo(4, "maps", Visibility::Internal);
    let all = [open, hidden, shared.clone(), own.clone()].to_vec();
    let list = Repos::of_a_person([own].to_vec(), [shared].to_vec(), all);
    let ids: Vec<i64> = list.iter().map(Repo::id).collect();
    assert_eq!(ids, [1, 2, 4]);
}

#[test]
fn a_search_reads_name_owner_and_description_newest_first() {
    let mut maps = Shelf::repo(3, "maps", Visibility::Public);
    maps.set_description("Where the GARDEN is".into());
    let seen: Vec<_> = [
        Shelf::repo(1, "Garden", Visibility::Public),
        Shelf::repo(2, "kitchen", Visibility::Public),
        maps,
    ]
    .map(|repo| (repo, Permission::Read))
    .to_vec();
    let ids = |words: &str, limit| {
        let search = RepoSearch {
            words: words.into(),
            limit,
        };
        let found = search.pick(seen.clone());
        found.iter().map(|(repo, _)| repo.id()).collect::<Vec<_>>()
    };
    assert_eq!(ids(" garden ", None), [3, 1]);
    assert_eq!(ids("MATUS", None), [3, 2, 1]);
    assert_eq!(ids("", Some(2)), [3, 2]);
    assert_eq!(ids("cellar", None).len(), 0);
    let sent: RepoSearch = serde_json::from_str(r#"{"q":"maps"}"#).unwrap();
    assert_eq!(sent.pick(seen)[0].0.id(), 3);
}
