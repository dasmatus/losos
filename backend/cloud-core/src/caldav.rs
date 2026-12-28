//! `CalDAV` and `CardDAV` without the data behind them: where a request
//! points, the properties of what is there, and what a report asks for.

mod condition;
mod fields;
mod limit;
mod member;
mod patch;
mod person;
mod place;
mod properties;
mod report;
mod rights;
mod shelf;
mod window;

#[cfg(test)]
mod tests;

pub use condition::Condition;
pub use fields::Fields;
pub use limit::BodyLimit;
pub use member::Member;
pub use patch::Patch;
pub use person::Person;
pub use place::{Kind, Place};
pub use properties::Properties;
pub use report::{Report, Since};
pub use rights::Rights;
pub use shelf::Shelf;
pub use window::Window;
