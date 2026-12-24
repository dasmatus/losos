//! The owner's load beside a mesh job.

use std::time::Duration;

use super::{OwnerLoad, Used};

/// Heartbeats 30 s apart on two cores, each second using this much CPU.
fn after(beats: u64, whole: u64, mesh: u64, average: f64) -> f64 {
    let mut load = OwnerLoad::default();
    let mut said = 0.0;
    for beat in 0..beats {
        let used = Used {
            whole: beat * 30 * whole,
            mesh: beat * 30 * mesh,
        };
        said = load.next(average, Some(used), Duration::from_secs(30), 2);
    }
    said
}

#[test]
fn a_box_without_mesh_work_goes_by_the_load_average() {
    assert!((after(5, 900_000, 0, 0.4) - 0.4).abs() < 1e-9);
}

#[test]
fn a_job_that_fills_the_box_is_not_its_owners_load() {
    let load = after(20, 2_000_000, 1_960_000, 1.0);
    assert!(load < 0.03, "{load}");
}

#[test]
fn an_owner_at_work_beside_a_job_still_counts() {
    let load = after(20, 2_000_000, 1_000_000, 1.0);
    assert!((load - 0.5).abs() < 0.01, "{load}");
}

#[test]
fn a_job_that_ended_leaves_no_load_behind() {
    let mut load = OwnerLoad::default();
    let beat = Duration::from_secs(30);
    let used = |whole, mesh| Some(Used { whole, mesh });
    load.next(0.0, used(0, 0), beat, 1);
    load.next(1.0, used(30_000_000, 30_000_000), beat, 1);
    // The average still remembers the job; the owner did nothing.
    assert!(load.next(0.6, used(30_000_000, 30_000_000), beat, 1) < 0.01);
    let quiet = Duration::from_mins(5);
    let later = load.next(0.6, used(30_000_000, 30_000_000), quiet, 1);
    assert!((later - 0.6).abs() < 1e-9, "the average counts again");
}

#[test]
fn the_kernels_files_are_read() {
    let stat = "cpu  10 20 30 1000 50 5 6 7 0 0\ncpu0 1 2 3\n";
    assert_eq!(Used::whole(stat), Some(780_000));
    assert_eq!(Used::mesh("usage_usec 42\nuser_usec 40\n"), Some(42));
    let passwd = "root:x:0:0::/root:/bin/sh\ndocker-mesh:x:987:980::/var/empty:/x\n";
    assert_eq!(Used::uid(passwd, "docker-mesh"), Some(987));
    assert_eq!(Used::uid(passwd, "docker"), None);
}
