//! The boxes an edge gateway lists, as they come on the control socket. A
//! gateway names a box, its port and its key and nothing else, so it cannot
//! send this box to an address outside its own network.

use alloc::format;
use alloc::string::{String, ToString as _};
use alloc::vec::Vec;

use crate::hex::Hex;
use crate::host_name::HostName;
use crate::peer::Peer;
use crate::public::PublicBytes;

/// The words of a gateway's list.
pub struct Listed;

/// The most boxes one gateway lists.
#[derive(Debug, Clone, Copy)]
#[repr(usize)]
enum Most {
    Boxes = 64,
}

impl Listed {
    /// The gateway's id: hex, as long as it may be in the index.
    ///
    /// # Errors
    /// It is anything else.
    pub fn gateway(word: &str) -> Result<String, &'static str> {
        let hex = word.bytes().all(|byte| byte.is_ascii_hexdigit());
        let good = hex && (16..=64).contains(&word.len());
        good.then(|| word.to_string()).ok_or("gateway")
    }

    /// The boxes, each a name, a port and a key in hex.
    ///
    /// # Errors
    /// There are too many, or one of them is not such a box.
    pub fn parse(words: &[&str]) -> Result<Vec<Peer>, &'static str> {
        let (boxes, rest) = words.as_chunks::<3>();
        if !rest.is_empty() || boxes.len() > Most::Boxes as usize {
            return Err("boxes");
        }
        boxes.iter().map(Self::one).collect()
    }

    fn one([name, port, key]: &[&str; 3]) -> Result<Peer, &'static str> {
        let name = HostName::check(name.as_bytes()).map_err(|_| "box name")?;
        if name
            .strip_suffix(".local")
            .is_none_or(|label| label.contains('.'))
        {
            return Err("box name");
        }
        let port = port.parse::<u16>().ok().filter(|port| *port != 0);
        let url = format!("ws://{name}:{}", port.ok_or("port")?);
        let public = Hex::decode(key).ok_or("key")?;
        PublicBytes::decode(&public).map_err(|_| "key")?;
        Ok(Peer::build().name(name).public(public).url(url).done())
    }
}

#[cfg(test)]
mod tests;
