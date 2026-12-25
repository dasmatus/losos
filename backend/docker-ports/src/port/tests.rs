use super::*;

#[test]
fn a_line_comes_back_as_it_went() {
    let line = "tcp/80 tcp/8080 udp/53";
    assert_eq!(Ports::parse(line).unwrap().to_string(), line);
    assert_eq!(Ports::parse(""), Some(Ports::default()));
}

#[test]
fn a_line_with_anything_else_opens_nothing() {
    for line in [
        "tcp/80 -j ACCEPT",
        "tcp/0",
        "tcp/65536",
        "sctp/80",
        "tcp/+",
        "80",
    ] {
        assert_eq!(Ports::parse(line), None, "{line}");
    }
}
