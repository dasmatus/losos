use super::*;

use actix_web::{test, App};
use std::os::unix::fs::PermissionsExt;

/// The spare key the reader is given.
pub(in crate::logs) enum SpareKey {
    Given,
}

impl SpareKey {
    pub(in crate::logs) fn text(&self) -> &'static str {
        match self {
            Self::Given => "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef",
        }
    }
}

pub(in crate::logs) fn reader(dir: &std::path::Path) -> web::Data<Reader> {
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
        graph: Graph::schema().unwrap(),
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
