mod boxes;
mod carry;
mod door;
mod edge;
mod env;
mod refusal;
mod status;

use std::path::PathBuf;

use super::T3Opts;
use crate::config::TenantView;

/// A live box as the reconciler sees it.
fn tenant(id: &str, token: &str) -> TenantView {
    TenantView::build()
        .id(id.to_string())
        .hostname(format!("{id}.edge.test"))
        .tunnel_port(7000)
        .token(token.to_string())
        .llm_port(None)
        .tls(None)
        .serve_port(None)
        .rented(Vec::new())
        .done()
}

fn opts(socket: PathBuf, boxes: &[&str], first_port: u16) -> T3Opts {
    let boxes: Vec<String> = boxes.iter().map(|id| (*id).to_string()).collect();
    let last = first_port + u16::try_from(boxes.len()).expect("a few boxes") - 1;
    T3Opts::new(socket, boxes, (first_port, last), None).expect("options")
}
