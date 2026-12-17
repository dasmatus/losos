use super::*;
use std::collections::BTreeMap;

/// A mail server in memory: folders, which folder each message is in,
/// one script, and every call made.
struct Fake {
    boxes: Vec<Folder>,
    mail: BTreeMap<String, Vec<String>>,
    script: Option<String>,
    blobs: BTreeMap<String, Vec<u8>>,
    next: u32,
    calls: Vec<String>,
}

impl Fake {
    fn new() -> Fake {
        let f = |id: &str, name: &str, parent: Option<&str>, role: Option<&str>| Folder {
            id: id.into(),
            name: name.into(),
            parent_id: parent.map(str::to_string),
            role: role.map(str::to_string),
        };
        Fake {
            boxes: vec![
                f("a", "Inbox", None, Some("inbox")),
                f("b", "Deleted Items", None, Some("trash")),
                f("h", "Projects", None, None),
                f("i", "LosOS box", Some("h"), None),
            ],
            mail: BTreeMap::new(),
            script: None,
            blobs: BTreeMap::new(),
            next: 0,
            calls: Vec::new(),
        }
    }

    fn id(&mut self) -> String {
        self.next += 1;
        format!("n{}", self.next)
    }

    fn one(&mut self, call: &Value) -> Value {
        let name = call[0].as_str().unwrap().to_string();
        let a = &call[1];
        let tag = call[2].clone();
        self.calls.push(name.clone());
        let out = match name.as_str() {
            "Mailbox/get" => json!({ "list": self.boxes }),
            "Mailbox/set" => {
                let mut out = json!({});
                if let Some(c) = a["create"]["f"].as_object() {
                    let name = c["name"].as_str().unwrap().to_string();
                    if self.boxes.iter().any(|b| b.name == name) {
                        out["notCreated"] = json!({ "f": { "type": "invalidProperties",
                            "description": format!("A mailbox with name '{name}' already exists.") } });
                    } else {
                        let id = self.id();
                        self.boxes.push(Folder {
                            id: id.clone(),
                            name,
                            parent_id: c["parentId"].as_str().map(str::to_string),
                            role: None,
                        });
                        out["created"] = json!({ "f": { "id": id } });
                    }
                }
                if let Some(u) = a["update"].as_object() {
                    for (id, patch) in u {
                        let b = self.boxes.iter_mut().find(|b| &b.id == id).unwrap();
                        if let Some(n) = patch.get("name") {
                            b.name = n.as_str().unwrap().into();
                        }
                        if let Some(p) = patch.get("parentId") {
                            b.parent_id = p.as_str().map(str::to_string);
                        }
                        out["updated"] = json!({ id.clone(): null });
                    }
                }
                if let Some(d) = a["destroy"].as_array() {
                    let id = d[0].as_str().unwrap();
                    if self.mail.values().any(|m| m.iter().any(|x| x == id)) {
                        out["notDestroyed"] = json!({ id: { "type": "mailboxHasEmail" } });
                    } else {
                        self.boxes.retain(|b| b.id != id);
                        out["destroyed"] = json!([id]);
                    }
                }
                out
            }
            "Email/query" => {
                let inside = a["filter"]["inMailbox"].as_str().unwrap();
                let limit = usize::try_from(a["limit"].as_u64().unwrap()).unwrap();
                let ids: Vec<&String> = self
                    .mail
                    .iter()
                    .filter(|(_, m)| m.iter().any(|x| x == inside))
                    .map(|(id, _)| id)
                    .take(limit)
                    .collect();
                json!({ "ids": ids })
            }
            "Email/set" => {
                for (id, patch) in a["update"].as_object().unwrap() {
                    let m = self.mail.get_mut(id).unwrap();
                    for (k, v) in patch.as_object().unwrap() {
                        let b = k.strip_prefix("mailboxIds/").unwrap().to_string();
                        if v.is_null() {
                            m.retain(|x| x != &b);
                        } else {
                            m.push(b);
                        }
                    }
                }
                json!({})
            }
            "SieveScript/get" => json!({ "list": self.script.as_ref().map(|b| vec![
                json!({ "id": "sc", "name": "losos", "blobId": b, "isActive": true })
            ]).unwrap_or_default() }),
            "SieveScript/set" => {
                let blob = a["update"]["sc"]["blobId"]
                    .as_str()
                    .or_else(|| a["create"]["s"]["blobId"].as_str())
                    .unwrap()
                    .to_string();
                let created = self.script.is_none();
                assert_eq!(
                    a["onSuccessActivateScript"],
                    if created { "#s" } else { "sc" }
                );
                self.script = Some(blob);
                if created {
                    json!({ "created": { "s": { "id": "sc" } } })
                } else {
                    json!({ "updated": { "sc": null } })
                }
            }
            other => panic!("unexpected {other}"),
        };
        json!([name, out, tag])
    }

    fn sieve(&self) -> String {
        String::from_utf8(self.blobs[self.script.as_ref().unwrap()].clone()).unwrap()
    }
}

impl Server for Fake {
    fn account(&self) -> &'static str {
        "c"
    }
    fn jmap(&mut self, calls: Vec<Value>) -> Result<Value, Refused> {
        for c in &calls {
            assert_eq!(c[1]["accountId"], "c");
        }
        let resps: Vec<Value> = calls.iter().map(|c| self.one(c)).collect();
        Ok(json!({ "methodResponses": resps }))
    }
    fn upload(&mut self, bytes: &[u8], kind: &str) -> Result<String, Refused> {
        assert_eq!(kind, "application/sieve");
        let id = self.id();
        self.blobs.insert(id.clone(), bytes.to_vec());
        Ok(id)
    }
    fn download(&mut self, blob: &str) -> Result<Vec<u8>, Refused> {
        self.blobs.get(blob).cloned().ok_or_else(|| odd("no blob"))
    }
}

fn named<'a>(s: &'a Fake, name: &str) -> &'a Folder {
    s.boxes.iter().find(|b| b.name == name).unwrap()
}

fn eva(to: Option<&str>) -> Value {
    json!({ "name": "Eva", "conditions": [{ "field": "from", "value": "eva@" }],
            "moveTo": to, "flag": false })
}

mod filters;
mod folders;
