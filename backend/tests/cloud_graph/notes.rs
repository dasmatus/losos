//! Notes, the knowledge bases made of them, and the sites people read.

use super::desk::Desk;
use serde_json::{json, Value};

#[actix_web::test]
async fn a_vault_is_read_searched_and_published() {
    let desk = Desk::new();
    desk.ask("folderCreate", json!({ "input": { "path": "Garden" } }))
        .await;
    desk.put(
        "Garden/Roses.md",
        "---\ntags: [red]\n---\n# Roses\n\nSee [[Soil]] #plants\n- [ ] water\n",
    )
    .await;
    desk.put("Garden/Soil.md", "# Soil\n\nWater drains.\n")
        .await;

    let vault = desk.ask("vault", json!({ "path": "Garden" })).await;
    assert!(vault.to_string().contains("Roses"), "{vault}");
    let hits = desk
        .ask("vaultSearch", json!({ "path": "Garden", "q": "drains" }))
        .await;
    assert_eq!(hits["hits"].as_array().unwrap().len(), 1, "{hits}");
    desk.ask("vaultRoot", json!({ "path": "Garden/Roses.md" }))
        .await;

    let input = json!({ "path": "Garden", "title": "The garden", "audience": "box" });
    let made = desk
        .ask("knowledgeBaseCreate", json!({ "input": input }))
        .await;
    let (id, slug) = (&made["id"], &made["slug"]);
    let listed = desk.ask("knowledgeBases", json!({})).await;
    assert!(listed.to_string().contains("The garden"), "{listed}");

    // For people on this box: somebody nobody signed in is told so.
    let site = desk.ask("site", json!({ "slug": slug })).await;
    assert_eq!(site["title"], "The garden");
    let shut = desk.answer(None, "site", json!({ "slug": slug })).await;
    assert_eq!(shut["errors"][0]["extensions"]["status"], 401, "{shut}");

    let input = json!({ "audience": "anyone" });
    desk.ask("knowledgeBaseUpdate", json!({ "id": id, "input": input }))
        .await;
    let open = desk.answer(None, "site", json!({ "slug": slug })).await;
    assert_eq!(open["data"]["site"]["audience"], "anyone", "{open}");
    let sites = desk.answer(None, "sites", json!({ "q": "drains" })).await;
    assert_eq!(sites["errors"], Value::Null, "{sites}");
    assert_eq!(sites["data"]["sites"]["hits"][0]["path"], "Soil.md");
    let found = json!({ "slug": slug, "q": "drains" });
    let found = desk.answer(None, "siteSearch", found).await;
    assert_eq!(found["errors"], Value::Null, "{found}");

    let gone = json!({ "id": id });
    assert_eq!(desk.ask("knowledgeBaseRemove", gone.clone()).await, true);
    assert_eq!(desk.refused("knowledgeBaseRemove", gone).await.0, 404);
}

#[actix_web::test]
async fn boards_are_read() {
    let desk = Desk::new();
    let boards = desk.ask("boards", json!({})).await;
    assert_eq!(
        boards["boards"].as_array().map(Vec::len),
        Some(0),
        "{boards}"
    );
    assert_eq!(desk.refused("board", json!({ "id": 9 })).await.0, 404);
    let collections = desk.ask("collections", json!({})).await;
    assert!(collections["collections"].as_array().unwrap().len() > 1);
}
