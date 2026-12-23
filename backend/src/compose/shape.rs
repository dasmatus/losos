//! The top of a Compose file shaped for this box: the `x-losos` settings,
//! the keys a file may have, its named volumes and its shipped files.

use super::{
    finish, is_service_name, is_volume_name, port_of, service_text::ServiceText, stack_name,
    Project, MAX_SERVICES,
};
use crate::apps::{refuse, Refusal, ShapeCtx};
use serde_json::{json, Map, Value};
use std::collections::{BTreeMap, BTreeSet};

mod service;
mod shares;

/// What every service of one Compose file is shaped against, and what the
/// services add up to.
pub(super) struct Shaper<'a> {
    pub(super) ctx: &'a ShapeCtx,
    pub(super) shipped_files: &'a [String],
    pub(super) root: String,
    pub(super) named: BTreeSet<String>,
    /// The shipped file of each secret and config, by kind and name.
    pub(super) shared_files: BTreeMap<String, BTreeMap<String, String>>,
    pub(super) service_names: Vec<String>,
    pub(super) dirs: Vec<String>,
    pub(super) mounted: BTreeSet<String>,
    pub(super) ports: Vec<(u16, String)>,
}

impl<'a> Shaper<'a> {
    /// Shape `doc` to run on this box as `ctx.run_as`.
    pub(super) fn shape(
        doc: Value,
        ctx: &'a ShapeCtx,
        shipped_files: &'a [String],
    ) -> Result<Project, Refusal> {
        let Value::Object(mut top) = doc else {
            return refuse("The app's compose file is not a map of settings.");
        };
        let meta = top.remove("x-losos").unwrap_or(Value::Null);
        let wanted = meta
            .get("port")
            .map(|p| {
                port_of(p).ok_or_else(|| Refusal("x-losos.port must be a port number.".into()))
            })
            .transpose()?;
        let images = Self::images(&meta)?;
        Self::check_keys(&top)?;
        let mut shaper = Shaper {
            ctx,
            shipped_files,
            root: ctx.run_as.data_root(&ctx.release),
            named: Self::named_volumes(&top)?,
            shared_files: BTreeMap::new(),
            service_names: Vec::new(),
            dirs: Vec::new(),
            mounted: BTreeSet::new(),
            ports: Vec::new(),
        };
        shaper.shared_files = shaper.shipped_shares(&top)?;
        let services = shaper.services(&mut top)?;
        let mut out = Map::new();
        for (name, svc) in services {
            let service = shaper.service(&name, svc)?;
            out.insert(name, Value::Object(service));
        }
        ServiceText::new(&out).check()?;
        let (all, primary) = finish(&shaper.ports, wanted, ctx)?;
        let listeners = shaper.listeners(wanted);
        let mut dirs = shaper.dirs;
        dirs.sort();
        dirs.dedup();
        let shares = |kind: &str| json!(shaper.shared_files.get(kind).cloned().unwrap_or_default());
        Ok(Project {
            compose: json!({
                "services": out,
                "secrets": shares("secrets"),
                "configs": shares("configs"),
            }),
            dirs,
            mounted: shaper.mounted,
            listeners,
            ports: all,
            primary,
            images,
        })
    }

    /// The services that hold a port. When no service lists the page's port,
    /// any of them may be the one, so all of them count.
    fn listeners(&self, wanted: Option<u16>) -> BTreeSet<String> {
        let unowned = wanted.is_some_and(|port| !self.ports.iter().any(|(p, _)| *p == port));
        if unowned {
            return self.service_names.iter().cloned().collect();
        }
        self.ports.iter().map(|(_, name)| name.clone()).collect()
    }

    /// The image archives `x-losos.images` names, each in the Nix store.
    fn images(meta: &Value) -> Result<Vec<String>, Refusal> {
        let mut images = Vec::new();
        let Some(list) = meta.get("images") else {
            return Ok(images);
        };
        let Some(list) = list.as_array() else {
            return refuse("x-losos.images must be a list of image archives.");
        };
        for archive in list {
            let Some(path) = archive.as_str() else {
                return refuse("x-losos.images must be a list of image archives.");
            };
            if !path.starts_with("/nix/store/") || path.contains("..") || path.contains('\n') {
                return refuse(format!(
                    "The image archive {path} is not in the Nix store, which is the only place \
                     this box loads one from."
                ));
            }
            images.push(path.to_string());
        }
        Ok(images)
    }

    /// Refuse a top-level key apps here cannot have.
    fn check_keys(top: &Map<String, Value>) -> Result<(), Refusal> {
        for key in top.keys() {
            match key.as_str() {
                "services" | "volumes" | "networks" | "name" | "version" | "secrets"
                | "configs" => {}
                other if other.starts_with("x-") => {}
                other => {
                    return refuse(format!(
                        "The compose file asks for {other}, which apps on this box cannot have."
                    ))
                }
            }
        }
        Ok(())
    }

    /// Named volumes: a folder each. Anything with a driver or outside the
    /// file cannot be made a folder.
    fn named_volumes(top: &Map<String, Value>) -> Result<BTreeSet<String>, Refusal> {
        let mut named = BTreeSet::new();
        let Some(Value::Object(volumes)) = top.get("volumes") else {
            return Ok(named);
        };
        for (name, def) in volumes {
            if !is_volume_name(name) {
                return refuse(format!("The compose file names a strange volume ({name})."));
            }
            if let Value::Object(def) = def {
                if def.get("external").and_then(Value::as_bool) == Some(true)
                    || def.get("driver").is_some()
                    || def.get("driver_opts").is_some()
                {
                    return refuse(format!(
                        "The volume {name} asks for a driver or for something outside the app, \
                         which apps on this box cannot have."
                    ));
                }
            }
            named.insert(name.clone());
        }
        Ok(named)
    }

    /// The file's services, checked for count and names.
    fn services(&mut self, top: &mut Map<String, Value>) -> Result<Map<String, Value>, Refusal> {
        let Some(Value::Object(services)) = top.remove("services") else {
            return refuse("The compose file has no services.");
        };
        if services.is_empty() {
            return refuse("The compose file has no services.");
        }
        if services.len() > MAX_SERVICES {
            return refuse(format!(
                "An app here can have at most {MAX_SERVICES} services."
            ));
        }
        self.service_names = services.keys().cloned().collect();
        if let Some(bad) = self.service_names.iter().find(|n| !is_service_name(n)) {
            return refuse(format!("The compose file names a strange service ({bad})."));
        }
        // Swarm calls it `<stack>_<service>`, in 63 characters at most.
        let room = 62 - stack_name(&self.ctx.release).len();
        if let Some(long) = self.service_names.iter().find(|n| n.len() > room) {
            return refuse(format!(
                "The service name {long} is too long: this app's may have {room} characters."
            ));
        }
        Ok(services)
    }
}
