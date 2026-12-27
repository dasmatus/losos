use super::*;
use crate::fake::FakeLosos;

const THUMBPRINT: &str = "x3ZDsT7uAzTcJiJ9qZ7f0wJ8Kq0pEJ2O5b5b7l7XyZk";

struct FakeDisk {
    chip: bool,
    installed: Vec<String>,
    opening: Opening,
    answers: Sealed,
    sealed: Vec<String>,
}

impl FakeDisk {
    fn new() -> Self {
        Self {
            chip: true,
            installed: Vec::new(),
            opening: Opening {
                chip: true,
                booted: false,
            },
            answers: Sealed::Done,
            sealed: Vec::new(),
        }
    }
}

impl Disk for FakeDisk {
    fn has_chip(&self) -> bool {
        self.chip
    }
    fn installed_servers(&self) -> Vec<String> {
        self.installed.clone()
    }
    fn opening(&mut self) -> anyhow::Result<Opening> {
        Ok(self.opening)
    }
    fn seal(&mut self, server: &UnlockServer) -> anyhow::Result<Sealed> {
        self.sealed.push(server.url().clone());
        Ok(self.answers)
    }
}

fn home() -> UnlockServer {
    UnlockServer::new("http://192.168.1.1:7500", THUMBPRINT).unwrap()
}

fn rebuilt(l: &mut FakeLosos) {
    let rebuild = l.state_mut().rebuild_mut().as_mut().unwrap();
    rebuild.set_state(RebuildState::Done);
}

#[test]
fn a_server_is_sealed_to_then_written_and_in_use_after_a_boot_through_it() {
    let (mut l, mut disk) = (FakeLosos::new(), FakeDisk::new());
    let out = cmd_set(&mut l, &mut disk, &home()).unwrap();
    assert!(out["job"].is_string());
    assert_eq!(disk.sealed, ["http://192.168.1.1:7500"]);

    let shown = cmd_show(&mut l, &mut disk).unwrap();
    assert_eq!(shown["url"], "http://192.168.1.1:7500");
    assert_eq!(shown["thumbprint"], THUMBPRINT);
    assert_eq!(shown["inUse"], false);

    disk.opening = Opening {
        chip: false,
        booted: true,
    };
    assert_eq!(cmd_show(&mut l, &mut disk).unwrap()["inUse"], true);

    rebuilt(&mut l);
    cmd_clear(&mut l, &mut disk).unwrap();
    let shown = cmd_show(&mut l, &mut disk).unwrap();
    assert_eq!(
        (&shown["url"], &shown["inUse"]),
        (&Value::Null, &json!(false))
    );
}

#[test]
fn a_server_that_does_not_answer_changes_nothing() {
    let (mut l, mut disk) = (FakeLosos::new(), FakeDisk::new());
    disk.answers = Sealed::NoServer;
    let before = l.read_overrides().unwrap();
    let why = cmd_set(&mut l, &mut disk, &home()).unwrap_err();
    assert!(why.downcast_ref::<Rejected>().is_some(), "{why}");
    assert_eq!(l.read_overrides().unwrap(), before);
    assert!(l.state().rebuild().is_none());
}

#[test]
fn a_box_that_may_not_change_it_never_touches_the_disk() {
    let mut l = FakeLosos::new();
    let mut no_chip = FakeDisk::new();
    no_chip.chip = false;
    assert!(cmd_set(&mut l, &mut no_chip, &home()).is_err());
    assert_eq!(cmd_show(&mut l, &mut no_chip).unwrap()["available"], false);

    let mut installed = FakeDisk::new();
    installed.installed = vec!["http://tang.lan".into()];
    assert!(cmd_set(&mut l, &mut installed, &home()).is_err());
    assert!(cmd_clear(&mut l, &mut installed).is_err());

    let mut disk = FakeDisk::new();
    cmd_clear(&mut l, &mut disk).unwrap();
    let why = cmd_set(&mut l, &mut disk, &home()).unwrap_err();
    assert!(why.downcast_ref::<Busy>().is_some(), "{why}");
    let all = [no_chip.sealed, installed.sealed, disk.sealed].concat();
    assert!(all.is_empty(), "{all:?}");
}
