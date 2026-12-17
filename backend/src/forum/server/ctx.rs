use super::{Assets, Context, Gate, Messages, Person, Prefs, Viewer};

/// The parts of a page every handler needs.
pub(super) struct Ctx {
    pub(super) m: Messages,
    pub(super) prefs: Prefs,
    pub(super) assets: Assets,
    pub(super) here: String,
    pub(super) who: Option<Person>,
    pub(super) gate: Gate,
    pub(super) flash: Option<(&'static str, String)>,
}

impl Ctx {
    pub(super) fn context(&self) -> Context<'_> {
        Context {
            viewer: Viewer {
                name: self.who.as_ref().map(|p| p.name.clone()),
                admin: self.who.as_ref().is_some_and(|p| p.admin),
            },
            closed: None,
            sign_in: Some(format!("/auth/?rd={}", self.here)),
            flash: self.flash.clone(),
        }
    }
}
