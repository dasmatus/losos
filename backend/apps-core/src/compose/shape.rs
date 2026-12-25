//! The top of a Compose file shaped for this box: the `x-losos` settings,
//! the keys a file may have, its named volumes and its shipped files.

use super::{
    page_ports::PagePorts, scalar::Scalar, service_text::ServiceText, Project, StackPlace,
};
use crate::apps::{Refusal, ShapeCtx};
use alloc::{
    collections::{BTreeMap, BTreeSet},
    format,
    string::String,
    vec::Vec,
};
use image_archives::ImageArchives;
use names::Name;
use serde_json::{json, Map, Value};

mod environment;
mod image_archives;
mod labels;
mod mount;
mod names;
mod service;
mod service_key;
mod shares;

/// The most an app may hold.
enum Limit {
    Services,
}

impl Limit {
    fn most(&self) -> usize {
        match self {
            Self::Services => 32,
        }
    }
}

/// What every service of one Compose file is shaped against, and what the
/// services add up to.
pub(super) struct Shaper<'a> {
    ctx: &'a ShapeCtx,
    shipped_files: &'a [String],
    root: String,
    named: BTreeSet<String>,
    /// The shipped file of each secret and config, by kind and name.
    shared_files: BTreeMap<String, BTreeMap<String, String>>,
    service_names: Vec<String>,
    dirs: Vec<String>,
    ports: PagePorts,
}

impl<'a> Shaper<'a> {
    /// Shape `doc` to run on this box as `ctx.run_as`.
    pub(super) fn shape(
        doc: Value,
        ctx: &'a ShapeCtx,
        shipped_files: &'a [String],
    ) -> Result<Project, Refusal> {
        let Value::Object(mut top) = doc else {
            return Refusal::because("The app's compose file is not a map of settings.");
        };
        let meta = top.remove("x-losos").unwrap_or(Value::Null);
        let wanted = meta
            .get("port")
            .map(|port| {
                Scalar::port(port)
                    .ok_or_else(|| Refusal::new("x-losos.port must be a port number.".into()))
            })
            .transpose()?;
        let images = ImageArchives::read(&meta)?;
        Self::check_keys(&top)?;
        let mut shaper = Shaper {
            ctx,
            shipped_files,
            root: ctx.run_as().data_root(ctx.release()),
            named: Self::named_volumes(&top)?,
            shared_files: BTreeMap::new(),
            service_names: Vec::new(),
            dirs: Vec::new(),
            ports: PagePorts::default(),
        };
        shaper.shared_files = shaper.shipped_shares(&top)?;
        let services = shaper.services(&mut top)?;
        let mut out = Map::new();
        for (name, asked) in services {
            let service = shaper.service(&name, asked)?;
            out.insert(name, Value::Object(service));
        }
        ServiceText::new(&out).check()?;
        let (all, primary) = shaper.ports.checked(wanted, ctx)?;
        let listeners = shaper.ports.listeners(wanted, &shaper.service_names);
        let mut dirs = shaper.dirs;
        dirs.sort();
        dirs.dedup();
        let shares = |kind: &str| json!(shaper.shared_files.get(kind).cloned().unwrap_or_default());
        Ok(Project::build()
            .compose(json!({
                "services": out,
                "secrets": shares("secrets"),
                "configs": shares("configs"),
            }))
            .dirs(dirs)
            .listeners(listeners)
            .ports(all)
            .primary(primary)
            .images(images)
            .done())
    }

    /// Refuse a top-level key apps here cannot have.
    fn check_keys(top: &Map<String, Value>) -> Result<(), Refusal> {
        for key in top.keys() {
            match key.as_str() {
                "services" | "volumes" | "networks" | "name" | "version" | "secrets"
                | "configs" => {}
                other if other.starts_with("x-") => {}
                other => {
                    return Refusal::because(format!(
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
            if !Name::is_volume(name) {
                return Refusal::because(format!(
                    "The compose file names a strange volume ({name})."
                ));
            }
            if let Value::Object(def) = def {
                if def.get("external").and_then(Value::as_bool) == Some(true)
                    || def.get("driver").is_some()
                    || def.get("driver_opts").is_some()
                {
                    return Refusal::because(format!(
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
            return Refusal::because("The compose file has no services.");
        };
        if services.is_empty() {
            return Refusal::because("The compose file has no services.");
        }
        if services.len() > Limit::Services.most() {
            return Refusal::because(format!(
                "An app here can have at most {} services.",
                Limit::Services.most()
            ));
        }
        self.service_names = services.keys().cloned().collect();
        if let Some(bad) = self
            .service_names
            .iter()
            .find(|name| !Name::is_service(name))
        {
            return Refusal::because(format!("The compose file names a strange service ({bad})."));
        }
        // Swarm calls it `<stack>_<service>`, in 63 characters at most.
        let room = 62 - StackPlace::of(self.ctx.release()).name().len();
        if let Some(long) = self.service_names.iter().find(|name| name.len() > room) {
            return Refusal::because(format!(
                "The service name {long} is too long: this app's may have {room} characters."
            ));
        }
        Ok(services)
    }
}
