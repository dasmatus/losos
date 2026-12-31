use std::format;
use std::string::{String, ToString};

use losos_states::State;

use super::{Handed, Image, Lease, Mac, Offer, Offers, Pcs, Script, Seen};

struct Bench {
    pcs: Pcs,
    offers: Offers,
    mac: Mac,
}

impl Bench {
    fn image() -> Image {
        Image::build()
            .address("192.168.1.20".parse().unwrap())
            .id("abc-losos-netboot".to_string())
            .cmdline("init=/nix/store/x/init loglevel=4".to_string())
            .done()
    }

    fn offer(image: Option<Image>) -> Offer {
        let lease = Lease::build()
            .overrides("{ ... }: { }".to_string())
            .seal("seal".to_string())
            .key("ed25519:k".to_string())
            .done();
        Offer::build().image(image).lease(lease).done()
    }

    /// An open edge with one image ready and one PC that asked.
    fn new() -> Self {
        let mut offers = Offers::default();
        offers
            .take("mattbox", Self::offer(Some(Self::image())), 100)
            .unwrap();
        let mac = Mac::read("52-54-00-12-34-AB").unwrap();
        let mut pcs = Pcs::default();
        pcs.set_open(true);
        assert!(pcs.ask(&mac, Seen::read("Dell OptiPlex"), 100));
        Self { pcs, offers, mac }
    }

    fn hand_over(&mut self, used: bool) -> Handed {
        self.pcs.hand_over(&self.mac, used, "mattbox")
    }

    fn says(&self, now: u64) -> String {
        let from = self.pcs.source(&self.mac, &self.offers, now);
        let lease = "http://192.168.1.2:8443/netboot/lease/t";
        self.pcs
            .answer(&self.mac, &self.offers, (from, lease), now)
            .to_string()
    }
}

#[test]
fn a_pc_loads_the_boxs_image_and_names_its_lease() {
    let bench = Bench::new();
    let said = bench.says(100);
    assert!(said.starts_with("#!ipxe\n"), "{said}");
    assert!(said.contains(
        "kernel http://192.168.1.20/netboot/abc-losos-netboot/bzImage init=/nix/store/x/init loglevel=4 losos.lease=http://192.168.1.2:8443/netboot/lease/t"
    ), "{said}");
    assert!(
        said.contains("initrd http://192.168.1.20/netboot/abc-losos-netboot/initrd"),
        "{said}"
    );
    // An image too old to trust to be there: the PC waits for the next offer.
    assert!(!bench.says(100_000).contains("kernel"));
}

#[test]
fn empty_disks_need_nobody_and_install_once() {
    let mut bench = Bench::new();
    assert_eq!(bench.hand_over(false), Handed::Settings);
    assert_eq!(bench.hand_over(false), Handed::Refused);
    assert_eq!(bench.says(100), Script::Disk.to_string());
    let row = &bench.pcs.rows()[0];
    assert_eq!(row["state"], State::Done.as_str());
    assert_eq!(row["from"], "mattbox");
}

#[test]
fn disks_that_hold_something_wait_for_an_admin() {
    let mut bench = Bench::new();
    assert_eq!(bench.hand_over(true), Handed::Wait);
    assert_eq!(bench.pcs.rows()[0]["used"], true);
    // Its next start is its own system's, without a detour.
    assert_eq!(bench.says(100), Script::Disk.to_string());
    bench
        .pcs
        .accept(&bench.mac, "mattbox", &bench.offers, 100)
        .unwrap();
    assert!(bench.says(100).contains("kernel"));
    assert_eq!(bench.hand_over(true), Handed::Settings);
}

#[test]
fn a_switch_turned_off_hands_nothing_over() {
    let mut bench = Bench::new();
    bench.pcs.set_open(false);
    assert_eq!(bench.hand_over(false), Handed::Refused);
}

#[test]
fn a_declined_pc_and_a_closed_edge_start_the_disk() {
    let mut bench = Bench::new();
    let disk = Script::Disk.to_string();
    bench.pcs.decline(&bench.mac).unwrap();
    assert_eq!(bench.says(100), disk);
    assert_eq!(bench.hand_over(false), Handed::Refused);
    bench
        .pcs
        .accept(&bench.mac, "mattbox", &bench.offers, 100)
        .unwrap();
    bench.pcs.set_open(false);
    assert_eq!(bench.says(100), disk);
}

#[test]
fn a_pc_waits_for_a_box_that_is_still_preparing() {
    let mut bench = Bench::new();
    bench
        .offers
        .take("mattbox", Bench::offer(None), 100)
        .unwrap();
    bench
        .pcs
        .accept(&bench.mac, "mattbox", &bench.offers, 100)
        .unwrap();
    assert!(bench.says(100).contains("preparing"));
    assert_eq!(
        bench.offers.rows(100)[0]["state"],
        State::Preparing.as_str()
    );
    assert!(bench
        .pcs
        .accept(&bench.mac, "other", &bench.offers, 100)
        .is_err());
}

#[test]
fn an_image_that_could_change_the_script_is_refused() {
    let image = |address: &str, id: &str, cmdline: &str| {
        Image::build()
            .address(address.parse().unwrap())
            .id(id.to_string())
            .cmdline(cmdline.to_string())
            .done()
    };
    let good = "init=/nix/store/x/init";
    assert!(Bench::image().is_plain());
    assert!(!image("8.8.8.8", "a", good).is_plain());
    assert!(!image("10.0.0.1", "../a", good).is_plain());
    for bad in ["\nboot", " || shell", " ${x}", ";"] {
        assert!(
            !image("10.0.0.1", "a", &format!("{good}{bad}")).is_plain(),
            "{bad}"
        );
    }
    let mut offers = Offers::default();
    assert!(offers
        .take("m", Bench::offer(Some(image("8.8.8.8", "a", good))), 1)
        .is_err());
}

#[test]
fn a_flood_of_pcs_never_drops_an_accepted_one() {
    let mut bench = Bench::new();
    bench
        .pcs
        .accept(&bench.mac, "mattbox", &bench.offers, 100)
        .unwrap();
    for index in 0..500_u64 {
        let mac = Mac::read(&format!(
            "02:00:00:00:{:02x}:{:02x}",
            index / 256,
            index % 256
        ))
        .unwrap();
        bench.pcs.ask(&mac, Seen::read("x"), 200 + index);
    }
    let rows = bench.pcs.rows();
    assert_eq!(rows.len(), 200);
    assert!(rows.iter().any(|row| row["mac"] == "52:54:00:12:34:ab"));
}

#[test]
fn the_file_keeps_the_switch_and_the_pcs() {
    let bench = Bench::new();
    let text = serde_json::to_string(&bench.pcs).unwrap();
    assert_eq!(serde_json::from_str::<Pcs>(&text).unwrap(), bench.pcs);
    assert!(!serde_json::from_str::<Pcs>("{}").unwrap().open());
}
