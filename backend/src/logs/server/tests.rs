use super::*;
use serde_json::{json, Value};

use actix_web::{test, App};
use std::os::unix::fs::PermissionsExt;

/// The spare key the reader is given.
enum SpareKey {
    Given,
}

impl SpareKey {
    fn text(&self) -> &'static str {
        match self {
            Self::Given => "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef",
        }
    }
}

fn reader(dir: &std::path::Path) -> web::Data<Reader> {
    let key = SpareKey::Given.text();
    let token = dir.join("admin-token");
    std::fs::write(&token, format!("{key}\n")).unwrap();
    let bin = dir.join("journalctl");
    std::fs::write(
        &bin,
        concat!(
            "#!/bin/sh\n",
            "echo \"$@\" > \"$(dirname \"$0\")/args\"\n",
            r#"echo '{"__CURSOR":"s=1;i=2","__REALTIME_TIMESTAMP":"1761739201000000","MESSAGE":"token=s3cr3t up","PRIORITY":"6","_SYSTEMD_UNIT":"lososd.service","_PID":"42"}'"#,
            "\n",
            r#"echo '{"__CURSOR":"s=1;i=1","__REALTIME_TIMESTAMP":"1761739200000000","MESSAGE":"starting","PRIORITY":"5","_SYSTEMD_UNIT":"lososd.service","_PID":"42"}'"#,
            "\n"
        ),
    )
    .unwrap();
    std::fs::set_permissions(&bin, std::fs::Permissions::from_mode(0o755)).unwrap();
    web::Data::new(Reader {
        logs: Logs::new(
            losos_logs::Journal::new(bin),
            losos_logs::Catalogue::single(DEFAULT_UNIT, "lososd.service"),
            Spare {
                token_file: Some(token),
                identity: true,
            },
            DEFAULT_UNIT,
        ),
        lososd: None,
        ui_dir: None,
        office: false,
    })
}

macro_rules! app {
    ($r:expr) => {
        test::init_service(App::new().app_data($r.clone()).configure(routes)).await
    };
}

mod excerpts;
mod page;

#[actix_web::test]
async fn the_api_wants_an_administrator() {
    let dir = tempfile::tempdir().unwrap();
    let r = reader(dir.path());
    let app = app!(r);
    let res =
        test::call_service(&app, test::TestRequest::get().uri("/api/logs").to_request()).await;
    assert_eq!(res.status(), 401);
    let res = test::call_service(
        &app,
        test::TestRequest::get()
            .uri("/api/logs")
            .insert_header(("Remote-User", "guest"))
            .insert_header(("Remote-Groups", "losos-viewers"))
            .to_request(),
    )
    .await;
    assert_eq!(res.status(), 403);
    let res = test::call_service(
        &app,
        test::TestRequest::get()
            .uri("/api/logs")
            .insert_header(("Authorization", "Bearer wrong"))
            .to_request(),
    )
    .await;
    assert_eq!(res.status(), 401);
}

#[actix_web::test]
async fn lines_come_oldest_first_and_redacted() {
    let dir = tempfile::tempdir().unwrap();
    let r = reader(dir.path());
    let app = app!(r);
    let v: Value = test::call_and_read_body_json(
        &app,
        test::TestRequest::get()
            .uri("/api/logs?unit=lososd&priority=5&span=hour")
            .insert_header(("Remote-User", "matus"))
            .insert_header(("Remote-Groups", "losos-owner,losos-admins"))
            .to_request(),
    )
    .await;
    assert_eq!(v["lines"][0]["message"], "starting");
    assert_eq!(v["lines"][1]["message"], "token=[hidden] up");
    assert_eq!(v["lines"][1]["pid"], 42);
    assert_eq!(v["newer"], "s=1;i=2");
    assert_eq!(v["sources"], json!(["lososd", "losos", "everything"]));
    let args = std::fs::read_to_string(dir.path().join("args")).unwrap();
    assert!(args.contains("--priority=5"), "{args}");
    assert!(args.contains("--since=-1h"), "{args}");
    assert!(args.contains("--unit=lososd.service"), "{args}");
}

#[actix_web::test]
async fn bad_filters_are_refused() {
    let key = SpareKey::Given.text();
    let dir = tempfile::tempdir().unwrap();
    let r = reader(dir.path());
    let app = app!(r);
    for uri in [
        "/api/logs?unit=*",
        "/api/logs?priority=9",
        "/api/logs?span=year",
        "/api/logs?before=--merge",
        "/api/logs?limit=0",
    ] {
        let res = test::call_service(
            &app,
            test::TestRequest::get()
                .uri(uri)
                .insert_header(("Authorization", format!("Bearer {key}")))
                .to_request(),
        )
        .await;
        assert_eq!(res.status(), 400, "{uri}");
    }
}

#[actix_web::test]
async fn a_download_is_a_text_file() {
    let key = SpareKey::Given.text();
    let dir = tempfile::tempdir().unwrap();
    let r = reader(dir.path());
    let app = app!(r);
    let res = test::call_service(
        &app,
        test::TestRequest::get()
            .uri("/api/logs/download?unit=lososd")
            .insert_header(("Authorization", format!("bearer {key}")))
            .to_request(),
    )
    .await;
    assert_eq!(res.status(), 200);
    let disposition = res
        .headers()
        .get(header::CONTENT_DISPOSITION)
        .unwrap()
        .to_str()
        .unwrap()
        .to_string();
    assert!(
        disposition.starts_with("attachment; filename=\"losos-lososd-"),
        "{disposition}"
    );
    let body = String::from_utf8(test::read_body(res).await.to_vec()).unwrap();
    assert!(
        body.contains(" lososd.service[42] notice: starting\n"),
        "{body}"
    );
    assert!(body.contains("token=[hidden] up"), "{body}");
}
