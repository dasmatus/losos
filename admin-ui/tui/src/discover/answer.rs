//! What a response says of one service: DNS-SD's PTR, SRV, TXT and the
//! addresses beside them.

use std::collections::BTreeMap;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

use super::Reader;

/// The record types read here.
#[derive(Debug, Clone, Copy)]
#[repr(u16)]
pub(super) enum Kind {
    Address = 1,
    Pointer = 12,
    Text = 16,
    Address6 = 28,
    Service = 33,
}

impl Kind {
    fn of(number: u16) -> Option<Self> {
        [
            Self::Address,
            Self::Pointer,
            Self::Text,
            Self::Address6,
            Self::Service,
        ]
        .into_iter()
        .find(|kind| *kind as u16 == number)
    }
}

/// One instance of the service asked for.
#[derive(Debug, Default, losos_fields::Fields)]
#[fields(get(addresses), take(name))]
pub(super) struct Answer {
    /// The instance's label.
    name: String,
    target: Option<String>,
    texts: Vec<String>,
    addresses: Vec<IpAddr>,
}

impl Answer {
    /// One question: `service`'s PTR, class IN with the unicast-response bit.
    pub(super) fn query(service: &str) -> Vec<u8> {
        let mut out = vec![0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0];
        for label in service.split('.') {
            out.push(u8::try_from(label.len()).unwrap_or(u8::MAX));
            out.extend_from_slice(label.as_bytes());
        }
        out.push(0);
        out.extend_from_slice(&(Kind::Pointer as u16).to_be_bytes());
        out.extend_from_slice(&0x8001u16.to_be_bytes());
        out
    }

    /// The instances of `service` in a response; none for a query, anything
    /// malformed or records of another service.
    pub(super) fn read(packet: &[u8], service: &str) -> Vec<Self> {
        Self::records(packet, service).unwrap_or_default()
    }

    /// The host the instance runs on.
    pub(super) fn host(&self) -> String {
        self.target
            .clone()
            .unwrap_or_else(|| format!("{}.local", self.name))
    }

    /// The TXT record's `key=` value.
    pub(super) fn text(&self, key: &str) -> Option<&str> {
        self.texts
            .iter()
            .filter_map(|text| text.split_once('='))
            .find(|(name, _)| *name == key)
            .map(|(_, value)| value)
    }

    fn records(packet: &[u8], service: &str) -> Option<Vec<Self>> {
        let mut reader = Reader::new(packet, 0);
        let _id = reader.u16()?;
        let flags = reader.u16()?;
        if flags & 0x8000 == 0 {
            return None;
        }
        let questions = reader.u16()?;
        let records =
            u32::from(reader.u16()?) + u32::from(reader.u16()?) + u32::from(reader.u16()?);
        for _ in 0..questions {
            reader.name()?;
            reader.bytes(4)?;
        }
        let suffix = format!(".{service}");
        let mut answers: BTreeMap<String, Self> = BTreeMap::new();
        let mut addresses: Vec<(String, IpAddr)> = Vec::new();
        for _ in 0..records {
            let owner = reader.name()?;
            let kind = Kind::of(reader.u16()?);
            let _class = reader.u16()?;
            reader.bytes(4)?;
            let len = usize::from(reader.u16()?);
            let start = reader.position();
            let data = reader.bytes(len)?;
            let label = owner
                .strip_suffix(&suffix)
                .filter(|label| !label.is_empty() && !label.contains('.'));
            match (kind, label) {
                (Some(Kind::Pointer), _) if owner == service => {
                    let (instance, _) = Reader::name_at(packet, start)?;
                    if let Some(label) = instance.strip_suffix(&suffix).filter(|l| !l.is_empty()) {
                        answers.entry(label.to_string()).or_default();
                    }
                }
                (Some(Kind::Service), Some(label)) if len > 6 => {
                    let (target, _) = Reader::name_at(packet, start + 6)?;
                    answers.entry(label.to_string()).or_default().target = Some(target);
                }
                (Some(Kind::Text), Some(label)) => {
                    let texts = Self::texts(data);
                    answers.entry(label.to_string()).or_default().texts = texts;
                }
                (Some(kind), _) => {
                    addresses.extend(Self::address(kind, data).map(|ip| (owner, ip)));
                }
                _ => {}
            }
        }
        let whole = answers.into_iter().map(|(name, answer)| {
            let mut answer = Self { name, ..answer };
            let host = answer.host();
            let own = addresses.iter().filter(|(owner, _)| *owner == host);
            answer.addresses = own.map(|(_, ip)| *ip).collect();
            answer
        });
        Some(whole.collect())
    }

    /// The strings of a TXT record.
    fn texts(data: &[u8]) -> Vec<String> {
        let mut reader = Reader::new(data, 0);
        std::iter::from_fn(|| {
            let len = reader.u8()?;
            let text = reader.bytes(usize::from(len))?;
            Some(String::from_utf8_lossy(text).into_owned())
        })
        .collect()
    }

    fn address(kind: Kind, data: &[u8]) -> Option<IpAddr> {
        match kind {
            Kind::Address => <[u8; 4]>::try_from(data)
                .ok()
                .map(|octets| IpAddr::V4(Ipv4Addr::from(octets))),
            Kind::Address6 => <[u8; 16]>::try_from(data)
                .ok()
                .map(|octets| IpAddr::V6(Ipv6Addr::from(octets))),
            _ => None,
        }
    }
}
