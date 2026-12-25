//! What the plugin host (`losos-plugin-host`) asks of lososd: the section
//! check a plugin's `dispatch.call` goes through, and this daemon's own
//! routes, replayed on the loopback API, for a call no plugin answers.

/// What the plugin host asks of this daemon: the section check a
/// dispatched call goes through, and this daemon's own routes for one no
/// plugin answers.
#[derive(losos_fields::Fields)]
#[fields(new)]
pub(crate) struct PluginHost {
    port: u16,
    token: String,
}

impl crate::plugin::Host for PluginHost {
    fn authorize(
        &self,
        caller: &crate::plugin::wit::Caller,
        method: &str,
        route: &str,
    ) -> Result<(), String> {
        Self::section_check(caller, method, route)
    }

    fn call(&self, request: &crate::plugin::wit::Request) -> Option<crate::plugin::wit::Response> {
        Some(self.forward(request))
    }
}

impl PluginHost {
    /// The section check for a call a plugin dispatches (`dispatch.call`),
    /// the same rule `crate::http` holds an arriving call to.
    fn section_check(
        caller: &crate::plugin::wit::Caller,
        method: &str,
        route: &str,
    ) -> Result<(), String> {
        use crate::plugin::wit::Principal as P;
        let section = crate::sections::section(method, route);
        match &caller.principal {
            P::Spare | P::Host => Ok(()),
            P::Anonymous if section == "public" => Ok(()),
            P::Anonymous => Err("unauthorized".to_string()),
            P::Edge if crate::sections::edge_allows(method, section) => Ok(()),
            P::Edge => Err("the edge may not use this part of the box".to_string()),
            P::Person(p) => {
                let person = crate::people::Person::build()
                    .name(p.name.clone())
                    .display_name(p.display_name.clone())
                    .groups(p.groups.clone())
                    .done();
                let locked = person.groups().iter().any(|g| g == crate::people::LOCKED);
                if locked && !matches!(section, "account" | "signed-in" | "public") {
                    return Err("finish what LosOS Login asks of your account first".to_string());
                }
                if (!locked || section != "account")
                    && !crate::sections::allows(&person, method, section)
                {
                    return Err("your account cannot use this part of the box".to_string());
                }
                Ok(())
            }
        }
    }

    /// A plugin's `dispatch.call` to one of this daemon's own routes, replayed
    /// on the loopback API as the caller ([`crate::access::Hop`]): a person
    /// as `X-Losos-As` under the admin token, the spare key and the host as
    /// the spare key, nobody with no credential. The route's own checks
    /// decide as for the page; the edge never reaches the host this way.
    fn forward(&self, request: &crate::plugin::wit::Request) -> crate::plugin::wit::Response {
        use crate::plugin::wit::{Principal as P, Response};
        let (port, token) = (self.port, self.token.as_str());
        let refused = |status: u16, why: &str| Response {
            status,
            headers: vec![("content-type".to_string(), "application/json".to_string())],
            body: serde_json::to_vec(&serde_json::json!({ "error": why })).unwrap_or_default(),
        };
        let (credential, person) = match &request.caller.principal {
            P::Anonymous => (None, None),
            P::Spare | P::Host => (Some(token), None),
            P::Person(p) => (Some(token), Some(p.name.as_str())),
            P::Edge => return refused(403, "the edge may not use this part of the box"),
        };
        let path = if request.query.is_empty() {
            request.path.clone()
        } else {
            format!("{}?{}", request.path, request.query)
        };
        let content_type = request
            .headers
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case("content-type"))
            .map(|(_, v)| v.as_str());
        let hop = crate::access::Hop::build()
            .port(port)
            .admin_token(credential)
            .remote(&request.caller.remote)
            .person(person)
            .passed(&[])
            .terminal(false)
            .done();
        match hop.send(
            &crate::access::RawCall::build()
                .method(&request.method)
                .path(&path)
                .content_type(content_type)
                .payload(&request.body)
                .done(),
        ) {
            Ok(answer) => Response {
                status: answer.status(),
                headers: answer
                    .content_type()
                    .clone()
                    .map_or_default(|v| vec![("content-type".to_string(), v)]),
                body: answer.into_body(),
            },
            Err(e) => {
                tracing::error!(error = %e, path = %request.path, "a plugin's call to the host failed");
                refused(502, "the call failed on the box")
            }
        }
    }
}
