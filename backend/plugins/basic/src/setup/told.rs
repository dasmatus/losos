//! What the box said when a step of the setup went wrong.

use super::Setup;
use losos_page::ui::Toast;

impl Setup<'_> {
    /// The word a set password leaves for the next step.
    pub(super) fn told(&mut self) {
        let name = self.cookies.flash().as_deref();
        if let Some(name) = name.and_then(|flash| flash.strip_prefix("setup.")) {
            let vars = [("name", name.into())];
            self.toasts.push(
                Toast::build()
                    .tone("success")
                    .title(self.messages.t("wizard.signin.done.title"))
                    .body(self.messages.tv("wizard.signin.done.toast", &vars))
                    .done(),
            );
        }
    }
}
