//! New PCs end to end: the switch, the DISCOVER, a box's offer, and what a PC
//! that boots from the network is told.

use std::time::Duration;

use losos_registrar::opts::ManageOpts;
use serde_json::{json, Value};
use tokio::net::UdpSocket;

use super::common::{Edge, TenantSpec};
use super::{get, key, TOKEN};

/// What the tests ask.
enum Path {
    Boot,
    Pc,
}

impl Path {
    fn as_str(&self) -> &'static str {
        match self {
            Self::Boot => "/netboot/boot?mac=52:54:00:12:34:56&model=QEMU%20PC",
            Self::Pc => "/manage/api/netboot/pcs/52:54:00:12:34:56",
        }
    }
}

/// An edge that installs PCs, and the socket of a box on its network.
struct Office {
    edge: Edge,
    key: String,
    box_side: UdpSocket,
}

impl Office {
    async fn start() -> Self {
        let box_side = UdpSocket::bind("127.0.0.1:0").await.unwrap();
        let target = box_side.local_addr().unwrap().to_string();
        let tenant = TenantSpec::new("office-box", "office-box.example.test", TOKEN);
        let edge = Edge::start_custom("netboot", &[tenant], move |opts, dir| {
            opts.set_manage(Some(
                ManageOpts::keyed(dir.path_str("manage-key"))
                    .with_netboot_marker(Some(dir.path_str("open")))
                    .with_netboot_discover(Some(target)),
            ));
        })
        .await;
        let key = key(&edge);
        Self {
            edge,
            key,
            box_side,
        }
    }

    async fn post(&self, path: &str, body: Value) -> (u16, Value) {
        let url = format!("{}{path}", self.edge.base());
        let request = self.edge.client().post(url).bearer_auth(&self.key);
        let said = request.json(&body).send().await.unwrap();
        let status = said.status().as_u16();
        (status, said.json().await.unwrap_or_default())
    }

    async fn offer(&self, token: &str, image: Value) -> u16 {
        let offer = json!({
            "image": image,
            "lease": { "overrides": "{ ... }: { }", "seal": "seal", "key": "key" },
        });
        let body = json!({
            "appliance_id": "office-box",
            "hostname": "office-box.example.test",
            "token": token,
            "offer": offer,
        });
        self.post("/netboot/offer", body).await.0
    }

    async fn switch(&self, open: bool) -> Value {
        let body = json!({ "open": open });
        self.post("/manage/api/netboot", body).await.1
    }

    /// Where the script sends the installer for its settings.
    async fn lease_path(&self) -> String {
        let script = self.boot().await;
        let lease = script.split("losos.lease=").nth(1).expect(&script);
        let lease = lease.split_whitespace().next().unwrap();
        lease
            .strip_prefix(self.edge.base())
            .expect(lease)
            .to_string()
    }

    async fn boot(&self) -> String {
        let (status, script) = get(&self.edge, Path::Boot.as_str(), None).await;
        assert_eq!(status, 200, "{script}");
        script
    }

    /// Wait for a DISCOVER.
    async fn discovered(&self) -> bool {
        let mut packet = [0; 64];
        let heard = self.box_side.recv_from(&mut packet);
        tokio::time::timeout(Duration::from_secs(5), heard)
            .await
            .is_ok()
    }

    fn image() -> Value {
        json!({
            "address": "192.168.1.20",
            "id": "abc-losos-netboot",
            "cmdline": "init=/nix/store/abc/init loglevel=4",
        })
    }
}

#[tokio::test]
async fn a_pc_with_empty_disks_installs_by_itself() {
    let office = Office::start().await;
    // Off: no answer but the PC's own disk, and nothing on the list.
    assert!(office.boot().await.contains("own disk"));
    let page = office.switch(true).await;
    assert_eq!((&page["open"], &page["pcs"]), (&json!(true), &json!([])));
    assert!(office.edge.dir().join("open").exists());
    assert!(office.discovered().await, "the edge asks for boxes");

    assert_eq!(office.offer(TOKEN, Value::Null).await, 200);
    assert!(office.boot().await.contains("preparing"));
    assert!(office.discovered().await, "a new PC asks for boxes again");
    assert_eq!(office.offer(TOKEN, Office::image()).await, 200);
    let path = office.lease_path().await;
    // The installer asks again when an answer was lost on the way.
    for _ in 0..2 {
        let (status, said) = get(&office.edge, &format!("{path}?used=false"), None).await;
        assert_eq!(status, 200, "{said}");
        let said: Value = serde_json::from_str(&said).unwrap();
        assert_eq!(said["overrides"], "{ ... }: { }");
    }
    assert!(office.boot().await.contains("own disk"), "installed once");
    let page = office.switch(false).await;
    assert_eq!(page["pcs"][0]["state"], "done");
    assert!(!office.edge.dir().join("open").exists());
    office.edge.shutdown().await;
}

#[tokio::test]
async fn a_pc_with_data_waits_for_an_admin() {
    let office = Office::start().await;
    office.switch(true).await;
    assert_eq!(office.offer(TOKEN, Office::image()).await, 200);
    let path = format!("{}?used=true", office.lease_path().await);
    assert_eq!(get(&office.edge, &path, None).await.0, 202);
    assert!(office.boot().await.contains("own disk"));

    let (status, page) = office
        .post(Path::Pc.as_str(), json!({ "from": "office-box" }))
        .await;
    assert_eq!(status, 200, "{page}");
    assert_eq!(page["pcs"][0]["state"], "accepted");
    // The installer that waited gets its settings without a restart.
    assert_eq!(get(&office.edge, &path, None).await.0, 200);

    office
        .post(&format!("{}/decline", Path::Pc.as_str()), json!({}))
        .await;
    assert!(office.boot().await.contains("own disk"));
    office.edge.shutdown().await;
}

#[tokio::test]
async fn strangers_get_no_settings() {
    let office = Office::start().await;
    office
        .post("/manage/api/netboot", json!({ "open": true }))
        .await;
    assert_eq!(office.offer("wrong-token", Office::image()).await, 401);
    let outside = json!({ "address": "8.8.8.8", "id": "a", "cmdline": "init=/nix/store/a/init" });
    assert_eq!(office.offer(TOKEN, outside).await, 400);
    assert_eq!(office.offer(TOKEN, Office::image()).await, 200);

    let (status, _) = get(&office.edge, "/netboot/lease/0123?used=false", None).await;
    assert_eq!(status, 404);
    let (status, _) = get(&office.edge, "/manage/api/netboot", None).await;
    assert_eq!(status, 401);
    let url = format!("{}{}", office.edge.base(), Path::Boot.as_str());
    let through = office
        .edge
        .client()
        .get(url)
        .header("x-forwarded-for", "1.2.3.4");
    assert_eq!(through.send().await.unwrap().status(), 403);
    let (status, _) = office
        .post(Path::Pc.as_str(), json!({ "from": "no-such-box" }))
        .await;
    assert_eq!(status, 400);
    office.edge.shutdown().await;
}
