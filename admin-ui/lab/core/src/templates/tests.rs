use super::Template;
use crate::model::{Edge, Node};
use alloc::vec::Vec;

#[test]
fn every_template_reads_in_every_language() {
    for t in Template::all() {
        for lang in ["en", "sk", "de"] {
            let doc = t.doc(lang);
            let nodes: Vec<Node> = doc.nodes().iter().filter_map(Node::read).collect();
            assert!(!nodes.is_empty(), "{t:?} {lang}");
            assert_eq!(
                nodes.len(),
                doc.nodes().len(),
                "{t:?} {lang}: a card does not read"
            );
            for e in doc.edges() {
                let e = Edge::read(e).expect("an arrow");
                assert!(nodes.iter().any(|n| *n.id() == *e.from_node()), "{t:?}");
                assert!(nodes.iter().any(|n| *n.id() == *e.to_node()), "{t:?}");
            }
        }
    }
    assert!(Template::parse("nope").is_none());
}
