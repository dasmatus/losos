use alloc::format;
use alloc::string::String;
use alloc::vec;

use losos_hivemind::hybrid::SignPublic;

use super::EdgeDocument;
use crate::fingerprint::Fingerprint;
use crate::peer::Peer;

#[test]
fn candidates_are_paired_boxes_only() {
    let peer = |name: &str, key: u8| {
        Peer::build()
            .name(name.into())
            .public(vec![key])
            .url(String::new())
            .done()
    };
    let peers = [peer("c.local", 3), peer("b.local", 2)];
    let (beta, gamma) = (Fingerprint::of(&[2]), Fingerprint::of(&[3]));
    let text = format!("{gamma}\n {beta} \n{}\n{gamma}\n\n", Fingerprint::of(&[9]));
    let named = EdgeDocument::candidates(&text, &peers);
    assert_eq!(named, ["b.local", "c.local"]);
    let own = SignPublic::new(vec![], vec![]);
    let key = Fingerprint::of(&[0; 16]);
    assert_eq!(
        EdgeDocument::text(&own, true, &peers),
        format!("{{\"key\":\"{key}\",\"standby\":true,\"peers\":[\"{gamma}\",\"{beta}\"]}}\n")
    );
}
