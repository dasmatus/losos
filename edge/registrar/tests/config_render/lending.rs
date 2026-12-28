//! A box that lends a model.

use super::{tenant, tunnel};
use losos_registrar::desired_config;

#[test]
fn a_lending_box_gets_a_second_tunnel_service_on_its_llm_port() {
    let mut lender = tenant("box-a", "a.example.org", 20001, "tok-a");
    lender.set_llm_port(Some(23001));
    let other = tenant("box-b", "b.example.org", 20002, "tok-b");
    // Tenants whose ids end the way older service names did: a direct one,
    // and a box called `llm` relayed by a spoke called `box-a`.
    let lookalike = tenant("box-a-llm", "c.example.org", 20003, "tok-c");
    let relayed = tenant("box-a.llm", "llm.box-a.example.org", 20004, "tok-d");
    let files = desired_config(&[lender, other, lookalike, relayed]);
    let file = tunnel(&files);
    let llm = &file.services()["box-a:llm"];
    assert_eq!(*llm.token(), "tok-a");
    assert_eq!(llm.bind().to_string(), "127.0.0.1:23001");
    assert!(!file.services().contains_key("box-b:llm"));
    assert_eq!(file.services()["box-a-llm"].bind().port(), 20003);
    assert_eq!(*file.services()["box-a.llm"].token(), "tok-d");
    assert_eq!(file.services().len(), 5);
    // The model port never becomes a web route.
    let yaml = files.traefik().document().unwrap();
    assert!(!yaml.contains("23001"), "{yaml}");
    assert!(!yaml.contains("box-a:llm"), "{yaml}");
}
