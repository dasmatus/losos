//! A buyer's own disk image: uploaded once, fetched only by its token.

use serde_json::{json, Value};

use super::common::{Edge, GOOD_TOKEN, OTHER_TOKEN};
use super::rig::Rig;
use super::{auth, parse, with};

/// A QCOW2 version 3 header for a disk of `virtual_size` bytes, padded to
/// `len` bytes.
pub(crate) fn qcow2(virtual_size: u64, len: usize) -> Vec<u8> {
    let mut file = vec![0u8; len.max(32)];
    file[..4].copy_from_slice(b"QFI\xfb");
    file[4..8].copy_from_slice(&3u32.to_be_bytes());
    file[24..32].copy_from_slice(&virtual_size.to_be_bytes());
    file
}

pub(crate) async fn put(edge: &Edge, path: &str, body: Vec<u8>) -> (u16, String) {
    let response = edge
        .client()
        .put(format!("{}{path}", edge.base()))
        .body(body)
        .send()
        .await
        .expect("upload reaches the registrar");
    let status = response.status().as_u16();
    (status, response.text().await.unwrap_or_default())
}

/// The fetch token is only in the store; read it there, as the
/// machine's box is told it, and fetch the upload whole and ranged.
async fn fetched_by_token(edge: &Edge, upload_id: &str, file: &[u8], body: &str) {
    // The harness key is a test key, so the store is the test ledger.
    let store: Value = serde_json::from_str(
        &std::fs::read_to_string(edge.dir().join("market-test.json")).expect("market-test.json"),
    )
    .expect("store is JSON");
    let token = store["uploads"][upload_id]["token"]
        .as_str()
        .expect("token");
    assert!(!body.contains(token), "the owner's view carries no token");
    let fetch = |token: &str| {
        edge.client()
            .get(format!("{}/market/vm-images/fetch/{token}", edge.base()))
    };
    let fetched = fetch(token).send().await.expect("fetch");
    assert_eq!(fetched.status().as_u16(), 200);
    assert_eq!(fetched.bytes().await.expect("bytes").as_ref(), file);
    let ranged = fetch(token)
        .header("range", "bytes=24-31")
        .send()
        .await
        .expect("ranged fetch");
    assert_eq!(ranged.status().as_u16(), 206);
    assert_eq!(
        ranged.bytes().await.expect("bytes").as_ref(),
        &(3u64 << 30).to_be_bytes()
    );
    let response = fetch(&"0".repeat(64)).send().await.expect("fetch");
    assert_eq!(response.status().as_u16(), 404);
}

#[tokio::test]
async fn an_uploaded_qcow2_is_kept_and_only_its_token_fetches_it() {
    let rig = Rig::start("vm-upload", 64 * 1024).await;
    let edge = rig.edge();

    let ticket = |name: &str| {
        with(
            auth("buyer-box", OTHER_TOKEN),
            json!({ "name": name, "efi": true }),
        )
    };
    let (status, _) = edge
        .post(
            "/market/vm-images/ticket",
            with(auth("buyer-box", "wrong"), json!({ "name": "x" })),
        )
        .await;
    assert_eq!(status, 401);

    // Not a QCOW2.
    let (status, body) = edge.post("/market/vm-images/ticket", ticket("junk")).await;
    assert_eq!(status, 201, "{body}");
    let path = parse(&body)["upload_path"]
        .as_str()
        .expect("path")
        .to_string();
    let (status, _) = put(edge, &path, b"<html>not a disk</html>".repeat(4)).await;
    assert_eq!(status, 415);
    // Too large.
    let (status, _) = put(edge, &path, qcow2(1 << 30, 128 * 1024)).await;
    assert_eq!(status, 413);
    assert!(
        std::fs::read_dir(edge.dir().join("vm-images"))
            .expect("upload dir")
            .next()
            .is_none(),
        "refused uploads leave no file"
    );

    // A good one, with a 3 GiB virtual disk.
    let (status, body) = edge.post("/market/vm-images/ticket", ticket("mine")).await;
    assert_eq!(status, 201, "{body}");
    let ticket_view = parse(&body);
    let upload_id = ticket_view["upload_id"].as_str().expect("id").to_string();
    let path = ticket_view["upload_path"]
        .as_str()
        .expect("path")
        .to_string();
    let file = qcow2(3 << 30, 40 * 1024);
    let (status, body) = put(edge, &path, file.clone()).await;
    assert_eq!(status, 201, "{body}");
    assert_eq!(parse(&body)["min_disk_gib"], 3);
    // The ticket is spent.
    let (status, _) = put(edge, &path, file.clone()).await;
    assert_eq!(status, 404);

    let (_, body) = edge
        .post("/market/account", auth("buyer-box", OTHER_TOKEN))
        .await;
    let account = parse(&body);
    let mine = account["uploads"]
        .as_array()
        .expect("uploads")
        .iter()
        .find(|u| u["id"] == upload_id.as_str())
        .expect("the stored upload is listed");
    assert_eq!(mine["stored"], true);
    assert_eq!(mine["name"], "mine");
    assert!(!body.contains(path.trim_start_matches("/market/vm-images/upload/")));

    fetched_by_token(edge, &upload_id, &file, &body).await;

    // Another tenant cannot remove it; the owner can, and the file goes.
    let (status, _) = edge
        .post(
            "/market/vm-images/remove",
            with(
                auth("seller-box", GOOD_TOKEN),
                json!({ "upload_id": upload_id }),
            ),
        )
        .await;
    assert_eq!(status, 404);
    let (status, _) = edge
        .post(
            "/market/vm-images/remove",
            with(
                auth("buyer-box", OTHER_TOKEN),
                json!({ "upload_id": upload_id }),
            ),
        )
        .await;
    assert_eq!(status, 204);
    assert!(!edge
        .dir()
        .join(&format!("vm-images/{upload_id}.qcow2"))
        .exists());

    rig.end().await;
}
