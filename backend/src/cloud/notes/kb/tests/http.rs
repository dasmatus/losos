use super::*;
use crate::office::archive::{pack_plain, Kind};
use actix_web::test::TestRequest;

async fn get(cloud: &Cloud, who: Option<&Who>, uri: &str) -> (u16, String) {
    let req = TestRequest::get().uri(uri).to_http_request();
    let path = req.path().to_owned();
    let r = public(&req, cloud, who, &path);
    let status = r.status().as_u16();
    let body = actix_web::body::to_bytes(r.into_body())
        .await
        .unwrap_or_default();
    (status, String::from_utf8_lossy(&body).into_owned())
}

fn eva() -> Who {
    Who::build()
        .login("eva".into())
        .name("Eva".into())
        .email(String::new())
        .via(crate::cloud::auth::Via::Header)
        .done()
}

#[actix_web::test]
async fn anyone_reads_a_public_site_but_never_a_private_note() {
    let (_d, cloud) = cloud(true);
    write(&cloud, "ann", "Garden/Open.md", "# Open");
    write(
        &cloud,
        "ann",
        "Garden/Secret.md",
        "---\nprivate: true\n---\nsecret words",
    );
    write(&cloud, "ann", "Garden/.obsidian/app.json", "{}");
    write(&cloud, "ann", "Elsewhere.md", "not published");
    create(&cloud.store, "ann", "Garden", "Garden", Audience::Anyone).unwrap();
    let (status, body) = get(&cloud, None, "/kb/api/garden/site").await;
    assert_eq!(status, 200, "{body}");
    assert!(
        body.contains("Open.md") && !body.contains("Secret.md"),
        "{body}"
    );
    assert!(
        !body.contains("\"root\":\"Garden\""),
        "the folder's place stays private: {body}"
    );
    assert_eq!(
        get(&cloud, None, "/kb/api/garden/note?path=Open.md").await,
        (200, "# Open".into())
    );
    for path in [
        "Secret.md",
        "../Elsewhere.md",
        ".obsidian/app.json",
        "%2E%2E/Elsewhere.md",
        "Missing.md",
    ] {
        let (status, body) = get(&cloud, None, &format!("/kb/api/garden/note?path={path}")).await;
        assert_eq!(status, 404, "{path}: {body}");
        assert!(!body.contains("secret") && !body.contains("not published"));
    }
    let (_, body) = get(&cloud, None, "/kb/api/garden/search?q=secret").await;
    assert!(body.contains("\"hits\":[]"), "{body}");
    assert_eq!(get(&cloud, None, "/kb/api/nothing/site").await.0, 404);
}

#[actix_web::test]
async fn a_box_site_wants_someone_signed_in() {
    let (_d, cloud) = cloud(true);
    write(&cloud, "ann", "Team/Plan.md", "plan");
    create(&cloud.store, "ann", "Team", "Team", Audience::Box).unwrap();
    assert_eq!(get(&cloud, None, "/kb/api/team/site").await.0, 401);
    assert_eq!(
        get(&cloud, None, "/kb/api/team/note?path=Plan.md").await.0,
        401
    );
    assert_eq!(
        get(&cloud, Some(&eva()), "/kb/api/team/note?path=Plan.md")
            .await
            .0,
        200
    );
}

#[actix_web::test]
async fn without_the_mesh_no_site_answers() {
    let (_d, cloud) = cloud(true);
    write(&cloud, "ann", "Garden/Open.md", "x");
    create(&cloud.store, "ann", "Garden", "Garden", Audience::Anyone).unwrap();
    let cloud = Cloud {
        config: Config {
            knowledge_bases: false,
            ..Config::default()
        },
        ..cloud
    };
    assert_eq!(get(&cloud, None, "/kb/api/garden/site").await.0, 404);
    assert_eq!(
        get(&cloud, Some(&eva()), "/kb/api/garden/site").await.0,
        404
    );
}

#[actix_web::test]
async fn a_packed_diagram_reads_as_its_text_and_its_pictures() {
    let (_d, cloud) = cloud(true);
    let canvas = r#"{"nodes":[{"type":"file","file":"cat.png"}],"edges":[]}"#;
    let mut cat = |file: &str| (file == "cat.png").then(|| b"MEOW".to_vec());
    let Ok(packed) = pack_plain(Kind::Canvas, "Map.canvasx", canvas, &mut cat) else {
        eprintln!("skipping: no xz");
        return;
    };
    write(&cloud, "ann", "Garden/Open.md", "# Open");
    let store = &cloud.store;
    store
        .write_bytes("ann", "Garden/Map.canvasx", &packed)
        .unwrap();
    create(store, "ann", "Garden", "Garden", Audience::Anyone).unwrap();
    let (status, body) = get(&cloud, None, "/kb/api/garden/note?path=Map.canvasx").await;
    assert_eq!(status, 200, "{body}");
    assert!(body.contains("media/cat.png"), "{body}");
    let picture = "/kb/api/garden/picture?path=";
    assert_eq!(
        get(&cloud, None, &format!("{picture}Map.canvasx&name=cat.png")).await,
        (200, "MEOW".into())
    );
    for away in ["Map.canvasx&name=dog.png", "Open.md&name=cat.png"] {
        let (status, _) = get(&cloud, None, &format!("{picture}{away}")).await;
        assert_eq!(status, 404, "{away}");
    }
}
