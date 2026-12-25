//! One request to LosOS Cloud and its bytes.

use alloc::{format, string::String, vec::Vec};
use core::fmt::Debug;

use super::bodies::Body;
use super::head::{Client, Head};
use super::DavPath;

/// A write into a person's files that knows its own bytes; the store's
/// templates have the only one (`losos_store_core::templates::DavWrite`).
pub trait CloudWrite: Debug {
    /// The whole request, body and all.
    fn request(&self) -> String;
    /// A short line for a log of calls.
    fn describe(&self) -> String;
}

/// One request to LosOS Cloud, as the person it names.
#[derive(Debug)]
pub enum CloudRequest<'a> {
    /// A new app password for `user`'s computer named `device`.
    MintKey { user: &'a str, device: &'a str },
    /// One folder, one level deep.
    List { user: &'a str, path: &'a str },
    /// Files and folders anywhere whose name holds `query`.
    Search { user: &'a str, query: &'a str },
    /// Sign `user` in once, so LosOS Cloud makes their account if it has
    /// none yet.
    Arrive {
        user: &'a str,
        display_name: &'a str,
    },
    /// `user`'s address books, one level under their `CardDAV` home.
    AddressBooks { user: &'a str },
    /// Every card in the address book at `href`, with its vCard, for the
    /// keys LosOS Mail looks for.
    Cards { user: &'a str, href: &'a str },
    /// `user`'s contacts that match `query`, for a people picker: `want` is
    /// `any`, `email`, `matrix` or `mesh`.
    ContactMatches {
        user: &'a str,
        query: &'a str,
        want: &'a str,
    },
    /// A folder or a new file written into a person's files.
    Write(&'a dyn CloudWrite),
}

impl CloudRequest<'_> {
    /// The bytes to send.
    #[must_use]
    pub fn bytes(&self) -> Vec<u8> {
        self.text().into_bytes()
    }

    fn text(&self) -> String {
        let client = Client::AdminPage.name();
        match self {
            // LosOS Cloud names the app password after the client.
            CloudRequest::MintKey { user, device } => {
                Head::open("GET /ocs/v2.php/core/getapppassword", user)
                    .with("OCS-APIRequest", "true")
                    .with("Accept", "application/json")
                    .close(&Head::clean(device))
            }
            CloudRequest::List { user, path } => {
                let line = format!("PROPFIND {}", DavPath::file(user, path));
                Self::one_level(&line, user, Body::Folder)
            }
            CloudRequest::Search { user, query } => Head::open("SEARCH /remote.php/dav/", user)
                .send("text/xml", &Body::search(user, query)),
            CloudRequest::Arrive { user, display_name } => {
                Head::open("GET /ocs/v2.php/cloud/user", user)
                    .with("X-Losos-Cloud-Name", &Head::clean(display_name))
                    .with("OCS-APIRequest", "true")
                    .close(client)
            }
            CloudRequest::AddressBooks { user } => {
                let line = format!("PROPFIND {}", DavPath::books(user));
                Self::one_level(&line, user, Body::Books)
            }
            CloudRequest::Cards { user, href } => {
                let line = format!("REPORT {}", Head::clean(href));
                Self::one_level(&line, user, Body::Cards)
            }
            CloudRequest::ContactMatches { user, query, want } => {
                let pairs = form_urlencoded::Serializer::new(String::new())
                    .append_pair("q", query)
                    .append_pair("want", want)
                    .finish();
                Head::open(&format!("GET /cloud/api/contacts/suggest?{pairs}"), user)
                    .with("Accept", "application/json")
                    .close(client)
            }
            CloudRequest::Write(write) => write.request(),
        }
    }

    fn one_level(line: &str, user: &str, body: Body) -> String {
        Head::open(line, user)
            .with("Depth", "1")
            .send("application/xml", body.text())
    }
}
