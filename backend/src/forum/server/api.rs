use super::{json, BodyForm, Caller, Comments, Deserialize, Error, Forum, Given, PersonActivity};
use super::{Publishing, Refusal, Reply, Value};
use losos_forum_core::records::Person;
use losos_graph::{Answer, Call};
use serde::Serialize;

#[derive(Deserialize)]
pub(super) struct ApiTopic {
    category: String,
    title: String,
    body: String,
}

/// The routes the schema's fields name. Only GraphQL calls them: no address
/// of the service answers to one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Route {
    Status,
    Categories,
    Category,
    Topic,
    Comments,
    WrittenBy,
    StartTopic,
    Reply,
    Comment,
    Publish,
}

impl Route {
    pub(super) fn all() -> [Route; 10] {
        [
            Route::Status,
            Route::Categories,
            Route::Category,
            Route::Topic,
            Route::Comments,
            Route::WrittenBy,
            Route::StartTopic,
            Route::Reply,
            Route::Comment,
            Route::Publish,
        ]
    }

    /// The route as the schema spells it.
    pub(super) fn spelled(self) -> (&'static str, &'static str) {
        match self {
            Route::Status => ("GET", "/api/forum/status"),
            Route::Categories => ("GET", "/api/forum/categories"),
            Route::Category => ("GET", "/api/forum/categories/{slug}"),
            Route::Topic => ("GET", "/api/forum/topics/{id}"),
            Route::Comments => ("GET", "/api/forum/comments"),
            Route::WrittenBy => ("GET", "/api/forum/people/{name}"),
            Route::StartTopic => ("POST", "/api/forum/topics"),
            Route::Reply => ("POST", "/api/forum/topics/{id}/replies"),
            Route::Comment => ("POST", "/api/forum/comments"),
            Route::Publish => ("POST", "/api/forum/articles"),
        }
    }

    /// What `call` comes to for `caller`.
    pub(super) fn answer(forum: &Forum, caller: &Caller, call: &Call) -> Answer {
        let asked = (call.method().as_str(), call.pattern().as_str());
        let route = Route::all().into_iter().find(|r| r.spelled() == asked);
        let reply = route.map_or(Err(Refusal::Store(Error::NotFound)), |route| {
            route.reply(forum, caller, &Given::new(call))
        });
        reply.map_or_else(Answer::from, |body| Answer::new(200, body))
    }

    fn reply(self, forum: &Forum, caller: &Caller, given: &Given<'_>) -> Reply {
        match self {
            Route::Status => Ok(Api::status(forum, caller)),
            Route::Categories => Api::made(forum.store.categories()?),
            Route::Category => Api::category(forum, given),
            Route::Topic => Api::topic(forum, given),
            Route::Comments => Comments::under(forum, given),
            Route::WrittenBy => PersonActivity::written(forum, caller, given),
            Route::StartTopic => Api::start_topic(forum, caller, given),
            Route::Reply => Api::reply(forum, caller, given),
            Route::Comment => Comments::comment(forum, caller, given),
            Route::Publish => Publishing::publish(forum, caller, given),
        }
    }
}

/// The boards, as data.
pub(super) struct Api;

impl Api {
    pub(super) fn made(answer: impl Serialize) -> Reply {
        serde_json::to_value(answer).map_err(|e| Refusal::Store(Error::Store(e.to_string())))
    }

    /// Whether people can write, and how the fediverse finds the blogs.
    fn status(forum: &Forum, caller: &Caller) -> Value {
        let gate = forum.gate();
        json!({
            "open": gate.open(),
            "reason": gate.reason(),
            "federating": forum.federating().is_some(),
            "host": forum.public_host(),
            "me": caller.who().as_ref().map(Person::name),
        })
    }

    fn category(forum: &Forum, given: &Given<'_>) -> Reply {
        let slug = given.path("slug");
        let category = forum.store.category(&slug)?;
        let topics = forum.store.topics(&slug, given.page())?;
        Ok(json!({ "category": category, "topics": topics }))
    }

    fn topic(forum: &Forum, given: &Given<'_>) -> Reply {
        let topic = forum.store.topic(given.id()?)?;
        let posts = forum.store.posts(topic.id(), given.page())?;
        Ok(json!({ "topic": topic, "posts": posts }))
    }

    fn start_topic(forum: &Forum, caller: &Caller, given: &Given<'_>) -> Reply {
        let who = caller.writer(forum)?;
        let new: ApiTopic = given.input()?;
        let topic = forum
            .store
            .start_topic(who, &new.category, &new.title, &new.body)?;
        Api::made(topic)
    }

    fn reply(forum: &Forum, caller: &Caller, given: &Given<'_>) -> Reply {
        let who = caller.writer(forum)?;
        let words: BodyForm = given.input()?;
        Api::made(forum.store.reply(who, given.id()?, words.body())?)
    }
}
