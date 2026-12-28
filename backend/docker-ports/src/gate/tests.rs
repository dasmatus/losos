use super::*;

#[test]
fn a_docker_opens_only_ports_it_holds_itself() {
    let accounts = ["mesh", "shared"].map(str::to_owned);
    let passwd = "root:x:0:0::/root:/bin/sh\ndocker-mesh:x:990:980::/var/empty:/bin/nologin\n\
                  docker-shared:x:991:981::/var/empty:/bin/nologin\ndocker-other:x:992:982::/:/\n";
    let owners = Gate::owners(passwd, &accounts);
    assert_eq!(owners.values().copied().collect::<Vec<_>>(), [990, 991]);

    // mesh asks for its own port, the web server's, another Docker's and
    // one nobody listens on.
    let asked = [
        (
            "mesh".to_owned(),
            Ports::parse("tcp/8080 tcp/443 tcp/9000 tcp/9999").unwrap(),
        ),
        ("shared".to_owned(), Ports::parse("udp/53").unwrap()),
    ];
    let sockets = Sockets::of(&[
        ("tcp/8080", 990),
        ("tcp/443", 0),
        ("tcp/9000", 991),
        ("udp/53", 991),
    ]);
    let open = Gate::allowed(&asked.into(), &owners, &sockets);
    assert_eq!(open.to_string(), "tcp/8080 udp/53");
}
