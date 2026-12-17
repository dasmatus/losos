//! The pages drawn from fixtures, for a look at them in a browser without a
//! box: `cargo run --example preview -- <admin-ui dist> <out dir>` writes one
//! HTML file per page under `<out>/basic/`, beside which the dist's own
//! `assets/` can be served.

use losos_plugin::{Caller, Person, Principal, Request};
use losos_plugin_basic::handle_with;
use losos_plugin_basic::host::{Answer, Forwarded, Host, LoginAnswer};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

struct Preview {
    dist: PathBuf,
    state: &'static str,
}

impl Host for Preview {
    fn call(&mut self, _method: &str, path: &str, _ct: Option<&str>, _body: &[u8]) -> Answer {
        let json = match path {
            "/api/me" => {
                json!({"name": "matus", "displayName": "Matus", "admin": true, "standalone": true, "sections": [], "accent": "teal"})
            }
            "/api/settings" => json!({
                "sharingMyStorage": false, "hostName": "mattbox", "gpuEnable": false,
                "proxyEnable": true, "clusterEnable": false, "shareCompute": false,
                "computeWindowStart": "23:00", "computeWindowEnd": "07:00",
                "hardeningApparmor": false, "hardeningMalloc": false,
                "hardeningNosmt": false, "hardeningUsbguard": false
            }),
            "/api/options" => json!({"options": [], "stray": []}),
            "/api/pins" => json!({"pins": [], "limit": 24}),
            "/api/domains" => json!({"available": false}),
            "/api/status" => {
                json!({"state": self.state, "progress": 0, "message": if self.state == "building" { "building '/nix/store/…-nixos-system-mattbox'" } else { "" }, "job": "j1"})
            }
            "/api/storage" => {
                json!({"totalBytes": 250_000_000_000u64, "usedBytes": 61_000_000_000u64, "reserveBytes": 24_000_000_000u64})
            }
            _ => {
                return Answer {
                    status: 404,
                    json: Value::Null,
                }
            }
        };
        Answer { status: 200, json }
    }

    fn login(
        &mut self,
        _m: &str,
        path: &str,
        _f: &Forwarded,
        _s: Option<&str>,
        _b: Option<&Value>,
    ) -> Option<LoginAnswer> {
        (path == "health" && self.state != "login-down").then(|| LoginAnswer {
            status: 200,
            ..LoginAnswer::default()
        })
    }

    fn key_opens(&mut self, _key: &str) -> bool {
        false
    }

    fn ui_file(&mut self, path: &str) -> Option<Vec<u8>> {
        std::fs::read(self.dist.join(path)).ok()
    }

    fn apps_running(&mut self) -> (bool, bool) {
        (true, true)
    }

    fn office_folder(&mut self) -> bool {
        true
    }
}

/// A page to write: its file name, the route, the path, the query, the
/// box's rebuild state and the extra request headers.
type Shot<'a> = (
    &'a str,
    &'a str,
    &'a str,
    &'a str,
    &'a str,
    &'a [(&'a str, &'a str)],
);

impl Preview {
    /// Every page the preview writes.
    fn shots() -> Vec<Shot<'static>> {
        let job: &'static [(&str, &str)] = &[("x-losos-basic-job", "j1.0")];
        vec![
            ("overview", "/api/basic/", "/api/basic/", "", "idle", &[]),
            Self::page("storage", "/api/basic/storage", ""),
            Self::pane("network", "/api/basic/settings/network", "idle", &[]),
            Self::pane("hardware", "/api/basic/settings/hardware", "idle", &[]),
            Self::pane("security", "/api/basic/settings/security", "idle", &[]),
            Self::pane(
                "rebuilding",
                "/api/basic/settings/hardware",
                "building",
                job,
            ),
            Self::pane("done", "/api/basic/settings/hardware", "done", job),
            Self::pane("backup", "/api/basic/settings/backup", "idle", &[]),
            Self::page("search", "/api/basic/search", "q=st"),
            (
                "rail",
                "/api/basic/",
                "/api/basic/",
                "",
                "idle",
                &[
                    ("x-losos-basic-prefs", "theme=dark&rail=1"),
                    ("x-losos-basic-flash", "rail"),
                ],
            ),
            Self::sign_in("sign-in", "next=/basic/", "idle"),
            Self::sign_in("sign-in-key", "with=key&next=/basic/", "idle"),
            Self::sign_in("sign-in-code", "step=code&next=/basic/", "idle"),
            Self::sign_in("sign-in-starting", "next=/basic/", "login-down"),
        ]
    }

    /// A page of `/api/basic/{page}`.
    fn page(name: &'static str, path: &'static str, query: &'static str) -> Shot<'static> {
        (name, "/api/basic/{page}", path, query, "idle", &[])
    }

    /// A settings pane, with the box's rebuild `state`.
    fn pane(
        name: &'static str,
        path: &'static str,
        state: &'static str,
        extra: &'static [(&'static str, &'static str)],
    ) -> Shot<'static> {
        (name, "/api/basic/settings/{pane}", path, "", state, extra)
    }

    /// The sign-in page with `query`.
    fn sign_in(name: &'static str, query: &'static str, state: &'static str) -> Shot<'static> {
        let route = "/api/basic/sign-in";
        (name, route, route, query, state, &[])
    }

    /// One page, written as `<out>/basic/<name>.html`.
    fn shoot(dist: &Path, out: &Path, caller: &Caller, shot: &Shot<'static>) {
        let (name, route, path, query, state, extra) = *shot;
        let mut headers: Vec<(String, String)> = vec![
            ("x-forwarded-host".into(), "mattbox.local".into()),
            ("x-forwarded-proto".into(), "https".into()),
            (
                "accept-language".into(),
                std::env::var("LANG_HEADER").unwrap_or_else(|_| "en".into()),
            ),
        ];
        headers.extend(
            extra
                .iter()
                .map(|(k, v)| ((*k).to_string(), (*v).to_string())),
        );
        let req = Request {
            method: "GET".into(),
            path: path.into(),
            route: route.into(),
            params: vec![],
            query: query.into(),
            headers,
            body: vec![],
            caller: caller.clone(),
        };
        let mut host = Preview {
            dist: dist.to_path_buf(),
            state,
        };
        let resp = handle_with(&mut host, &req, 10);
        std::fs::write(out.join("basic").join(format!("{name}.html")), &resp.body).unwrap();
        println!("{name}: {}", resp.status);
    }
}

fn main() {
    let mut args = std::env::args().skip(1);
    let dist = PathBuf::from(args.next().expect("the admin UI's dist"));
    let out = PathBuf::from(args.next().expect("an out dir"));
    let caller = Caller {
        principal: Principal::Person(Person {
            name: "matus".into(),
            display_name: "Matus".into(),
            groups: vec![],
            admin: true,
        }),
        remote: "192.168.1.20".into(),
        section: "admin".into(),
    };
    std::fs::create_dir_all(out.join("basic")).unwrap();
    for shot in &Preview::shots() {
        Preview::shoot(&dist, &out, &caller, shot);
    }
    let css = Request {
        method: "GET".into(),
        path: "/api/basic/counts.css".into(),
        route: "/api/basic/counts.css".into(),
        params: vec![],
        query: "lang=en".into(),
        headers: vec![],
        body: vec![],
        caller,
    };
    let resp = handle_with(
        &mut Preview {
            dist,
            state: "idle",
        },
        &css,
        10,
    );
    std::fs::write(out.join("basic").join("counts.css"), &resp.body).unwrap();
}
