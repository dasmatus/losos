//! A person's own folders and their filters, written against [`Server`], so
//! the tests run them against a mail server in memory.
//!
//! LosOS Mail's own folders (the inbox, drafts, sent, archive, junk and the
//! bin, the ones with a JMAP role) stay as they are: a person adds folders
//! of their own beside and inside them, renames and moves those, and
//! deletes them. Deleting a folder moves its mail to the bin first, so
//! nothing is lost by a slip, and a folder with folders inside it is
//! refused rather than taking them along.

use crate::sieve::{self, Filter, Invalid};
use serde::Serialize;
use serde_json::{json, Value};

/// The longest folder name, in characters.
pub const MAX_NAME: usize = 100;
/// Messages moved per request while a folder is emptied into the bin.
const BATCH: usize = 256;
/// Rounds of [`BATCH`] before a delete gives up: 256 000 messages.
const MAX_ROUNDS: usize = 1000;

/// A request the page cannot have, in words it shows as they are, and what
/// the journal gets when the words are not the whole story.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Refused {
    pub status: u16,
    pub message: String,
    /// A word the page says the refusal by in its own language.
    pub code: Option<&'static str>,
    pub detail: Option<String>,
}

impl std::fmt::Display for Refused {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}

/// A refusal of `status` with `message`.
///
/// # Errors
/// Always: the refusal.
pub fn refuse<T>(status: u16, message: impl Into<String>) -> Result<T, Refused> {
    Err(Refused {
        status,
        message: message.into(),
        code: None,
        detail: None,
    })
}

/// [`refuse`] with the word the page knows it by.
///
/// # Errors
/// Why it was refused, as the answer to send.
pub fn refuse_as<T>(
    status: u16,
    code: &'static str,
    message: impl Into<String>,
) -> Result<T, Refused> {
    Err(Refused {
        status,
        message: message.into(),
        code: Some(code),
        detail: None,
    })
}

impl From<Invalid> for Refused {
    fn from(e: Invalid) -> Self {
        Refused {
            status: 400,
            message: e.0,
            code: None,
            detail: None,
        }
    }
}

/// The server answered something this plugin did not expect.
#[must_use]
pub fn odd(what: &str) -> Refused {
    Refused {
        status: 502,
        message: "the mail server gave an answer LosOS Mail does not understand".into(),
        code: None,
        detail: Some(format!(
            "the mail server answered something unexpected: {what}"
        )),
    }
}

/// The mail server, as one person.
pub trait Server {
    /// The person's JMAP account id.
    fn account(&self) -> &str;
    /// One JMAP request: the method calls in, the whole answer out.
    ///
    /// # Errors
    /// Why it was refused, as the answer to send.
    fn jmap(&mut self, calls: Vec<Value>) -> Result<Value, Refused>;
    /// Store `bytes` as a blob of `kind`; its id.
    ///
    /// # Errors
    /// Why it was refused, as the answer to send.
    fn upload(&mut self, bytes: &[u8], kind: &str) -> Result<String, Refused>;
    /// A blob's bytes.
    ///
    /// # Errors
    /// Why it was refused, as the answer to send.
    fn download(&mut self, blob: &str) -> Result<Vec<u8>, Refused>;
}

/// One folder, as the folder routes see it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Folder {
    pub id: String,
    pub name: String,
    pub parent_id: Option<String>,
    pub role: Option<String>,
}

/// The answer to call `tag`, or the reason it failed.
fn answer<'a>(resp: &'a Value, name: &str, tag: &str) -> Result<&'a Value, Refused> {
    let calls = resp
        .get("methodResponses")
        .and_then(Value::as_array)
        .ok_or_else(|| odd("no methodResponses"))?;
    for call in calls {
        if call.get(2).and_then(Value::as_str) != Some(tag) {
            continue;
        }
        let args = call.get(1).ok_or_else(|| odd(name))?;
        return match call.get(0).and_then(Value::as_str) {
            Some(n) if n == name => Ok(args),
            Some("error") => {
                let kind = args.get("type").and_then(Value::as_str).unwrap_or("");
                Err(odd(&format!("{name}: {kind}")))
            }
            _ => Err(odd(name)),
        };
    }
    Err(odd(name))
}

/// The first reason a `/set` call gave for not doing what was asked: its
/// JMAP type and description.
fn set_failure(args: &Value) -> Option<(String, String)> {
    ["notCreated", "notUpdated", "notDestroyed"]
        .iter()
        .filter_map(|k| args.get(*k).and_then(Value::as_object))
        .flat_map(|m| m.values())
        .next()
        .map(|e| {
            let s = |k: &str| e.get(k).and_then(Value::as_str).unwrap_or("").to_string();
            (s("type"), s("description"))
        })
}

/// The person's folders.
///
/// # Errors
/// Why it was refused, as the answer to send.
pub fn folders(server: &mut dyn Server) -> Result<Vec<Folder>, Refused> {
    let account = server.account().to_string();
    let resp = server.jmap(vec![json!(["Mailbox/get", {
        "accountId": account,
        "properties": ["name", "parentId", "role"],
    }, "m"])])?;
    let list = answer(&resp, "Mailbox/get", "m")?
        .get("list")
        .and_then(Value::as_array)
        .ok_or_else(|| odd("Mailbox/get list"))?;
    Ok(list
        .iter()
        .filter_map(|m| {
            let s = |k: &str| m.get(k).and_then(Value::as_str).map(str::to_string);
            Some(Folder {
                id: s("id")?,
                name: s("name")?,
                parent_id: s("parentId"),
                role: s("role"),
            })
        })
        .collect())
}

/// A folder name a person typed.
///
/// # Errors
/// Why it was refused, as the answer to send.
pub fn check_name(name: &str) -> Result<String, Refused> {
    let name = name.trim();
    if name.is_empty() {
        return refuse_as(400, "badName", "a folder needs a name");
    }
    if name.chars().count() > MAX_NAME {
        return refuse_as(
            400,
            "badName",
            format!("a folder's name is at most {MAX_NAME} characters"),
        );
    }
    // A slash is the folder separator of every IMAP client.
    if name.contains('/') || name.chars().any(char::is_control) {
        return refuse_as(
            400,
            "badName",
            "a folder's name cannot have a slash or a line break in it",
        );
    }
    Ok(name.to_string())
}

fn find<'a>(boxes: &'a [Folder], id: &str) -> Result<&'a Folder, Refused> {
    boxes.iter().find(|f| f.id == id).ok_or_else(|| Refused {
        status: 404,
        message: "there is no such folder".into(),
        code: Some("notFound"),
        detail: None,
    })
}

/// One of the person's own, not one LosOS Mail keeps.
fn own<'a>(boxes: &'a [Folder], id: &str) -> Result<&'a Folder, Refused> {
    let f = find(boxes, id)?;
    if f.role.is_some() {
        return refuse_as(
            403,
            "own",
            "LosOS Mail's own folders keep their names and places",
        );
    }
    Ok(f)
}

/// Whether `id` is `ancestor` or sits somewhere inside it.
fn within(boxes: &[Folder], id: &str, ancestor: &str) -> bool {
    let mut at = Some(id.to_string());
    for _ in 0..=boxes.len() {
        match at {
            Some(ref a) if a == ancestor => return true,
            Some(a) => {
                at = boxes
                    .iter()
                    .find(|f| f.id == a)
                    .and_then(|f| f.parent_id.clone());
            }
            None => return false,
        }
    }
    false
}

/// What a `Mailbox/set` refusal means to the person.
fn mailbox_refused(args: &Value, name: &str) -> Refused {
    match set_failure(args) {
        Some((_, d)) if d.contains("already exists") => Refused {
            status: 409,
            message: format!("there is already a folder called “{name}” there"),
            code: Some("exists"),
            detail: None,
        },
        Some((kind, d)) => Refused {
            status: 409,
            message: if d.is_empty() {
                kind.clone()
            } else {
                d.clone()
            },
            code: None,
            detail: Some(format!("the mail server refused a folder: {kind} {d}")),
        },
        None => odd("Mailbox/set"),
    }
}

/// The `parentId` a body asks for.
enum Parent {
    /// Absent: leave the folder where it is.
    Unchanged,
    /// `null`: the top.
    Top,
    /// Inside the folder with this id.
    Folder(String),
}

impl Parent {
    /// The folder id JMAP is sent: `None` for the top or no change.
    fn id(self) -> Option<String> {
        match self {
            Parent::Unchanged | Parent::Top => None,
            Parent::Folder(id) => Some(id),
        }
    }
}

/// The `parentId` a body asks for: absent, `null` (the top) or a folder.
fn parent_of(doc: &Value, boxes: &[Folder]) -> Result<Parent, Refused> {
    match doc.get("parentId") {
        None => Ok(Parent::Unchanged),
        Some(Value::Null) => Ok(Parent::Top),
        Some(Value::String(p)) => Ok(Parent::Folder(find(boxes, p)?.id.clone())),
        Some(_) => refuse(400, "parentId is a folder's id or null"),
    }
}

/// `POST /api/mail/folders` `{"name", "parentId"?}`: a new folder of the
/// person's own, at the top or inside another one.
///
/// # Errors
/// Why it was refused, as the answer to send.
pub fn create_folder(server: &mut dyn Server, doc: &Value) -> Result<Value, Refused> {
    let name = check_name(doc.get("name").and_then(Value::as_str).unwrap_or(""))?;
    let boxes = folders(server)?;
    let parent = parent_of(doc, &boxes)?.id();
    let account = server.account().to_string();
    let resp = server.jmap(vec![json!(["Mailbox/set", {
        "accountId": account,
        "create": { "f": { "name": name, "parentId": parent } },
    }, "s"])])?;
    let args = answer(&resp, "Mailbox/set", "s")?;
    match args.pointer("/created/f/id").and_then(Value::as_str) {
        Some(id) => Ok(json!({ "id": id })),
        None => Err(mailbox_refused(args, &name)),
    }
}

/// `PUT /api/mail/folders/{id}` `{"name"?, "parentId"?}`: rename one of the
/// person's own folders, or move it to the top or into another folder.
///
/// # Errors
/// Why it was refused, as the answer to send.
pub fn update_folder(server: &mut dyn Server, id: &str, doc: &Value) -> Result<Value, Refused> {
    let boxes = folders(server)?;
    let folder = own(&boxes, id)?.clone();
    let mut patch = serde_json::Map::new();
    let name = match doc.get("name") {
        Some(Value::String(n)) => {
            let n = check_name(n)?;
            patch.insert("name".into(), json!(n));
            n
        }
        Some(_) => return refuse(400, "name is text"),
        None => folder.name.clone(),
    };
    let parent = parent_of(doc, &boxes)?;
    if let Parent::Folder(p) = &parent {
        if within(&boxes, p, id) {
            return refuse_as(409, "loop", "a folder cannot go inside itself");
        }
    }
    if !matches!(parent, Parent::Unchanged) {
        patch.insert("parentId".into(), json!(parent.id()));
    }
    if patch.is_empty() {
        return refuse(400, "nothing to change");
    }
    let account = server.account().to_string();
    let resp = server.jmap(vec![json!(["Mailbox/set", {
        "accountId": account,
        "update": { id: patch },
    }, "s"])])?;
    let args = answer(&resp, "Mailbox/set", "s")?;
    if args.get("updated").and_then(|u| u.get(id)).is_some() {
        Ok(json!({ "ok": true }))
    } else {
        Err(mailbox_refused(args, &name))
    }
}

/// `DELETE /api/mail/folders/{id}`: its mail to the bin, then the folder.
/// Filters that filed into it stop doing so; one left with nothing to do
/// is turned off. How many messages went to the bin is the answer.
/// # Errors
/// Why it was refused, as the answer to send.
pub fn delete_folder(server: &mut dyn Server, id: &str) -> Result<Value, Refused> {
    let boxes = folders(server)?;
    let folder = own(&boxes, id)?;
    if boxes.iter().any(|f| f.parent_id.as_deref() == Some(id)) {
        return refuse_as(
            409,
            "hasFolders",
            format!(
                "“{}” has folders inside it; move or delete those first",
                folder.name
            ),
        );
    }
    let trash = boxes
        .iter()
        .find(|f| f.role.as_deref() == Some("trash"))
        .ok_or_else(|| odd("no Deleted Items"))?
        .id
        .clone();
    let account = server.account().to_string();
    let mut moved = 0usize;
    for _ in 0..MAX_ROUNDS {
        let resp = server.jmap(vec![json!(["Email/query", {
            "accountId": account,
            "filter": { "inMailbox": id },
            "limit": BATCH,
        }, "q"])])?;
        let ids: Vec<String> = answer(&resp, "Email/query", "q")?
            .get("ids")
            .and_then(Value::as_array)
            .ok_or_else(|| odd("Email/query ids"))?
            .iter()
            .filter_map(|v| v.as_str().map(str::to_string))
            .collect();
        if ids.is_empty() {
            break;
        }
        let update: serde_json::Map<String, Value> = ids
            .iter()
            .map(|m| {
                (
                    m.clone(),
                    json!({ format!("mailboxIds/{id}"): null, format!("mailboxIds/{trash}"): true }),
                )
            })
            .collect();
        let resp = server.jmap(vec![json!(["Email/set", {
            "accountId": account,
            "update": update,
        }, "u"])])?;
        let args = answer(&resp, "Email/set", "u")?;
        if let Some((kind, d)) = set_failure(args) {
            return Err(odd(&format!(
                "Email/set while emptying a folder: {kind} {d}"
            )));
        }
        moved += ids.len();
    }
    let resp = server.jmap(vec![json!(["Mailbox/set", {
        "accountId": account,
        "destroy": [id],
        "onDestroyRemoveEmails": false,
    }, "d"])])?;
    let args = answer(&resp, "Mailbox/set", "d")?;
    let gone = args
        .get("destroyed")
        .and_then(Value::as_array)
        .is_some_and(|d| d.iter().any(|v| v.as_str() == Some(id)));
    if !gone {
        let name = folder.name.clone();
        return Err(mailbox_refused(args, &name));
    }

    let (mut filters, _) = load_filters(server)?;
    let mut changed = false;
    for f in &mut filters {
        if f.move_to.as_deref() == Some(id) {
            f.move_to = None;
            if !f.mark_read && !f.flag {
                f.enabled = false;
            }
            changed = true;
        }
    }
    if changed {
        let boxes: Vec<Folder> = boxes.into_iter().filter(|f| f.id != id).collect();
        save_filters(server, &filters, &boxes)?;
    }
    Ok(json!({ "moved": moved }))
}

/// The LosOS script, if the person has one: its id and blob.
fn script(server: &mut dyn Server) -> Result<Option<(String, String)>, Refused> {
    let account = server.account().to_string();
    let resp = server.jmap(vec![
        json!(["SieveScript/get", { "accountId": account }, "g"]),
    ])?;
    Ok(answer(&resp, "SieveScript/get", "g")?
        .get("list")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .find(|s| s.get("name").and_then(Value::as_str) == Some(sieve::SCRIPT_NAME))
        .and_then(|s| {
            Some((
                s.get("id")?.as_str()?.to_string(),
                s.get("blobId")?.as_str()?.to_string(),
            ))
        }))
}

/// The filters, and the script's id when there is one.
fn load_filters(server: &mut dyn Server) -> Result<(Vec<Filter>, Option<String>), Refused> {
    match script(server)? {
        Some((id, blob)) => {
            let bytes = server.download(&blob)?;
            Ok((
                sieve::from_script(&String::from_utf8_lossy(&bytes)),
                Some(id),
            ))
        }
        None => Ok((Vec::new(), None)),
    }
}

/// Write `filters` as the person's active script.
fn save_filters(
    server: &mut dyn Server,
    filters: &[Filter],
    boxes: &[Folder],
) -> Result<(), Refused> {
    let text = sieve::script(filters, &|id| {
        boxes.iter().find(|f| f.id == id).map(|f| f.name.clone())
    });
    let blob = server.upload(text.as_bytes(), "application/sieve")?;
    let existing = script(server)?.map(|(id, _)| id);
    let account = server.account().to_string();
    let (set, tag_id) = match &existing {
        Some(id) => (
            json!({ "accountId": account, "update": { id: { "blobId": blob } }, "onSuccessActivateScript": id }),
            id.clone(),
        ),
        None => (
            json!({
                "accountId": account,
                "create": { "s": { "name": sieve::SCRIPT_NAME, "blobId": blob } },
                "onSuccessActivateScript": "#s",
            }),
            "s".to_string(),
        ),
    };
    let resp = server.jmap(vec![json!(["SieveScript/set", set, "s"])])?;
    let args = answer(&resp, "SieveScript/set", "s")?;
    let done = args.get("updated").and_then(|u| u.get(&tag_id)).is_some()
        || args.get("created").and_then(|c| c.get(&tag_id)).is_some();
    if done {
        Ok(())
    } else {
        let (kind, d) = set_failure(args).unwrap_or_default();
        Err(odd(&format!(
            "SieveScript/set refused the filters: {kind} {d}"
        )))
    }
}

/// `GET /api/mail/filters`.
///
/// # Errors
/// Why it was refused, as the answer to send.
pub fn get_filters(server: &mut dyn Server) -> Result<Value, Refused> {
    let (filters, _) = load_filters(server)?;
    Ok(json!({ "filters": filters }))
}

/// `PUT /api/mail/filters` `{"filters": [...]}`: the whole list, in order.
///
/// # Errors
/// Why it was refused, as the answer to send.
pub fn put_filters(server: &mut dyn Server, doc: &Value) -> Result<Value, Refused> {
    let boxes = folders(server)?;
    let ids: Vec<String> = boxes.iter().map(|f| f.id.clone()).collect();
    let filters = sieve::parse_filters(doc, &ids)?;
    save_filters(server, &filters, &boxes)?;
    Ok(json!({ "filters": filters }))
}

#[cfg(test)]
mod tests;
