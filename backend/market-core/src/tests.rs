//! The operations' tests, one file per subject.

use std::prelude::v1::*;
use std::{format, vec};

use serde_json::{json, Value};

use crate::Size;
use crate::{Amount, ChatAsk, Compute, Config, HardwareOrder, Op, Outcome, Payment, Refused};

mod answers;
mod chat;
mod compute;
mod domains;
mod hardware;
mod meters;
mod relay;
mod taps;
mod trades;

fn meter() -> &'static str {
    "mtr_0a1b2c3d4e5f60718293a4b5"
}

fn wallet() -> &'static str {
    "0x00000000000000000000000000000000000000b1"
}

fn ask(meter: &str, messages: &[(&str, &str)]) -> ChatAsk {
    ChatAsk::build()
        .meter(meter.to_string())
        .messages(
            messages
                .iter()
                .map(|(r, c)| ((*r).to_string(), (*c).to_string()))
                .collect(),
        )
        .max_tokens(None)
        .temperature(None)
        .top_p(None)
        .stop(Vec::new())
        .done()
}
