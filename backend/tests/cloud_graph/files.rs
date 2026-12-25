//! Files, the trash, photos and Office.

use super::desk::Desk;
use serde_json::{json, Value};

#[actix_web::test]
async fn a_file_is_found_moved_starred_and_thrown_away() {
    let desk = Desk::new();
    desk.ask("folderCreate", json!({ "input": { "path": "Trips" } }))
        .await;
    let id = desk.put("Trips/plan.txt", "one").await;
    desk.put("Trips/plan.txt", "two").await;

    let home = desk.ask("folder", json!({ "path": "" })).await;
    assert_eq!(home["entries"][0]["name"], "Trips");
    let trips = desk.ask("folder", json!({ "path": "Trips" })).await;
    assert_eq!(trips["entries"][0]["id"], id);
    assert_eq!(
        desk.refused("folder", json!({ "path": "Nowhere" })).await.0,
        404
    );

    let versions = desk
        .ask("fileVersions", json!({ "path": "Trips/plan.txt" }))
        .await;
    if let Some(old) = versions["versions"].as_array().and_then(|all| all.first()) {
        let input = json!({ "id": id, "mtime": old["mtime"] });
        desk.ask("fileVersionRestore", json!({ "input": input }))
            .await;
    }
    let input = json!({ "path": "Trips/plan.txt", "favorite": true });
    assert_eq!(
        desk.ask("fileFavorite", json!({ "input": input })).await["favorite"],
        true
    );
    for field in ["filesRecent", "filesFavorite"] {
        assert_eq!(
            desk.ask(field, json!({})).await["entries"][0]["id"],
            id,
            "{field}"
        );
    }
    let found = desk.ask("filesSearch", json!({ "q": "plan" })).await;
    assert_eq!(found["entries"][0]["id"], id);
    desk.ask("filesMedia", json!({ "kind": "image", "limit": 5 }))
        .await;

    let input = json!({ "from": "Trips/plan.txt", "to": "plan.txt" });
    assert_eq!(
        desk.ask("fileMove", json!({ "input": input })).await["id"],
        id
    );
    let input = json!({ "from": "plan.txt", "to": "copy.txt" });
    desk.ask("fileCopy", json!({ "input": input })).await;
    let again = desk.refused("fileCopy", json!({ "input": input })).await;
    assert_eq!(again.1, "exists");
    let moved = desk.ask("fileById", json!({ "id": id })).await;
    assert_eq!(moved["path"], "plan.txt");
}

#[actix_web::test]
async fn the_trash_gives_back_and_forgets() {
    let desk = Desk::new();
    for name in ["a.txt", "b.txt", "c.txt"] {
        desk.put(name, name).await;
    }
    let input = json!({ "paths": ["a.txt", "b.txt", "c.txt"] });
    let thrown = desk.ask("filesDelete", json!({ "input": input })).await;
    assert_eq!(thrown["trashed"].as_array().unwrap().len(), 3);
    let trash = desk.ask("trash", json!({})).await;
    let one = |at: usize| json!({ "input": { "id": trash["entries"][at]["id"] } });
    assert_eq!(desk.ask("trashRestore", one(0)).await["dir"], false);
    assert_eq!(desk.ask("trashDelete", one(1)).await, true);
    assert_eq!(desk.ask("trashEmpty", json!({})).await["deleted"], 1);
}

#[actix_web::test]
async fn a_photo_says_what_is_known_of_it() {
    let desk = Desk::new();
    let mut picture = std::io::Cursor::new(Vec::new());
    image::RgbImage::new(8, 6)
        .write_to(&mut picture, image::ImageFormat::Png)
        .unwrap();
    let id = desk.put("one.png", picture.into_inner()).await;
    let photos = desk.ask("photos", json!({})).await;
    assert!(photos.to_string().contains("one.png"), "{photos}");
    let photo = desk.ask("photo", json!({ "id": id })).await;
    assert_eq!(photo["id"], id);
    let input = json!({ "input": { "name": "Eva" }, "id": 7 });
    let nobody = desk.answer(Some("eva"), "photoPersonName", input).await;
    assert_eq!(
        nobody["errors"][0]["extensions"]["status"].as_u64(),
        Some(404),
        "{nobody}"
    );
}

#[actix_web::test]
async fn office_opens_and_converts_what_it_can() {
    let desk = Desk::new();
    let types = desk.ask("officeTypes", json!({})).await;
    assert!(types["extensions"].as_array().unwrap().len() > 3);
    let id = desk.put("Note.paper", "# Note\n").await;
    let file = |id: i64| json!({ "input": { "fileId": id.to_string() } });
    let opened = desk.ask("officeOpen", file(id)).await;
    assert_eq!(
        (&opened["kind"], &opened["writable"]),
        (&json!("native"), &json!(true))
    );
    let text = desk.put("plain.bin", "x").await;
    let refused = desk.refused("officeImportPrepare", file(text)).await;
    assert!((400..500).contains(&refused.0), "{refused:?}");
    let refused = desk.refused("officeConvert", file(text)).await;
    assert!((400..500).contains(&refused.0), "{refused:?}");
    let refused = desk.refused("officeTemplate", json!({ "id": text })).await;
    assert!((400..500).contains(&refused.0), "{refused:?}");
    let template = desk.put("Letter.tmplt", "Dear reader").await;
    let read = desk.ask("officeTemplate", json!({ "id": template })).await;
    assert_eq!(read, Value::from("Dear reader"));
    for text in ["", "2026", "null", "\"x\""] {
        let template = desk.put("Odd.tmplt", text).await;
        let read = desk.ask("officeTemplate", json!({ "id": template })).await;
        assert_eq!(read, Value::from(text));
    }
}
