//! The HTTP side end to end, on an in-memory store, a gate the test sets
//! and a network that answers from a map.

use super::*;
use actix_web::{test, App};
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

/// One POST: where, its headers, its body.
type Posted = (String, Vec<(String, String)>, Vec<u8>);

/// A network of documents, recording what was posted.
#[derive(Default)]
struct FakeNet {
    docs: Mutex<HashMap<String, Value>>,
    posted: Mutex<Vec<Posted>>,
}

impl Net for Arc<FakeNet> {
    fn fetch(&self, url: &str) -> store::Result<Value> {
        let url = url.split('#').next().unwrap_or(url);
        self.docs
            .lock()
            .unwrap()
            .get(url)
            .cloned()
            .ok_or(Error::NotFound)
    }
    fn post(&self, url: &str, headers: &[(String, String)], body: &[u8]) -> store::Result<()> {
        self.posted
            .lock()
            .unwrap()
            .push((url.to_string(), headers.to_vec(), body.to_vec()));
        Ok(())
    }
}

struct Rig {
    forum: web::Data<Forum>,
    open: Arc<AtomicBool>,
    net: Arc<FakeNet>,
}

fn rig() -> Rig {
    let open = Arc::new(AtomicBool::new(true));
    let net = Arc::new(FakeNet::default());
    let g = Arc::clone(&open);
    let forum = Forum {
        store: Store::memory().unwrap(),
        ui_dir: None,
        gate: Box::new(move || {
            if g.load(Ordering::SeqCst) {
                Gate::opened()
            } else {
                Gate::closed("secondaryPath")
            }
        }),
        tunnel_name: Some("box.edge.example".into()),
        public_names: None,
        net: Box::new(Arc::clone(&net)),
        lososd: None,
        office: false,
        graph: Graph::schema().unwrap(),
    };
    Rig {
        forum: web::Data::new(forum),
        open,
        net,
    }
}

macro_rules! app {
    ($rig:expr) => {
        test::init_service(
            App::new()
                .app_data($rig.forum.clone())
                .configure(Routes::routes),
        )
        .await
    };
}

fn as_person(req: test::TestRequest, name: &str) -> test::TestRequest {
    req.insert_header((Header::User.name(), name))
        .insert_header((Header::Name.name(), "Ana Nová"))
        .insert_header((Header::Groups.name(), "losos-people"))
        .insert_header(("host", "box.local"))
}

fn location(res: &actix_web::dev::ServiceResponse) -> String {
    res.headers()
        .get(header::LOCATION)
        .and_then(|v| v.to_str().ok())
        .unwrap_or_default()
        .to_string()
}

async fn body_text(res: actix_web::dev::ServiceResponse) -> String {
    String::from_utf8(test::read_body(res).await.to_vec()).unwrap()
}

mod asking;
mod blog;
mod board;
mod federation;
mod forgery;
mod graph;
mod person;
mod publish;
mod writes;
