//! The rules of opening LosOS Cloud's share with a LosOS Login name and
//! password: reading the request, telling an app password apart, and
//! remembering what checked out. The people file, the password check and the
//! clock are the caller's.

mod basic;
mod remembered;
#[cfg(test)]
mod tests;

pub use basic::Basic;
pub use remembered::Remembered;
