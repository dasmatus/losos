use super::*;

/// A peer's signed copy in the mesh's folder; a box that has never seen
/// it takes it through the Apply gates and rebuilds.
#[test]
fn mesh_takes_the_mirror_through_the_gates_and_rebuilds() {
    let mut f = Doc::sampled(FakeLosos::new().with_mesh());
    let at = i64::try_from(f.clock()).unwrap() - 7;
    // A box whose file sets only what the sample document declares, so
    // the take's held settings (none here) match.
    f.set_config(vec!["{ ... }:".into(), "{".into(), "}".into()]);
    let text = "{ ... }:\n{\n  losos.sharingMyStorage = true;\n  losos.repos.enable = false;\n}\n";
    let head = f.mesh_signed(text, at);
    let out = cmd_mesh_sync(&mut f).unwrap();
    assert_eq!(out["sync"]["state"], "ok", "{}", out["sync"]["detail"]);
    assert_eq!(
        *f.commits().last().unwrap().subject(),
        "autoprovision: took the mesh's configuration"
    );
    assert!(f.spawned(), "a take rebuilds");
    assert_eq!(*f.mesh_mark().as_ref().unwrap().sha(), head);
    assert_eq!(f.mesh_mark().as_ref().unwrap().at(), Some(at));
    // Nothing on the box was wrong, so nothing was pushed.
    assert_eq!(*f.mesh_published(), [] as [crate::mesh_folder::MeshCopy; 0]);
}

/// Each box keeps its own name through a take, and pushes the mesh its
/// settings under the stock name, so a mesh of named boxes never trades
/// names back and forth.
#[test]
fn mesh_sync_keeps_every_box_its_own_name() {
    use crate::host_name::HostName;
    let settings = |sharing: bool, name: &str| {
        format!("{{ ... }}:\n{{\n  losos.sharingMyStorage = {sharing};\n  losos.hostName = \"{name}\";\n}}\n")
    };
    let mut f = Doc::sampled(FakeLosos::new().with_mesh());
    f.set_config(
        settings(false, "calm-losos")
            .lines()
            .map(str::to_string)
            .collect(),
    );
    let at = i64::try_from(f.clock()).unwrap() - 7;
    f.mesh_signed(&settings(true, "quiet-losos"), at);
    let out = cmd_mesh_sync(&mut f).unwrap();
    assert_eq!(out["sync"]["state"], "ok", "{}", out["sync"]["detail"]);
    let file = f.config().join("\n");
    assert_eq!(*HostName::read_from(&file).value(), "calm-losos");
    assert!(file.contains("sharingMyStorage = true"), "{file}");
    // The next cycle has nothing to do: the name is not a difference.
    let before = f.commits().len();
    let out = cmd_mesh_sync(&mut f).unwrap();
    assert_eq!(out["sync"]["state"], "ok", "{}", out["sync"]["detail"]);
    assert_eq!(f.commits().len(), before);
    assert_eq!(*f.mesh_published(), [] as [crate::mesh_folder::MeshCopy; 0]);
}

/// A mesh whose configuration fails the Apply gates stays refused, with
/// the box keeping its own; the next cycle tries the folder again.
#[test]
fn mesh_refuses_a_configuration_the_gates_reject() {
    let mut f = Doc::sampled(FakeLosos::new().with_mesh());
    cmd_mesh_sync(&mut f).unwrap();
    let at = i64::try_from(f.clock()).unwrap();
    f.mesh_signed("this is not nix at all", at);
    let out = cmd_mesh_sync(&mut f).unwrap();
    assert_eq!(out["sync"]["state"], "refused", "{}", out["sync"]["detail"]);
    assert_eq!(f.commits().len(), 1, "nothing was taken");
    assert!(!f.spawned());
}

/// An empty folder is seeded with the box's own copy; from there every
/// later change is written there, and a newer peer copy is taken.
#[test]
fn mesh_pushes_its_word_and_marks_the_push() {
    let mut f = FakeLosos::new().with_mesh();
    let out = cmd_mesh_sync(&mut f).unwrap();
    assert_eq!(out["sync"]["state"], "ok", "{}", out["sync"]["detail"]);
    assert_eq!(
        f.mesh_published().len(),
        1,
        "the first run seeds the folder"
    );
    assert_eq!(
        f.mesh_mark().as_ref().unwrap().pushed_at(),
        Some(i64::try_from(f.clock()).unwrap())
    );
    // In step: nothing more happens.
    cmd_mesh_sync(&mut f).unwrap();
    assert_eq!(f.mesh_published().len(), 1);
    // An apply moves the box ahead: pushed on the next run, with the
    // box's own commit recorded beside it.
    cmd_apply(&mut f, "{ losos.hostName = \"box2\"; }").unwrap();
    let out = cmd_mesh_sync(&mut f).unwrap();
    assert_eq!(f.mesh_published().len(), 2);
    assert!(out["sync"]["detail"]
        .as_str()
        .unwrap()
        .starts_with("Pushed "));
    // The rebuild the apply queued has finished by the time the mirror
    // moved (a peer's push): the box takes it.
    let at = i64::try_from(f.clock()).unwrap() + 5;
    f.mesh_signed("{ ... }:\n{\n  losos.hostName = \"box3\";\n}\n", at);
    f.state_mut().set_rebuild(None);
    let out = cmd_mesh_sync(&mut f).unwrap();
    assert_eq!(out["sync"]["state"], "ok", "{}", out["sync"]["detail"]);
    assert_eq!(
        *f.commits().last().unwrap().subject(),
        "autoprovision: took the mesh's configuration"
    );
    assert!(out["sync"]["detail"]
        .as_str()
        .unwrap()
        .starts_with("Took the mesh"));
}
