//! What the screen says while the network is awaited.

use super::Console;

impl Console {
    pub fn set_network_wait(&mut self, secs: Option<u64>) {
        self.network_wait = secs;
        if let Some((splash, progress)) = self.screen.as_mut() {
            progress.set_network_wait(secs);
            splash.show_progress(progress);
        }
        self.sync_watch();
    }
}
