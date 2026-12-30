//! The Store without a script: its pages, its dialogs and its forms.

use super::*;

impl Fake {
    /// A box with a service, an add-on, an app that runs and an assistant.
    pub(super) fn shop() -> Fake {
        let mut f = Fake::owner();
        f.set(
            "/api/store/services",
            json!({"items": [
                {"id": "svc:jellyfin", "kind": "service", "name": "Jellyfin", "summary": "Films", "publisher": "jellyfin", "source": "Docker Hub", "category": "media", "verified": true},
                {"id": "svc:n8n", "kind": "service", "name": "n8n", "summary": "Flows", "publisher": "n8nio", "source": "Docker Hub", "category": "automation"}
            ], "refreshing": true, "unread": ["dasmatus/dots"], "runAs": ["notshared"]}),
        );
        f.set(
            "/api/store/mcps",
            json!({"items": [{"id": "mcp:one", "kind": "mcp", "name": "Files", "summary": "Reads", "publisher": "them", "source": "x"}]}),
        );
        f.set(
            "/api/store/installed",
            json!({"items": [{"id": "rec-1", "itemId": "mcp:one", "kind": "mcp", "name": "Files", "target": "box", "installedAt": "2026-12-21T10:00:00Z"}]}),
        );
        f.set(
            "/api/services",
            json!({"services": [{"key": "app:wiki", "kind": "app", "id": "wiki", "name": "Wiki", "runAs": "notshared", "frontPort": 30001, "state": "running", "message": null}]}),
        );
        f
    }
}

pub(super) fn open(f: &mut Fake, query: &str) -> Response {
    let req = request(
        "GET",
        "/api/basic/{page}",
        "/api/basic/apps",
        query,
        "",
        &[],
    );
    handle_with(f, &req, 1000)
}

fn send(f: &mut Fake, query: &str, body: &str) -> Response {
    let from = [("sec-fetch-site", "same-origin")];
    let req = request(
        "POST",
        "/api/basic/{page}",
        "/api/basic/apps",
        query,
        body,
        &from,
    );
    handle_with(f, &req, 0)
}

fn sent(f: &Fake, path: &str) -> Value {
    serde_json::from_str(&f.posted(path).unwrap()).unwrap()
}

#[test]
fn the_store_opens_on_its_apps_and_what_else_there_is() {
    let page = html(&open(&mut Fake::shop(), ""));
    no_script(&page);
    assert!(page.contains("data-key=\"app:wiki\""));
    assert!(page.contains("href=\"http://losos.local:30001/\""));
    assert!(page.contains("data-item-id=\"svc:jellyfin\""));
    assert!(
        page.contains("href=\"/basic/apps?view=skills\""),
        "no subitem"
    );
    assert!(page.contains("http-equiv=\"refresh\""), "more is coming");
}

#[test]
fn a_category_shows_its_services_and_names_what_did_not_load() {
    let page = html(&open(&mut Fake::shop(), "view=media"));
    no_script(&page);
    assert!(page.contains("data-view=\"media\""));
    assert!(page.contains("data-item-id=\"svc:jellyfin\""));
    assert!(!page.contains("data-item-id=\"svc:n8n\""));
    assert!(page.contains("data-testid=\"store-unread\""));
    assert!(page.contains("href=\"/basic/apps?view=media&amp;again=1\""));
    assert!(page.contains("href=\"https://awesome-selfhosted.net\""));
}

#[test]
fn trying_again_reads_the_sources_and_goes_back() {
    let mut f = Fake::shop();
    let answer = open(&mut f, "view=mcp&again=1");
    assert_eq!(location(&answer), "/basic/apps?view=mcp");
    assert!(f
        .calls()
        .iter()
        .any(|(_, path, _)| path == "/api/store/mcps?again=1"));
}

#[test]
fn a_member_sees_no_services() {
    let mut f = Fake::shop();
    f.set(
        "/api/me",
        json!({"name": "eva", "displayName": "Eva", "admin": false, "standalone": true, "sections": ["apps"]}),
    );
    let page = html(&open(&mut f, "view=services"));
    assert!(page.contains("data-view=\"all\""));
    assert!(!page.contains("svc:jellyfin"));
    assert!(!page.contains("view=media"));
    assert!(page.contains("view=mcp"));
}

#[test]
fn a_service_is_installed_with_its_name_account_and_settings() {
    let mut f = Fake::shop();
    let page = html(&open(&mut f, "view=media&install=svc%3Ajellyfin"));
    no_script(&page);
    assert!(page.contains("data-testid=\"store-install-dialog\""));
    assert!(page.contains("value=\"jellyfin\""));
    assert!(
        !page.contains("http-equiv=\"refresh\""),
        "it would empty the form"
    );
    f.set("/api/store/install", json!({"id": "r", "name": "Jellyfin"}));
    let body = "install=svc%3Ajellyfin&kind=service&title=Jellyfin&name=films&runAs=notshared\
                &key=TZ&value=UTC&key=&value=&key=&value=";
    let answer = send(&mut f, "view=media", body);
    assert_eq!(location(&answer), "/basic/apps?view=media");
    assert!(cookies(&answer)
        .iter()
        .any(|cookie| cookie.contains("store-install.done.Jellyfin.")));
    assert_eq!(
        sent(&f, "/api/store/install"),
        json!({"itemId": "svc:jellyfin", "target": "box", "runAs": "notshared", "values": {"TZ": "UTC", "release": "films"}})
    );
}

#[test]
fn a_skill_goes_to_the_assistant_that_was_picked() {
    let mut f = Fake::shop();
    let answer = send(
        &mut f,
        "view=skills",
        "install=skill%3Aone&kind=skill&title=One&place=anna",
    );
    assert_eq!(
        sent(&f, "/api/store/install"),
        json!({"itemId": "skill:one", "target": "assistant", "assistantSlug": "anna"})
    );
    assert!(cookies(&answer)
        .iter()
        .any(|cookie| cookie.contains("store-install.failed.One.")));
}

#[test]
fn a_record_and_an_app_are_removed() {
    let mut f = Fake::shop();
    send(&mut f, "view=installed", "remove=rec-1");
    assert!(f
        .calls()
        .iter()
        .any(|(method, path, _)| method == "DELETE" && path == "/api/store/installed/rec%2D1"));
    let page = html(&open(&mut f, "remove=wiki"));
    assert!(page.contains("data-testid=\"store-remove-app-dialog\""));
    assert!(f.posted("/api/apps/remove").is_none(), "it asks first");
    send(&mut f, "", "remove-app=wiki");
    assert_eq!(sent(&f, "/api/apps/remove"), json!({"release": "wiki"}));
}

#[test]
fn a_share_is_made_shown_and_taken_back() {
    let mut f = Fake::shop();
    f.set(
        "/api/tag",
        json!({"assistants": [{"slug": "anna", "display": "Anna", "enabled": true}], "skills": [], "areas": []}),
    );
    f.set("/api/store/shares", json!({"shares": []}));
    let page = html(&open(&mut f, "view=sharing&share=1"));
    no_script(&page);
    assert!(page.contains("value=\"tag-assistant:anna\""));
    let share = json!({"token": "t1", "mode": "link", "url": "/api/store/share/t1#sig", "item": {"name": "Anna"}, "createdAt": "2026-12-21T10:00:00Z", "expiresAt": null});
    f.set("/api/store/share", share.clone());
    f.set("/api/store/share/t1", share);
    let answer = send(
        &mut f,
        "view=sharing",
        "share=1&config=tag-assistant%3Aanna&mode=link&expiry=day",
    );
    assert_eq!(location(&answer), "/basic/apps?view=sharing&open=t1");
    assert_eq!(
        sent(&f, "/api/store/share"),
        json!({"itemId": "tag-assistant:anna", "mode": "link", "expiresAt": "1970-01-02T00:00:00Z"})
    );
    let page = html(&open(&mut f, "view=sharing&open=t1"));
    assert!(page.contains("https://losos.local/api/store/share/t1#sig"));
    send(&mut f, "view=sharing", "unshare=t1");
    assert!(f
        .calls()
        .iter()
        .any(|(method, path, _)| method == "DELETE" && path == "/api/store/share/t1"));
}
