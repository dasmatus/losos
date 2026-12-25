use super::*;
use alloc::{format, string::String, vec::Vec};

#[derive(Default)]
struct Fake {
    files: BTreeMap<String, String>,
    defaults: BTreeMap<String, String>,
    commits: Vec<(String, String, Vec<String>)>,
    clock: u64,
}

impl Fake {
    fn new() -> Fake {
        let mut f = Fake {
            clock: 1_800_000_000,
            ..Fake::default()
        };
        f.defaults
            .insert("overview".into(), "<BoxName />\n\n<Apps />\n".into());
        f.defaults
            .insert("settings.storage".into(), "<Disk />\n".into());
        f
    }
}

impl Store for Fake {
    fn registry(&mut self) -> anyhow::Result<String> {
        Ok(r#"{"pages":{
    "overview":{"title":"Overview","blocks":{"BoxName":{},"Apps":{"props":{"hideStorage":{"type":"flag"}}}}},
    "settings.storage":{"title":"Storage","blocks":{"Disk":{}}}
}}"#
        .into())
    }
    fn default_source(&mut self, id: &str) -> anyhow::Result<Option<String>> {
        Ok(self.defaults.get(id).cloned())
    }
    fn read(&mut self, file: &str) -> anyhow::Result<Option<String>> {
        Ok(self.files.get(file).cloned())
    }
    fn commit(&mut self, writes: &[Write], author: &Author, message: &str) -> anyhow::Result<()> {
        let mut touched = Vec::new();
        for (file, content) in writes {
            match content {
                Some(c) => {
                    self.files.insert(file.clone(), c.clone());
                }
                None => {
                    self.files.remove(file);
                }
            }
            touched.push(file.clone());
        }
        self.commits
            .push((author.login().clone(), message.into(), touched));
        Ok(())
    }
    fn history(&mut self, file: &str, max: usize) -> anyhow::Result<Vec<Commit>> {
        Ok(self
            .commits
            .iter()
            .rev()
            .filter(|(_, _, t)| t.iter().any(|f| f == file))
            .take(max)
            .enumerate()
            .map(|(n, (by, message, _))| {
                Commit::build()
                    .id(format!("c{n}"))
                    .at(String::new())
                    .by(by.clone())
                    .message(message.clone())
                    .done()
            })
            .collect())
    }
    fn now(&mut self) -> u64 {
        self.clock
    }
}

fn admin() -> Author {
    Author::new("matus".into(), "Matus".into())
}

mod editing;
mod listing;
