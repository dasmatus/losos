//! The parts and pictures found by looking through a package's entry names.

use super::Format;
use crate::import::paths::PartPath;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

impl Format {
    /// Supporting parts whose names vary, out of the package's entry names.
    #[must_use]
    pub fn listed(self, names: &[String]) -> Vec<String> {
        match self {
            Format::Document => Self::sorted(names, |name| {
                PartPath::numbered(name, "word/header", ".xml")
                    || PartPath::numbered(name, "word/footer", ".xml")
            }),
            Format::Workbook => Self::xml_under(names, "xl/drawings/"),
            Format::Presentation => [
                "ppt/slideLayouts/",
                "ppt/slideMasters/",
                "ppt/notesSlides/",
                "ppt/charts/",
            ]
            .iter()
            .flat_map(|folder| Self::xml_under(names, folder))
            .collect(),
            Format::OpenDocument => Vec::new(),
        }
    }

    /// The path and the name of each picture, out of the package's entry names.
    #[must_use]
    pub fn pictures(self, names: &[String]) -> Vec<(String, String)> {
        let folder = match self {
            Format::Document => "word/media/",
            Format::Workbook => "xl/media/",
            Format::Presentation => "ppt/media/",
            Format::OpenDocument => "Pictures/",
        };
        let paths = Self::sorted(names, |path| {
            PartPath::safe(path)
                && path
                    .strip_prefix(folder)
                    .is_some_and(PartPath::safe_basename)
        });
        paths
            .into_iter()
            .map(|path| {
                let name = path[folder.len()..].to_string();
                (path, name)
            })
            .collect()
    }

    fn xml_under(names: &[String], folder: &str) -> Vec<String> {
        Self::sorted(names, |name| {
            name.starts_with(folder) && PartPath::is_xml(name) && PartPath::safe(name)
        })
    }

    fn sorted(names: &[String], wanted: impl Fn(&str) -> bool) -> Vec<String> {
        let mut out: Vec<String> = names.iter().filter(|name| wanted(name)).cloned().collect();
        out.sort();
        out
    }
}
