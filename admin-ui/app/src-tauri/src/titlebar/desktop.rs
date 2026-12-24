//! The Linux desktop's own say on window buttons: GTK's setting for their
//! order and side, the icon theme in use, and the compositor. GNOME, KDE,
//! Xfce and the rest each keep GTK's settings in step with their own.

use base64::Engine;
use gtk::prelude::*;
use tauri::WebviewWindow;

use super::compositor::Compositor;
use super::Titlebar;

pub(crate) struct Desktop;

impl Desktop {
    /// The buttons this desktop wants now. Only on GTK's thread.
    pub(crate) fn titlebar() -> Titlebar {
        let Some(settings) = gtk::Settings::default() else {
            return Titlebar::laid_out(":minimize,maximize,close");
        };
        let wayland = gtk::gdk::Display::default()
            .is_some_and(|display| display.type_().name().contains("Wayland"));
        let said = if wayland {
            Compositor::ask()
        } else {
            Compositor::default()
        };
        let layout = settings.gtk_decoration_layout().unwrap_or_default();
        let mut bar = Desktop::allowed(&layout, said);
        bar.icons = Desktop::icons();
        bar
    }

    /// The desktop's layout, less what its compositor has no use for.
    fn allowed(layout: &str, said: Compositor) -> Titlebar {
        if !said.buttons {
            return Titlebar::default();
        }
        let mut bar = Titlebar::laid_out(layout);
        for side in [&mut bar.left, &mut bar.right] {
            side.retain(|name| match name.as_str() {
                "minimize" => said.minimize,
                "maximize" => said.maximize,
                _ => true,
            });
        }
        bar
    }

    /// The icon theme's own pictures for the buttons.
    fn icons() -> std::collections::BTreeMap<String, String> {
        let Some(theme) = gtk::IconTheme::default() else {
            return std::collections::BTreeMap::new();
        };
        ["minimize", "maximize", "restore", "close"]
            .into_iter()
            .filter_map(|name| {
                let icon = theme.lookup_icon(
                    &format!("window-{name}-symbolic"),
                    16,
                    gtk::IconLookupFlags::empty(),
                )?;
                let file = icon.filename()?;
                let kind = match file.extension()?.to_str()? {
                    "svg" => "svg+xml",
                    "png" => "png",
                    _ => return None,
                };
                let small = std::fs::metadata(&file).ok()?.len() < 64 * 1024;
                let bytes = small.then(|| std::fs::read(&file).ok()).flatten()?;
                let text = base64::engine::general_purpose::STANDARD.encode(bytes);
                Some((name.to_string(), format!("data:image/{kind};base64,{text}")))
            })
            .collect()
    }

    /// Follow a change of the button layout or the icon theme.
    pub(crate) fn follow(window: &WebviewWindow) {
        let Some(settings) = gtk::Settings::default() else {
            return;
        };
        for name in ["gtk-decoration-layout", "gtk-icon-theme-name"] {
            let window = window.clone();
            settings.connect_notify_local(Some(name), move |_, _| {
                Desktop::titlebar().change(&window);
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_compositor_with_its_own_buttons_leaves_none() {
        let own = Compositor {
            buttons: false,
            ..Compositor::default()
        };
        assert_eq!(
            Desktop::allowed(":minimize,close", own),
            Titlebar::default()
        );
        let tiling = Compositor {
            minimize: false,
            ..Compositor::default()
        };
        let bar = Desktop::allowed("close:minimize,maximize", tiling);
        assert_eq!(
            (bar.left, bar.right),
            (vec!["close".into()], vec!["maximize".into()])
        );
    }
}
