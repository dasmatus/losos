//! An event on its way to a service that listens on a Unix socket.

use alloc::format;
use alloc::string::String;

/// `POST /events`, of whose answer only the status line is read.
pub struct Delivery;

impl Delivery {
    #[must_use]
    pub fn request(body: &str) -> String {
        format!(
            "POST /events HTTP/1.1\r\nHost: localhost\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        )
    }

    /// Whether the first bytes of the answer (`HTTP/1.1 204`) say it was
    /// taken.
    ///
    /// # Errors
    /// The status it was answered with.
    pub fn taken(head: &[u8; 12]) -> Result<(), String> {
        let status = String::from_utf8_lossy(&head[9..12]);
        if status.starts_with('2') {
            Ok(())
        } else {
            Err(format!("answered {status}"))
        }
    }
}

#[cfg(test)]
mod tests;
