use super::{Measure, Unit};
use alloc::format;
use alloc::string::String;

struct Lines;

impl Lines {
    /// What nix 2.34 draws on a terminal while it copies.
    fn nix(done: &str, total: &str) -> String {
        format!(
            "[\x1b[34;1m2\x1b[0m/\x1b[32;1m7\x1b[0m/63 copied (\x1b[32;1m{done}\x1b[0m/{total}), \x1b[32;1m4.5\x1b[0m/53.8 MiB DL] fetching \x1b[1mglibc\x1b[0m\x1b[K"
        )
    }

    fn mib(done: u64, total: u64) -> Measure {
        Measure {
            unit: Unit::Bytes,
            done: done << 20,
            total: total << 20,
        }
    }
}

#[test]
fn nix_copies_are_read_in_bytes() {
    assert_eq!(
        Measure::parse(&Lines::nix("45.0", "418.0 MiB")),
        Some(Lines::mib(45, 418))
    );
    assert_eq!(
        Measure::parse(&Lines::nix("512.0 MiB", "3.0 GiB")),
        Some(Lines::mib(512, 3072))
    );
    let start = Measure::parse(&Lines::nix("0.0 KiB", "164.0 MiB"));
    assert_eq!(start, Some(Lines::mib(0, 164)));
    let end = "[\x1b[34;1m1\x1b[0m/\x1b[32;1m62\x1b[0m/63 copied (\x1b[32;1m418.0\x1b[0m MiB)]";
    assert_eq!(Measure::parse(end), Some(Lines::mib(418, 418)));
}

#[test]
fn a_clone_is_read_in_objects() {
    let line = "Receiving objects:  45% (120/266), 1.20 MiB | 2.00 MiB/s";
    let measure = Measure {
        unit: Unit::Objects,
        done: 120,
        total: 266,
    };
    assert_eq!(Measure::parse(line), Some(measure));
    let redrawn = format!("Receiving objects:   1% (3/266)\r{line}\rReceiving objects:  46% (12");
    assert_eq!(Measure::last_in(&redrawn), Some(measure));
}

#[test]
fn other_output_is_no_measure() {
    for line in [
        "",
        "[1/2 built] building x",
        "Resolving deltas:  45% (1/2)",
        "copied (1/2)",
        "[1 copied (x/y MiB)]",
        "[1 copied (1.0/2.0 parsecs)]",
        "[1 copied (0.0 KiB)]",
    ] {
        assert_eq!(Measure::parse(line), None, "{line}");
    }
}
