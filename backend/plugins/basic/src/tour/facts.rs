//! Who is looking and what the box has: what decides which steps of the
//! tour are shown (admin-ui/app/src/tour/features.ts).

use crate::host::Host;
use crate::view::Me;
use alloc::vec::Vec;
use losos_page::nav::SignIn;

/// Whose tour it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Audience {
    Owner,
    Member,
}

impl Audience {
    /// An administrator or the spare key runs the box; anyone else uses it.
    #[must_use]
    pub fn of(me: &Me) -> Audience {
        if me.admin() || me.spare_key() {
            Audience::Owner
        } else {
            Audience::Member
        }
    }
}

/// A feature a step needs, beyond the steps every tour shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Feature {
    Office,
    Repos,
    Lend,
    ByName,
    Chat,
    Builder,
    Profile,
    People,
    SignIn,
}

/// The features this box has, for this person.
#[derive(Debug, Clone, Default, PartialEq, Eq, losos_fields::Fields)]
#[fields(new)]
pub struct Facts {
    features: Vec<Feature>,
}

impl Facts {
    #[must_use]
    pub fn has(&self, feature: Feature) -> bool {
        self.features.contains(&feature)
    }

    /// The box's answers, as the script page's features.ts reads them. The
    /// options and the names are an administrator's to read.
    pub fn read(host: &mut dyn Host, me: &Me) -> Facts {
        let (options, names) = if me.admin() {
            (host.get("/api/options"), host.get("/api/domains"))
        } else {
            (None, None)
        };
        let option = |name: &str, on: bool| {
            options
                .as_ref()
                .and_then(|o| o["options"].as_array())
                .is_some_and(|rows| {
                    rows.iter()
                        .any(|r| r["name"] == name && (!on || r["current"] == true))
                })
        };
        let has_names = names
            .as_ref()
            .and_then(|d| d["names"].as_array())
            .is_some_and(|n| !n.is_empty());
        let person = me.name().is_some() && !me.spare_key();
        let found = [
            (
                Feature::Office,
                option("office.enable", true) || host.office_folder(),
            ),
            (Feature::Repos, host.apps_running().1),
            (
                Feature::Lend,
                option("inference.lend.enable", false) && me.pane_open("market"),
            ),
            (Feature::ByName, has_names && me.pane_open("network")),
            (Feature::Chat, me.shares("chat")),
            (
                Feature::Builder,
                option("builder.enable", true)
                    && !option("ai.disable", true)
                    && me.pane_open("look"),
            ),
            (Feature::Profile, person && me.pane_open("account")),
            (
                Feature::People,
                (*me.sign_in() == SignIn::ThisBox) && me.pane_open("users"),
            ),
            (
                Feature::SignIn,
                person && (*me.sign_in() == SignIn::ThisBox) && me.pane_open("account"),
            ),
        ];
        Facts {
            features: found
                .into_iter()
                .filter(|(_, on)| *on)
                .map(|(f, _)| f)
                .collect(),
        }
    }
}
