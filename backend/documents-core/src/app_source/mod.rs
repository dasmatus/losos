//! What the box knows of an app's source before and after a compiler reads
//! it: the names the app frame has (`admin-ui/app/src/app-frame/`), the
//! sentences for the mistakes a small model makes, and the script the frame
//! runs. The compiler itself is lososd's.

mod browser;
mod checked;
mod names;
mod problem;
#[cfg(test)]
mod tests;
mod text;

pub use checked::Checked;
pub use names::Names;
pub use problem::Problem;
pub use text::SourceText;
