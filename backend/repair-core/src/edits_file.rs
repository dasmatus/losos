//! The changes only an app's own Compose file takes: its images' versions,
//! where its volumes are mounted, and its health checks.

use alloc::string::String;
use alloc::{format, vec};

use serde_json::{json, Value};

use super::edits::Edits;
use super::setting::Mounted;
use super::{Change, Refused, Step};

impl Edits<'_> {
    /// `CMD` or `CMD-SHELL` and a program that can fail.
    pub(crate) fn is_real_test(words: &[String]) -> bool {
        let first = words.get(1).and_then(|line| line.split_whitespace().next());
        matches!(words[0].as_str(), "CMD" | "CMD-SHELL")
            && first.is_some_and(|program| {
                let program = program.rsplit('/').next().unwrap_or(program);
                !matches!(
                    program,
                    "true" | ":" | "echo" | "exit" | "test" | "ls" | "sleep"
                )
            })
    }

    pub(crate) fn image_tag(
        &mut self,
        name: &str,
        service: &Value,
        change: &Change,
    ) -> Result<(), Refused> {
        if service
            .get("volumes")
            .and_then(Value::as_array)
            .is_some_and(|list| !list.is_empty())
        {
            return Err(Refused::HoldsData);
        }
        let image = service
            .get("image")
            .and_then(Value::as_str)
            .ok_or(Refused::Unknown)?;
        let tag = change
            .to()
            .as_str()
            .filter(|tag| Self::is_tag(tag))
            .ok_or(Refused::Shape)?;
        let image = image.split('@').next().unwrap_or(image);
        let cut = image.rfind('/').map_or(0, |slash| slash + 1);
        let end = image[cut..]
            .find(':')
            .map_or(image.len(), |colon| cut + colon);
        let value = json!(format!("{}:{tag}", &image[..end]));
        self.put(name, vec![Step::Key("image".into())], Some(value));
        Ok(())
    }

    fn is_tag(tag: &str) -> bool {
        (1..=128).contains(&tag.len())
            && tag.starts_with(|first: char| first.is_ascii_alphanumeric() || first == '_')
            && tag
                .chars()
                .all(|letter| letter.is_ascii_alphanumeric() || matches!(letter, '.' | '_' | '-'))
    }

    pub(crate) fn volume(
        &mut self,
        name: &str,
        service: &Value,
        change: &Change,
    ) -> Result<(), Refused> {
        let volume = self.real(change.name())?;
        let mounts = Mounted::all(service);
        let mut held = mounts.iter().filter(|mount| mount.volume() == volume);
        let mount = held.next().ok_or(Refused::Unknown)?;
        if held.next().is_some() {
            return Err(Refused::Reach);
        }
        let path = change
            .to()
            .as_str()
            .filter(|path| Self::is_path(path))
            .ok_or(Refused::Shape)?;
        let mut way = vec![Step::Key("volumes".into()), Step::Place(mount.place())];
        let value = if mount.is_map() {
            way.push(Step::Key("target".into()));
            json!(path)
        } else {
            json!(format!("{volume}:{path}{}", mount.options()))
        };
        self.put(name, way, Some(value));
        Ok(())
    }

    fn is_path(path: &str) -> bool {
        (2..=128).contains(&path.len())
            && path.starts_with('/')
            && !path.split('/').any(|part| part == "..")
            && !["/proc", "/sys", "/dev", "/run"]
                .iter()
                .any(|start| path.starts_with(start))
            && path.chars().all(|letter| {
                letter.is_ascii_alphanumeric() || matches!(letter, '/' | '.' | '_' | '-')
            })
    }
}
