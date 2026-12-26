//! Whom a call rings, and when it stops.

use std::cell::RefCell;
use std::collections::{BTreeSet, VecDeque};
use std::format;
use std::rc::Rc;

use super::*;

/// What a page was told, in order. The page is open while this is held.
#[derive(Default)]
struct Heard(Rc<RefCell<VecDeque<RingMsg>>>);

impl Heard {
    fn next(&mut self) -> Option<RingMsg> {
        self.0.borrow_mut().pop_front()
    }
}

/// The SFU's end of a [`Heard`].
struct Recorder(Rc<RefCell<VecDeque<RingMsg>>>);

impl Page for Recorder {
    fn say(&self, msg: RingMsg) {
        self.0.borrow_mut().push_back(msg);
    }

    fn is_closed(&self) -> bool {
        Rc::strong_count(&self.0) == 1
    }
}

/// Eva's call in a room with Jan and Ota, and the pages they have open.
struct Scene {
    calls: Calls<Duration>,
    rings: Rings<Duration, Recorder>,
    call: CallId,
    now: Duration,
}

impl Scene {
    fn person(name: &str) -> UserId {
        UserId::parse(&format!("@{name}:b")).unwrap()
    }

    fn new() -> Self {
        let mut calls = Calls::new("b", |room| room.starts_with('!'));
        let now = Duration::from_hours(1);
        let invited = BTreeSet::from(["eva", "jan", "ota"].map(Self::person));
        let id = CallId("0".repeat(32));
        let eva = Self::person("eva");
        let (call, _) = calls.create(id, eva, "!r:b", invited, true, now).unwrap();
        let mut rings = Rings::default();
        rings.add(
            &call,
            Sign {
                caller_name: "Eva".into(),
                room_name: Some("Kitchen".into()),
            },
        );
        Scene {
            calls,
            rings,
            call,
            now,
        }
    }

    fn page(&mut self, name: &str) -> Heard {
        let heard = Heard::default();
        let out = Recorder(heard.0.clone());
        self.rings.watch(Self::person(name), out, self.now);
        heard
    }

    fn joins(&mut self, pid: u64, name: &str) {
        let user = Self::person(name);
        self.calls
            .admit(&self.call, pid, user, "D", self.now)
            .unwrap();
        self.follow();
    }

    fn follow(&mut self) {
        self.rings.follow(&self.calls, self.now);
    }

    fn nothing() -> RingMsg {
        RingMsg::Rings { rings: Vec::new() }
    }

    fn over(&self, missed: bool) -> RingMsg {
        RingMsg::Over {
            call: self.call.0.clone(),
            missed,
        }
    }
}

#[test]
fn a_call_rings_the_others_once_its_caller_is_in_it() {
    let mut scene = Scene::new();
    let (mut eva, mut jan) = (scene.page("eva"), scene.page("jan"));
    scene.follow();
    assert_eq!(jan.next().unwrap(), Scene::nothing());
    assert!(jan.next().is_none(), "nobody is in the call yet");

    scene.joins(1, "eva");
    let RingMsg::Ring { ring } = jan.next().unwrap() else {
        panic!("Jan's page did not ring");
    };
    assert_eq!((ring.caller_name.as_str(), ring.left), ("Eva", 90_000));
    assert_eq!(eva.next().unwrap(), Scene::nothing());
    assert!(eva.next().is_none(), "the caller's own page is quiet");

    // A page opened while it rings hears of it at once.
    scene.now += Duration::from_secs(30);
    let RingMsg::Rings { rings } = scene.page("ota").next().unwrap() else {
        panic!("a page opens with what rings");
    };
    assert_eq!(rings.len(), 1);
    assert_eq!(rings[0].left, 60_000);
}

#[test]
fn an_answer_or_a_no_stops_it_on_that_persons_pages_only() {
    let mut scene = Scene::new();
    scene.joins(1, "eva");
    let (mut jan, mut jans_other) = (scene.page("jan"), scene.page("jan"));
    let mut ota = scene.page("ota");
    for page in [&mut jan, &mut jans_other, &mut ota] {
        assert!(matches!(page.next(), Some(RingMsg::Rings { rings }) if rings.len() == 1));
    }
    let call = scene.call.clone();
    assert!(scene.rings.decline(&call, &Scene::person("jan")));
    assert!(!scene.rings.decline(&call, &Scene::person("jan")));
    assert!(!scene.rings.decline(&call, &Scene::person("mallory")));
    assert_eq!(jan.next().unwrap(), scene.over(false));
    assert_eq!(jans_other.next().unwrap(), scene.over(false));
    assert!(ota.next().is_none());

    scene.joins(2, "ota");
    assert_eq!(ota.next().unwrap(), scene.over(false));
    assert!(jan.next().is_none());
}

#[test]
fn a_call_nobody_took_is_missed() {
    let mut late = Scene::new();
    late.joins(1, "eva");
    let mut jan = late.page("jan");
    jan.next().unwrap();
    late.now += Duration::from_secs(90);
    late.follow();
    assert_eq!(jan.next().unwrap(), late.over(true));

    let mut hung_up = Scene::new();
    hung_up.joins(1, "eva");
    let mut jan = hung_up.page("jan");
    jan.next().unwrap();
    hung_up.calls.leave(1, hung_up.now);
    hung_up.follow();
    assert_eq!(jan.next().unwrap(), hung_up.over(true));
    hung_up.follow();
    assert!(jan.next().is_none(), "it is said once");
}

#[test]
fn the_page_reads_these_shapes() {
    let mut scene = Scene::new();
    scene.joins(1, "eva");
    let heard = scene.page("jan").next().unwrap();
    let call = &scene.call.0;
    assert_eq!(
        serde_json::to_string(&heard).unwrap(),
        format!(
            r#"{{"type":"rings","rings":[{{"call":"{call}","room":"!r:b","roomName":"Kitchen","caller":"@eva:b","callerName":"Eva","video":true,"left":90000}}]}}"#
        )
    );
    assert_eq!(
        serde_json::to_string(&scene.over(true)).unwrap(),
        format!(r#"{{"type":"over","call":"{call}","missed":true}}"#)
    );
}

#[test]
fn a_closed_page_is_forgotten() {
    let mut scene = Scene::new();
    let (jan, mut ota) = (scene.page("jan"), scene.page("ota"));
    drop(jan);
    scene.joins(1, "eva");
    assert_eq!(scene.rings.pages.len(), 1);
    assert_eq!(ota.next().unwrap(), Scene::nothing());
    assert!(matches!(ota.next(), Some(RingMsg::Ring { .. })));
}
