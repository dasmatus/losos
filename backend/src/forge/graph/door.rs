//! The way from a GraphQL field to its route, inside the process. The
//! routes are an application of their own that no listener reaches: a task
//! of each worker thread owns it and answers the calls sent to it.

use std::rc::Rc;
use std::sync::OnceLock;

use actix_web::dev::Service;
use actix_web::test::init_service;
use actix_web::{web, App, HttpRequest};
use losos_graph::{BadSchema, Call, Carried, Carrier, Schema};
use tokio::sync::{mpsc, oneshot};

use super::errand::{Asker, Errand};
use crate::forge::api;
use crate::forge::server::{Fail, Listener, State};

/// One worker's schema and the routes behind it.
pub(super) struct Door {
    schema: Result<Schema, BadSchema>,
    inside: OnceLock<mpsc::UnboundedSender<Errand>>,
}

/// Carries the fields of one request.
pub(super) struct Courier {
    asker: Asker,
    inside: mpsc::UnboundedSender<Errand>,
}

impl Door {
    pub(super) fn new(schema: Result<Schema, BadSchema>) -> Door {
        Door {
            schema,
            inside: OnceLock::new(),
        }
    }

    pub(super) fn schema(&self) -> Result<&Schema, Fail> {
        self.schema
            .as_ref()
            .map_err(|why| anyhow::anyhow!("the GraphQL schema: {why}").into())
    }

    /// The carrier for the fields `req` asks for.
    pub(super) fn carrier(
        &self,
        req: &HttpRequest,
        state: web::Data<State>,
        listener: Option<web::Data<Listener>>,
    ) -> Courier {
        let inside = self.inside.get_or_init(|| Self::open(state, listener));
        Courier {
            asker: Asker::of(req),
            inside: inside.clone(),
        }
    }

    /// Starts the task that owns the routes. It ends with the last sender,
    /// which this worker's [`Door`] holds.
    fn open(
        state: web::Data<State>,
        listener: Option<web::Data<Listener>>,
    ) -> mpsc::UnboundedSender<Errand> {
        let (sender, mut errands) = mpsc::unbounded_channel::<Errand>();
        actix_web::rt::spawn(async move {
            let app = App::new().app_data(state).configure(|cfg| {
                if let Some(listener) = listener {
                    cfg.app_data(listener);
                }
                api::routes(cfg);
            });
            let routes = Rc::new(init_service(app).await);
            while let Some(errand) = errands.recv().await {
                let routes = routes.clone();
                actix_web::rt::spawn(async move {
                    let answer = match errand.request() {
                        None => Errand::plain(400, "That is not an address."),
                        Some(request) => match routes.call(request.to_request()).await {
                            Ok(response) => Errand::answered(response).await,
                            Err(error) => Errand::refused(&error),
                        },
                    };
                    // Whoever asked may have gone.
                    let _ = errand.answer.send(answer);
                });
            }
        });
        sender
    }
}

impl Carrier for Courier {
    fn carry(&self, call: Call) -> Carried {
        let (answer, answered) = oneshot::channel();
        let sent = self.inside.send(Errand {
            call,
            asker: self.asker.clone(),
            answer,
        });
        Box::pin(async move {
            let gone = || Errand::plain(500, "LosOS Repos could not answer.");
            match sent {
                Ok(()) => answered.await.unwrap_or_else(|_| gone()),
                Err(_) => gone(),
            }
        })
    }
}
