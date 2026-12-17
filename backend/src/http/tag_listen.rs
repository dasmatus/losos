//! LosOS Tag's start in lososd: the queue's runner thread and, while LosOS
//! Chat runs, the rooms' listener.

use actix_web::web;

use super::{listen_tag_events, Api, TagPost};

/// LosOS Tag's threads in lososd.
pub(super) struct TagThreads;

impl TagThreads {
    /// When the tag runs on this box: asks run on the queue
    /// ([`crate::tag::queue::run`]) with LosOS Chat on or off, and while Chat runs
    /// the listener hears every room's unencrypted messages over the application
    /// service's `/sync` ([`super::listen_tag_events`]); answers post back into rooms.
    pub(super) fn start(api: &web::Data<Api>) {
        if std::env::var_os("LOSOS_TAG").is_none() || crate::ai::blocked("TAG") {
            return;
        }
        // One runner thread, sharing the api's own tag through the same Arc:
        // an ask a page enqueued and the runner's next state agree on the one
        // instance.
        let runner = api.tag.clone();
        let post: std::sync::Arc<dyn crate::tag::queue::Post> =
            std::sync::Arc::new(TagPost { api: api.clone() });
        let config = crate::tag::queue::Runner::from_env();
        let awake = api.tag.signals();
        let _ = std::thread::spawn(move || {
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                crate::tag::queue::run(&runner, &post, &config, &awake);
            }))
            .ok();
        });
        if api.chat.live() {
            listen_tag_events(api.clone());
        }
    }
}
