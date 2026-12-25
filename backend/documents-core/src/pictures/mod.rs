//! The rules of the pictures that reach someone in LosOS Chat and LosOS
//! Mail: which arrive blurred, whom the person trusts, whether the warnings
//! are on, and what marks a person as an adult or a child.

mod age;
mod blur;
mod change;
mod document;
mod limit;
mod refused;
mod sender;
mod settings;
#[cfg(test)]
mod tests;

pub use age::{Age, By, Mark};
pub use blur::Blur;
pub use change::Change;
pub use document::{Document, Order, Outcome};
pub use limit::Limit;
pub use refused::Refused;
pub use sender::Sender;
pub use settings::Settings;
