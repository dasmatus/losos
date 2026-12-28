//! `WebDAV` beyond the files themselves: the trash bin, earlier versions
//! and uploads in chunks, by what a request asks of them.

mod chunks;
mod served;
mod trash;
mod uploads;
mod versions;

pub use chunks::Chunks;
pub use served::Served;
pub use trash::{Discarded, TrashAsk, TrashList};
pub use uploads::UploadAsk;
pub use versions::{Earlier, VersionAsk};
