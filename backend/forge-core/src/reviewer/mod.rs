//! LosOS Reviewer's rules: how a pull request is cut up for the box's code
//! model, what the box finds by itself, what the model is asked, which of
//! its findings are kept, and the review that comes out of it.

mod checks;
pub mod model;
pub mod patch;
pub mod queue;
pub mod review;
