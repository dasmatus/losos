use super::super::*;

#[test]
fn the_follow_plan_takes_new_commits_and_never_overwrites_edits() {
    let mark = FollowMark {
        upstream: "u1".into(),
        followed: "b1".into(),
    };
    // A box that never followed takes the published tree.
    assert_eq!(
        FollowPlan::decide("u1", None, false, false),
        FollowPlan::Follow
    );
    assert_eq!(
        FollowPlan::decide("u1", Some(&mark), false, false),
        FollowPlan::UpToDate
    );
    assert_eq!(
        FollowPlan::decide("u2", Some(&mark), false, false),
        FollowPlan::Follow
    );
    // An edit outside the box's own files wins, new commit or not.
    assert_eq!(
        FollowPlan::decide("u2", Some(&mark), true, false),
        FollowPlan::Kept
    );
    assert_eq!(
        FollowPlan::decide("u1", Some(&mark), true, false),
        FollowPlan::Kept
    );
    assert_eq!(
        FollowPlan::decide("u1", None, true, false),
        FollowPlan::Kept
    );
    assert_eq!(
        FollowPlan::decide("u2", Some(&mark), true, true),
        FollowPlan::Kept
    );
}

#[test]
fn a_slower_channel_never_takes_the_box_back() {
    let mark = FollowMark {
        upstream: "daily".into(),
        followed: "b1".into(),
    };
    assert_eq!(
        FollowPlan::decide("weekly", Some(&mark), false, true),
        FollowPlan::Holding
    );
    // Once the channel passes the box, it moves again.
    assert_eq!(
        FollowPlan::decide("weekly", Some(&mark), false, false),
        FollowPlan::Follow
    );
    // Without a mark there is nothing to be older than.
    assert_eq!(
        FollowPlan::decide("weekly", None, false, true),
        FollowPlan::Follow
    );
}

#[test]
fn the_base_of_a_channel_commit_is_its_trailer() {
    // A commit of main: its own time.
    assert_eq!(
        ChannelBase::of(1_700_000_000, "Merge pull request #12\n\nA fix"),
        1_700_000_000
    );
    // A cut: the main commit it was cut from.
    let cut = "Cut channel/weekly from main 1234567\n\nChannel-Base: 1234567890abcdef 1690000000\n";
    assert_eq!(ChannelBase::of(1_700_000_000, cut), 1_690_000_000);
    // A hotfix keeps the channel's base; the last trailer counts.
    let hotfix = "Hotfix #40 on channel/weekly: Fix the tunnel\n\n\
                  Channel-Base: aaaa 1680000000\nChannel-Base: bbbb 1690000000\nHotfix: #40 cccc";
    assert_eq!(ChannelBase::of(1_700_000_000, hotfix), 1_690_000_000);
    // A trailer that does not parse is no trailer.
    assert_eq!(ChannelBase::of(5, "Channel-Base: nonsense"), 5);
    assert_eq!(ChannelBase::of(5, "Channel-Base: abc soon"), 5);
}

#[test]
fn the_upstream_label_names_the_repository_and_branch() {
    let up = |url: &str| Upstream {
        url: url.into(),
        branch: "main".into(),
    };
    assert_eq!(
        up("https://github.com/dasmatus/losos.git").label(),
        "dasmatus/losos main"
    );
    assert_eq!(
        up("https://example.org/acme/losos/").label(),
        "acme/losos main"
    );
    assert_eq!(
        up("git@github.com:acme/losos.git").label(),
        "acme/losos main"
    );
    assert_eq!(up("/srv/losos.git").label(), "srv/losos main");
}

#[test]
fn following_is_off_without_a_url() {
    assert_eq!(Upstream::from_settings(None, Some("main")), None);
    assert_eq!(Upstream::from_settings(Some("  "), None), None);
    let up = Upstream::from_settings(Some(" /srv/losos.git "), Some(" ")).unwrap();
    assert_eq!(
        (up.url.as_str(), up.branch.as_str()),
        ("/srv/losos.git", "main")
    );
    let up = Upstream::from_settings(Some("u"), Some("channel/daily")).unwrap();
    assert_eq!(up.branch, "channel/daily");
}
