//! Rented jobs through the real routes, against a stand-in for the mesh's
//! Docker: what a job costs, what it runs as, and how each one ends.

#[path = "rented_jobs/docker.rs"]
mod docker;
#[path = "rented_jobs/rig.rs"]
mod rig;
#[path = "rented_jobs/trouble.rs"]
mod trouble;

pub mod common;

use rig::Rig;
use serde_json::json;

#[tokio::test]
async fn a_paid_job_runs_on_the_sellers_box_and_pays_for_what_it_used() {
    let rig = Rig::start("jobs-paid").await;
    let (status, job) = rig.rent(json!({})).await;
    assert_eq!((status, &job["state"]), (202, &json!("queued")), "{job}");
    assert_eq!(job["order"], "ord_a");
    assert_eq!(job["vcpuHoursDrawn"], 4);
    assert!(!job.to_string().contains("seller-box"), "{job}");
    let spec = rig.docker().specs().await.remove(0);
    let rules = &spec["TaskTemplate"]["Placement"]["Constraints"];
    assert_eq!(rules[0], "engine.labels.losos.node==seller-box");
    assert_eq!(rules[1], "node.labels.losos.window==open");
    assert_eq!(spec["Labels"]["losos.job.owner"], "buyer-box");

    rig.docker().all_are("running", 0).await;
    rig.wait_for("running").await;
    let id = json!({ "job": job["id"] });
    let (_, live) = rig.call("/market/compute/jobs/logs", id.clone()).await;
    assert_eq!(live["logs"], "hello\n");

    rig.docker().all_are("complete", 0).await;
    let ended = rig.wait_for("done").await;
    assert_eq!(ended["exitCode"], 0);
    assert_eq!(ended["vcpuHoursCharged"], 1);
    rig.wait_for_an_empty_swarm().await;
    let (_, kept) = rig.call("/market/compute/jobs/logs", id).await;
    assert_eq!(kept["logs"], "hello\n");
    // Nine of ten hours are left: two more jobs of four fit, a third not.
    assert_eq!(rig.rent(json!({})).await.0, 202);
    assert_eq!(rig.rent(json!({})).await.0, 202);
    assert_eq!(rig.rent(json!({})).await.0, 402);
}

#[tokio::test]
async fn a_failing_job_says_so() {
    let rig = Rig::start("jobs-fail").await;
    rig.rent(json!({})).await;
    rig.docker().all_are("failed", 3).await;
    let ended = rig.wait_for("failed").await;
    assert_eq!(ended["exitCode"], 3);
}

#[tokio::test]
async fn a_stopped_job_that_never_ran_costs_nothing() {
    let rig = Rig::start("jobs-stop").await;
    let (_, job) = rig.rent(json!({})).await;
    let id = json!({ "job": job["id"] });
    let (status, stopped) = rig.call("/market/compute/jobs/stop", id.clone()).await;
    assert_eq!((status, &stopped["outcome"]), (200, &json!("stopped")));
    assert_eq!(stopped["vcpuHoursCharged"], 0);
    assert_eq!(rig.docker().specs().await, Vec::<serde_json::Value>::new());
    let whole = json!({ "vcpu": 5 });
    assert_eq!(rig.rent(whole).await.0, 202, "all ten hours are back");
}

#[tokio::test]
async fn a_job_docker_refuses_gives_its_hours_back() {
    let rig = Rig::start("jobs-refused").await;
    rig.docker().refuse().await;
    assert_eq!(rig.rent(json!({ "vcpu": 5 })).await.0, 503);
    let (_, jobs) = rig.call("/market/compute/jobs", json!({})).await;
    assert_eq!(jobs["jobs"], json!([]));
}

#[tokio::test]
async fn what_the_rules_forbid_is_refused_before_anything_is_drawn() {
    let rig = Rig::start("jobs-rules").await;
    for bad in [
        json!({ "image": "busybox" }),
        json!({ "memoryMib": 4097 }),
        json!({ "maxSeconds": 0 }),
        // The buyer's own box is not in the mesh, so nothing runs there free.
        json!({ "paid": false }),
    ] {
        let (status, answer) = rig.rent(bad).await;
        assert_eq!(status, 400, "{answer}");
    }
    assert_eq!(rig.docker().specs().await, Vec::<serde_json::Value>::new());
    assert_eq!(rig.rent(json!({ "vcpu": 5 })).await.0, 202);
}

#[tokio::test]
async fn nobody_reads_or_stops_a_job_of_someone_elses() {
    let rig = Rig::start("jobs-others").await;
    let (_, job) = rig.rent(json!({})).await;
    let seller = json!({
        "appliance_id": "seller-box", "token": "seller-token-0123456789abcdef0123456789abcdef", "job": job["id"]
    });
    for path in ["/market/compute/jobs/logs", "/market/compute/jobs/stop"] {
        assert_eq!(rig.edge().post(path, seller.clone()).await.0, 404);
    }
    assert_eq!(rig.docker().specs().await.len(), 1);
}

#[tokio::test]
async fn a_service_no_ledger_knows_is_cleared() {
    let rig = Rig::start("jobs-stray").await;
    rig.docker().stray("rent-stray").await;
    rig.wait_for_an_empty_swarm().await;
}

#[tokio::test]
async fn the_owners_own_jobs_on_the_same_swarm_stay() {
    let rig = Rig::start("own").await;
    rig.docker().stray("job-own").await;
    rig.docker().stray("rent-stray").await;
    for _ in 0..100 {
        if rig.docker().specs().await.len() == 1 {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    }
    let left = rig.docker().specs().await;
    assert_eq!(left.len(), 1);
    assert_eq!(left[0]["Name"], "job-own");
}
