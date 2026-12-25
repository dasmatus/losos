use super::{Assets, Context, Gate, Messages, Person, Prefs, Viewer};

/// The parts of a page every handler needs.
#[derive(losos_fields::Fields)]
#[fields(get(m, prefs, assets, here, who, gate), build)]
pub(super) struct Ctx {
    m: Messages,
    prefs: Prefs,
    assets: Assets,
    here: String,
    who: Option<Person>,
    gate: Gate,
    flash: Option<(&'static str, String)>,
}

impl Ctx {
    pub(super) fn context(&self) -> Context<'_> {
        Context::build()
            .viewer(Viewer::new(
                self.who.as_ref().map(|p| p.name().clone()),
                self.who.as_ref().is_some_and(Person::admin),
            ))
            .closed(None)
            .sign_in(Some(format!("/auth/?rd={}", self.here)))
            .flash(self.flash.clone())
            .done()
    }
}
