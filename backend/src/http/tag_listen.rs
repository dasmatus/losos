//! LosOS Tag's start in lososd: the queue's runner thread and, while LosOS
//! Chat runs, one listener per assistant ([`super::tag_hear`]).

use crate::http::tag::post::TagPost;
use std::collections::HashMap;
use std::thread::JoinHandle;
use std::time::Duration;

use actix_web::web;

use super::tag_hear::Listener;
use super::Api;

/// LosOS Tag's threads in lososd.
pub(super) struct TagThreads;

impl TagThreads {
    /// When the tag runs on this box: asks run on the queue
    /// ([`crate::tag::queue::run`]) with LosOS Chat on or off, and while Chat
    /// runs every assistant hears the rooms it is a member of; answers post
    /// back into those rooms.
    pub(super) fn start(api: &web::Data<Api>) {
        if std::env::var_os("LOSOS_TAG").is_none() || crate::ai::blocked("TAG") {
            return;
        }
        // One runner thread, sharing the api's own tag through the same Arc:
        // an ask a page enqueued and the runner's next state agree on the one
        // instance.
        let runner = api.tag.clone();
        let post: std::sync::Arc<dyn crate::tag::queue::Post> =
            std::sync::Arc::new(TagPost::new(api.clone()));
        let config = crate::tag::queue::Runner::of(|name| std::env::var(name).ok());
        let awake = api.tag.signals();
        let _ = std::thread::spawn(move || {
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                crate::tag::queue::run(&runner, &post, &config, &awake);
            }))
            .ok();
        });
        if api.chat.live() {
            let api = api.clone();
            let _ = std::thread::spawn(move || Self::keep_listening(&api));
        }
    }

    /// One listener for each assistant that is on, those made or switched on
    /// later too. A listener ends when its assistant is switched off or the
    /// homeserver fails it; the next look starts it again if it should run.
    fn keep_listening(api: &web::Data<Api>) {
        let mut running: HashMap<String, JoinHandle<()>> = HashMap::new();
        loop {
            running.retain(|_, listener| !listener.is_finished());
            for assistant in api.tag.state().assistants() {
                if assistant.enabled() && !running.contains_key(assistant.slug()) {
                    let slug = assistant.slug().clone();
                    let listener = Listener::new(api.clone(), assistant.clone());
                    running.insert(slug, std::thread::spawn(move || listener.run()));
                }
            }
            std::thread::sleep(Duration::from_secs(5));
        }
    }
}
