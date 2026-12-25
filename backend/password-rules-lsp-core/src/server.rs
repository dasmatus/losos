//! The conversation with one editor.

use alloc::{collections::BTreeMap, string::String, vec, vec::Vec};

use serde_json::{json, Value};

use crate::document::Document;
use crate::meanings::Meanings;
use crate::message::{Message, Refusal};
use crate::wishes::Wishes;

/// Where the conversation is. An editor says `shutdown`, then `exit`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Stage {
    New,
    Open,
    Closing,
    Left { asked: bool },
}

#[derive(Debug)]
pub struct Server<M> {
    meanings: M,
    version: &'static str,
    stage: Stage,
    wishes: Wishes,
    documents: BTreeMap<String, Document>,
}

impl<M: Meanings> Server<M> {
    /// `version` is what the editor's log shows.
    #[must_use]
    pub fn new(meanings: M, version: &'static str) -> Server<M> {
        Server {
            meanings,
            version,
            stage: Stage::New,
            wishes: Wishes::default(),
            documents: BTreeMap::new(),
        }
    }

    /// Whether the editor said goodbye, and if it did so in order.
    #[must_use]
    pub fn left(&self) -> Option<bool> {
        match self.stage {
            Stage::Left { asked } => Some(asked),
            _ => None,
        }
    }

    /// The messages to send after hearing one. `now` is the seconds since
    /// 1970, which a rule may ask for.
    pub fn hear(&mut self, message: &Value, now: u64) -> Vec<Value> {
        let params = message.get("params").unwrap_or(&Value::Null);
        match (
            message.get("id"),
            message.get("method").and_then(Value::as_str),
        ) {
            (Some(id), Some(method)) => vec![match self.request(method, params) {
                Ok(result) => Message::answer(id, &result),
                Err(refusal) => Message::refusal(id, refusal),
            }],
            (None, Some(method)) => self.notified(method, params, now).into_iter().collect(),
            // An answer to a request: this server makes none.
            (Some(_), None) if message.get("result").or(message.get("error")).is_some() => vec![],
            _ => vec![Message::refusal(&Value::Null, Refusal::Invalid)],
        }
    }

    fn request(&mut self, method: &str, params: &Value) -> Result<Value, Refusal> {
        match (self.stage, method) {
            (Stage::New, "initialize") => Ok(self.initialize(params)),
            (Stage::New, _) => Err(Refusal::NotInitialized),
            (Stage::Open, "initialize") | (Stage::Closing | Stage::Left { .. }, _) => {
                Err(Refusal::Invalid)
            }
            (Stage::Open, "shutdown") => {
                self.stage = Stage::Closing;
                Ok(Value::Null)
            }
            (Stage::Open, _) => self.ask(method, params),
        }
    }

    fn initialize(&mut self, params: &Value) -> Value {
        self.stage = Stage::Open;
        self.wishes = Wishes::read(params);
        if let Some(locale) = params.get("locale").and_then(Value::as_str) {
            self.meanings.speak(locale);
        }
        json!({
            "capabilities": {
                "positionEncoding": "utf-16",
                "textDocumentSync": { "openClose": true, "change": 1 },
                "completionProvider": { "triggerCharacters": ["."] },
                "hoverProvider": true,
                "signatureHelpProvider": { "triggerCharacters": ["(", ","] },
                "documentSymbolProvider": true,
            },
            "serverInfo": { "name": "losos", "version": self.version },
        })
    }

    fn ask(&self, method: &str, params: &Value) -> Result<Value, Refusal> {
        let document = || {
            let uri = Server::<M>::uri(params).ok_or(Refusal::WrongParams)?;
            let document = self.documents.get(uri).ok_or(Refusal::WrongParams)?;
            Ok((uri, document))
        };
        let place = || {
            let (_, document) = document()?;
            let position = params.get("position").ok_or(Refusal::WrongParams)?;
            let at = document.offset(position).ok_or(Refusal::WrongParams)?;
            Ok((document, at))
        };
        match method {
            "textDocument/completion" => {
                place().map(|(document, at)| document.completion(at, self.wishes, &self.meanings))
            }
            "textDocument/hover" => {
                place().map(|(document, at)| document.hover(at, &self.meanings))
            }
            "textDocument/signatureHelp" => {
                place().map(|(document, at)| document.signature(at, &self.meanings))
            }
            "textDocument/documentSymbol" => {
                document().map(|(uri, document)| document.symbols(uri))
            }
            _ => Err(Refusal::UnknownMethod),
        }
    }

    fn uri(params: &Value) -> Option<&str> {
        params.pointer("/textDocument/uri").and_then(Value::as_str)
    }

    fn notified(&mut self, method: &str, params: &Value, now: u64) -> Option<Value> {
        if method == "exit" {
            let asked = self.stage == Stage::Closing;
            self.stage = Stage::Left { asked };
            return None;
        }
        if self.stage != Stage::Open {
            return None;
        }
        let uri = Server::<M>::uri(params)?;
        let text = match method {
            "textDocument/didOpen" => params.pointer("/textDocument/text"),
            // The whole text comes each time, and the last one counts.
            "textDocument/didChange" => {
                let changes = params.get("contentChanges")?.as_array()?;
                changes.last()?.get("text")
            }
            "textDocument/didClose" => {
                self.documents.remove(uri)?;
                return Some(Server::<M>::publish(uri, &json!([])));
            }
            _ => None,
        }?;
        let document = Document::new(String::from(text.as_str()?));
        let found = document.diagnostics(now);
        self.documents.insert(String::from(uri), document);
        Some(Server::<M>::publish(uri, &found))
    }

    fn publish(uri: &str, diagnostics: &Value) -> Value {
        let params = json!({ "uri": uri, "diagnostics": diagnostics });
        Message::notice("textDocument/publishDiagnostics", &params)
    }
}
