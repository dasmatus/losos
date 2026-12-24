//! The schema, and running a request against it.

use std::future::Future;
use std::pin::Pin;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

use async_graphql::parser::parse_query;
use async_graphql::{dynamic, Response, ServerError};
use tokio::sync::Semaphore;

use crate::allowance::{Allowance, Budget};
use crate::builder::{BadSchema, Builder};
use crate::place::Place;
use crate::{Answer, Asked, Call, Route};

/// The answer a [`Carrier`] is fetching.
pub type Carried = Pin<Box<dyn Future<Output = Answer> + Send>>;

/// Takes a field's call to its route as whoever asked, with every check
/// that route makes.
pub trait Carrier: Send + Sync {
    fn carry(&self, call: Call) -> Carried;
}

/// How much one request may ask for.
enum Limit {
    /// Selections inside selections; introspection needs 13.
    Depth = 16,
    /// Routes called.
    Calls = 32,
    /// Routes called at once.
    Together = 4,
}

/// A service's GraphQL schema.
#[derive(Clone)]
pub struct Schema {
    inner: dynamic::Schema,
    routes: Arc<[(String, Route)]>,
}

/// One request's carrier, with what is left of its calls.
pub(crate) struct Trip {
    carrier: Box<dyn Carrier>,
    called: AtomicUsize,
    together: Semaphore,
    pub(crate) budget: Budget,
}

impl Schema {
    /// The schema the `.graphql` text describes.
    /// # Errors
    /// When the text does not parse, a root field has no route, or a type
    /// is named and not declared.
    pub fn parse(text: &str) -> Result<Schema, BadSchema> {
        let mut builder = Builder::default();
        let registered = builder.read(text)?;
        let inner = registered.limit_depth(Limit::Depth as usize).finish()?;
        Ok(Schema {
            inner,
            routes: builder.routes.into(),
        })
    }

    /// Every root field and its route.
    #[must_use]
    pub fn routes(&self) -> &[(String, Route)] {
        &self.routes
    }

    /// Runs `asked` for a caller the service knows, each root field
    /// through `carrier`.
    pub async fn run(&self, asked: Asked, carrier: Box<dyn Carrier>) -> Response {
        self.run_within(Allowance::known(), asked, carrier).await
    }

    /// Runs `asked` as [`Schema::run`] does, with what `allowance` leaves it.
    pub async fn run_within(
        &self,
        allowance: Allowance,
        asked: Asked,
        carrier: Box<dyn Carrier>,
    ) -> Response {
        // A document that does not parse passes: running it says what is wrong.
        let parsed = parse_query(&asked.query);
        let request = asked.into_request();
        if parsed.is_ok_and(|document| !allowance.covers(&document, &request.variables)) {
            let refused = ServerError::new("the query asks for too much", None);
            return Response::from_errors(vec![refused]);
        }
        let trip = Trip {
            carrier,
            called: AtomicUsize::new(0),
            together: Semaphore::new(Limit::Together as usize),
            budget: allowance.budget(),
        };
        Place::settle(self.inner.execute(request.data(trip)).await)
    }
}

impl Trip {
    /// Carries one call, or `None` when the request has made all of its.
    pub(crate) async fn take(&self, call: Call) -> Option<Answer> {
        if self.called.fetch_add(1, Ordering::Relaxed) >= Limit::Calls as usize {
            return None;
        }
        let _turn = self.together.acquire().await.ok()?;
        Some(self.carrier.carry(call).await)
    }
}
