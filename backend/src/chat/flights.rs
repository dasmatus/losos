//! The questions to LosOS Login in flight. A page sends many requests at
//! once, each of which nginx checks; the ones that arrive while LosOS Login
//! is being asked about the same cookie wait for that answer instead of
//! asking again. Nothing is kept once it is given, so a sign-out still ends
//! chat at the next request.

use std::collections::HashMap;
use std::sync::{Arc, Condvar, Mutex, PoisonError};
use std::time::Duration;

use losos_chat_core::chat::SignedIn;

use super::{Asked, ChatError, Inner, LoginGate};

/// The questions, by [`Asked::key`].
#[derive(Default)]
pub(super) struct Flights(Mutex<HashMap<String, Arc<Flight>>>);

#[derive(Default)]
struct Flight {
    /// `Err(())` when the first asker's question failed.
    answer: Mutex<Option<Result<SignedIn, ()>>>,
    done: Condvar,
}

impl Flights {
    pub(super) fn ask(&self, gate: &dyn LoginGate, asked: &Asked) -> Result<SignedIn, ChatError> {
        let key = asked.key();
        let (flight, first) = {
            let mut all = Inner::lock(&self.0);
            if let Some(flight) = all.get(&key) {
                (flight.clone(), false)
            } else {
                let flight = Arc::new(Flight::default());
                all.insert(key.clone(), flight.clone());
                (flight, true)
            }
        };
        if first {
            let answer = gate.ask(asked);
            *Inner::lock(&flight.answer) = Some(answer.as_ref().map(Clone::clone).map_err(|_| ()));
            Inner::lock(&self.0).remove(&key);
            flight.done.notify_all();
            return answer;
        }
        let slot = Inner::lock(&flight.answer);
        let (slot, _) = flight
            .done
            .wait_timeout_while(slot, Duration::from_secs(30), |answer| answer.is_none())
            .unwrap_or_else(PoisonError::into_inner);
        match slot.as_ref() {
            Some(Ok(answer)) => Ok(answer.clone()),
            _ => Err(ChatError::NotUp),
        }
    }
}
