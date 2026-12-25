use super::SeedPlan;
use crate::paths::Paths;

#[test]
fn a_seed_names_the_machine_and_holds_both_files() {
    let paths = Paths::in_container();
    let seed = SeedPlan {
        name: "vm-1",
        paths: &paths,
    };
    assert_eq!(seed.meta(), "instance-id: vm-1\nlocal-hostname: vm-1\n");
    assert_eq!(
        seed.format().words().join(" "),
        "-n CIDATA /run/machine/seed.img"
    );
    assert_eq!(
        seed.copy().words().join(" "),
        "-i /run/machine/seed.img /run/machine/seed/user-data /run/machine/seed/meta-data ::"
    );
}
