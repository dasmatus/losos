//! The top of a Compose file shaped for this box: the `x-losos` settings,
//! the keys a file may have, its named volumes and its shipped files.

use super::{
    finish, is_service_name, is_volume_name, port_of, project_dir, relative, shipped,
    unit_text::UnitText, Project, FILES_DIR, MAX_SERVICES,
};
use crate::apps::{refuse, Refusal, ShapeCtx};
use serde_json::{Map, Value};
use std::collections::{BTreeMap, BTreeSet};

mod service;

/// What every service of one Compose file is shaped against, and what the
/// services add up to.
pub(super) struct Shaper<'a> {
    pub(super) ctx: &'a ShapeCtx,
    pub(super) shipped_files: &'a [String],
    pub(super) root: String,
    pub(super) files_root: String,
    pub(super) named: BTreeSet<String>,
    pub(super) shared_files: BTreeMap<(String, String), String>,
    pub(super) service_names: Vec<String>,
    pub(super) dirs: Vec<String>,
    pub(super) ports: Vec<(u16, Option<String>)>,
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
            files_root: format!("{}/{FILES_DIR}", project_dir(ctx.run_as, &ctx.release)),
            named: Self::named_volumes(&top)?,
            shared_files: BTreeMap::new(),
            service_names: Vec::new(),
            dirs: Vec::new(),
            ports: Vec::new(),
        };
        shaper.shared_files = shaper.shipped_shares(&top)?;
        let services = shaper.services(&mut top)?;
        let mut out = Map::new();
        for (name, svc) in services {
            let service = shaper.service(&name, svc)?;
            out.insert(name, Value::Object(service));
        }
        UnitText::new(&out).check()?;
        let (compose, all, primary) = finish(out, &shaper.ports, wanted, ctx)?;
        let mut dirs = shaper.dirs;
        dirs.sort();
        dirs.dedup();
        Ok(Project {
            compose,
            files: Vec::new(),
            dirs,
            scratch: Vec::new(),
            ports: all,
            primary,
            images,
        })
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

    /// Secrets and configs: files the app shipped, mounted read-only.
    fn shipped_shares(
        &self,
        top: &Map<String, Value>,
    ) -> Result<BTreeMap<(String, String), String>, Refusal> {
        let mut shares = BTreeMap::new();
        for kind in ["secrets", "configs"] {
            let Some(Value::Object(defs)) = top.get(kind) else {
                continue;
            };
            for (name, def) in defs {
                let file = def.get("file").and_then(Value::as_str).and_then(relative);
                match file {
                    Some(f) if !f.is_empty() && shipped(&f, self.shipped_files) => {
                        let path = format!("{}/{f}", self.files_root);
                        shares.insert((kind.to_string(), name.clone()), path);
                    }
                    _ => {
                        return refuse(format!(
                            "The {} {name} must be a file the app ships beside its compose file.",
                            &kind[..kind.len() - 1]
                        ))
                    }
                }
            }
        }
        Ok(shares)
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
        Ok(services)
    }
}
