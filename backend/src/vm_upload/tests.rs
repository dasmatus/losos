//! A copy from LosOS Cloud to the edge, with a socket for the one and a
//! shell script for the other.

use super::cloud_copy::CloudCopies;
use super::cloud_file::CloudFile;
use super::copy_end::End;
use super::Answer;
use serde_json::json;
use std::sync::Arc;
use std::time::Duration;

mod stand_ins;
use stand_ins::{edge, never_whole, Cloud};

#[test]
fn a_file_goes_from_the_callers_cloud_to_the_edge_whole() {
    let dir = assert_fs::TempDir::new().unwrap();
    let kept = dir.path().join("kept");
    let image = Cloud::image(700_000);
    let (cloud, stream) = Cloud::answering("200 OK", image.len(), image.clone());
    let file = CloudFile::ask(stream, "anna", "Images/a b\r\nX: 1&c.qcow2").unwrap();
    let copies = CloudCopies::default();
    let copy = copies.begin("Router", file.size()).unwrap();
    assert_eq!(copies.view()["copy"]["state"], "copying");

    let end = copy.carry(file, edge(&kept, r#"{"upload_id":"upl_1"}"#, 200));
    copies.settle(&copy, end, || panic!("a whole image is kept"));

    assert_eq!(std::fs::read(&kept).unwrap(), image);
    let view = copies.view();
    assert_eq!(
        view,
        json!({ "copy": {
            "id": view["copy"]["id"],
            "name": "Router", "size": 700_000, "sent": 700_000,
            "state": "stored", "upload_id": "upl_1", "error": null,
        }})
    );
    let asked = cloud.asked();
    assert_eq!(
        asked[0],
        "GET /cloud/api/files/content?path=Images%2Fa+b%0D%0AX%3A+1%26c.qcow2 HTTP/1.1"
    );
    assert!(asked.contains(&"X-Losos-Cloud-User: anna".to_string()));
    assert_eq!(asked.len(), 5, "the path may not add a header: {asked:?}");
}

#[test]
fn a_file_that_ends_early_never_looks_whole_to_the_edge() {
    let dir = assert_fs::TempDir::new().unwrap();
    let kept = dir.path().join("kept");
    let (_cloud, stream) = Cloud::answering("200 OK", 900_000, Cloud::image(300_000));
    let file = CloudFile::ask(stream, "anna", "disk.qcow2").unwrap();
    let copies = CloudCopies::default();
    let copy = copies.begin("Router", file.size()).unwrap();

    let end = copy.carry(file, edge(&kept, "{}", 200));
    let mut cleaned = false;
    copies.settle(&copy, end, || {
        assert_eq!(copies.begin("Early", 9).err().unwrap().status(), 409);
        cleaned = true;
    });
    assert!(cleaned);

    assert!(never_whole(&kept));
    assert_eq!(copies.view()["copy"]["state"], "failed");
}

#[test]
fn a_copy_called_off_half_way_is_broken_off_and_then_frees_the_place() {
    let dir = assert_fs::TempDir::new().unwrap();
    let kept = dir.path().join("kept");
    // LosOS Cloud goes quiet after 600 kB, with the connection open.
    let (_cloud, stream, quiet) = Cloud::stalling(900_000, Cloud::image(600_000));
    let file = CloudFile::ask(stream, "anna", "disk.qcow2").unwrap();
    let copies = CloudCopies::default();
    let copy = copies.begin("Router", file.size()).unwrap();
    assert_eq!(copies.begin("Second", 9).err().unwrap().status(), 409);

    let pipe = edge(&kept, r#"{"upload_id":"upl_1"}"#, 200);
    let carried = Arc::clone(&copy);
    let carrying = std::thread::spawn(move || carried.carry(file, pipe));
    while copies.view()["copy"]["sent"].as_u64() < Some(500_000) {
        std::thread::sleep(Duration::from_millis(5));
    }
    copies.stop("another copy");
    assert_eq!(copies.view()["copy"]["state"], "copying");
    let id = copies.view()["copy"]["id"].as_str().unwrap().to_string();
    copies.stop(&id);
    assert_eq!(copies.view()["copy"]["state"], "stopping");
    assert_eq!(copies.begin("Second", 9).err().unwrap().status(), 409);

    drop(quiet);
    let end = carrying.join().unwrap();
    let mut cleaned = false;
    copies.settle(&copy, end, || {
        assert_eq!(copies.begin("Early", 9).err().unwrap().status(), 409);
        cleaned = true;
    });
    assert!(cleaned);

    assert!(never_whole(&kept));
    assert_eq!(copies.view(), json!({ "copy": null }));
    assert!(copies.begin("Second", 9).is_ok());
}

#[test]
fn leaving_the_market_calls_the_running_copy_off_and_keeps_a_finished_ones_word() {
    let copies = CloudCopies::default();
    copies.call_off();
    let copy = copies.begin("Router", 9).unwrap();
    copies.settle(&copy, End::Stored("upl_1".to_string()), || {});
    copies.call_off();
    assert_eq!(copies.view()["copy"]["state"], "stored");
    let late = copies.stop(copies.view()["copy"]["id"].as_str().unwrap());
    assert_eq!(late["copy"]["state"], "stored", "a stop too late says so");
    assert_eq!(copies.view(), json!({ "copy": null }));
    copies.begin("Second", 9).unwrap();
    copies.call_off();
    assert_eq!(copies.view()["copy"]["state"], "stopping");
}

#[test]
fn the_edges_refusal_keeps_its_words() {
    let dir = assert_fs::TempDir::new().unwrap();
    let image = Cloud::image(1000);
    let (_cloud, stream) = Cloud::answering("200 OK", image.len(), image);
    let file = CloudFile::ask(stream, "anna", "disk.qcow2").unwrap();
    let copies = CloudCopies::default();
    let copy = copies.begin("Router", file.size()).unwrap();
    let pipe = edge(&dir.path().join("kept"), "the disk is over 512 GiB", 413);
    let end = copy.carry(file, pipe);
    let mut cleaned = false;
    copies.settle(&copy, end, || {
        assert_eq!(copies.begin("Early", 9).err().unwrap().status(), 409);
        cleaned = true;
    });
    assert!(cleaned);
    assert_eq!(copies.view()["copy"]["error"], "the disk is over 512 GiB");
}

#[test]
fn a_file_that_is_gone_or_no_image_is_refused() {
    assert_eq!(Cloud::refusal("404 Not Found", b"{}").status(), 400);
    assert_eq!(Cloud::refusal("409 Conflict", b"{}").status(), 400);
    assert_eq!(Cloud::refusal("200 OK", b"PK\x03\x04 a zip").status(), 415);
    assert_eq!(Cloud::refusal("200 OK", b"QF").status(), 415);
}

#[test]
fn an_answer_that_is_the_edges_own_trouble_is_a_502() {
    let answer = |status| Answer {
        status,
        body: r#"{"error":"why"}"#.to_string(),
    };
    assert!(answer(200).stored().is_ok());
    assert_eq!(answer(404).stored().unwrap_err().status(), 400);
    assert_eq!(*answer(415).stored().unwrap_err().message(), "why");
    assert_eq!(answer(500).stored().unwrap_err().status(), 502);
}
