use super::Console;

#[test]
fn the_worker_takes_agents_once_it_listens() {
    for line in [
        "listening on 0.0.0.0:80\n",
        "booting\n[   42.123456] losos-t3code[812]: listening on 0.0.0.0:80\r\nlogin:\n",
        "Dec 24 20:00:00 t3code losos-t3code[812]: listening on 0.0.0.0:80\r\n",
        "\x1b[1mlistening on \x1b[32m0.0.0.0:80\x1b[0m\r\n",
    ] {
        assert!(Console(line.as_bytes()).takes_agents(), "{line:?}");
    }
}

#[test]
fn other_words_are_not_the_workers() {
    for line in [
        "booting\n",
        "sshd: Server listening on port 22\n",
        "listening\n",
        "",
    ] {
        assert!(!Console(line.as_bytes()).takes_agents(), "{line:?}");
    }
}
