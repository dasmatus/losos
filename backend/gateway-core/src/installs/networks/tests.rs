use core::net::Ipv4Addr;

use super::Networks;

#[test]
fn a_discover_goes_to_every_private_network_on_a_card() {
    let table =
        "Iface\tDestination\tGateway\tFlags\tRefCnt\tUse\tMetric\tMask\tMTU\tWindow\tIRTT\n\
        eth0\t00000000\t0202000A\t0003\t0\t0\t1002\t00000000\t0\t0\t0\n\
        eth0\t0002000A\t00000000\t0001\t0\t0\t1002\t00FFFFFF\t0\t0\t0\n\
        eth1\t004DA8C0\t00000000\t0001\t0\t0\t0\t00FFFFFF\t0\t0\t0\n\
        eth1\t0000FEA9\t00000000\t0001\t0\t0\t0\t0000FFFF\t0\t0\t0\n\
        eth1\t0050A8C0\t014DA8C0\t0003\t0\t0\t0\t00FFFFFF\t0\t0\t0\n\
        docker0\t000011AC\t00000000\t0001\t0\t0\t0\t0000FFFF\t0\t0\t0\n";
    let found = Networks::read(table, |card| card.starts_with("eth")).broadcasts();
    let wanted = [
        Ipv4Addr::new(10, 0, 2, 255),
        Ipv4Addr::new(192, 168, 77, 255),
    ];
    assert_eq!(found, wanted);
    let none = Networks::read("", |_| true).broadcasts();
    assert_eq!(none, [Ipv4Addr::BROADCAST]);
}
