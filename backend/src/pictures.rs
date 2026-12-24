//! Pictures that reach someone in LosOS Chat and LosOS Mail: which of them
//! arrive blurred, whom the person trusts, and whether the nudity warning
//! is on.
//!
//! Every picture that arrives is blurred until the person presses it, unless
//! the sender is someone they trust (`trusted`), or their setting is
//! `strangers` and the sender is a person on this box or in their contacts.
//! The third setting, `nobody`, shows every picture at once; only a person
//! marked as an adult may choose it. The mark comes from one of two places:
//! a Binance purchase the person started finishing (Binance checks the
//! buyer's age before it takes a payment), or an administrator in People.
//! An administrator may mark a person as a child instead. A child keeps the
//! nudity warning on and may not choose `nobody`, and a Binance purchase
//! does not change an administrator's child mark.
//!
//! Nothing here looks at a picture. The blur is drawn by the person's own
//! browser, and so is the nudity warning (`nudityCheck`): the page scores
//! the picture on the device and the box never sees what it scored.
//!
//! The same goes for the private-details warning (`detailsCheck`, on unless
//! the person turns it off): before a message goes out, the page looks in
//! its text for a card number, an IBAN, a passport or ID card number or a
//! birth number and asks first. The text never comes here for that.
//!
//! The settings live in `$LOSOS_PICTURES_FILE` (`/var/lib/losos/pictures.json`,
//! in lososd's state directory), one entry per sign-in name, beside the
//! Binance orders that are waiting to finish. The rules are
//! `losos_documents_core::pictures`; this keeps the file and the clock.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::{Mutex, PoisonError};

use losos_documents_core::pictures::{Document, Outcome};

use crate::people::BadDetails;

pub use losos_documents_core::pictures::{
    Age, Blur, By, Change, Limit, Mark, Refused, Sender, Settings,
};

const DEFAULT_FILE: &str = "/var/lib/losos/pictures.json";

/// Every person's picture settings. One lock around every read-modify-write.
pub struct Pictures {
    file: PathBuf,
    lock: Mutex<()>,
}

pub(crate) fn now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

impl Pictures {
    pub fn new(file: impl Into<PathBuf>) -> Pictures {
        Pictures {
            file: file.into(),
            lock: Mutex::new(()),
        }
    }

    pub fn from_env() -> Pictures {
        Pictures::new(
            std::env::var_os("LOSOS_PICTURES_FILE")
                .map_or_else(|| PathBuf::from(DEFAULT_FILE), PathBuf::from),
        )
    }

    fn check_name(name: &str) -> anyhow::Result<()> {
        crate::people::validate_name(name)
            .map(|_| ())
            .map_err(|e| anyhow::anyhow!(e))
    }

    fn read(&self) -> anyhow::Result<Document> {
        match std::fs::read(&self.file) {
            Ok(bytes) => serde_json::from_slice(&bytes)
                .map_err(|e| anyhow::anyhow!("reading {}: {e}", self.file.display())),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Document::default()),
            Err(e) => Err(anyhow::anyhow!("reading {}: {e}", self.file.display())),
        }
    }

    fn write(&self, doc: &Document) -> anyhow::Result<()> {
        use std::io::Write;
        use std::os::unix::fs::OpenOptionsExt;
        if let Some(dir) = self.file.parent() {
            std::fs::create_dir_all(dir)?;
        }
        let tmp = self.file.with_extension("tmp");
        {
            let mut f = std::fs::OpenOptions::new()
                .create(true)
                .write(true)
                .truncate(true)
                .mode(0o600)
                .open(&tmp)?;
            f.write_all(&serde_json::to_vec_pretty(doc)?)?;
            f.sync_all()?;
        }
        std::fs::rename(&tmp, &self.file)?;
        Ok(())
    }

    fn edit(
        &self,
        name: &str,
        change: impl FnOnce(&mut Settings) -> anyhow::Result<()>,
    ) -> anyhow::Result<Settings> {
        Pictures::check_name(name)?;
        let _held = self.lock.lock().unwrap_or_else(PoisonError::into_inner);
        let mut doc = self.read()?;
        let mut settings = doc.settings(name);
        change(&mut settings)?;
        doc.keep(name, settings.clone());
        self.write(&doc)?;
        Ok(settings)
    }

    /// `name`'s settings, or the defaults.
    /// # Errors
    /// When the settings exist but cannot be read.
    pub fn get(&self, name: &str) -> anyhow::Result<Settings> {
        let _held = self.lock.lock().unwrap_or_else(PoisonError::into_inner);
        Ok(self.read()?.settings(name))
    }

    /// Everyone's age mark, for People.
    pub(crate) fn marks(&self) -> anyhow::Result<BTreeMap<String, Mark>> {
        let _held = self.lock.lock().unwrap_or_else(PoisonError::into_inner);
        Ok(self.read()?.marks())
    }

    /// The person's own change. Refused with [`Refused`] when the age mark
    /// does not allow it.
    pub(crate) fn set(&self, name: &str, change: &Change) -> anyhow::Result<Settings> {
        self.edit(name, |settings| Ok(settings.apply(change)?))
    }

    /// Trust `id`, or stop trusting it.
    pub(crate) fn trust(&self, name: &str, id: &str, trusted: bool) -> anyhow::Result<Settings> {
        let id = Sender::checked(id).map_err(BadDetails)?;
        self.edit(name, |settings| {
            Ok(settings.trust(id, trusted).map_err(BadDetails)?)
        })
    }

    /// An administrator's mark: adult, child, or none.
    pub(crate) fn set_age(&self, name: &str, age: Option<Age>) -> anyhow::Result<Settings> {
        self.edit(name, |settings| {
            settings.mark(age, now());
            Ok(())
        })
    }

    /// Note that `name` started the Binance order `order_id`.
    pub(crate) fn order_started(&self, name: &str, order_id: &str) -> anyhow::Result<()> {
        Pictures::check_name(name)?;
        let _held = self.lock.lock().unwrap_or_else(PoisonError::into_inner);
        let mut doc = self.read()?;
        doc.order_started(name, order_id, now());
        self.write(&doc)
    }

    /// Binance said where `order_id` is ([`Document::order_stage`]). Returns
    /// the person it marked as an adult, if one was.
    pub(crate) fn order_stage(
        &self,
        order_id: &str,
        stage: &str,
    ) -> anyhow::Result<Option<String>> {
        let _held = self.lock.lock().unwrap_or_else(PoisonError::into_inner);
        let mut doc = self.read()?;
        let marked = match doc.order_stage(order_id, stage, now()) {
            Outcome::Unchanged => return Ok(None),
            Outcome::Closed => None,
            Outcome::Marked(name) => Some(name),
        };
        self.write(&doc)?;
        Ok(marked)
    }

    /// Forget everything about `name`, for a person taken off the box.
    pub(crate) fn forget(&self, name: &str) -> anyhow::Result<()> {
        Pictures::check_name(name)?;
        let _held = self.lock.lock().unwrap_or_else(PoisonError::into_inner);
        let mut doc = self.read()?;
        if doc.forget(name) {
            self.write(&doc)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[cfg(test)]
    mod removal;

    fn store() -> (assert_fs::TempDir, Pictures) {
        let dir = assert_fs::TempDir::new().unwrap();
        let pictures = Pictures::new(dir.path().join("pictures.json"));
        (dir, pictures)
    }

    fn refused(e: anyhow::Error) -> Refused {
        e.downcast::<Refused>().unwrap()
    }

    const ORDER: &str = "0123456789abcdef0123456789abcdef";

    #[test]
    fn a_new_person_has_every_picture_blurred_and_nothing_stored() {
        let (_d, p) = store();
        let s = p.get("ana").unwrap();
        assert_eq!(s.blur(), Blur::Everyone);
        assert!(!s.nudity_check());
        assert!(s.details_check());
        assert_eq!(s.render()["mayShowAll"], json!(false));
        assert!(!p.file.exists());
    }

    #[test]
    fn showing_every_picture_needs_the_adult_mark() {
        let (_d, p) = store();
        let nobody = Change {
            blur: Some(Blur::Nobody),
            ..Change::default()
        };
        assert_eq!(
            refused(p.set("ana", &nobody).unwrap_err()),
            Refused::NotAdult
        );
        p.set_age("ana", Some(Age::Adult)).unwrap();
        assert_eq!(p.set("ana", &nobody).unwrap().blur(), Blur::Nobody);
        // The mark taken back: the stored choice no longer counts.
        p.set_age("ana", None).unwrap();
        assert_eq!(p.get("ana").unwrap().blur(), Blur::Everyone);
    }

    #[test]
    fn a_child_keeps_the_warning_and_the_blur() {
        let (_d, p) = store();
        p.set_age("tom", Some(Age::Child)).unwrap();
        let s = p.get("tom").unwrap();
        assert!(s.nudity_check());
        let off = Change {
            nudity_check: Some(false),
            ..Change::default()
        };
        assert_eq!(refused(p.set("tom", &off).unwrap_err()), Refused::Child);
        let quiet = Change {
            details_check: Some(false),
            ..Change::default()
        };
        assert_eq!(refused(p.set("tom", &quiet).unwrap_err()), Refused::Child);
        assert!(p.get("tom").unwrap().details_check());
        let strangers = Change {
            blur: Some(Blur::Strangers),
            ..Change::default()
        };
        assert_eq!(p.set("tom", &strangers).unwrap().blur(), Blur::Strangers);
    }

    #[test]
    fn a_finished_binance_purchase_marks_whoever_started_it() {
        let (_d, p) = store();
        p.order_started("ana", ORDER).unwrap();
        assert_eq!(p.order_stage(ORDER, "paying").unwrap(), None);
        assert_eq!(
            p.order_stage(ORDER, "done").unwrap().as_deref(),
            Some("ana")
        );
        let mark = p.get("ana").unwrap().age.unwrap();
        assert_eq!((mark.age, mark.by), (Age::Adult, By::Binance));
        // Asked again, the order is gone and nothing changes.
        assert_eq!(p.order_stage(ORDER, "done").unwrap(), None);
    }

    #[test]
    fn coins_kept_on_binance_count_and_a_failed_order_does_not() {
        let (_d, p) = store();
        p.order_started("ana", ORDER).unwrap();
        p.order_started("bo", &ORDER.replace('0', "1")).unwrap();
        assert_eq!(
            p.order_stage(ORDER, "kept").unwrap().as_deref(),
            Some("ana")
        );
        assert_eq!(
            p.order_stage(&ORDER.replace('0', "1"), "failed").unwrap(),
            None
        );
        assert!(p.get("bo").unwrap().age.is_none());
    }

    #[test]
    fn an_order_nobody_here_started_marks_nobody() {
        let (_d, p) = store();
        assert_eq!(p.order_stage(ORDER, "done").unwrap(), None);
        assert!(p.marks().unwrap().is_empty());
    }

    #[test]
    fn a_purchase_never_overrules_an_administrators_child_mark() {
        let (_d, p) = store();
        p.set_age("tom", Some(Age::Child)).unwrap();
        p.order_started("tom", ORDER).unwrap();
        assert_eq!(p.order_stage(ORDER, "done").unwrap(), None);
        assert!(p.get("tom").unwrap().is_child());
    }

    #[test]
    fn trusted_people_are_folded_kept_once_and_shown_at_once() {
        let (_d, p) = store();
        p.trust("ana", "@Bo:Box.local", true).unwrap();
        p.trust("ana", "@bo:box.local", true).unwrap();
        let s = p.trust("ana", "Eva@Example.org", true).unwrap();
        assert_eq!(s.trusted, vec!["@bo:box.local", "eva@example.org"]);
        assert_eq!(s.shown_because("@BO:box.local", || false), Some("trusted"));
        let s = p.trust("ana", "eva@example.org", false).unwrap();
        assert_eq!(s.trusted, vec!["@bo:box.local"]);
    }

    #[test]
    fn what_is_not_an_id_is_refused_in_words() {
        let (_d, p) = store();
        let said = p.trust("ana", "nobody", true).unwrap_err();
        assert!(said.downcast_ref::<BadDetails>().is_some(), "{said}");
        assert!(!p.file.exists());
    }
}
