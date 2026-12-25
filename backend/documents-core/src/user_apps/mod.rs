//! The rules of the owner's own apps: how large one may be, what its data
//! holds and what one write does to it. An app keeps named collections of
//! objects (`useCollection` in the frame) and named values (`useStored`),
//! and the limits keep one app from filling `/persist`.

mod data;
mod draft;
mod invalid;
mod limit;
mod name;
mod op;
#[cfg(test)]
mod tests;

pub use data::AppData;
pub use draft::Draft;
pub use invalid::Invalid;
pub use limit::Limit;
pub use name::Name;
pub use op::DataOp;
