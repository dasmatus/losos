use super::*;
use std::io::Write as _;

/// What was held after `sent`, and what is left once the plugin is gone.
struct Told(Option<String>, bool);

impl Told {
    fn by(sent: &str) -> Self {
        let leases = Leases::default();
        let (mut plugin, gate) = UnixStream::pair().unwrap();
        std::thread::scope(|scope| {
            let following = scope.spawn(|| leases.follow("mesh", gate));
            plugin.write_all(sent.as_bytes()).unwrap();
            let mut held = None;
            for _ in 0..100 {
                held = leases.asked().get("mesh").map(ToString::to_string);
                if held.is_some() || following.is_finished() {
                    break;
                }
                std::thread::sleep(Duration::from_millis(10));
            }
            drop(plugin);
            let _ = following.join().unwrap();
            Self(held, leases.asked().is_empty())
        })
    }
}

#[test]
fn ports_go_back_when_the_plugin_goes() {
    let Told(held, returned) = Told::by("tcp/8080\n");
    assert_eq!(held.as_deref(), Some("tcp/8080"));
    assert!(returned);
}

#[test]
fn a_wide_range_of_ports_is_held_whole() {
    let range: Vec<String> = (10_000..20_000).map(|port| format!("udp/{port}")).collect();
    let range = range.join(" ");
    let Told(held, _) = Told::by(&format!("{range}\n"));
    assert_eq!(held, Some(range));
}

#[test]
fn a_plugin_that_talks_nonsense_holds_nothing() {
    for sent in ["tcp/80 -j ACCEPT\n".to_owned(), "tcp/80 ".repeat(2000)] {
        let Told(held, returned) = Told::by(&sent);
        assert_eq!(held, None);
        assert!(returned);
    }
}
