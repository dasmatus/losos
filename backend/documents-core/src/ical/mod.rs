//! iCalendar (RFC 5545) in and out of LosOS Calendar. The objects stay the
//! text a client stored: this reads what the page shows, writes the events
//! the page makes, and expands the ones that repeat, in wall-clock time.
//! Turning a zoned wall clock into a moment is the browser's job, so the
//! query window is widened by [`Bound::ZoneSlack`] and the page trims it.

mod bound;
mod bundle;
mod calendar;
mod civil;
mod component;
mod duration;
mod event;
mod exclude;
mod fields;
mod invitation;
mod line;
mod own_lines;
mod period;
mod person;
mod piece;
mod repeat;
mod rewrite;
mod rule;
mod rule_text;
mod starts;
#[cfg(test)]
mod tests;
mod text;
mod time;
mod time_read;
mod zone;

pub use bound::Bound;
pub use calendar::Calendar;
pub use event::Event;
pub use fields::Fields;
pub use invitation::Invitation;
pub use line::Line;
pub use person::Person;
pub use piece::Piece;
pub use repeat::Repeat;
pub use rule::{Freq, Rule};
pub use time::Time;
pub use zone::Zone;
