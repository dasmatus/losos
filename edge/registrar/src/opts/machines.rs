//! The `--vm-*` flags: virtual machines on the mesh (`crate::vms`), turned
//! on by `--vm-enable` on an edge that runs the market.

use std::ops::RangeInclusive;

use miette::{miette, Result};

use super::{arg, parse_range, req};
use crate::vms::{fetch_base_ok, Catalogue, Shape, VmOpts, MAX_DISK_GIB, MAX_MEMORY_MIB};

impl VmOpts {
    /// The machine settings, or `None` without `--vm-enable`. The catalogue
    /// is loaded here so a bad file stops the unit at start rather than at
    /// the first order.
    pub(super) fn parse(args: &[String]) -> Result<Option<Self>> {
        if !args.iter().any(|word| word == "--vm-enable") {
            return Ok(None);
        }
        let catalogue = arg(args, "--vm-catalogue").map(str::to_string);
        Catalogue::load(catalogue.as_deref()).map_err(|e| miette!("bad --vm-catalogue: {e}"))?;
        let fetch_base = req(args, "--vm-fetch-base")?.trim_end_matches('/');
        if !fetch_base_ok(fetch_base) {
            return Err(miette!(
                "--vm-fetch-base must be this registrar's public https:// origin"
            ));
        }
        let domain = arg(args, "--vm-domain").map(str::to_string);
        if let Some(name) = &domain {
            if !crate::relay::dns_name(name) || !name.contains('.') {
                return Err(miette!("bad --vm-domain {name:?}; expected a domain name"));
            }
        }
        let upload_dir = arg(args, "--vm-upload-dir");
        let upload_gib = Self::number(args, "--vm-upload-max-gib", 32, 1..=MAX_DISK_GIB)?;
        Ok(Some(Self {
            catalogue,
            shape: Self::shape(args)?,
            edge_ports: parse_range(arg(args, "--vm-port-range").unwrap_or("24000-24999"))?,
            emulate: args.iter().any(|word| word == "--vm-emulate"),
            upload_dir: upload_dir
                .unwrap_or("/var/lib/losos-registrar/vm-images")
                .to_string(),
            max_upload_bytes: upload_gib << 30,
            fetch_base: fetch_base.to_string(),
            domain,
        }))
    }

    /// Refuse a range of the edge's ports that shares one with the machines':
    /// both are listened on at its loopback.
    pub(super) fn apart_from(&self, flag: &str, other: Option<(u16, u16)>) -> Result<()> {
        let (low, high) = self.edge_ports;
        match other {
            Some((from, to)) if from <= high && low <= to => Err(miette!(
                "{flag} {from}-{to} overlaps the machines' ports {low}-{high} (--vm-port-range)"
            )),
            _ => Ok(()),
        }
    }

    fn shape(args: &[String]) -> Result<Shape> {
        let usual = Shape::default();
        let memory = 512..=MAX_MEMORY_MIB;
        Ok(Shape {
            cpu: u32::try_from(Self::number(args, "--vm-cpu", usual.cpu.into(), 1..=16)?)
                .map_err(|_| miette!("bad --vm-cpu"))?,
            memory_mib: Self::number(args, "--vm-memory-mib", usual.memory_mib, memory)?,
            disk_gib: Self::number(args, "--vm-disk-gib", usual.disk_gib, 1..=MAX_DISK_GIB)?,
        })
    }

    fn number(args: &[String], flag: &str, usual: u64, range: RangeInclusive<u64>) -> Result<u64> {
        let Some(raw) = arg(args, flag) else {
            return Ok(usual);
        };
        let given = raw.parse::<u64>().ok();
        given.filter(|n| range.contains(n)).ok_or_else(|| {
            let (low, high) = (range.start(), range.end());
            miette!("bad {flag} {raw:?}; expected {low}..={high}")
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::vms::VmOpts;

    #[test]
    fn machine_ports_share_none_with_the_edges_other_ranges() {
        let words = "--vm-enable --vm-fetch-base https://register.example.test";
        let args: Vec<String> = words.split(' ').map(str::to_string).collect();
        let vms = VmOpts::parse(&args).expect("good flags").expect("on");
        for apart in [None, Some((23000, 23999)), Some((25000, 25100))] {
            assert!(vms.apart_from("--port-range", apart).is_ok(), "{apart:?}");
        }
        for shared in [(23000, 24000), (24999, 25100), (24100, 24200), (1, 65535)] {
            let why = vms.apart_from("--port-range", Some(shared));
            assert!(why.is_err(), "{shared:?}");
        }
    }
}
