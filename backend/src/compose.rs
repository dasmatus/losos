//! Running an app as a Docker Swarm stack on the box's rootless Docker
//! (`modules/apps/`). The rules, from the Compose file to the stack, are
//! `losos_apps_core::compose`. Here is what touches the disk: the folder an
//! app came in ([`SourceFolder`]), the stack and the app's data folders
//! ([`OnDisk`]), and the access lists on the way to them ([`AccessGrant`]).

mod access_grant;
mod compose_text;
mod mounted_files;
mod on_disk;
mod service_data;
mod source_folder;
mod sources;
mod tree;

pub use access_grant::AccessGrant;
pub use compose_text::ComposeText;
pub use losos_apps_core::compose::{
    AccessList, AppFolder, AppSource, EnvFile, Image, Project, ServiceText, Shipped, SocketScan,
    Stack, StackPlace,
};
pub use on_disk::OnDisk;
pub use source_folder::SourceFolder;
pub use sources::{ComposeSources, Edition, SourceOf};
pub use tree::Tree;
