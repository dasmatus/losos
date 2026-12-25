//! Step 1, trust this box (screens/wizard/StepTrust.tsx). It is drawn on
//! plain http only: a page already on https has nothing to install.
//!
//! The device picker is three radio buttons, and basic-setup.css shows what
//! goes with the chosen one.

use alloc::format;

mod details;

use super::facts::{Certificate, Facts};
use super::parts::Parts;
use super::progress::Step;
use losos_page::html::{el, El, Html};
use losos_page::i18n::Messages;
use losos_page::icons;
use losos_page::ui::{self, Size, Variant};

/// Where the page is being read, a hint for the first choice only.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Device {
    Windows,
    Mac,
    Linux,
    Phone,
}

impl Device {
    fn all() -> [Device; 4] {
        [Device::Windows, Device::Mac, Device::Linux, Device::Phone]
    }

    fn of(agent: &str) -> Device {
        let has = |words: &[&str]| words.iter().any(|word| agent.contains(word));
        if has(&["iPhone", "iPad", "iPod", "Android"]) {
            Device::Phone
        } else if has(&["Windows"]) {
            Device::Windows
        } else if has(&["Mac OS X"]) {
            Device::Mac
        } else {
            Device::Linux
        }
    }

    fn code(self) -> &'static str {
        match self {
            Device::Windows => "windows",
            Device::Mac => "mac",
            Device::Linux => "linux",
            Device::Phone => "phone",
        }
    }
}

#[derive(losos_fields::Fields)]
#[fields(build)]
pub(crate) struct Trust<'a> {
    messages: &'a Messages,
    facts: &'a Facts,
    certificate: &'a Certificate,
    agent: &'a str,
}

impl Trust<'_> {
    /// The fingerprint is not here: over plain http it comes the same way as
    /// the file, so only the box's own screen can vouch for it.
    pub(crate) fn draw(&self) -> Html {
        let messages = self.messages;
        let shown = |device: Device, step: &str| {
            let words = messages.t(&format!("wizard.trust.{step}.{}", device.code()));
            Parts::text(Html::text(&words))
                .class("break-words")
                .attr("data-device", device.code())
        };
        let steps = el("div")
            .class("flex flex-col gap-3")
            .attr("data-testid", "trust-steps")
            .children(Device::all().map(|device| shown(device, "check")))
            .child(
                Parts::text(Html::text(&messages.t("wizard.trust.match"))).class("font-semibold"),
            )
            .children(Device::all().map(|device| shown(device, "add")));
        Parts::head(
            &messages.t("wizard.steps.trust"),
            Some(&messages.t("wizard.trust.intro")),
        )
        .with(
            el("div")
                .class("wizard-ask wizard-devices")
                .child(self.picker())
                .child(self.download())
                .child(steps)
                .child(self.details())
                .child(self.actions()),
        )
    }

    fn picker(&self) -> El {
        let messages = self.messages;
        let here = Device::of(self.agent);
        el("div")
            .attr("role", "radiogroup")
            .attr("data-slot", "toggle-group")
            .attr("data-variant", "outline")
            .attr("aria-label", &messages.t("wizard.trust.osLabel"))
            .class("group/toggle-group inline-flex items-center gap-0.5 rounded-control border p-0.5 border-line bg-surface wizard-pick w-fit")
            .children(Device::all().map(|device| {
                let code = device.code();
                el("label")
                    .attr("data-slot", "toggle-group-item")
                    .class("relative inline-flex cursor-pointer items-center justify-center gap-1.5 whitespace-nowrap select-none text-[12.5px] font-medium transition-colors duration-150 text-muted hover:text-ink has-checked:bg-accent has-checked:text-surface has-focus-visible:ring-2 has-focus-visible:ring-accent/40 min-w-0 shrink-0 rounded-[calc(var(--control-radius)-2px)]")
                    .child(
                        el("input")
                            .attr("type", "radio")
                            .attr("name", "device")
                            .attr("value", code)
                            .class("absolute inset-0 cursor-pointer opacity-0")
                            .flag("checked", device == here),
                    )
                    .text(&messages.t(&format!("wizard.trust.os.{code}")))
            }))
    }

    fn download(&self) -> El {
        ui::link_button(self.certificate.url(), Variant::Outline, Size::Lg)
            .attr("rel", "noopener")
            .attr("data-testid", "trust-certificate")
            .class("w-fit")
            .child(ui::icon(icons::DOWNLOAD_04, 18, ""))
            .text(&self.messages.t("wizard.trust.getCert"))
    }

    fn actions(&self) -> El {
        let fqdn = self.facts.fqdn();
        let reopen = self
            .messages
            .tv("wizard.trust.reopen", &[("fqdn", fqdn.as_str().into())]);
        Parts::actions()
            .child(
                ui::link_button(
                    &format!("https://{fqdn}/basic/setup"),
                    Variant::Primary,
                    Size::Lg,
                )
                .child(ui::icon(icons::LINK_SQUARE_02, 18, ""))
                .text(&reopen),
            )
            .child(
                ui::link_button(&Step::Password.href(), Variant::Outline, Size::Lg)
                    .text(&self.messages.t("wizard.trust.stay")),
            )
    }
}
