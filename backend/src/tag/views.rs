//! What the read-only tools hand the model: the graded search's hits, the
//! assistants and clearance this person may see, and the skills by name.

use serde_json::{json, Value};

use super::tools::Dispatch;

/// `losos_search` reads the room cache at the ask's own clearance. Box
/// files, repositories and mail were front-loaded into `<material>`; the
/// tool cannot reach behind the route that gathered them.
pub(super) fn dispatch_search(args: &Value, ctx: &Dispatch<'_>) -> Result<String, String> {
    let query = args.get("query").and_then(Value::as_str).unwrap_or("");
    if query.trim().is_empty() {
        return Err("a search needs a query".into());
    }
    let terms: Vec<String> = query
        .split_whitespace()
        .take(8)
        .map(|word| bounded(word, 128))
        .collect();
    let hits = ctx.tag.events().find(&terms, crate::textsearch::MAX_HITS);
    let reader = crate::tag::Reader {
        name: ctx.person.to_string(),
        rooms: ctx.rooms.iter().cloned().collect(),
        ..crate::tag::Reader::default()
    };
    let found = ctx
        .tag
        .search(&reader, ctx.clearance, vec![], vec![], vec![], hits);
    serde_json::to_string(&json!({ "hits": found })).map_err(|e| format!("the search answer: {e}"))
}

/// The person's own Tag view, cut to config: no conversations, no jobs.
pub(super) fn tag_config(ctx: &Dispatch<'_>) -> String {
    let view = ctx.tag.view(ctx.person, false);
    let assistants = view["assistants"]
        .as_array()
        .map(|list| {
            list.iter()
                .map(|a| {
                    json!({
                        "slug": a["slug"], "display": a["display"],
                        "clearance": a["clearance"], "enabled": a["enabled"],
                        "mcps": a["mcps"],
                    })
                })
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    json!({
        "assistants": assistants,
        "clearance": view["clearance"],
    })
    .to_string()
}

/// Skills are prose: instructions an ask names, which never widen its
/// clearance and carry no tools of their own. Listing them as text is
/// the whole exposure; making one callable would turn advice into a verb.
pub(super) fn skill_list(ctx: &Dispatch<'_>) -> String {
    let view = ctx.tag.view(ctx.person, false);
    json!({ "skills": view["skills"] }).to_string()
}

/// Untrusted text from a tool: control-free and capped, never HTML.
pub(super) fn bounded(text: &str, max: usize) -> String {
    text.chars()
        .filter(|c| !c.is_control() || *c == '\n' || *c == '\t')
        .take(max)
        .collect()
}
