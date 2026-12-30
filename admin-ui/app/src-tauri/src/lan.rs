//! How the gate finds a box: over mDNS by the app itself, as the check
//! before it does. A computer's resolver may know no `.local` name, and the
//! window would then stay empty for a box the app had just reached.

use std::io;
use std::net::SocketAddr;

use losos::local_name::resolver::LocalResolver;
use losos_pin_gate::Names;

/// The `losos` client's lookup. A new one each time: it remembers names
/// nobody answered for, and a box may be switched on later.
pub(crate) struct Lan;

impl Names for Lan {
    fn addresses(&self, host: &str, port: u16) -> io::Result<Vec<SocketAddr>> {
        LocalResolver::lan().lookup(&format!("{host}:{port}"))
    }
}
