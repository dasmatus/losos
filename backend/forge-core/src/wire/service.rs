//! The two services of git's smart protocol.

use super::{PktLine, Protocol};
use crate::records::Permission;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Service {
    /// A clone or a fetch.
    UploadPack,
    /// A push.
    ReceivePack,
}

impl Service {
    #[must_use]
    pub fn parse(name: &str) -> Option<Service> {
        match name {
            "git-upload-pack" => Some(Service::UploadPack),
            "git-receive-pack" => Some(Service::ReceivePack),
            _ => None,
        }
    }

    /// The git subcommand.
    #[must_use]
    pub fn command(self) -> &'static str {
        match self {
            Service::UploadPack => "upload-pack",
            Service::ReceivePack => "receive-pack",
        }
    }

    /// What a caller must be allowed in the repository.
    #[must_use]
    pub fn needs(self) -> Permission {
        match self {
            Service::UploadPack => Permission::Read,
            Service::ReceivePack => Permission::Write,
        }
    }

    /// The content type a request must have.
    #[must_use]
    pub fn request_type(self) -> String {
        format!("application/x-git-{}-request", self.command())
    }

    /// The content type of the answer.
    #[must_use]
    pub fn result_type(self) -> String {
        format!("application/x-git-{}-result", self.command())
    }

    /// The content type of the refs (`info/refs`).
    #[must_use]
    pub fn advertisement_type(self) -> String {
        format!("application/x-git-{}-advertisement", self.command())
    }

    /// What goes before the refs git lists: the service's name, which
    /// version 2 of the protocol leaves out.
    #[must_use]
    pub fn announced(self, protocol: Option<&str>) -> Vec<u8> {
        if Protocol::wants_v2(protocol) {
            return Vec::new();
        }
        let mut head = PktLine::of(&format!("# service=git-{}\n", self.command()));
        head.extend(PktLine::flush());
        head
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn services_are_the_two_smart_ones() {
        assert_eq!(Service::parse("git-upload-pack"), Some(Service::UploadPack));
        assert_eq!(
            Service::parse("git-receive-pack"),
            Some(Service::ReceivePack)
        );
        assert_eq!(Service::parse("git-upload-archive"), None);
        assert_eq!(Service::parse("upload-pack"), None);
        assert_eq!(Service::UploadPack.needs(), Permission::Read);
        assert_eq!(Service::ReceivePack.needs(), Permission::Write);
    }

    #[test]
    fn content_types_and_the_first_line_name_the_service() {
        let push = Service::ReceivePack;
        assert_eq!(
            push.request_type(),
            "application/x-git-receive-pack-request"
        );
        assert_eq!(push.result_type(), "application/x-git-receive-pack-result");
        assert_eq!(
            push.advertisement_type(),
            "application/x-git-receive-pack-advertisement"
        );
        assert_eq!(
            Service::UploadPack.announced(None),
            b"001e# service=git-upload-pack\n0000"
        );
        let modern = Service::UploadPack.announced(Some("version=2"));
        assert_eq!(modern.len(), 0);
    }
}
