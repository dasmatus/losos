//! `join`'s flags as [`JoinOpts`].

use miette::Result;

use super::{arg, parse_bool, parse_hhmm, parse_tz, req, JoinOpts};

impl JoinOpts {
    /// The flags after `join`.
    pub(super) fn parse(rest: &[String]) -> Result<Self> {
        Ok(Self {
            registrar_url: req(rest, "--registrar-url")?.to_string(),
            appliance_id: req(rest, "--appliance-id")?.to_string(),
            node_name: req(rest, "--node-name")?.to_string(),
            token_file: req(rest, "--token-file")?.to_string(),
            out_token_file: req(rest, "--out-token-file")?.to_string(),
            share_compute: parse_bool(
                "--share-compute",
                arg(rest, "--share-compute").unwrap_or("false"),
            )?,
            host_vms: parse_bool("--host-vms", arg(rest, "--host-vms").unwrap_or("false"))?,
            host_storage: parse_bool(
                "--host-storage",
                arg(rest, "--host-storage").unwrap_or("false"),
            )?,
            node_id: arg(rest, "--node-id").map(str::to_string),
            window_start: parse_hhmm(arg(rest, "--window-start").unwrap_or("23:00"))?.to_string(),
            window_end: parse_hhmm(arg(rest, "--window-end").unwrap_or("07:00"))?.to_string(),
            window_tz: parse_tz(arg(rest, "--window-tz").unwrap_or("UTC"))?.to_string(),
            expect_server_addr: arg(rest, "--expect-server-addr").map(str::to_string),
        })
    }
}
