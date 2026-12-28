use super::*;

#[test]
fn selling_needs_the_matching_mesh_contribution() {
    use crate::window::ComputeWindow;
    let w = |share| {
        ComputeWindow::build()
            .share_compute(share)
            .window_start("23:00".to_string())
            .window_end("07:00".to_string())
            .tz("UTC".to_string())
            .host_vms(share)
            .host_storage(!share)
            .node_id(None)
            .done()
    };
    let sharing = Sharing::from_windows(&BTreeMap::from([
        ("on".to_string(), w(true)),
        ("off".to_string(), w(false)),
    ]));
    assert!(!sharing.allows("on", Kind::Storage) && sharing.allows("on", Kind::Compute));
    assert!(sharing.allows("off", Kind::Storage) && !sharing.allows("off", Kind::Compute));
    // Holding storage and hosting machines are said by the box, and only
    // while its shared storage is on.
    assert!(sharing.allows("on", Kind::Vm) && !sharing.allows("off", Kind::Vm));

    // The operator's opt-in narrows it: a revoked seller sells nothing.
    let sharing = sharing.only_sellers(|seller| seller == "off");
    assert!(!sharing.allows("on", Kind::Storage) && !sharing.allows("on", Kind::Compute));
    assert!(!sharing.allows("on", Kind::Vm));
    assert!(sharing.allows("off", Kind::Storage));
}

fn vm_order(id: &str, qty: u64, buyer: &str, expires_at: Option<u64>) -> Order {
    let mut o = paid(id, Kind::Vm, qty, buyer, expires_at);
    o.fee = fee_for(o.amount, VM_FEE_BPS);
    o.vm = Some(
        VmOrder::default()
            .with_image("debian-13".to_string())
            .with_name("web".to_string()),
    );
    o
}

fn vm_opts() -> crate::vms::VmOpts {
    crate::vms::VmOpts::build()
        .catalogue(None)
        .shape(crate::vms::Shape::default())
        .edge_ports((24000, 24999))
        .emulate(false)
        .upload_dir("/nonexistent".to_string())
        .max_upload_bytes(1 << 30)
        .fetch_base("https://register.example".to_string())
        .domain(Some("vm.example".to_string()))
        .done()
}

#[test]
fn a_machine_is_split_half_and_half_whatever_the_operator_set() {
    assert_eq!(fee_bps_for(Kind::Vm, 400), 5_000);
    assert_eq!(fee_bps_for(Kind::Storage, 400), 400);
    let q = quote(799, 3, fee_bps_for(Kind::Vm, DEFAULT_FEE_BPS)).unwrap();
    assert_eq!((q.amount, q.fee, q.seller_net), (2397, 1199, 1198));
}

#[test]
fn a_paid_machine_order_is_created_once_and_its_replicas_hold_the_host() {
    let catalogue = crate::vms::Catalogue::load(None).unwrap();
    let opts = vm_opts();
    let mut st = state_of(vec![vm_order(
        "ord_0123456789abcdef",
        3,
        "buyer-box",
        Some(100),
    )]);
    st.listings
        .insert("lst_1".to_string(), listing("lst_1", true));
    let resolve =
        |o: &Order, vm: &VmOrder| opts.resolve(&catalogue, &st.uploads, &o.buyer, vm.image());
    let todo = pending_vms(&st, 10, resolve);
    assert_eq!(todo.len(), 1);
    assert_eq!(*todo[0].host(), "s");
    assert_eq!(todo[0].replicas(), 3);
    assert!(matches!(*todo[0].source(), crate::vms::Source::Http(_)));
    // While paid it holds three of the listing's units.
    assert_eq!(reserved(&st, "lst_1", 10), 3);

    let vm = st
        .orders
        .get_mut("ord_0123456789abcdef")
        .unwrap()
        .vm
        .as_mut()
        .unwrap();
    vm.set_created(true);
    vm.set_places(vec![crate::machines::Place::new(0, 24000)]);
    assert_eq!(pending_vms(&st, 10, |_, _| None).len(), 0);
    // Lapsed but still running: held, and due to be halted.
    assert_eq!(reserved(&st, "lst_1", 200), 3);
    assert_eq!(
        lapsed_vms(&st, 200),
        vec![("ord_0123456789abcdef".to_string(), 3)]
    );
    // Halted: the host gets its replicas back.
    st.orders
        .get_mut("ord_0123456789abcdef")
        .unwrap()
        .vm
        .as_mut()
        .unwrap()
        .set_halted(true);
    assert_eq!(reserved(&st, "lst_1", 200), 0);
    assert_eq!(lapsed_vms(&st, 200).len(), 0);
    assert_eq!(entitlements(&st, "buyer-box", 10).vm_replicas, 3);
    assert_eq!(entitlements(&st, "buyer-box", 200).vm_replicas, 0);
}

#[test]
fn an_order_for_an_upload_imports_it_from_the_edge() {
    let catalogue = crate::vms::Catalogue::load(None).unwrap();
    let opts = vm_opts();
    let mut st = state_of(vec![]);
    let upload = |owner: &str, stored: bool| {
        Upload::build()
            .id("upl_1".to_string())
            .owner(owner.to_string())
            .name("mine".to_string())
            .ticket(None)
            .token("ab".repeat(32))
            .created_at(0)
            .size(stored.then_some(1))
            .virtual_size(stored.then_some(40 * 1024 * 1024 * 1024))
            .efi(true)
            .done()
    };
    st.uploads
        .insert("upl_1".to_string(), upload("buyer-box", true));
    let r = opts
        .resolve(&catalogue, &st.uploads, "buyer-box", "upl_1")
        .unwrap();
    assert_eq!(
        *r.source(),
        crate::vms::Source::Http(format!(
            "https://register.example/market/vm-images/fetch/{}",
            "ab".repeat(32)
        ))
    );
    assert_eq!(r.disk_gib(), 40);
    assert!(r.efi());
    // Nobody else's upload, and nothing not yet stored.
    assert!(opts
        .resolve(&catalogue, &st.uploads, "other", "upl_1")
        .is_none());
    st.uploads
        .insert("upl_1".to_string(), upload("buyer-box", false));
    assert!(opts
        .resolve(&catalogue, &st.uploads, "buyer-box", "upl_1")
        .is_none());
}
