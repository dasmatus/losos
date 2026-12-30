//! The settings of the apps, and of a managed box, on a route of their own.
//!
//! `GET /api/site` and `POST /api/site` are the apps section's way to change
//! what LosOS Cloud keeps (`losos.cloud.trashDays`), LosOS Repos's site
//! settings and the switches of the AI pane, without `POST /api/apply`, which
//! writes any option and is admin only. The local edge gateway this box
//! joined (`crate::edge::Manager`) uses the same two routes for every option
//! the document marks as managed, and has no other way to write
//! `overrides.nix`.
//!
//! The change is still an apply: [`patch`] rewrites only the named lines,
//! and `cmd_site_set` hands the whole file to `cmd_apply`, so the typed gate,
//! the commit in the box's history and the rebuild are the same ones.

mod scope;

pub(crate) use scope::Scope;

use serde_json::Value;

use crate::options::{OptionsDoc, Rejected};
use crate::overrides::{Line, Overrides};

/// The options the apps section may read and write, by name or by prefix (a
/// name ending in `.`), without the `losos.` prefix. The AI ones are the rows
/// of `pane-ai.tsx`, named one by one so a new `ai.*` option stays with the
/// administrators. So does lending memory, which sells the box's memory.
pub const OPTIONS: &[&str] = &[
    "cloud.trashDays",
    "repos.site.",
    "ai.disable",
    "ai.office.enable",
    "ai.thinking",
    "ai.review.enable",
    "ai.issues.enable",
    "assistant.enable",
    "builder.enable",
    "tag.enable",
    "calls.agent.enable",
    "cloud.photos.faces",
];

/// The name this build writes. An older client (or a persisted
/// overrides.nix) still says `git.site.…`; canonicalise it the way
/// `options::Alias` does for Apply, so both spellings land on
/// the one `repos.site.…` option.
fn canonical_name(name: &str) -> String {
    name.strip_prefix("git.")
        .map_or_else(|| name.to_string(), |rest| format!("repos.{rest}"))
}

#[must_use]
pub fn is_site(name: &str) -> bool {
    OPTIONS.iter().any(|o| match o.strip_suffix('.') {
        Some(_) => name.starts_with(o) && name.len() > o.len(),
        None => name == *o,
    })
}

/// `GET /api/site`: [`OptionsDoc::join`] cut down to the options `scope`
/// covers. `stray` is left empty, because the lines it lists are none of this
/// route's business.
pub(crate) fn view(doc: &OptionsDoc, overrides: &str, scope: Scope) -> Value {
    let mut v = doc.join(overrides);
    if let Some(obj) = v.as_object_mut() {
        if let Some(Value::Array(options)) = obj.get_mut("options") {
            options.retain(|o| {
                let named = o["name"].as_str().and_then(|name| doc.find(name));
                named.is_some_and(|option| scope.covers(option))
            });
        }
        obj.insert("stray".to_string(), Value::Array(Vec::new()));
        obj.insert(
            "excluded".to_string(),
            Value::Object(serde_json::Map::new()),
        );
    }
    v
}

/// Check one change against the document: an option the box declares and
/// `scope` covers, not fixed by someone else, and a literal of its kind on
/// one line.
pub(crate) fn check(
    doc: &OptionsDoc,
    name: &str,
    raw: Option<&str>,
    scope: Scope,
) -> Result<(), Rejected> {
    let owned = canonical_name(name);
    let name = &owned;
    let Some(opt) = doc.find(name) else {
        return Err(Rejected::new(format!(
            "losos.{name} is not an option this box declares"
        )));
    };
    if !scope.covers(opt) {
        return Err(scope.refusal(name));
    }
    if let Some(owner) = opt.fixed() {
        return Err(Rejected::new(format!(
            "losos.{name} is set by the {owner} and cannot be changed from here"
        )));
    }
    let Some(raw) = raw else { return Ok(()) };
    if raw.contains("${") {
        return Err(Rejected::new(format!(
            "losos.{name} must not contain Nix interpolation"
        )));
    }
    if raw.contains(['\n', '\r']) {
        return Err(Rejected::new(format!("losos.{name} must be one line")));
    }
    if !scope.plain(raw) {
        return Err(Rejected::new(format!(
            "losos.{name} must not contain any of \\ ; {{ }} ` $"
        )));
    }
    opt.editor()
        .fits(raw)
        .map_err(|why| Rejected::new(format!("losos.{name} {why}")))
}

/// `overrides` with each named option set to its literal, or its line
/// removed for `None`. A line is replaced in place, a new one goes before
/// the closing brace. Only lines that hold one assignment are touched; an
/// option set on a line that also sets something else is refused rather
/// than half rewritten.
pub(crate) fn patch(
    overrides: &str,
    changes: &[(String, Option<String>)],
) -> Result<String, Rejected> {
    let mut lines: Vec<String> = overrides.lines().map(str::to_string).collect();
    for (raw_name, raw) in changes {
        let owned = canonical_name(raw_name);
        let name = &owned;
        let alone = |l: &String| {
            Line::new(l).assignment().is_some_and(|(k, _)| k == *name)
                && l.matches('=').count() == 1
                && !l.contains('{')
        };
        let held = |l: &String| {
            Overrides::new(l)
                .assignments()
                .iter()
                .any(|(k, _)| k == name)
        };
        if lines.iter().any(|l| held(l) && !alone(l)) {
            return Err(Rejected::new(format!(
                "losos.{name} shares its line in overrides.nix with another setting; change it on the Advanced pane"
            )));
        }
        match raw {
            None => lines.retain(|l| !alone(l)),
            Some(raw) => {
                let line = format!("  losos.{name} = {raw};");
                if let Some(i) = lines.iter().position(alone) {
                    lines[i] = line;
                    lines.retain({
                        let mut first = true;
                        move |l| {
                            if alone(l) {
                                let keep = first;
                                first = false;
                                keep
                            } else {
                                true
                            }
                        }
                    });
                } else {
                    match lines.iter().rposition(|l| l.trim() == "}") {
                        Some(i) => lines.insert(i, line),
                        None => {
                            return Err(Rejected::new(
                                "overrides.nix has no closing brace on a line of its own"
                                    .to_string(),
                            ))
                        }
                    }
                }
            }
        }
    }
    let mut out = lines.join("\n");
    out.push('\n');
    Ok(out)
}

#[cfg(test)]
mod tests;
