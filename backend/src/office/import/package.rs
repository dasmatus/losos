//! Reading a legacy package's ZIP: the core names the parts, and this opens
//! them within its budget.

use losos_office_core::import::{
    Budget, Entry, Format, ImportError, ImportLimits, Page, Selection,
};
use std::io::{Cursor, Read};
use zip::result::ZipError;
use zip::ZipArchive;

/// One open package, and what was read from it so far.
pub(super) struct OpenPackage<'bytes> {
    zip: ZipArchive<Cursor<&'bytes [u8]>>,
    budget: Budget,
    out: Selection,
}

impl<'bytes> OpenPackage<'bytes> {
    pub(super) fn open(bytes: &'bytes [u8]) -> Result<Self, ImportError> {
        let zip = ZipArchive::new(Cursor::new(bytes)).map_err(|error| Self::bad(&error))?;
        if zip.len() > ImportLimits::entries() {
            return Err(ImportError::TooManyEntries);
        }
        Ok(Self {
            zip,
            budget: Budget::default(),
            out: Selection::default(),
        })
    }

    /// Every part and picture of `format`, in the order the browser wants.
    pub(super) fn select(mut self, format: Format) -> Result<Selection, ImportError> {
        self.templates(format.before())?;
        if let Some(path) = format.main() {
            let content = self.required(path)?;
            self.out.main(path, content);
        }
        self.templates(format.after())?;
        let names = match format.index() {
            Some((index, relations)) => self.pages(format, index, relations)?,
            None => self.names()?,
        };
        self.templates(&format.listed(&names))?;
        for (path, name) in format.pictures(&names) {
            let mut file = self.zip.by_name(&path).map_err(|error| Self::bad(&error))?;
            let bytes = Self::read(&mut file, &path, Entry::Picture, &mut self.budget)?;
            drop(file);
            self.out.picture(path, name, bytes);
        }
        Ok(self.out)
    }

    /// The sheets or slides, every slide's relationships before the first.
    /// Answers the entry names.
    fn pages(
        &mut self,
        format: Format,
        index: &str,
        relations: &str,
    ) -> Result<Vec<String>, ImportError> {
        let listing = self.required(index)?;
        let relations = self.text(relations)?.unwrap_or_default();
        let pages = format.pages(&listing, &relations)?;
        let early = match format {
            Format::Presentation => Some(self.names()?),
            _ => None,
        };
        for relations in pages.iter().filter_map(Page::relations) {
            self.template(&relations)?;
        }
        for page in pages {
            let content = self.required(page.path())?;
            self.out.page(page, content);
        }
        early.map_or_else(|| self.names(), Ok)
    }

    fn templates(&mut self, paths: &[impl AsRef<str>]) -> Result<(), ImportError> {
        paths
            .iter()
            .try_for_each(|path| self.template(path.as_ref()))
    }

    fn template(&mut self, path: &str) -> Result<(), ImportError> {
        if let Some(content) = self.text(path)? {
            self.out.template(path, content);
        }
        Ok(())
    }

    fn text(&mut self, path: &str) -> Result<Option<String>, ImportError> {
        let mut file = match self.zip.by_name(path) {
            Ok(file) => file,
            Err(ZipError::FileNotFound) => return Ok(None),
            Err(error) => return Err(Self::bad(&error)),
        };
        let bytes = Self::read(&mut file, path, Entry::Part, &mut self.budget)?;
        let text = String::from_utf8(bytes).map_err(|_| ImportError::BadPart(path.to_string()))?;
        Ok(Some(text))
    }

    fn required(&mut self, path: &str) -> Result<String, ImportError> {
        self.text(path)?
            .ok_or_else(|| ImportError::MissingPart(path.to_string()))
    }

    /// Read one entry with a hard byte bound, never trusting the header size,
    /// and charge the bytes read against `budget`.
    fn read(
        file: &mut zip::read::ZipFile<'_, Cursor<&[u8]>>,
        path: &str,
        entry: Entry,
        budget: &mut Budget,
    ) -> Result<Vec<u8>, ImportError> {
        // Cheap early reject on the header; the `take` bound below is the guard.
        entry.admit(path, file.size())?;
        let compressed = file.compressed_size();
        let mut bytes = Vec::new();
        // Read at most one byte over the cap, so a lying header cannot expand us.
        file.take(entry.cap() + 1)
            .read_to_end(&mut bytes)
            .map_err(|error| Self::bad(&error))?;
        budget.charge(entry, path, bytes.len() as u64, compressed)?;
        Ok(bytes)
    }

    fn names(&mut self) -> Result<Vec<String>, ImportError> {
        (0..self.zip.len())
            .map(|index| {
                let file = self
                    .zip
                    .by_index(index)
                    .map_err(|error| Self::bad(&error))?;
                file.name()
                    .map(|name| name.to_string())
                    .map_err(|error| Self::bad(&error))
            })
            .collect()
    }

    fn bad(error: &dyn std::fmt::Display) -> ImportError {
        ImportError::BadPackage(error.to_string())
    }
}
