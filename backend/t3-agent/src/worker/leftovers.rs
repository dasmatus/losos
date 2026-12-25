//! Ending everything an agent started.

use losos_t3_core::Wait;
use rustix::process::{kill_process, kill_process_group, waitpid, Pid, Signal, WaitOptions};
use tokio::time::{sleep, Instant};

use crate::processes::Processes;

/// The processes that are left when an agent or its connection is gone.
pub(crate) struct Leftovers {
    agent: Pid,
}

impl Leftovers {
    pub(crate) fn of(agent: Pid) -> Self {
        Self { agent }
    }

    /// Ask them to end, and after a while make them. This process takes over
    /// whoever loses its parent, so none is out of reach, but one that runs
    /// as another user may stay.
    pub(crate) async fn end(&self) {
        let _ = kill_process_group(self.agent, Signal::TERM);
        let mut asked = Vec::new();
        let start = Instant::now();
        loop {
            let left = self.left();
            let waited = start.elapsed();
            if left.is_empty() || waited > Wait::Ending.long() * 2 {
                return;
            }
            let by_force = waited > Wait::Ending.long();
            if by_force {
                let _ = kill_process_group(self.agent, Signal::KILL);
            }
            for process in left {
                if by_force {
                    let _ = kill_process(process, Signal::KILL);
                } else if !asked.contains(&process) {
                    let _ = kill_process(process, Signal::TERM);
                    asked.push(process);
                }
            }
            sleep(Wait::Rest.long() / 5).await;
        }
    }

    /// The children that still run. Those that ended are forgotten, but for
    /// the agent itself, whose end somebody else waits for.
    fn left(&self) -> Vec<Pid> {
        Processes::children(std::process::id())
            .into_iter()
            .filter_map(|process| Pid::from_raw(i32::try_from(process).ok()?))
            .filter(|process| {
                *process == self.agent
                    || !matches!(waitpid(Some(*process), WaitOptions::NOHANG), Ok(Some(_)))
            })
            .collect()
    }
}
