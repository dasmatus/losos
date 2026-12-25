//! What the kernel's own lines say went wrong.

use super::bracketed_name;
use alloc::borrow::ToOwned;
use losos_report::problem::{Kind, Problem};

/// What the kernel's own lines say went wrong.
pub(super) struct Kernel;

impl Kernel {
    /// The kernel's words for a process it killed or that crashed outside a
    /// unit's notice: the OOM killer, a segfault, a general protection fault.
    pub(super) fn kernel_event(message: &str) -> Option<Problem> {
        if let Some(rest) = message.split("Out of memory: Killed process ").nth(1) {
            // "Out of memory: Killed process 1234 (name) total-vm:…"
            let name = rest.split('(').nth(1)?.split(')').next()?.trim();
            return Some(
                Problem::build()
                    .kind(Kind::OutOfMemory)
                    .unit(None)
                    .process(Some(name.to_owned()))
                    .signal(None)
                    .result(None)
                    .done(),
            );
        }
        let signal =
            if message.contains(": segfault at ") || message.contains("general protection fault") {
                "SEGV"
            } else if message.contains("trap invalid opcode") {
                "ILL"
            } else if message.contains("trap divide error") {
                "FPE"
            } else {
                return None;
            };
        // "traps: name[123] general protection fault ip:…" or
        // "name[123]: segfault at 0 ip …"
        let text = message.strip_prefix("traps: ").unwrap_or(message);
        Some(
            Problem::build()
                .kind(Kind::Crashed)
                .unit(None)
                .process(Some(bracketed_name(text)?))
                .signal(Some(signal.to_owned()))
                .result(None)
                .done(),
        )
    }
}
