//! Which language a file is in, and the person's own words for what the
//! languages say.

use std::cell::OnceCell;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use losos_code_help_core::{Blocks, Draft, Format, Note, PageFile};
use losos_editor_core::Language;
use losos_formula_help_core::TexFile;
use losos_lsp_core::Host;
use losos_password_rules_core::Written;
use losos_settings_help_core::{Command, JsonFile, NixFile, Reach};
use losos_state_core::options::OptionsDoc;
use losos_yaml_help_core::{Kind as YamlKind, YamlFile};

use super::folder::{Folder, Kind};
use super::samples::Code;
use crate::i18n::{self, Arg, Locale};

/// The descriptions the admin pages show, in the person's language.
pub(super) struct Languages {
    locale: Locale,
    /// `--lang` was given, which the editor's own language does not change.
    chosen: bool,
    /// Read when the first Nix file is opened.
    options: OnceCell<Arc<OptionsDoc>>,
}

impl Languages {
    pub(super) fn new(locale: Locale, chosen: bool) -> Languages {
        Languages {
            locale,
            chosen,
            options: OnceCell::new(),
        }
    }

    /// The options a box of this release has.
    fn options(&self) -> Arc<OptionsDoc> {
        let read = || {
            let text = include_str!("../../../../app/tests/fixtures/options.json");
            Arc::new(OptionsDoc::parse(text).unwrap_or_default())
        };
        self.options.get_or_init(read).clone()
    }

    /// Where a file the editor opened from a folder is.
    fn path(uri: &str) -> PathBuf {
        let path = uri.strip_prefix("file://").unwrap_or_default();
        let path = percent_encoding::percent_decode_str(path).decode_utf8_lossy();
        PathBuf::from(path.as_ref())
    }

    /// Password rules, as they are at this moment.
    pub(super) fn rules(text: String) -> Box<dyn Language> {
        let now = u64::try_from(losos_access::now_secs()).unwrap_or_default();
        Box::new(Written::new(text, now))
    }

    /// A note or a wiki page by the folder it is in, else a file whose code
    /// blocks alone get help.
    fn markdown(path: &Path, note: bool, text: String) -> Box<dyn Language> {
        let Some(folder) = Folder::around(path, note) else {
            return Box::new(Blocks::new(text, Code));
        };
        Box::new(match folder.kind() {
            Kind::Notes => Note::new(text, folder),
            Kind::Wiki => Note::wiki(text, folder.inside(path), folder),
        })
    }

    /// The names of the files beside one the editor opened from a folder.
    fn beside(uri: &str) -> Vec<String> {
        let path = Self::path(uri);
        let Some(folder) = path.parent() else {
            return Vec::new();
        };
        let entries = std::fs::read_dir(folder).into_iter().flatten().flatten();
        let files = entries.filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_file()));
        let mut names: Vec<String> = files
            .filter_map(|entry| entry.file_name().into_string().ok())
            .filter(|name| !name.starts_with('.'))
            .collect();
        names.sort_unstable();
        names
    }
}

impl Host for Languages {
    /// By the ending of its name; a file with none of these holds password
    /// rules.
    fn read(&self, uri: &str, text: String) -> Box<dyn Language> {
        let name = uri.rsplit('/').next().unwrap_or(uri);
        let (stem, ending) = name.rsplit_once('.').unwrap_or((name, ""));
        let format = match ending {
            "mdx" => return Box::new(PageFile::new(stem, text)),
            "tex" => return Box::new(TexFile::new(text)),
            "jsx" => Format::Jsx,
            "js" | "mjs" => Format::JavaScript,
            "html" => Format::Html,
            "css" => Format::Css,
            "yml" | "yaml" => return Box::new(YamlFile::new(YamlKind::of(uri, &text), text)),
            // cloud-init's own name for its file.
            _ if name == "user-data" => return Box::new(YamlFile::new(YamlKind::CloudInit, text)),
            "note" => return Self::markdown(&Self::path(uri), true, text),
            "md" | "markdown" => return Self::markdown(&Self::path(uri), false, text),
            "paper" | "slides" | "tmplt" => return Box::new(Blocks::new(text, Code)),
            "json" | "canvas" => return Box::new(JsonFile::new(text)),
            "sh" => return Box::new(Command::new(text)),
            "nix" => {
                let reach = if stem == "overrides" {
                    Reach::Whole
                } else {
                    Reach::Part
                };
                return Box::new(NixFile::new(self.options(), text, reach));
            }
            _ => return Self::rules(text),
        };
        Box::new(Draft::new(format, text, Self::beside(uri)))
    }

    fn says(&self, key: &str, holes: &[(&'static str, String)]) -> String {
        let holes = holes.iter();
        let holes: Vec<(&str, Arg)> = holes
            .map(|(name, value)| (*name, Arg::Str(value.clone())))
            .collect();
        let sentence = i18n::template(key, &holes, self.locale);
        i18n::interpolate(&sentence, &holes, self.locale)
    }

    fn speak(&mut self, locale: &str) {
        if !self.chosen {
            let current = self.locale.code().to_string();
            self.locale = Locale::detect(Some(locale), |_| Some(current.clone()));
        }
    }
}
