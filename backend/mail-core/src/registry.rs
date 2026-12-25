//! Making a person's account in the server's registry.

use alloc::{
    string::{String, ToString},
    vec,
    vec::Vec,
};

use serde_json::Value;

use crate::setup::{Account, Calls, Domain};
use crate::{Login, Refused, Request, Transport};

/// The server's registry, as its administrator.
pub struct Registry<'wire> {
    transport: &'wire dyn Transport,
    secret: String,
}

impl<'wire> Registry<'wire> {
    #[must_use]
    pub fn new(transport: &'wire dyn Transport, secret: String) -> Registry<'wire> {
        Registry { transport, secret }
    }

    fn call(&self, calls: Vec<Value>) -> Result<Value, Refused> {
        let login = Login::admin(self.secret.clone());
        let resp = self
            .transport
            .send(&Request::jmap(&login, &Calls::envelope(calls)))?;
        if resp.status() != 200 {
            tracing::warn!(
                status = resp.status(),
                "the mail server refused an account request"
            );
            return Err(Refused::odd("registry status"));
        }
        resp.json("registry JSON")
    }

    /// The id of the mail domain. The domain is the server's own setting
    /// (modules/mail.nix); only its id is looked up.
    /// # Errors
    /// When the server does not answer, or has no such domain.
    pub fn domain_id(&self, domain: &str) -> Result<String, Refused> {
        let resp = self.call(vec![Domain::list_call()])?;
        Domain::id(&resp, domain).map_err(|e| {
            tracing::warn!(error = %e, "no mail domain");
            Refused::odd("x:Domain")
        })
    }

    /// Make the account `name` in the domain, or find it made.
    /// # Errors
    /// When the server does not answer, or would not make it.
    pub fn make_account(&self, domain_id: &str, name: &str, shown: &str) -> Result<(), Refused> {
        let resp = self.call(vec![Account::call(domain_id, name, shown)])?;
        Account::made(&resp).map_err(|e| {
            tracing::warn!(error = %e, "the mail server would not make an account");
            Refused::odd("x:Account")
        })
    }

    /// The JMAP id of the account the person `name` in `domain` has.
    /// # Errors
    /// When the server does not answer, or names no account.
    pub fn account_id(&self, name: &str, domain: &str) -> Result<String, Refused> {
        let login = Login::person(name, domain, self.secret.clone());
        let resp = self.transport.send(&Request::session(&login))?;
        if resp.status() != 200 {
            return Err(Refused::odd("/jmap/session"));
        }
        let session = resp.json("session JSON")?;
        let id = session
            .pointer("/primaryAccounts/urn:ietf:params:jmap:mail")
            .and_then(Value::as_str)
            .ok_or_else(|| Refused::odd("primaryAccounts"))?;
        Ok(id.to_string())
    }
}
