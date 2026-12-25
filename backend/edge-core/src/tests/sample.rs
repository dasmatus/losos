//! Texts more than one test reads.

/// What a kernel file, a daemon or an edge says.
#[derive(Clone, Copy)]
pub(super) enum Sample {
    /// `/proc/net/route` of a box on 192.168.1.0/24.
    Route,
    /// `/proc/net/if_inet6` of the same box.
    Inet6,
    /// The browse of a LAN with one dual-stack edge on one link, as resolved
    /// sends it: the instance over its IPv6 and its IPv4 mDNS scope.
    BrowseReply,
    /// resolved's answer to `ResolveService` for that instance: the SRV
    /// record, the host's link-local IPv6 and its IPv4 address, the TXT
    /// strings.
    ResolveReply,
    GatewayUrl,
    Pin,
    /// `delv`'s output for a signed HTTPS record with an ECH key.
    DelvEch,
}

impl Sample {
    pub(super) fn as_str(self) -> &'static str {
        match self {
            Sample::Route => { "Iface\tDestination\tGateway \tFlags\tRefCnt\tUse\tMetric\tMask\t\tMTU\tWindow\tIRTT\n\
eth0\t00000000\t0101A8C0\t0003\t0\t0\t100\t00000000\t0\t0\t0\n\
eth0\t0001A8C0\t00000000\t0001\t0\t0\t100\t00FFFFFF\t0\t0\t0\n\
lo\t0000007F\t00000000\t0001\t0\t0\t0\t000000FF\t0\t0\t0\n" }
            Sample::Inet6 => { "fe80000000000000505400fffe123456 02 40 20 80     eth0\n\
00000000000000000000000000000001 01 80 10 80       lo\n\
fd00000000000000505400fffe123456 02 40 00 00     eth0\n" }
            Sample::BrowseReply => { r#"{"parameters":{"browserServiceData":[{"updateFlag":"added","family":10,"name":"edge demo","type":"_losos-edge._tcp","domain":"local","ifindex":2},{"updateFlag":"added","family":2,"name":"edge demo","type":"_losos-edge._tcp","domain":"local","ifindex":2}]},"continues":true}"# }
            Sample::ResolveReply => { r#"{"parameters":{"services":[{"priority":0,"weight":0,"port":8443,"hostname":"edge.local","addresses":[{"ifindex":2,"family":10,"address":[254,128,0,0,0,0,0,0,80,84,0,255,254,18,52,86]},{"ifindex":2,"family":2,"address":[192,168,100,1]}]}],"txt":["url=http://edge.local:8443","txtvers=1"],"canonical":{"name":"edge demo","type":"_losos-edge._tcp","domain":"local"},"flags":0}}"# }
            Sample::GatewayUrl => "http://gw.local:8443",
            Sample::Pin => "q83vEjRWeJCrze8SNFZ4kKvN7xI0VniQq83vEjRWeJA=",
            Sample::DelvEch => { "; fully validated\n\
    mattbox.boxes.example.test. 300\tIN\tHTTPS\t1 . alpn=\"h3,h2\" ech=\"AEX+DQBBAQAgACA=\"\n\
    mattbox.boxes.example.test. 300\tIN\tRRSIG\tHTTPS 13 4 300 20261111000000 20261028000000 1234 boxes.example.test. abc=\n" }
        }
    }
}
