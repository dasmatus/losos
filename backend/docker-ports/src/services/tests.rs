use super::*;

#[test]
fn a_port_docker_forgets_for_a_moment_stays() {
    let (old, new) = (
        Port::parse("tcp/80").unwrap(),
        Port::parse("tcp/81").unwrap(),
    );
    let both = Sockets::of(&[("tcp/80", 0), ("tcp/81", 0)]);
    let mut services = Services::default();
    services.saw(vec![old]);
    assert_eq!(services.now(&both), [old]);
    services.saw(vec![new]);
    assert_eq!(services.now(&both), [old, new]);
    assert_eq!(services.now(&Sockets::of(&[("tcp/81", 0)])), [new]);
}

#[test]
fn a_port_docker_forgets_for_good_goes() {
    let port = Port::parse("tcp/80").unwrap();
    let held = Sockets::of(&[("tcp/80", 0)]);
    let mut services = Services::default();
    services.saw(vec![port]);
    assert_eq!(
        (0..30).filter(|_| !services.now(&held).is_empty()).count(),
        14
    );
}
