use super::*;

use alloc::collections::BTreeMap;

/// The look in memory: the box's document, each person's, and the
/// pictures by whose they are (`None` the box's).
#[derive(Default)]
struct Mem {
    look: Look,
    people: BTreeMap<String, Mine>,
    pictures: BTreeMap<Option<String>, Vec<u8>>,
}

impl Store for Mem {
    fn load_look(&mut self) -> Look {
        self.look.clone()
    }
    fn save_look(&mut self, look: &Look) -> anyhow::Result<()> {
        self.look = look.clone();
        Ok(())
    }
    fn load_person(&mut self, name: &str) -> Option<Mine> {
        self.people.get(name).cloned()
    }
    fn save_person(&mut self, name: &str, mine: &Mine) -> anyhow::Result<()> {
        self.people.insert(name.to_string(), mine.clone());
        Ok(())
    }
    fn write_picture(&mut self, name: Option<&str>, bytes: &[u8]) -> anyhow::Result<()> {
        self.pictures
            .insert(name.map(str::to_string), bytes.to_vec());
        Ok(())
    }
    fn read_picture(&mut self, name: Option<&str>) -> anyhow::Result<Option<Vec<u8>>> {
        Ok(self.pictures.get(&name.map(str::to_string)).cloned())
    }
    fn remove_picture(&mut self, name: Option<&str>) -> anyhow::Result<()> {
        self.pictures.remove(&name.map(str::to_string));
        Ok(())
    }
}

impl Mem {
    fn box_picture(&self) -> Option<&[u8]> {
        self.pictures.get(&None).map(Vec::as_slice)
    }
    fn picture_of(&self, name: &str) -> Option<&[u8]> {
        self.pictures
            .get(&Some(name.to_string()))
            .map(Vec::as_slice)
    }
}

fn person(name: &str) -> Whose {
    Whose::Person {
        name: name.to_string(),
        owner: false,
    }
}

fn owner(name: &str) -> Whose {
    Whose::Person {
        name: name.to_string(),
        owner: true,
    }
}

fn pixels() -> Value {
    json!({ "kind": "shipped", "name": "pixels" })
}

fn png() -> &'static [u8] {
    b"\x89PNG\r\n\x1a\n0000"
}

fn jpeg() -> &'static [u8] {
    b"\xff\xd8\xff\xe0JFIF"
}

fn webp() -> &'static [u8] {
    b"RIFF\x00\x00\x00\x00WEBPVP8 "
}

fn draft(name: &str, source: &str) -> WidgetDraft {
    WidgetDraft {
        id: None,
        name: name.to_string(),
        span: Span::Half,
        files: vec![WidgetFile::entry(source)],
    }
}

fn file(name: &str, content: &str) -> WidgetFile {
    WidgetFile {
        name: name.to_string(),
        content: content.to_string(),
    }
}

mod background;
mod patches;
mod widgets;
