//! What a Wayland compositor says about window buttons: whether it keeps
//! them to itself, as `LosOS` Desktop does in its top bar, and which of them
//! it has a use for. A window that is never shown asks.

use wayland_client::globals::{registry_queue_init, GlobalListContents};
use wayland_client::protocol::{
    wl_compositor::WlCompositor, wl_registry::WlRegistry, wl_surface::WlSurface,
};
use wayland_client::{delegate_noop, Connection, Dispatch, Proxy, QueueHandle, WEnum};
use wayland_protocols::xdg::decoration::zv1::client::{
    zxdg_decoration_manager_v1::ZxdgDecorationManagerV1,
    zxdg_toplevel_decoration_v1::{Event as Decorated, Mode, ZxdgToplevelDecorationV1},
};
use wayland_protocols::xdg::shell::client::{
    xdg_surface::{Event as Surfaced, XdgSurface},
    xdg_toplevel::{Event as Windowed, WmCapabilities, XdgToplevel},
    xdg_wm_base::{Event as Based, XdgWmBase},
};

/// The compositor's answer. One that says nothing leaves all to the app.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Compositor {
    /// The app may draw buttons at all.
    pub(crate) buttons: bool,
    pub(crate) minimize: bool,
    pub(crate) maximize: bool,
}

impl Default for Compositor {
    fn default() -> Self {
        Self {
            buttons: true,
            minimize: true,
            maximize: true,
        }
    }
}

impl Compositor {
    /// Ask the compositor this session runs on.
    pub(crate) fn ask() -> Self {
        Self::asked().unwrap_or_default()
    }

    fn asked() -> Option<Self> {
        let connection = Connection::connect_to_env().ok()?;
        let (globals, mut queue) = registry_queue_init::<Self>(&connection).ok()?;
        let handle = queue.handle();
        let compositor: WlCompositor = globals.bind(&handle, 1..=4, ()).ok()?;
        let base: XdgWmBase = globals.bind(&handle, 1..=6, ()).ok()?;
        let surface = compositor.create_surface(&handle, ());
        let shell = base.get_xdg_surface(&surface, &handle, ());
        let window = shell.get_toplevel(&handle, ());
        let manager = globals.bind::<ZxdgDecorationManagerV1, _, _>(&handle, 1..=1, ());
        let decoration = manager.ok().map(|manager| {
            let decoration = manager.get_toplevel_decoration(&window, &handle, ());
            decoration.set_mode(Mode::ClientSide);
            decoration
        });
        // No picture is ever attached, so the window does not appear.
        surface.commit();
        let mut said = Self::default();
        for _ in 0..2 {
            queue.roundtrip(&mut said).ok()?;
        }
        if let Some(decoration) = decoration {
            decoration.destroy();
        }
        window.destroy();
        shell.destroy();
        surface.destroy();
        let _ = connection.flush();
        Some(said)
    }

    /// Take the list of what the compositor can do with a window.
    fn can(&mut self, list: &[u8]) {
        let has = |able: WmCapabilities| {
            list.as_chunks::<4>()
                .0
                .contains(&u32::from(able).to_ne_bytes())
        };
        self.minimize = has(WmCapabilities::Minimize);
        self.maximize = has(WmCapabilities::Maximize);
    }
}

impl Dispatch<XdgToplevel, ()> for Compositor {
    fn event(
        said: &mut Self,
        _: &XdgToplevel,
        event: Windowed,
        (): &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        if let Windowed::WmCapabilities { capabilities } = event {
            said.can(&capabilities);
        }
    }
}

impl Dispatch<ZxdgToplevelDecorationV1, ()> for Compositor {
    fn event(
        said: &mut Self,
        _: &ZxdgToplevelDecorationV1,
        event: Decorated,
        (): &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        if let Decorated::Configure { mode } = event {
            said.buttons = mode != WEnum::Value(Mode::ServerSide);
        }
    }
}

impl Dispatch<XdgSurface, ()> for Compositor {
    fn event(
        _: &mut Self,
        surface: &XdgSurface,
        event: Surfaced,
        (): &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        if let Surfaced::Configure { serial } = event {
            surface.ack_configure(serial);
        }
    }
}

impl Dispatch<XdgWmBase, ()> for Compositor {
    fn event(
        _: &mut Self,
        base: &XdgWmBase,
        event: Based,
        (): &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        if let Based::Ping { serial } = event {
            base.pong(serial);
        }
    }
}

impl Dispatch<WlRegistry, GlobalListContents> for Compositor {
    fn event(
        _: &mut Self,
        _: &WlRegistry,
        _: <WlRegistry as Proxy>::Event,
        _: &GlobalListContents,
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}

delegate_noop!(Compositor: ignore WlCompositor);
delegate_noop!(Compositor: ignore WlSurface);
delegate_noop!(Compositor: ignore ZxdgDecorationManagerV1);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_what_the_compositor_can_do_is_offered() {
        let list = |able: &[WmCapabilities]| -> Vec<u8> {
            able.iter()
                .flat_map(|able| u32::from(*able).to_ne_bytes())
                .collect()
        };
        let mut said = Compositor::default();
        said.can(&list(&[
            WmCapabilities::Fullscreen,
            WmCapabilities::Maximize,
        ]));
        assert!(said.maximize && !said.minimize && said.buttons);
        said.can(&[]);
        assert!(!said.maximize);
    }
}
