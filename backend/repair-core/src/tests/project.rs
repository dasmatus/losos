//! A project's own file, made into one this box runs.

use alloc::string::String;
use alloc::vec::Vec;

use serde_json::{json, Value};

use crate::project::{Lososifier, Unfit};

fn made(ours: &Value, theirs: &Value) -> Result<Vec<Value>, Unfit> {
    let mut number = 0;
    let mut draw = |chars: usize| {
        number += 1;
        alloc::format!("made{number}").repeat(chars.div_ceil(5))
    };
    Lososifier::new(ours, true).run(theirs, &mut draw)
}

/// `IHateMoney` as the Store sets it up.
fn store() -> Value {
    json!({
        "x-losos": { "port": 13100 },
        "services": { "service": {
            "image": "docker.io/ihatemoney/ihatemoney:latest",
            "environment": { "HOME": "/data", "PORT": "13100", "SECRET_KEY": "the owner's own",
                "SESSION_COOKIE_SECURE": "False" },
            "volumes": ["data:/database"],
        } },
        "volumes": { "data": {} },
    })
}

/// The project's `docker-compose.yml`, as it is on GitHub.
fn theirs() -> Value {
    json!({ "version": "3.9", "services": { "ihatemoney": {
        "image": "ihatemoney/ihatemoney:latest",
        "container_name": "ihatemoney",
        "environment": [
            "DEBUG=False", "ACTIVATE_DEMO_PROJECT=True", "ADMIN_PASSWORD=",
            "MAIL_DEFAULT_SENDER=Budget manager <admin@example.com>",
            "SECRET_KEY=tralala", "SESSION_COOKIE_SECURE=True", "FORCE_HTTPS=true", "PORT=8000", "PUID=0", "PGID=0",
            "SQLALCHEMY_DATABASE_URI=sqlite:////database/ihatemoney.db",
        ],
        "volumes": ["/path/to/local/dir/for/sqlite/db:/database"],
        "ports": ["8000:8000"],
        "restart": "unless-stopped",
    } } })
}

#[test]
fn a_projects_file_keeps_what_is_the_owners() {
    let files = made(&store(), &theirs()).unwrap();
    let ports: Vec<&Value> = files.iter().map(|file| &file["x-losos"]["port"]).collect();
    assert_eq!(ports, [&json!(8000), &json!(13100)]);
    let service = &files[0]["services"]["service"];
    assert_eq!(service["image"], "docker.io/ihatemoney/ihatemoney:latest");
    assert_eq!(service["volumes"], json!(["data:/database"]));
    assert_eq!(
        service["environment"],
        json!({
            "DEBUG": "False", "ACTIVATE_DEMO_PROJECT": "True", "SECRET_KEY": "the owner's own",
            "PORT": "8000", "SQLALCHEMY_DATABASE_URI": "sqlite:////database/ihatemoney.db",
            "HOME": "/data", "SESSION_COOKIE_SECURE": "False",
        })
    );
    assert!(service.get("ports").is_none() && service.get("restart").is_none());
    assert_eq!(
        files[1]["services"]["service"]["environment"]["PORT"],
        "13100"
    );
}

#[test]
fn a_database_comes_with_one_new_password() {
    let ours = json!({ "services": { "web": { "image": "team/wiki:1" } } });
    let theirs = json!({ "services": {
        "app": {
            "image": "team/wiki:${VERSION:-2}",
            "environment": {
                "DATABASE_URL": "postgres://wiki:${DB_PASSWORD:-hunter2}@db:5432/wiki",
                "SECRET": "changeme", "TEAM_ID": "${TEAM_ID}",
            },
            "depends_on": ["db", "proxy"],
            "volumes": ["./files:/var/files", "/etc/localtime:/etc/localtime:ro"],
            "ports": ["127.0.0.1:3000:3000"],
        },
        "db": {
            "image": "postgres:17",
            "environment": ["POSTGRES_PASSWORD=${DB_PASSWORD:-hunter2}", "POSTGRES_USER=wiki"],
            "volumes": ["pg:/var/lib/postgresql/data"],
        },
        "proxy": { "image": "caddy:2" },
        "updates": {
            "image": "containrrr/watchtower",
            "volumes": ["/var/run/docker.sock:/var/run/docker.sock"],
        },
    }, "volumes": { "pg": null } });
    let file = made(&ours, &theirs).unwrap().remove(0);
    let services = file["services"].as_object().unwrap();
    let names: Vec<&String> = services.keys().collect();
    assert_eq!(names, ["web", "db", "proxy"]);
    let (web, db) = (&services["web"], &services["db"]);
    assert_eq!(web["image"], "team/wiki:1");
    let password = db["environment"]["POSTGRES_PASSWORD"].as_str().unwrap();
    assert!(password.len() >= 32 && !password.contains("hunter2"));
    assert_eq!(
        web["environment"]["DATABASE_URL"],
        alloc::format!("postgres://wiki:{password}@db:5432/wiki")
    );
    let secret = web["environment"]["SECRET"].as_str().unwrap();
    assert!(secret.len() >= 32 && secret != password);
    assert!(web["environment"].get("TEAM_ID").is_none());
    assert_eq!(web["volumes"], json!(["var-files:/var/files"]));
    assert_eq!(file["volumes"], json!({ "var-files": {}, "pg": {} }));
    assert_eq!(file["x-losos"]["port"], 3000);
}

#[test]
fn a_port_that_cannot_move_is_offered_as_it_is() {
    let mut theirs = theirs();
    let service = &mut theirs["services"]["ihatemoney"];
    service["environment"] = json!({ "MODE": "live" });
    let files = made(&store(), &theirs).unwrap();
    assert_eq!(files.len(), 1);
    assert_eq!(files[0]["x-losos"]["port"], 8000);
    assert_eq!(
        files[0]["services"]["service"]["environment"]["PORT"],
        "8000"
    );
    // A command says it as well as a setting does.
    theirs["services"]["ihatemoney"]["command"] = json!("serve --listen :8000 --max=80001");
    let files = made(&store(), &theirs).unwrap();
    assert_eq!(
        files[1]["services"]["service"]["command"],
        "serve --listen :13100 --max=80001"
    );
}

#[test]
fn another_image_s_file_is_not_used() {
    let mut theirs = theirs();
    theirs["services"]["ihatemoney"]["image"] = json!("someone/else");
    assert_eq!(made(&store(), &theirs), Err(Unfit::OtherImage));
    assert_eq!(made(&store(), &json!("text")), Err(Unfit::Shape));
}
