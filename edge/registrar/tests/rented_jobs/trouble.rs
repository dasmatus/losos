//! Rented jobs when a disk is full, a job writes a lot, or a buyer loops.

use serde_json::json;

use super::rig::Rig;

#[tokio::test]
async fn output_too_long_to_read_whole_keeps_its_end() {
    let rig = Rig::start("jobs-long").await;
    let mut lines = vec!["x".repeat(4000); 1500];
    lines.push("the last word".into());
    rig.docker().wrote(lines).await;
    let (_, job) = rig.rent(json!({})).await;
    let id = json!({ "job": job["id"] });
    let (_, live) = rig.call("/market/compute/jobs/logs", id).await;
    let text = live["logs"].as_str().expect("text");
    assert!(text.ends_with("the last word\n"), "{}", text.len());
}

#[tokio::test]
async fn a_shelf_that_takes_nothing_keeps_no_job_running() {
    let rig = Rig::start("jobs-full").await;
    let (_, job) = rig.rent(json!({})).await;
    rig.block_the_shelf();
    let id = json!({ "job": job["id"] });
    let (status, stopped) = rig.call("/market/compute/jobs/stop", id).await;
    assert_eq!((status, &stopped["outcome"]), (200, &json!("stopped")));
    rig.wait_for_an_empty_swarm().await;
}

#[tokio::test]
async fn a_buyer_who_loops_keeps_only_the_newest_records() {
    let rig = Rig::start("jobs-loop").await;
    for _ in 0..60 {
        let (status, job) = rig.rent(json!({})).await;
        assert_eq!(status, 202, "{job}");
        let id = json!({ "job": job["id"] });
        rig.call("/market/compute/jobs/stop", id).await;
    }
    for _ in 0..200 {
        let (_, jobs) = rig.call("/market/compute/jobs", json!({})).await;
        if jobs["jobs"].as_array().expect("a list").len() == 50 {
            return;
        }
        tokio::time::sleep(std::time::Duration::from_millis(25)).await;
    }
    panic!("more than 50 ended jobs stay");
}

#[tokio::test]
async fn a_job_stopped_before_a_pass_saw_it_run_is_not_free() {
    let rig = Rig::start("jobs-quick-stop").await;
    let (_, job) = rig.rent(json!({})).await;
    rig.docker().all_are("running", 0).await;
    let id = json!({ "job": job["id"] });
    let (status, stopped) = rig.call("/market/compute/jobs/stop", id).await;
    assert_eq!((status, &stopped["outcome"]), (200, &json!("stopped")));
    assert_eq!(stopped["vcpuHoursCharged"], 1, "{stopped}");
    assert_eq!(rig.docker().specs().await, Vec::<serde_json::Value>::new());
}
