use alloc::string::{String, ToString};

use super::{Bot, Change, Job, JobState, PullReview, Reason, Refusal, Setting, Step};
use crate::records::Permission;

fn job(state: JobState) -> Job {
    Job::build()
        .id(7)
        .repo_id(1)
        .issue_id(2)
        .head("abc".into())
        .since(None)
        .reason(Reason::Pushed)
        .state(state)
        .files_total(3)
        .files_done(1)
        .comments(0)
        .review_id(None)
        .error(None)
        .created("2026-01-01".into())
        .started(Some("2026-01-02".into()))
        .finished(None)
        .done()
}

#[test]
fn the_queue_reads_back_the_words_it_keeps() {
    for reason in [Reason::Opened, Reason::Pushed, Reason::Requested] {
        assert_eq!(Reason::parse(reason.as_str()), reason);
    }
    assert_eq!(Reason::parse("?"), Reason::Opened);
    assert_eq!(JobState::parse("superseded"), JobState::Superseded);
    assert_eq!(JobState::parse("queued"), JobState::Queued);
}

#[test]
fn events_that_change_the_code_are_reviewed() {
    assert_eq!(Change::of("merged"), Change::Over);
    assert_eq!(Change::of("closed"), Change::Over);
    assert_eq!(Change::of("reopened"), Change::Review(Reason::Opened));
    assert_eq!(Change::of("synchronize"), Change::Review(Reason::Pushed));
    assert_eq!(Change::of("labeled"), Change::Other);
}

#[test]
fn the_checks_box_says_how_far_a_review_is() {
    let said = |step: Step| (step.state().as_str(), step.description());
    let one = Step::Reviewing { done: 0, total: 1 };
    assert_eq!(said(one), ("running", "Reviewing: 0 of 1 file done".into()));
    let two = Step::Reviewing { done: 1, total: 2 };
    assert_eq!(two.description(), "Reviewing: 1 of 2 files done");
    assert_eq!(
        said(Step::Posted(0)),
        ("success", "Found nothing to comment on".into())
    );
    assert_eq!(Step::Posted(1).description(), "Left 1 comment");
    assert_eq!(Step::Posted(2).description(), "Left 2 comments");
    let full = "ollama: model requires more system memory (5 GiB)";
    assert_eq!(Step::after(full), Step::NoMemory);
    assert_eq!(Step::after("ollama: model not found"), Step::Failed);
    assert_eq!(
        Bot::files_page("eva", "app", 4),
        "/repos/eva/app/pulls/4/files"
    );
}

#[test]
fn turning_it_on_needs_an_administrator_and_a_model() {
    let refused = Refusal::of;
    let admin = Permission::Admin;
    assert_eq!(
        refused(Permission::Write, false, true, false),
        Some(Refusal::NotAdmin)
    );
    assert_eq!(refused(admin, true, true, false), Some(Refusal::Off));
    assert_eq!(refused(admin, true, false, false), Some(Refusal::NoModel));
    assert_eq!(refused(admin, true, false, true), None);
    assert_eq!(refused(admin, false, true, false), None);
}

#[test]
fn the_setting_is_told_in_this_shape() {
    let setting = Setting::build()
        .enabled(true)
        .available(false)
        .model(None)
        .permission(Permission::Write)
        .done();
    assert_eq!(
        setting.json().to_string(),
        r#"{"enabled":true,"available":false,"model":null,"reviewer":{"login":"losos-reviewer","full_name":"LosOS Reviewer"},"canChange":false}"#
    );
}

#[test]
fn a_pull_request_is_told_where_its_review_is() {
    let state = |enabled: bool, available: bool, job: Option<&Job>| {
        let view = PullReview::build()
            .enabled(enabled)
            .available(available)
            .job(job)
            .ahead(0)
            .done();
        view.json()["state"].as_str().map(String::from)
    };
    let (queued, old) = (job(JobState::Queued), job(JobState::Superseded));
    assert_eq!(state(true, false, Some(&queued)).unwrap(), "unavailable");
    assert_eq!(state(false, true, None).unwrap(), "off");
    assert_eq!(state(true, true, None).unwrap(), "idle");
    assert_eq!(state(true, true, Some(&queued)).unwrap(), "queued");
    assert_eq!(state(true, true, Some(&old)).unwrap(), "idle");
    assert_eq!(state(false, true, Some(&old)).unwrap(), "off");
    let view = PullReview::build()
        .enabled(true)
        .available(true)
        .job(Some(&queued))
        .ahead(2)
        .done();
    assert_eq!(
        view.json().to_string(),
        r#"{"enabled":true,"available":true,"state":"queued","reason":"pushed","head":"abc","filesDone":1,"filesTotal":3,"comments":0,"ahead":2,"reviewId":null,"error":null,"started":"2026-01-02","finished":null}"#
    );
}
