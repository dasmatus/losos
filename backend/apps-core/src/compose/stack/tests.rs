//! The stack file a shaped app becomes.

use super::*;
use crate::RunAs;
use alloc::{borrow::ToOwned, string::ToString};

/// An app's folder in memory: each file and what it holds.
struct Folder<'a>(&'a [(&'a str, &'a str)]);

impl AppFolder for Folder<'_> {
    type Error = &'static str;

    fn read(&self, path: &str) -> Result<Vec<u8>, Self::Error> {
        let file = self.0.iter().find(|(name, _)| *name == path);
        file.map(|(_, text)| text.as_bytes().to_vec())
            .ok_or("no such file")
    }

    fn walk(&self) -> Result<Vec<String>, Self::Error> {
        Ok(self.0.iter().map(|(name, _)| (*name).to_owned()).collect())
    }

    fn runs(&self, _path: &str) -> Result<bool, Self::Error> {
        Ok(false)
    }
}

fn ctx(release: &str) -> ShapeCtx {
    ShapeCtx::build()
        .release(release.into())
        .run_as(RunAs::Notshared)
        .reserved(Vec::new())
        .taken(Vec::new())
        .service(None)
        .done()
}

/// An app with the files `files`, as the stack of the release `board`.
fn stack(doc: Value, files: &[(&str, &str)]) -> Result<Stack, Refusal> {
    let ctx = ctx("board");
    let shipped: Vec<String> = files.iter().map(|(name, _)| (*name).to_string()).collect();
    let project = Project::shape(doc, &ctx, &shipped)?;
    Stack::build(&project, &ctx, Some(&Folder(files)))
}

#[test]
fn a_service_keeps_its_health_check_and_rolls_back() {
    let made = stack(
        json!({ "services": {
            "web": {
                "image": "a", "ports": [8080],
                "healthcheck": { "test": ["CMD", "true"], "interval": "5s", "x-odd": 1 },
            },
            "worker": { "image": "b", "platform": "linux/amd64", "restart": "on-failure" },
        }}),
        &[],
    )
    .unwrap();
    let web = &made.doc["services"]["web"];
    assert_eq!(
        web["healthcheck"],
        json!({ "test": ["CMD", "true"], "interval": "5s" })
    );
    assert_eq!(web["networks"], json!(["host"]));
    assert_eq!(web["cap_drop"], json!(["ALL"]));
    let order = |name: &str| made.doc["services"][name]["deploy"]["update_config"].clone();
    assert_eq!(order("web")["order"], "stop-first");
    assert_eq!(order("worker")["order"], "start-first");
    assert_eq!(order("worker")["failure_action"], "rollback");
    let worker = &made.doc["services"]["worker"];
    assert_eq!(
        worker["deploy"]["restart_policy"]["condition"],
        "on-failure"
    );
    assert!(worker.get("platform").is_none());
    let lines: Vec<String> = made.images.iter().map(Image::line).collect();
    assert!(
        lines.contains(&"b linux/amd64 missing".to_string()),
        "{lines:?}"
    );
}

#[test]
fn a_service_with_data_stops_first() {
    let made = stack(
        json!({
            "services": { "db": { "image": "a", "volumes": ["data:/data"] } },
            "volumes": { "data": {} },
        }),
        &[],
    )
    .unwrap();
    let deploy = &made.doc["services"]["db"]["deploy"];
    assert_eq!(deploy["update_config"]["order"], "stop-first");
}

#[test]
fn secrets_and_configs_are_named_by_what_they_hold() {
    let app = json!({
        "services": { "db": { "image": "a", "secrets": ["pw"], "configs": ["conf"] } },
        "secrets": { "pw": { "file": "./pw" } },
        "configs": { "conf": { "file": "./conf" } },
    });
    let first = stack(app.clone(), &[("pw", "one"), ("conf", "c")]).unwrap();
    let second = stack(app.clone(), &[("pw", "two"), ("conf", "c")]).unwrap();
    let name = |made: &Stack, kind: &str, key: &str| made.doc[kind][key]["name"].clone();
    assert_ne!(
        name(&first, "secrets", "pw"),
        name(&second, "secrets", "pw")
    );
    assert_eq!(
        name(&first, "configs", "conf"),
        name(&second, "configs", "conf")
    );
    let file = first.doc["secrets"]["pw"]["file"].as_str().unwrap();
    assert_eq!(first.shares[file.trim_start_matches("./")], b"one");
    let mounted = &first.doc["services"]["db"]["secrets"][0];
    assert_eq!(mounted["target"], "/run/secrets/pw");
    assert_eq!(mounted["uid"], "1000");
    assert_eq!(mounted["mode"], 0o400);
    assert!(!first.doc.to_string().contains("one"));
    assert!(stack(app, &[("pw", ""), ("conf", "c")]).is_err());
}

#[test]
fn names_fit_swarms_64_characters() {
    let source = Folder(&[("pw", "x")]);
    let release = "r".repeat(40);
    let project = Project::build()
        .compose(json!({ "services": {}, "secrets": { "pw": "pw" }, "configs": {} }))
        .dirs(Vec::new())
        .listeners(BTreeSet::new())
        .ports(Vec::new())
        .primary(None)
        .images(Vec::new())
        .done();
    let made = Stack::build(&project, &ctx(&release), Some(&source)).unwrap();
    let name = made.doc["secrets"]["pw"]["name"].as_str().unwrap();
    assert!(name.len() <= 64, "{name}");
}

#[test]
fn settings_files_are_read_and_a_dollar_stays_one() {
    let made = stack(
        json!({ "services": { "web": {
            "image": "a", "env_file": ["app.env"],
            "environment": { "MODE": "live", "PRICE": "$5" },
            "command": ["sh", "-c", "echo $HOME"],
        }}}),
        &[("app.env", "MODE=test\nTEAM=board\n")],
    )
    .unwrap();
    let web = &made.doc["services"]["web"];
    assert_eq!(
        web["environment"],
        json!({ "MODE": "live", "TEAM": "board", "PRICE": "$$5" })
    );
    assert_eq!(web["command"][2], "echo $$HOME");
}

#[test]
fn mounted_files_live_in_a_folder_named_by_what_they_hold() {
    let app = json!({ "services": { "web": {
        "image": "a", "volumes": ["./site:/srv:ro"],
        "tmpfs": "/tmp:size=1m", "shm_size": "64m",
    }}});
    let first = stack(app.clone(), &[("site/a.html", "one"), ("notes", "x")]).unwrap();
    let second = stack(app, &[("site/a.html", "two"), ("notes", "x")]).unwrap();
    assert_ne!(first.folders, second.folders);
    let volumes = &first.doc["services"]["web"]["volumes"];
    let version = first.folders.keys().next().unwrap();
    assert_eq!(
        volumes[0]["source"],
        format!("/var/lib/losos-stacks/notshared/board/{version}/site")
    );
    assert_eq!(volumes[1], json!({ "type": "tmpfs", "target": "/tmp" }));
    assert_eq!(volumes[2]["tmpfs"]["size"], 64 << 20);
}

#[test]
fn a_changed_file_moves_only_the_service_that_mounts_it() {
    let app = json!({ "services": {
        "web": { "image": "a", "volumes": ["./site:/srv"] },
        "worker": { "image": "a", "volumes": ["./jobs:/jobs"], "pull_policy": "always" },
        "plain": { "image": "a" },
    }});
    let first = stack(app.clone(), &[("site/a", "one"), ("jobs/b", "x")]).unwrap();
    let second = stack(app, &[("site/a", "two"), ("jobs/b", "x")]).unwrap();
    let source =
        |made: &Stack, name: &str| made.doc["services"][name]["volumes"][0]["source"].clone();
    assert_ne!(source(&first, "web"), source(&second, "web"));
    assert_eq!(source(&first, "worker"), source(&second, "worker"));
    assert_eq!(first.folders.len(), 2);
    let lines: Vec<String> = first.images.iter().map(Image::line).collect();
    assert_eq!(lines, ["a - missing", "a - fresh"]);
}
