use super::*;
use crate::fake::FakeLosos;
use losos_state_core::erase::Erase;

mod backups;
mod erasing;
mod keys;
mod leaving;

fn recovery_code() -> &'static str {
    "0f8fad5b-d9cb-469f-a165-70867728950e"
}

fn with_bucket() -> FakeLosos {
    let mut f = FakeLosos::new();
    f.state_mut().set_claimed(true);
    let input = crate::backup::TargetInput {
        endpoint: "https://s3.example.org".into(),
        bucket: "box-backups".into(),
        access_key_id: "AKIDEXAMPLE".into(),
        secret_access_key: Some("secretEXAMPLE".into()),
        ..Default::default()
    };
    f.set_backup_target(crate::backup::Target::from_input(input, None).ok());
    f
}

fn phase(f: &FakeLosos) -> Option<Phase> {
    f.state().erase().as_ref().map(Erase::phase)
}
