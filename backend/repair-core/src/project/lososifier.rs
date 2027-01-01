//! The lososifier: a project's Compose file, made into one this box runs.
//! The project's file says how the program is set up. What is the owner's
//! stays: passwords, addresses, data, the version and the page's address.

use alloc::borrow::ToOwned;
use alloc::string::String;
use alloc::vec::Vec;

use serde_json::{json, Map, Value};

use super::analysis::Analysis;
use super::env_merge::EnvMerge;
use super::made::Made;
use super::reachable::Reachable;
use super::service_rules::ServiceRules;
use super::variables::Variables;
use super::volume_names::VolumeNames;
use super::{PagePort, Unfit};
use crate::guard::Guard;
use crate::Image;

/// A service of the project, and the owner's that runs the same image.
type Pair = (String, String);

/// The owner's file, which a project's is fitted to.
pub(crate) struct Lososifier<'a> {
    ours: &'a Value,
    /// A Store service keeps the command the Store starts it with.
    of_the_store: bool,
}

impl<'a> Lososifier<'a> {
    pub(crate) fn new(ours: &'a Value, of_the_store: bool) -> Self {
        Self { ours, of_the_store }
    }

    /// The project's file for this box, once for each port its page could
    /// be on, the project's own first.
    ///
    /// # Errors
    /// Something in it rules it out.
    pub(crate) fn run(
        &self,
        theirs: &Value,
        draw: &mut dyn FnMut(usize) -> String,
    ) -> Result<Vec<Value>, Unfit> {
        let mut theirs = theirs.to_owned();
        let mut made = Made::new(draw);
        let guard = Guard::new(self.ours);
        for (name, own) in self.pairs(&theirs)? {
            let (shown, own) = (Self::service(&theirs, &name), self.own(&own));
            EnvMerge::new(&guard, &mut made).learn(shown, own);
        }
        Variables::new(&mut made).fill(&mut theirs);
        let pairs = self.pairs(&theirs)?;
        let first: Vec<String> = pairs.iter().map(|(name, _)| name.clone()).collect();
        let empty = Map::new();
        let services = theirs["services"].as_object().unwrap_or(&empty);
        let names = Reachable::new(services).from(&first);
        for name in &names {
            Analysis::of(Self::service(&theirs, name), &guard).check()?;
        }
        let mut volumes = VolumeNames::of(self.ours);
        let mut out = Map::new();
        for name in &names {
            let shown = Self::service(&theirs, name);
            let pair = pairs.iter().find(|(one, _)| one == name);
            let own = pair.map_or(&Value::Null, |(_, own)| self.own(own));
            let rules = ServiceRules::new(shown, own, self.of_the_store);
            let mut service = rules.shaped(&names)?;
            let mounts = volumes.mounts(shown, own)?;
            if !mounts.is_empty() {
                service.insert("volumes".into(), Value::Array(mounts));
            }
            let merged = EnvMerge::new(&guard, &mut made).merged(shown, own);
            service.insert("environment".into(), merged);
            let called = match pair {
                Some((_, own)) if pairs.len() == 1 => own,
                _ => name,
            };
            out.insert(called.to_owned(), Value::Object(service));
        }
        let listed = PagePort::listed(Self::service(&theirs, &first[0]));
        let mut whole = self.ours.to_owned();
        whole["services"] = Value::Object(out);
        whole["volumes"] = volumes.defined(self.ours);
        Ok(self.with_page(&whole, &listed))
    }

    /// Each of the owner's services with the project's that runs its image.
    /// With more than one, the names have to be the same too, since the
    /// services know each other by them.
    fn pairs(&self, theirs: &Value) -> Result<Vec<Pair>, Unfit> {
        let services = |file: &Value| file.get("services").and_then(Value::as_object).cloned();
        let ours = services(self.ours).ok_or(Unfit::Shape)?;
        let theirs = services(theirs).ok_or(Unfit::Shape)?;
        let is_alone = ours.len() == 1;
        let pairs = ours.iter().map(|(own, service)| {
            let image = Self::repository(service).ok_or(Unfit::OtherImage)?;
            let found = theirs.iter().find(|(name, shown)| {
                (is_alone || *name == own) && Self::repository(shown).as_ref() == Some(&image)
            });
            found
                .map(|(name, _)| (name.clone(), own.clone()))
                .ok_or(Unfit::OtherImage)
        });
        let pairs: Vec<Pair> = pairs.collect::<Result<_, _>>()?;
        if pairs.is_empty() {
            return Err(Unfit::Shape);
        }
        Ok(pairs)
    }

    /// The image without its registry and version: projects put the same
    /// one on several registries.
    fn repository(service: &Value) -> Option<String> {
        let written = service.get("image")?.as_str()?;
        // The version may be a variable that is not filled in yet.
        let bare = written.split("${").next()?.trim_end_matches([':', '@']);
        Some(Image::parse(bare).ok()?.repository().clone())
    }

    fn service<'f>(file: &'f Value, name: &str) -> &'f Value {
        file.pointer("/services")
            .and_then(|services| services.get(name))
            .unwrap_or(&Value::Null)
    }

    fn own(&self, name: &str) -> &'a Value {
        Self::service(self.ours, name)
    }

    /// `whole` on the project's port, and on the owner's if the program can
    /// be told to use it.
    fn with_page(&self, whole: &Value, listed: &[u16]) -> Vec<Value> {
        let own = self
            .ours
            .pointer("/x-losos/port")
            .and_then(Value::as_u64)
            .and_then(|port| u16::try_from(port).ok());
        let (Some(own), Some(port)) = (own, listed.first().copied()) else {
            return match own.or(listed.first().copied()) {
                Some(port) => [Self::on(whole, port)].into(),
                None => [whole.to_owned()].into(),
            };
        };
        let all = |moved: PagePort| {
            let mut file = whole.to_owned();
            let services = file["services"].as_object_mut();
            let mut is_set = false;
            for service in services.into_iter().flat_map(Map::values_mut) {
                is_set |= moved.apply(service);
            }
            (file, is_set)
        };
        let theirs = Self::on(&all(PagePort::moved(own, port)).0, port);
        let (file, is_set) = all(PagePort::moved(port, own));
        let mut ours = self.ours["services"].as_object().into_iter().flatten();
        let is_told = is_set || ours.any(|(_, service)| PagePort::is_told(own, service));
        let mut files: Vec<Value> = [theirs].into();
        if is_told && own != port {
            files.push(Self::on(&file, own));
        }
        files
    }

    fn on(whole: &Value, port: u16) -> Value {
        let mut file = whole.to_owned();
        file["x-losos"]["port"] = json!(port);
        file
    }
}
