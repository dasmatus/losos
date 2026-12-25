//! The schema, and running a request against it.

use std::future::Future;
use std::pin::Pin;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

use async_graphql::parser::parse_query;
use async_graphql::{dynamic, Response, ServerError};
use tokio::sync::{Mutex, OnceCell, Semaphore};

use crate::allowance::{Allowance, Budget};
use crate::builder::{BadSchema, Builder};
use crate::bulk::Bulk;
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
#[derive(losos_fields::Fields)]
#[fields(get(budget))]
pub(crate) struct Trip {
    carrier: Box<dyn Carrier>,
    called: AtomicUsize,
    together: Semaphore,
    budget: Budget,
    turns: Mutex<Vec<Arc<Turn>>>,
}

/// One root field's call and its answer. A field may be written twice, in two
/// fragments for one, and is still one field: its route is called once.
struct Turn {
    /// The name the answer goes under.
    key: String,
    call: Call,
    answer: OnceCell<Option<Answer>>,
}

impl Schema {
    /// The schema the `.graphql` text describes.
    /// # Errors
    /// When the text does not parse, a root field has no route, or a type
    /// is named and not declared.
    pub fn parse(text: &str) -> Result<Schema, BadSchema> {
        let mut builder = Builder::default();
        let registered = builder.read(text)?;
        // A suggestion compares a mistyped name with every field of its type.
        let bounded = registered.limit_depth(Limit::Depth as usize);
        let inner = bounded.disable_suggestions().finish()?;
        Ok(Schema {
            inner,
            routes: builder.into_routes().into(),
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
        let bulky = Bulk::too_much(asked.query());
        let parsed = (!bulky).then(|| parse_query(asked.query()).ok()).flatten();
        let request = asked.into_request();
        let over = |document| !allowance.covers(&document, &request.variables);
        if bulky || parsed.is_some_and(over) {
            let refused = ServerError::new("the query asks for too much", None);
            return Response::from_errors(vec![refused]);
        }
        let trip = Trip {
            carrier,
            called: AtomicUsize::new(0),
            together: Semaphore::new(Limit::Together as usize),
            budget: allowance.budget(),
            turns: Mutex::default(),
        };
        Place::settle(self.inner.execute(request.data(trip)).await)
    }
}

impl Trip {
    /// The answer to the call of the field under `key`, or `None` when the
    /// request has made all of its calls.
    pub(crate) async fn take(&self, key: &str, call: Call) -> Option<Answer> {
        let turn = self.turn(key, call).await;
        let answer = turn.answer.get_or_init(|| self.carry(&turn.call));
        answer.await.clone()
    }

    async fn turn(&self, key: &str, call: Call) -> Arc<Turn> {
        let mut turns = self.turns.lock().await;
        let mut taken = turns.iter();
        if let Some(turn) = taken.find(|turn| turn.key == key && turn.call == call) {
            return turn.clone();
        }
        let turn = Arc::new(Turn {
            key: key.to_string(),
            call,
            answer: OnceCell::new(),
        });
        turns.push(turn.clone());
        turn
    }

    async fn carry(&self, call: &Call) -> Option<Answer> {
        if self.called.fetch_add(1, Ordering::Relaxed) >= Limit::Calls as usize {
            return None;
        }
        let _turn = self.together.acquire().await.ok()?;
        Some(self.carrier.carry(call.clone()).await)
    }
}
