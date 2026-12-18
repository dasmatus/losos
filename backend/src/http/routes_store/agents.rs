//! `GET /api/agents/tools`: the box's API as MCP tools (`crate::agents`),
//! only those the caller may call.

use actix_web::{web, HttpRequest, HttpResponse};
use serde_json::json;

use crate::agents::{Catalogue, Tool};
use crate::http::{guarded_as, Api, Principal};

/// The route that lists the tools.
pub(in crate::http) struct AgentTools;

impl AgentTools {
    /// Registers the route.
    pub(in crate::http) fn routes(cfg: &mut web::ServiceConfig) {
        cfg.route(
            "/api/agents/tools",
            web::get().to(|api: web::Data<Api>, req: HttpRequest| async move {
                AgentTools::list(&api, &req)
            }),
        );
    }

    /// `GET /api/agents/tools`: `{"tools": [<MCP tool>]}`, each tool's route
    /// in its `_meta`. A tool is listed when the caller's sections reach its
    /// route; the box still checks every call, so the list is advice.
    fn list(api: &Api, req: &HttpRequest) -> HttpResponse {
        guarded_as(api, req, "/api/agents/tools", false, |who| {
            let catalogue = Catalogue::load();
            let tools: Vec<_> = catalogue
                .tools
                .iter()
                .filter(|tool| AgentTools::may(who, tool))
                .map(Tool::listing)
                .collect();
            HttpResponse::Ok().json(json!({ "tools": tools }))
        })
    }

    /// Whether `who` reaches `tool`'s route, as the guard would decide it.
    fn may(who: &Principal, tool: &Tool) -> bool {
        let section = crate::sections::section(&tool.method, &tool.path);
        match who {
            Principal::Spare => true,
            Principal::Edge => crate::sections::edge_allows(&tool.method, section),
            Principal::Companion(person) => {
                tool.method == "GET"
                    && losos_access::COMPANION_ROUTES.contains(&tool.path.as_str())
                    && AgentTools::may(&Principal::Person(person.clone()), tool)
            }
            Principal::Person(person) => {
                let guest = person.groups.iter().any(|g| g == crate::roles::GUESTS);
                crate::sections::allows(person, &tool.method, section)
                    && (!guest || crate::sections::guest_allows(&tool.method, &tool.path, section))
            }
            Principal::Backups(_) | Principal::Directory(_) => false,
        }
    }
}
