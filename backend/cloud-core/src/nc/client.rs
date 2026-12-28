//! What an app calls itself, and the address it reached the box on.

use alloc::borrow::ToOwned;
use alloc::format;
use alloc::string::String;

/// The app at the other end.
pub struct Client;

impl Client {
    /// A name for the Devices list from what the app calls itself:
    /// "Mozilla/5.0 (Linux) mirall/3.16.0" is the desktop client on Linux,
    /// an Android user agent the Android app.
    #[must_use]
    pub fn device_name(agent: &str) -> String {
        let lower = agent.to_ascii_lowercase();
        let says = |words: &[&str]| words.iter().any(|word| lower.contains(word));
        if says(&["android"]) {
            return "Android sync client".to_owned();
        }
        if says(&["iphone", "ipad"]) {
            return "iOS sync client".to_owned();
        }
        if says(&["mirall", "desktop", "cmd"]) {
            let system = if says(&["windows"]) {
                "Windows"
            } else if says(&["macintosh", "mac os", "macos"]) {
                "macOS"
            } else if says(&["linux"]) {
                "Linux"
            } else {
                return "Desktop sync client".to_owned();
            };
            return format!("Desktop sync client on {system}");
        }
        let trimmed: String = agent
            .chars()
            .filter(|letter| !letter.is_control())
            .take(80)
            .collect();
        if trimmed.trim().is_empty() {
            "A device".to_owned()
        } else {
            trimmed
        }
    }

    /// The origin the client reached the box on, for the addresses Login
    /// Flow v2 hands back. nginx passes the scheme it saw (behind the edge,
    /// the browser's) in `X-Forwarded-Proto`.
    #[must_use]
    pub fn origin(forwarded_proto: Option<&str>, host: Option<&str>) -> String {
        let scheme = forwarded_proto
            .filter(|scheme| matches!(*scheme, "http" | "https"))
            .unwrap_or("https");
        let plain = |letter: char| {
            letter.is_ascii_alphanumeric() || matches!(letter, '.' | '-' | ':' | '[' | ']')
        };
        let host = host
            .filter(|host| host.chars().all(plain))
            .unwrap_or("localhost");
        format!("{scheme}://{host}")
    }
}

#[cfg(test)]
mod tests;
