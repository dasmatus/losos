use super::*;

#[test]
fn the_chain_is_replaced_whole() {
    let ports = Ports::parse("udp/53 tcp/8080").unwrap();
    assert_eq!(
        Firewall::rules(&ports),
        "*filter\n:losos-docker-ports - [0:0]\n\
         -A losos-docker-ports -p tcp --dport 8080 -j ACCEPT\n\
         -A losos-docker-ports -p udp --dport 53 -j ACCEPT\n\
         COMMIT\n"
    );
}
