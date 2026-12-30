//! The pages lososd's `basic` plugin draws for a browser that runs no
//! JavaScript, in the admin UI's own markup and its built stylesheet, so
//! the two look alike: an HTML builder ([`html`]), the catalogue's text
//! ([`i18n`]), the icons ([`icons`]), the components ([`ui`], [`fold`]) and the
//! frame around a page ([`shell`]), with the sidebar a person sees
//! ([`nav`], and the Store's pages in it, [`store_view`]), Settings › Logs
//! ([`logs`]), which lososd's log reader draws too, and LosOS Forum and the
//! blogs ([`forum`]), which the losos-forum service draws for every browser.
#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;

mod document;
pub mod fold;
pub mod forum;
pub mod html;
pub mod i18n;
pub mod icons;
pub mod language_picker;
pub mod logs;
pub mod nav;
pub mod person_menu;
pub mod pin_links;
pub mod setup_icons;
pub mod shell;
pub mod sidebar;
pub mod store_view;
pub mod table;
pub mod ui;
