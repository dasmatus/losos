//! `losos-office` — native LosOS Office over a plain folder.
//!
//! Serves the folder UI's `/office/api/*` routes (list/open/extensions)
//! for `losos.office.folder`. Legacy Collabora/WOPI integration has been
//! removed; legacy formats are handled as native import targets.

use actix_web::{App, HttpServer};
use anyhow::Context;
use clap::Parser;
use losos_ctl::office::actix::{folder_routes, session_routes, Sessions};
use losos_ctl::office::archive::{self, Kind};
use losos_ctl::office::extension;
use losos_ctl::office::store::DirStore;
use std::os::unix::fs::PermissionsExt;
use std::path::{Component, Path, PathBuf};
use std::sync::Arc;

#[derive(Parser)]
#[command(version, about = "Native LosOS Office over a folder")]
struct Cli {
    /// The folder whose documents are served.
    #[arg(long, required_unless_present_any = ["pack", "unpack"])]
    root: Option<PathBuf>,
    /// The Unix socket nginx relays the Office page's calls to.
    #[arg(long, required_unless_present_any = ["pack", "unpack"])]
    socket: Option<PathBuf>,
    /// Pack a plain .paper/.slides/.tmplt (and its sibling pictures) into a
    /// `.paperx`/`.slidesx`/`.tmpltx` next to it; does not start the server.
    #[arg(long, conflicts_with = "unpack")]
    pack: Option<PathBuf>,
    /// Unpack a `.paperx`/`.slidesx`/`.tmpltx` into a plain file plus sibling
    /// pictures next to it; does not start the server.
    #[arg(long, conflicts_with = "pack")]
    unpack: Option<PathBuf>,
}

fn main() -> anyhow::Result<()> {
    losos_trace::Stderr::init("info");
    let cli = Cli::parse();

    if let Some(file) = cli.pack {
        return pack_file(&file);
    }
    if let Some(file) = cli.unpack {
        return unpack_file(&file);
    }

    let root = cli.root.clone().context("--root is required")?;
    let socket = cli.socket.clone().context("--socket is required")?;
    let folder = Arc::new(DirStore::new(&root));
    let sessions = Arc::new(Sessions::new(folder.clone()));

    let _ = std::fs::remove_file(&socket);
    actix_web::rt::System::new().block_on(async move {
        let socket = socket.clone();
        let server = HttpServer::new(move || {
            App::new()
                .configure(session_routes("/office/api", sessions.clone()))
                .configure(folder_routes("/office/api", folder.clone()))
        })
        .workers(1)
        .bind_uds(&socket)?;
        std::fs::set_permissions(&socket, std::fs::Permissions::from_mode(0o660))?;
        tracing::info!(root = %root.display(), "native office host up");
        server.run().await?;
        Ok(())
    })
}

/// A picture `relative` name read with plain `std::fs`, refusing `..`,
/// absolute paths and backslashes; missing/unreadable yields `None`.
fn read_picture_fs(folder: &Path, relative: &str) -> Option<Vec<u8>> {
    if relative.is_empty() || relative.contains('\\') {
        return None;
    }
    let wanted = Path::new(relative);
    if wanted.is_absolute() {
        return None;
    }
    for component in wanted.components() {
        match component {
            Component::Normal(_) | Component::CurDir => {}
            Component::ParentDir | Component::RootDir | Component::Prefix(_) => return None,
        }
    }
    std::fs::read(folder.join(wanted)).ok()
}

/// `--pack FILE`: a plain document into a packed sibling.
fn pack_file(file: &Path) -> anyhow::Result<()> {
    let ext = extension(file.to_string_lossy().as_ref()).unwrap_or_default();
    let kind = Kind::from_plain_ext(&ext)
        .with_context(|| format!("{}: not a .paper/.slides/.tmplt file", file.display()))?;
    let document = std::fs::read_to_string(file)
        .with_context(|| format!("{}: could not read", file.display()))?;
    let stem = file
        .file_stem()
        .and_then(|s| s.to_str())
        .context("could not work out the file stem")?;
    let folder = file.parent().unwrap_or_else(|| Path::new(""));
    let out = file.with_file_name(format!("{stem}.{}", kind.packed_ext()));
    anyhow::ensure!(!out.exists(), "{}: already exists", out.display());
    let mut read_picture = |relative: &str| read_picture_fs(folder, relative);
    let packed = archive::pack_plain(kind, stem, &document, &mut read_picture)
        .with_context(|| format!("{}: could not pack", file.display()))?;
    std::fs::write(&out, &packed).with_context(|| format!("{}: could not write", out.display()))?;
    println!("{}", out.display());
    Ok(())
}

/// `--unpack FILE`: a packed document into a plain sibling plus pictures.
fn unpack_file(file: &Path) -> anyhow::Result<()> {
    let name = file.to_string_lossy();
    anyhow::ensure!(
        archive::is_packed(name.as_ref()),
        "{}: not a .paperx/.slidesx/.tmpltx file",
        file.display()
    );
    let bytes =
        std::fs::read(file).with_context(|| format!("{}: could not read", file.display()))?;
    let package =
        archive::unpack(&bytes).with_context(|| format!("{}: could not unpack", file.display()))?;
    let stem = file
        .file_stem()
        .and_then(|s| s.to_str())
        .context("could not work out the file stem")?;
    let folder = file.parent().unwrap_or_else(|| Path::new(""));
    let out_doc = folder.join(format!("{stem}.{}", package.kind.plain_ext()));
    // Plan every target; refuse to overwrite anything, including duplicates.
    let mut targets: Vec<(PathBuf, Vec<u8>)> =
        vec![(out_doc.clone(), package.document.into_bytes())];
    for (pic_name, data) in package.media {
        targets.push((folder.join(&pic_name), data));
    }
    let mut seen: Vec<PathBuf> = Vec::new();
    for (path, _) in &targets {
        anyhow::ensure!(!path.exists(), "{}: already exists", path.display());
        anyhow::ensure!(!seen.contains(path), "duplicate output {}", path.display());
        anyhow::ensure!(
            path.as_path() != file,
            "{}: would overwrite the input",
            path.display()
        );
        seen.push(path.clone());
    }
    for (path, data) in &targets {
        std::fs::write(path, data)
            .with_context(|| format!("{}: could not write", path.display()))?;
    }
    println!("{}", out_doc.display());
    Ok(())
}
