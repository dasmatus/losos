//! What two boxes say to each other once their link is open, one binary
//! frame each, in hivemind's own byte format.

use losos_hivemind::codec::{Reader, Writer};
use losos_hivemind::{Error, ObjectId};

/// The first byte of a frame.
#[derive(Debug, Clone, Copy)]
#[repr(u8)]
enum Tag {
    Head = 1,
    Want = 2,
    Objects = 3,
    Drop = 4,
    Ask = 5,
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
        }
        w.0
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
        let mut r = Reader(bytes);
        let tag = r.byte()?;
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
            _ => return Err(Error::Malformed),
        };
        r.end()?;
        Ok(frame)
    }
}

#[cfg(test)]
mod tests {
    use super::Frame;
    use losos_hivemind::ObjectId;

    #[test]
    fn every_frame_round_trips() {
        let person = "ab12".to_string();
        for frame in [
            Frame::Head {
                person: person.clone(),
                head: vec![1, 2, 3],
            },
            Frame::Want {
                person: person.clone(),
                ids: vec![ObjectId([4; 32])],
            },
            Frame::Objects {
                person: person.clone(),
                objects: vec![(ObjectId([5; 32]), vec![6; 40])],
            },
            Frame::Drop {
                person: person.clone(),
            },
            Frame::Ask { person },
        ] {
            assert_eq!(Frame::decode(&frame.encode()), Ok(frame));
        }
    }

    #[test]
    fn a_short_frame_is_refused() {
        let mut bytes = Frame::Drop {
            person: "ab".into(),
        }
        .encode();
        bytes.pop();
        assert!(Frame::decode(&bytes).is_err());
    }

    #[test]
    fn a_person_id_that_names_another_folder_is_refused() {
        for person in ["", "..", "../x", "AB12", "ab/12", &"a".repeat(65)] {
            let bytes = Frame::Drop {
                person: person.into(),
            }
            .encode();
            assert!(Frame::decode(&bytes).is_err(), "{person:?}");
        }
    }
}
