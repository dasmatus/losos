//! What two boxes say to each other once their link is open, one binary
//! frame each, in hivemind's own byte format.

use alloc::string::String;
use alloc::vec::Vec;

use losos_hivemind::codec::{Reader, Writer};
use losos_hivemind::{Error, ObjectId};

use crate::host_name::HostName;

/// The first byte of a frame.
#[derive(Debug, Clone, Copy)]
#[repr(u8)]
enum Tag {
    Head = 1,
    Want = 2,
    Objects = 3,
    Drop = 4,
    Ask = 5,
    Cert = 6,
    Hear = 7,
    Word = 8,
}

/// One message on a link. `person` is the hex id of a person's hive,
/// never a name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Frame {
    /// "This is my latest head for this person."
    Head { person: String, head: Vec<u8> },
    /// "Send me these objects of this person."
    Want { person: String, ids: Vec<ObjectId> },
    /// Sealed objects, each with its id.
    Objects {
        person: String,
        objects: Vec<(ObjectId, Vec<u8>)>,
    },
    /// "Delete this person's data": the person signed in elsewhere, or
    /// their session here ended and their writes are home.
    Drop { person: String },
    /// "Send me your head of this shared folder." The answer is a `Head`,
    /// empty when the folder is not shared there.
    Ask { person: String },
    /// "Hold my certificate for `name`": a home box's own, for a standby
    /// to answer at that name while it serves for it ([`crate::certs`]).
    Cert {
        name: String,
        chain: Vec<u8>,
        key: Vec<u8>,
    },
    /// "What do you yourself say about this topic?" A topic is a hex id.
    Hear { topic: String },
    /// The answer to a `Hear`, empty when the box says nothing.
    Word { topic: String, body: Vec<u8> },
}

impl Frame {
    #[must_use]
    pub fn encode(&self) -> Vec<u8> {
        let mut w = Writer::default();
        match self {
            Self::Head { person, head } => {
                w.byte(Tag::Head as u8);
                w.bytes(person.as_bytes());
                w.bytes(head);
            }
            Self::Want { person, ids } => {
                w.byte(Tag::Want as u8);
                w.bytes(person.as_bytes());
                w.number(ids.len() as u64);
                for id in ids {
                    w.id(id);
                }
            }
            Self::Objects { person, objects } => {
                w.byte(Tag::Objects as u8);
                w.bytes(person.as_bytes());
                w.number(objects.len() as u64);
                for (id, sealed) in objects {
                    w.id(id);
                    w.bytes(sealed);
                }
            }
            Self::Drop { person } => {
                w.byte(Tag::Drop as u8);
                w.bytes(person.as_bytes());
            }
            Self::Ask { person } => {
                w.byte(Tag::Ask as u8);
                w.bytes(person.as_bytes());
            }
            Self::Cert { name, chain, key } => {
                w.byte(Tag::Cert as u8);
                w.bytes(name.as_bytes());
                w.bytes(chain);
                w.bytes(key);
            }
            Self::Hear { topic } => {
                w.byte(Tag::Hear as u8);
                w.bytes(topic.as_bytes());
            }
            Self::Word { topic, body } => {
                w.byte(Tag::Word as u8);
                w.bytes(topic.as_bytes());
                w.bytes(body);
            }
        }
        w.into_value()
    }

    /// A person id as a peer may send it: 1 to 64 lowercase hex digits,
    /// so it can never name a folder outside that person's own.
    fn person_id(raw: &[u8]) -> Result<String, Error> {
        let fits = (1..=64).contains(&raw.len())
            && raw
                .iter()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(b));
        if !fits {
            return Err(Error::Malformed);
        }
        String::from_utf8(raw.to_vec()).map_err(|_| Error::Malformed)
    }

    /// # Errors
    /// [`Error::Malformed`] when `bytes` is not one whole frame, or names
    /// a person id that is not lowercase hex.
    pub fn decode(bytes: &[u8]) -> Result<Self, Error> {
        let mut r = Reader::new(bytes);
        let tag = r.byte()?;
        if tag == Tag::Cert as u8 {
            let name = HostName::check(r.bytes()?)?;
            let frame = Self::Cert {
                name,
                chain: r.bytes()?.to_vec(),
                key: r.bytes()?.to_vec(),
            };
            r.end()?;
            return Ok(frame);
        }
        let person = Self::person_id(r.bytes()?)?;
        let frame = match tag {
            t if t == Tag::Head as u8 => Self::Head {
                person,
                head: r.bytes()?.to_vec(),
            },
            t if t == Tag::Want as u8 => {
                let ids = (0..r.number()?).map(|_| r.id()).collect::<Result<_, _>>()?;
                Self::Want { person, ids }
            }
            t if t == Tag::Objects as u8 => {
                let n = r.number()?;
                let objects = (0..n)
                    .map(|_| Ok((r.id()?, r.bytes()?.to_vec())))
                    .collect::<Result<_, Error>>()?;
                Self::Objects { person, objects }
            }
            t if t == Tag::Drop as u8 => Self::Drop { person },
            t if t == Tag::Ask as u8 => Self::Ask { person },
            t if t == Tag::Hear as u8 => Self::Hear { topic: person },
            t if t == Tag::Word as u8 => Self::Word {
                topic: person,
                body: r.bytes()?.to_vec(),
            },
            _ => return Err(Error::Malformed),
        };
        r.end()?;
        Ok(frame)
    }
}
