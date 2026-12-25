//! One call of the box's GraphQL API, as the person of the token.

use alloc::format;
use alloc::string::{String, ToString as _};

use losos_agents_core::patience::Patience;
use serde_json::{json, Map, Value};

use crate::lososd::Lososd;
use crate::request::Request;
use crate::trouble::Trouble;

/// The box, asked as the person of the token.
#[derive(Clone, Copy)]
pub(crate) struct Graph<'env> {
    lososd: &'env dyn Lososd,
}

impl<'env> Graph<'env> {
    pub(crate) fn new(lososd: &'env dyn Lososd) -> Self {
        Self { lososd }
    }

    /// Refuses to ask without a token.
    /// # Errors
    /// When there is none.
    pub(crate) fn ready(self) -> Result<(), String> {
        if self.lososd.has_token() {
            return Ok(());
        }
        Err(
            "run losos-mcp with LOSOS_MCP_TOKEN: a token of the person the tools \
             read as (losos_access::COMPANION or the Access tokens pane)"
                .into(),
        )
    }

    /// The whole answer of the field called `name`.
    pub(crate) fn field(self, name: &str, args: &Value) -> Result<Value, Trouble> {
        self.document(&self.operation(name, args, Patience::Usual)?)
    }

    /// The answer of a field that takes nothing and that the box has at hand.
    pub(crate) fn briefly(self, name: &str) -> Result<Value, Trouble> {
        self.document(&self.operation(name, &json!({}), Patience::Brief)?)
    }

    /// The request for the field called `name`, with `args` as its variables:
    /// whole as `input` where it takes one, else those it knows by name.
    /// # Errors
    /// When the box has no such field.
    pub(crate) fn operation(
        self,
        name: &str,
        args: &Value,
        patience: Patience,
    ) -> Result<Request, Trouble> {
        let missing = || Trouble::Unreached(format!("the box has no field {name}"));
        let operation = self.lososd.operation(name).ok_or_else(missing)?;
        let known = &operation.arguments()["properties"];
        let variables = if known.get("input").is_some() {
            json!({ "input": args })
        } else {
            let given = args.as_object().into_iter().flatten();
            given
                .filter(|(key, _)| known.get(key.as_str()).is_some())
                .map(|(key, value)| (key.clone(), value.clone()))
                .collect::<Map<_, _>>()
                .into()
        };
        Ok(Request::new(operation.into_document(), variables, patience))
    }

    /// The answer of the one field `request` asks for.
    pub(crate) fn document(self, request: &Request) -> Result<Value, Trouble> {
        let printed = self.lososd.send(&request.call());
        let printed = printed.map_err(|why| Trouble::silent(None, &why))?;
        let (code, answer) = printed.read(request.writes())?;
        Self::unwrap(code, answer)
    }

    /// The value of the answer's one field, or its first error.
    pub(crate) fn unwrap(code: u16, mut answer: Value) -> Result<Value, Trouble> {
        if let Some(error) = answer["errors"].get(0) {
            let mut said = match &error["extensions"] {
                Value::Object(details) => details.clone(),
                _ => Map::new(),
            };
            let status = said.shift_remove("status");
            let status = status.and_then(|status| u16::try_from(status.as_u64()?).ok());
            // An error of the document itself has no route's status.
            let code = status.unwrap_or(if code == 200 { 400 } else { code });
            said.insert("error".to_string(), error["message"].clone());
            return Err(Trouble::Refused {
                code,
                answer: said.into(),
            });
        }
        let data = answer.get_mut("data").and_then(Value::as_object_mut);
        match data.and_then(|data| data.values_mut().next()) {
            Some(value) if code == 200 => Ok(value.take()),
            _ => Err(Self::refused(code, answer)),
        }
    }

    /// A refusal that is no GraphQL answer, such as a token nobody knows.
    fn refused(code: u16, answer: Value) -> Trouble {
        let answer = match answer {
            Value::Object(_) => answer,
            Value::String(text) if !text.is_empty() => {
                json!({ "error": text.chars().take(200).collect::<String>() })
            }
            _ => json!({ "error": format!("HTTP {code}") }),
        };
        Trouble::Refused { code, answer }
    }
}
