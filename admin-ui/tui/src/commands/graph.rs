//! `losos graph`: one document to a box's GraphQL API, sent as it was typed,
//! and `losos agents call`, the same as the companion.

use serde_json::Value;

use super::{kept_companion, link, pick_host, show, transport_for, Io};
use crate::cli::GraphArgs;
use crate::envelope::{Answer, Transport};
use crate::graph::Question;
use crate::problem::{Problem, Result};
use crate::prompt::read_piped;
use crate::tr;
use crate::vault::HostKind;

impl Io {
    pub(super) fn graph(&mut self, host: Option<&str>, asked: &GraphArgs) -> Result<u8> {
        let edge = |url: &str| Problem::new("losos::host", tr!("tui.graph.notBox", url = url));
        // On a CI runner the only host there is, is an edge.
        if self.ci_mode() {
            return Err(edge(&self.var("LOSOS_EDGE_URL").unwrap_or_default()));
        }
        self.keychain.probe()?;
        let record = pick_host(&self.vault(), host, Some(HostKind::Box))?;
        if record.kind() != HostKind::Box {
            return Err(edge(record.url()));
        }
        let variables = Self::variables(asked.variables().as_deref())?;
        let document = self.document(asked.document())?;
        // A box is always asked with the person's own sign-in, which may POST.
        let question = Question::new(document, variables).posted();
        let (data, errors) = Self::told(transport_for(self, &record)?.call(&question)?)?;
        self.data_and_errors(&data, &errors)
    }

    /// The document as typed, or from stdin for `-`.
    fn document(&mut self, typed: &str) -> Result<String> {
        match typed {
            "-" => read_piped(&mut self.stdin),
            typed => Ok(typed.to_string()),
        }
    }

    /// `losos agents call`: one question as the companion asks it, to see
    /// what it can reach. The status goes first; a document of one field
    /// prints that field alone, or its refusal.
    pub(super) fn companion_graph(&mut self, host: Option<&str>, asked: &GraphArgs) -> Result<u8> {
        let url = kept_companion(self.keychain.as_ref(), host)?.into_url();
        let variables = Self::variables(asked.variables().as_deref())?;
        let question = Question::new(self.document(asked.document())?, variables);
        let whole = link(self, &url)?.call(&question.posted())?;
        let first = Question::answered(whole.clone())?;
        let _ = writeln!(self.err, "{}", first.status());
        let fields = whole.body()["data"].as_object();
        let one = fields.is_none_or(|fields| fields.len() == 1);
        let bare = fields.is_none_or(|fields| fields.values().all(Value::is_null));
        let faults = whole.body()["errors"].as_array().map_or(0, Vec::len);
        if (faults == 0 && one) || (faults == 1 && bare) {
            self.line(show(first.body()));
            return Ok(u8::from(!first.ok()));
        }
        let (data, errors) = Self::told(whole)?;
        self.data_and_errors(&data, &errors)
    }

    /// Prints the data there is, then fails with every error beside it.
    fn data_and_errors(&mut self, data: &Value, errors: &[String]) -> Result<u8> {
        if !data.is_null() {
            self.line(show(data));
        }
        if errors.is_empty() {
            return Ok(0);
        }
        Err(Problem::new("losos::refused", errors.join("\n")))
    }

    fn variables(typed: Option<&str>) -> Result<Value> {
        let Some(typed) = typed else {
            return Ok(Value::Null);
        };
        serde_json::from_str(typed)
            .ok()
            .filter(Value::is_object)
            .ok_or_else(|| Problem::new("losos::json", tr!("tui.graph.badVariables")))
    }

    /// The data of an answer and a line for each of its errors. An answer
    /// that is no GraphQL is read as any other question's.
    fn told(mut answer: Answer) -> Result<(Value, Vec<String>)> {
        let errors = match answer.body().get("errors").and_then(Value::as_array) {
            Some(errors) => errors.iter().map(Self::error_line).collect(),
            None => Vec::new(),
        };
        match answer.body_mut().get_mut("data").map(Value::take) {
            Some(data) => Ok((data, errors)),
            None if !errors.is_empty() => Ok((Value::Null, errors)),
            None => Ok((Question::answered(answer)?.into_result()?, errors)),
        }
    }

    /// `line:column: what went wrong`, or only the sentence for an error that
    /// points nowhere in the document.
    fn error_line(error: &Value) -> String {
        let said = error["message"].as_str().unwrap_or_default();
        let at = &error["locations"][0];
        match (at["line"].as_u64(), at["column"].as_u64()) {
            (Some(line), Some(column)) => format!("{line}:{column}: {said}"),
            _ => said.to_string(),
        }
    }
}
