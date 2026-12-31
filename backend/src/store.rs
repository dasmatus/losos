//! The app store: external catalogues, installs and shares. The rules and
//! the documents (`admin-ui/app/src/store/types.ts`) are `losos-store-core`'s,
//! which does no I/O. What is here reads the catalogues and runs the
//! commands, each under the daemon's state lock.

use crate::losos::Losos;

mod catalogue;
mod closed;
mod connection;
mod on_box;
mod pages;
mod service_editor;
mod shelves;
pub mod templates;
mod wire;
pub use catalogue::Catalogue;
pub use closed::Closed;
pub use connection::GateFile;
pub use losos_store_core::*;
pub use on_box::OnBox;
pub use pages::Pages;
pub use service_editor::ServiceEditor;
pub use shelves::Shelves;
pub use wire::Curl;

/// The core's lists, with the connection gate as the pages draw it.
pub type StoreList = losos_store_core::StoreList<losos_gate::View>;
pub type ServiceList = losos_store_core::ServiceList<losos_gate::View>;

fn find_item<L: Losos + ?Sized>(losos: &mut L, id: &str) -> Result<StoreItem, Invalid> {
    if let Some(item) = losos.store_kept(id) {
        return Ok(item);
    }
    let named = Named::of(id)?;
    let listed = match named {
        Named::Mcp => Catalogue::mcps(losos, Look::Wait).into_items(),
        Named::Skill => Catalogue::skills(losos, "", Look::Wait).into_items(),
        // Checked in with the box, below.
        Named::Service | Named::Template | Named::Config => Vec::new(),
    };
    listed
        .into_iter()
        .find(|item| *item.id() == id)
        .map_or_else(|| named.checked_in(id, &OnBox::taken()), Ok)
}

/// `POST /api/store/install`: each accepted call appends one record and
/// writes the per-item file beside the aggregate. A Docker service changes
/// the whole box, so it needs `admin`.
/// # Errors
/// When the item is refused or the record cannot be written.
pub fn cmd_install<L: Losos + ?Sized>(
    losos: &mut L,
    request: &InstallRequest,
    admin: bool,
) -> anyhow::Result<StoreInstalled> {
    cmd_install_for(losos, request, admin, None)
}

/// [`cmd_install`], recording whose LosOS Cloud the item went into.
pub(crate) fn cmd_install_for<L: Losos + ?Sized>(
    losos: &mut L,
    request: &InstallRequest,
    admin: bool,
    cloud_user: Option<&str>,
) -> anyhow::Result<StoreInstalled> {
    request.allow(admin)?;
    let item = find_item(losos, request.item_id())?;
    request.fits(&item)?;
    // An MCP is an agent add-on: community code, run only while the box
    // reaches an accountable edge. Services and skills stay open.
    if item.kind() == StoreKind::Mcp {
        let gate = losos.connection_gate();
        if !gate.open() {
            return Err(Closed::Gate(gate).into());
        }
    }
    let run_as = OnBox::accounts(losos)?
        .decide(item.kind(), request.run_as())
        .map_err(Closed::declined)?;
    let launch = Launch::needed(&item)?;
    let mut state = losos.load_store()?;
    let id = loop {
        if let Some(id) = state.free_id(&losos.store_token()?) {
            break id;
        }
    };
    let mut record = NewInstall::build()
        .id(id)
        .item(item)
        .request(request)
        .launch(launch)
        .run_as(run_as)
        .cloud_user(cloud_user)
        .installed_at(OnBox::iso_time(losos.now()))
        .done()
        .record();
    Pages::open(losos, state.installed(), &mut record)?;
    state.installed_mut().push(record.clone());
    losos.save_store(&state)?;
    losos.save_installed(&record)?;
    Ok(record)
}

/// `DELETE /api/store/installed/{id}`. Removing a service is the same
/// whole-box change as installing one, so it needs an administrator.
/// # Errors
/// When the caller is not an administrator or the record cannot be removed.
pub fn cmd_remove<L: Losos + ?Sized>(
    losos: &mut L,
    id: &str,
    admin: bool,
) -> anyhow::Result<StoreRemoval> {
    cmd_remove_as(losos, id, admin, crate::setup::DEFAULT_ADMIN_USER)
}

/// [`cmd_remove`] for the person whose LosOS Cloud is `viewer`: another
/// person's template is not theirs to see or remove.
pub(crate) fn cmd_remove_as<L: Losos + ?Sized>(
    losos: &mut L,
    id: &str,
    admin: bool,
    viewer: &str,
) -> anyhow::Result<StoreRemoval> {
    let id = Text::id(id)?;
    let mut state = losos.load_store()?;
    let at = state.installed_at(&id, viewer)?;
    state.remove(at, admin)?;
    losos.save_store(&state)?;
    losos.remove_installed(&id)?;
    losos.drop_source(crate::compose::SourceOf::Service(&id))?;
    Ok(StoreRemoval::new(id, true))
}

/// `GET /api/store/installed` for the person whose LosOS Cloud is
/// `viewer`: the box's items and that person's own templates.
pub(crate) fn installed<L: Losos + ?Sized>(
    losos: &mut L,
    viewer: &str,
) -> anyhow::Result<StoreInstalledList> {
    Ok(losos.load_store()?.shown_to(viewer))
}

/// `POST /api/store/share`. Recorded on the box, so an administrator's.
/// # Errors
/// When the caller is not an administrator or the share cannot be written.
pub fn cmd_share<L: Losos + ?Sized>(
    losos: &mut L,
    request: &ShareRequest,
    admin: bool,
) -> anyhow::Result<StoreShare> {
    AdminAct::Share.allow(admin)?;
    let share = NewShare::build()
        .item(find_item(losos, request.item_id())?)
        .token(losos.store_token()?)
        .request(request)
        .created_at(OnBox::iso_time(losos.now()))
        .done()
        .record();
    let mut state = losos.load_store()?;
    state.keep_share(share.clone());
    losos.save_store(&state)?;
    Ok(share)
}

/// `GET /api/store/shares`.
/// # Errors
/// When the shares cannot be read.
pub fn shares<L: Losos + ?Sized>(losos: &mut L) -> anyhow::Result<StoreShareList> {
    Ok(losos.load_store()?.share_list())
}

/// `GET /api/store/share/{token}`. The token is the whole check; it is 192
/// bits from the system random source and never a name someone can guess.
/// # Errors
/// When the shares cannot be read.
pub fn get_share<L: Losos + ?Sized>(losos: &mut L, token: &str) -> anyhow::Result<StoreShare> {
    let token = Text::id(token)?;
    let now = losos.now();
    let share = losos.load_store()?.take_share(&token)?;
    Ok(share.unexpired(|when| OnBox::is_over(when, now))?)
}

/// `DELETE /api/store/share/{token}`. Revoking a share is the same
/// box-wide change as making one.
/// # Errors
/// When the caller is not an administrator or the share cannot be removed.
pub fn remove_share<L: Losos + ?Sized>(
    losos: &mut L,
    token: &str,
    admin: bool,
) -> anyhow::Result<StoreRemoval> {
    AdminAct::Revoke.allow(admin)?;
    let token = Text::id(token)?;
    let mut state = losos.load_store()?;
    state.take_share(&token)?;
    losos.save_store(&state)?;
    Ok(StoreRemoval::new(token, true))
}
