//! The list of services checked in with the box.

use std::collections::BTreeSet;

use losos_store_core::{Gathered, Launch, ListedService, Named, Start, StoreList, Taken};

fn list() -> StoreList<()> {
    Gathered::services()
}

/// The services with their start, for the ones the list says how to start.
fn started() -> Vec<(ListedService, Start)> {
    ListedService::every()
        .into_iter()
        .filter_map(|service| service.start().clone().map(|start| (service, start)))
        .collect()
}

#[test]
fn the_list_is_there_without_a_network() {
    let list = list();
    assert!(list.total() > 40, "{} services", list.total());
    assert_eq!(list.total(), ListedService::every().len());
    assert!(!list.refreshing() && list.unread().is_empty());
}

#[test]
fn every_service_has_an_image_the_box_can_run() {
    for item in list().items() {
        let launch = Launch::of(item).unwrap_or_else(|| panic!("{}", item.name()));
        let registry = launch.package().split('/').next().unwrap();
        assert!(
            matches!(registry, "docker.io" | "ghcr.io" | "quay.io"),
            "{}",
            launch.package()
        );
        assert!(!item.summary().is_empty(), "{}", item.name());
    }
}

/// The Store's pages have a heading for these words and no others.
#[test]
fn every_service_is_in_a_category_with_a_heading() {
    for item in list().items() {
        let category = item.category().as_deref().unwrap_or_default();
        assert!(
            matches!(
                category,
                "media"
                    | "files"
                    | "reading"
                    | "home"
                    | "automation"
                    | "monitoring"
                    | "databases"
                    | "programming"
                    | "other"
            ),
            "{}: {category}",
            item.name()
        );
    }
}

/// The Store credits the author with a link to that account.
#[test]
fn every_service_links_to_its_author() {
    for item in list().items() {
        let name = item.author().as_deref().unwrap_or_default();
        let address = item.author_url().as_deref().unwrap_or_default();
        let forge = address
            .strip_suffix(&format!("/{name}"))
            .unwrap_or_default();
        assert!(!name.is_empty(), "{}", item.name());
        assert!(
            matches!(
                forge,
                "https://github.com" | "https://gitlab.com" | "https://codeberg.org"
            ),
            "{}: {address}",
            item.name()
        );
    }
}

#[test]
fn an_image_of_docker_hub_keeps_the_id_boxes_have_recorded() {
    let ids: BTreeSet<String> = list()
        .items()
        .iter()
        .map(|item| item.id().clone())
        .collect();
    for id in [
        "service:dockerhub:postgres",
        "service:dockerhub:jellyfin:jellyfin",
        "service:dockerhub:homeassistant:home-assistant",
        "service:ghcr.io:advplyr:audiobookshelf",
    ] {
        assert!(ids.contains(id), "{id}");
        let taken = Taken::default();
        assert!(Named::of(id).unwrap().checked_in(id, &taken).is_ok());
    }
}

#[test]
fn a_service_is_found_by_its_image_whatever_the_tag() {
    for image in [
        "ghcr.io/advplyr/audiobookshelf",
        "ghcr.io/advplyr/audiobookshelf:latest",
        "ghcr.io/advplyr/audiobookshelf:2@sha256:00",
    ] {
        assert!(ListedService::of(image).is_some(), "{image}");
    }
    assert!(ListedService::of("docker.io/jellyfin/jellyfin:latest").is_some());
    assert!(ListedService::of("someone/audiobookshelf:latest").is_none());
}

#[test]
fn a_start_is_something_the_sync_worker_takes() {
    for (service, start) in started() {
        let image = service.image();
        assert!(start.folder().starts_with('/'), "{image}");
        assert_ne!(start.folder(), "/", "{image}");
        for (name, value) in start.env() {
            let plain = |sign: char| sign.is_ascii_uppercase() || sign.is_ascii_digit();
            assert!(
                name.chars()
                    .all(|sign| plain(sign) || sign == '_' || sign.is_ascii_lowercase()),
                "{image}: {name}"
            );
            assert!(!value.contains(['"', '\\', '\n']), "{image}: {name}");
        }
    }
}

/// A page on a port of the box's own would hand that port to the LAN.
#[test]
fn no_page_sits_on_a_port_the_box_uses() {
    let own: [u16; 44] = [
        1080, 1081, 2333, 2334, 2377, 2471, 2472, 2473, 3000, 4001, 4002, 4789, 4790, 5225, 7882,
        7883, 7946, 8008, 8009, 8080, 8082, 8089, 8090, 8091, 8093, 8197, 8291, 8332, 8443, 8444,
        8446, 8447, 8448, 8480, 8481, 8482, 8787, 8790, 9001, 9002, 9065, 9091, 9345, 9980,
    ];
    for (service, start) in started() {
        let port = start.port();
        let image = service.image();
        assert!(
            (1024..10_000).contains(&port) || (13_100..13_200).contains(&port),
            "{image}: {port}"
        );
        assert!(!own.contains(&port), "{image}: {port}");
        assert_eq!(start.fixed(), port != 13_100, "{image}: {port}");
    }
}
