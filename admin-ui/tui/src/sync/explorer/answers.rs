//! What Windows asks while the folder is synced: the content of a file that
//! was left on the box, and whether one may be left there.

use std::io::Read;
use std::path::PathBuf;

use cloud_filter::error::{CResult, CloudErrorKind};
use cloud_filter::filter::{info, ticket, Request, SyncFilter};
use cloud_filter::utility::WriteAt;

use crate::sync::base::Base;
use crate::sync::local::Local;
use crate::sync::remote::Remote;
use crate::sync::tree::Here;

/// The answers for one folder.
#[derive(losos_fields::Fields)]
#[fields(get(local, state), new)]
pub(super) struct Answers {
    local: Local,
    remote: Remote,
    /// Where the folder's record is.
    state: PathBuf,
}

impl Answers {
    /// The path a file had when it was last the same on the box.
    fn path(request: &Request) -> CResult<String> {
        String::from_utf8(request.file_blob().to_vec()).map_err(|_| CloudErrorKind::MetadataCorrupt)
    }

    /// Fill `piece` as far as the answer goes.
    fn fill(body: &mut dyn Read, piece: &mut [u8]) -> CResult<usize> {
        let mut full = 0;
        while full < piece.len() {
            match body.read(&mut piece[full..]) {
                Ok(0) => break,
                Ok(read) => full += read,
                Err(_) => return Err(CloudErrorKind::NetworkUnavailable),
            }
        }
        Ok(full)
    }
}

impl SyncFilter for Answers {
    /// The whole file, and only in the version the folder's record names: a
    /// newer one on the box comes with the next pass.
    fn fetch_data(
        &self,
        request: Request,
        ticket: ticket::FetchData,
        _info: info::FetchData,
    ) -> CResult<()> {
        let path = Answers::path(&request)?;
        let base = Base::load(&self.state);
        let agreed = base.agreed().get(&path).ok_or(CloudErrorKind::NotInSync)?;
        let answer = self.remote.open(&path);
        let mut answer = answer.map_err(|_| CloudErrorKind::NetworkUnavailable)?;
        let same = answer
            .etag()
            .as_ref()
            .is_none_or(|etag| etag == agreed.etag());
        if answer.status() != 200 || !same {
            return Err(CloudErrorKind::NotInSync);
        }
        let total = request.file_size();
        let mut piece = vec![0; 1 << 20];
        let mut sent = 0;
        while sent < total {
            let read = Answers::fill(&mut **answer.body_mut(), &mut piece)?;
            let length = u64::try_from(read).map_err(|_| CloudErrorKind::Unsuccessful)?;
            if read == 0 || (read < piece.len() && sent + length != total) {
                return Err(CloudErrorKind::NetworkUnavailable);
            }
            ticket
                .write_at(&piece[..read], sent)
                .map_err(|_| CloudErrorKind::RequestAborted)?;
            sent += length;
            // Without it Windows gives up on a large file after a minute.
            let _ = ticket.report_progress(total, sent);
        }
        Ok(())
    }

    /// Only a file that is on the box as it is here may leave this computer.
    fn dehydrate(
        &self,
        request: Request,
        ticket: ticket::Dehydrate,
        _info: info::Dehydrate,
    ) -> CResult<()> {
        let path = Answers::path(&request)?;
        let base = Base::load(&self.state);
        let agreed = base.agreed().get(&path).ok_or(CloudErrorKind::NotInSync)?;
        match self.local.look(&path) {
            Ok(Some(Here::File(stamp))) if stamp == *agreed.stamp() => {
                ticket.pass().map_err(|_| CloudErrorKind::Unsuccessful)
            }
            _ => Err(CloudErrorKind::NotInSync),
        }
    }

    /// The next pass tells the box.
    fn delete(
        &self,
        _request: Request,
        ticket: ticket::Delete,
        _info: info::Delete,
    ) -> CResult<()> {
        ticket.pass().map_err(|_| CloudErrorKind::Unsuccessful)
    }

    /// The next pass tells the box.
    fn rename(
        &self,
        _request: Request,
        ticket: ticket::Rename,
        _info: info::Rename,
    ) -> CResult<()> {
        ticket.pass().map_err(|_| CloudErrorKind::Unsuccessful)
    }
}
