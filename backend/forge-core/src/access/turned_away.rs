//! What a caller with bad credentials is told.

use super::{Refusal, Refused};

impl From<Refused> for Refusal {
    fn from(refused: Refused) -> Refusal {
        match refused {
            Refused::BadCredentials => Refusal::sign_in("The token is not one this box made."),
            Refused::BadName(why) => Refusal::forbidden(why),
        }
    }
}

#[cfg(test)]
mod tests;
