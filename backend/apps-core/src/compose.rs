//! An app as a Docker Swarm stack on the box's rootless Docker
//! (`modules/apps/`). [`Project::shape`] takes a Compose file in the LosOS
//! app format (`handbook/docs/in-depth/app-format.md`) and holds it to the
//! box's rules; [`Stack`] turns the result into the file
//! `docker stack deploy` takes, reading the app's files by [`AppFolder`].

mod access_list;
mod app_source;
mod content_hash;
mod env_file;
mod page_ports;
mod place;
mod project;
mod scalar;
mod service_text;
mod shape;
mod shipped_path;
mod socket_scan;
mod stack;

pub use access_list::AccessList;
pub use app_source::AppSource;
pub use env_file::EnvFile;
pub use place::StackPlace;
pub use project::Project;
pub use service_text::ServiceText;
pub use socket_scan::SocketScan;
pub use stack::{AppFolder, Image, Shipped, Stack};

#[cfg(test)]
mod tests;
