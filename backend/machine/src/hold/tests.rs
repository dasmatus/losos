use super::Hold;
use losos_machine_core::{Paths, Room};

#[tokio::test]
async fn what_is_held_goes_down_as_the_work_writes() {
    let folder = std::env::temp_dir().join(format!("losos-hold-{}", std::process::id()));
    std::fs::create_dir_all(folder.join("layers")).expect("a folder");
    let paths = Paths::on(&folder.display().to_string());
    let room = |spare| Room { whole: 5000, spare };
    let held = || std::fs::metadata(paths.held()).map(|file| file.len()).ok();

    std::fs::write(paths.fetching(), [0; 100]).expect("an earlier start's part");
    let taken = Hold::take(&paths, room(0)).expect("room");
    assert_eq!(held(), Some(4900));
    let work = async {
        std::fs::write(folder.join("layers/one"), [0; 900])?;
        tokio::time::sleep(std::time::Duration::from_millis(1200)).await;
        Ok(held())
    };
    assert_eq!(taken.during(work).await.expect("done"), Some(4000));
    drop(taken);
    assert_eq!(held(), None);

    assert!(Hold::take(&paths, room(u64::MAX)).is_err());
    assert_eq!(held(), None);
    let _ = std::fs::remove_dir_all(&folder);
}
