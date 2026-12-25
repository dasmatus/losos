//! Calendars and contacts.

use super::desk::Desk;
use actix_web::test::TestRequest;
use serde_json::{json, Value};

#[actix_web::test]
async fn an_event_is_kept_changed_and_answered() {
    let desk = Desk::new();
    let input = json!({ "name": "Work", "color": "#336699" });
    let work = desk.ask("calendarCreate", json!({ "input": input })).await;
    let uri = &work["uri"];
    let input = json!({ "name": "Office", "color": "#336699" });
    desk.ask("calendarUpdate", json!({ "uri": uri, "input": input }))
        .await;
    let published = desk.ask("calendarPublish", json!({ "uri": uri })).await;
    assert_eq!(published["uri"], *uri);
    desk.ask("calendarUnpublish", json!({ "uri": uri })).await;
    assert!(
        desk.ask("calendars", json!({})).await["calendars"]
            .as_array()
            .unwrap()
            .len()
            > 1
    );

    let mut event = json!({
        "calendar": uri, "summary": "Standup", "location": "Room 2",
        "start": "2026-12-01T09:00:00", "end": "2026-12-01T09:15:00", "zone": "Europe/Bratislava",
        "repeat": { "freq": "daily", "interval": 1, "count": 3 },
        "organizer": { "email": "eva@box.local", "name": "Eva" },
        "attendees": [{ "email": "jan@box.local", "name": "Jan" }],
        "alarms": [10],
    });
    let made = desk.ask("eventCreate", json!({ "input": event })).await;
    let (id, etag) = (made["id"].clone(), made["etag"].clone());
    let range = json!({ "from": "2026-12-01", "to": "2026-12-31" });
    let shown = desk.ask("events", range).await;
    assert_eq!(shown["events"].as_array().unwrap().len(), 3, "{shown}");
    desk.ask("event", json!({ "id": id })).await;
    let invite = desk.ask("eventInvite", json!({ "id": id })).await;
    let invite = invite.as_str().unwrap().to_string();
    assert!(invite.contains("METHOD:REQUEST"), "{invite}");

    // Two pages with one event open: the second to save is told.
    event["summary"] = json!("Daily standup");
    let change = json!({ "id": id, "ifMatch": etag, "input": event });
    desk.ask("eventUpdate", change.clone()).await;
    assert_eq!(desk.refused("eventUpdate", change).await.0, 412);

    let removed = json!({ "id": id, "occurrence": "2026-12-02T09:00:00" });
    desk.ask("eventRemove", removed).await;

    let read = json!({ "email": "jan@box.local", "text": invite });
    let read = desk.ask("invitationRead", read).await;
    assert!(read.to_string().contains("Standup"), "{read}");
    let input = json!({ "ics": invite, "email": "jan@box.local", "status": "ACCEPTED" });
    let answered = desk
        .ask("invitationAnswer", json!({ "input": input }))
        .await;
    let reply = answered["reply"].as_str().unwrap_or(&invite).to_string();
    desk.ask("invitationApply", json!({ "text": reply })).await;
    desk.ask("calendarRemove", json!({ "uri": uri })).await;
}

#[actix_web::test]
async fn a_calendar_of_ones_own_is_not_read_from_elsewhere() {
    let desk = Desk::new();
    let calendars = desk.ask("calendars", json!({})).await;
    let own = &calendars["calendars"][0]["uri"];
    let refused = desk.refused("calendarRefresh", json!({ "uri": own })).await;
    assert!((400..500).contains(&refused.0), "{refused:?}");
    let input = json!({ "url": "ftp://calendar.example/one.ics", "name": "x" });
    let refused = desk
        .refused("calendarSubscribe", json!({ "input": input }))
        .await;
    assert!((400..500).contains(&refused.0), "{refused:?}");
}

#[actix_web::test]
async fn a_contact_is_kept_tagged_and_offered() {
    let desk = Desk::new();
    let input = json!({
        "name": "Jan Novák", "n": { "family": "Novák", "given": "Jan" }, "org": "Salmon",
        "emails": [{ "value": "jan@salmon.example", "label": "work" }],
        "phones": [{ "value": "+421 900 000 000", "label": "mobile" }],
        "addresses": [{ "street": "Hlavná 1", "locality": "Košice" }],
        "tags": ["friends"], "birthday": "1990-05-06",
    });
    let made = desk.ask("contactCreate", json!({ "input": input })).await;
    let id = &made["id"];
    let bare = desk
        .ask(
            "contactCreate",
            json!({ "input": { "name": "Only a name" } }),
        )
        .await;
    assert_eq!(bare["org"], Value::Null);
    assert_eq!(
        desk.ask("contacts", json!({})).await["contacts"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
    desk.ask("contact", json!({ "id": id })).await;
    let offered = desk
        .ask("contactMatches", json!({ "q": "jan", "want": "email" }))
        .await;
    assert!(
        offered.to_string().contains("jan@salmon.example"),
        "{offered}"
    );

    let tags = |tag: &str| json!({ "id": id, "input": { "tags": [tag] } });
    desk.ask("contactTagsAdd", tags("climbing")).await;
    let left = desk.ask("contactTagsRemove", tags("friends")).await;
    assert_eq!(left["tags"], json!(["climbing"]));
    assert_eq!(
        desk.ask("contactTagsSet", tags("work")).await["tags"],
        json!(["work"])
    );
    let change = json!({ "id": id, "input": { "name": "Jan N." } });
    assert_eq!(desk.ask("contactUpdate", change).await["name"], "Jan N.");
    desk.ask("contactPhotoRemove", json!({ "id": id })).await;
    desk.ask("contactRemove", json!({ "id": id })).await;
    assert_eq!(desk.refused("contact", json!({ "id": id })).await.0, 404);
}

#[actix_web::test]
async fn a_calendar_an_app_named_is_changed_by_its_name() {
    let desk = Desk::new();
    let method = actix_web::http::Method::from_bytes(b"MKCALENDAR").unwrap();
    let made = TestRequest::default()
        .method(method)
        .uri("/remote.php/dav/calendars/eva/me@work%20%2B1/");
    let (status, body) = desk.send(Some("eva"), made).await;
    assert_eq!(status, 201, "{body}");
    let uri = "me@work +1";
    let input = json!({ "name": "Work", "color": null });
    let named = desk
        .ask("calendarUpdate", json!({ "uri": uri, "input": input }))
        .await;
    assert_eq!(
        (&named["uri"], &named["name"]),
        (&json!(uri), &json!("Work"))
    );
    desk.ask("calendarRemove", json!({ "uri": uri })).await;
    assert_eq!(
        desk.refused("calendarRemove", json!({ "uri": uri }))
            .await
            .0,
        404
    );
}

#[actix_web::test]
async fn a_contact_goes_back_as_it_was_read() {
    let desk = Desk::new();
    let input = json!({ "name": "Jan", "nickname": null, "phones": null,
        "emails": [{ "value": "jan@box.local", "label": null }] });
    let made = desk
        .answer(Some("eva"), "contactCreate", json!({ "input": input }))
        .await;
    assert_eq!(made["errors"], Value::Null, "{made}");
}
