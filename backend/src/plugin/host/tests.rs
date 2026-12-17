//! Tests of `host`.

use super::*;

#[test]
fn a_lock_is_held_until_its_guard_drops() {
    let locks = Arc::new(Locks::default());
    let soon = || Instant::now() + Duration::from_millis(100);
    let g = locks.acquire("state", soon()).unwrap();
    assert!(matches!(
        locks.acquire("state", soon()),
        Err(Error::TimedOut)
    ));
    // Another name is another lock.
    let other = locks.acquire("look", soon()).unwrap();
    let l2 = locks.clone();
    let waiter = std::thread::spawn(move || {
        l2.acquire("state", Instant::now() + Duration::from_secs(5))
            .is_ok()
    });
    std::thread::sleep(Duration::from_millis(50));
    drop(g);
    assert!(waiter.join().unwrap());
    drop(other);
}

#[test]
fn the_cache_expires_and_evicts_the_oldest() {
    let mut c = Cache::default();
    c.set("a", vec![1], None);
    assert_eq!(c.get("a"), Some(vec![1]));
    c.set("t", vec![2], Some(Duration::from_millis(1)));
    std::thread::sleep(Duration::from_millis(5));
    assert_eq!(c.get("t"), None);
    let big = vec![0u8; CACHE_BYTES / 2];
    c.set("b1", big.clone(), None);
    c.set("b2", big.clone(), None);
    assert_eq!(c.get("a"), None, "the oldest goes first");
    assert_eq!(c.get("b1"), None);
    assert!(c.get("b2").is_some());
    assert!(c.bytes <= CACHE_BYTES);
    c.set("huge", vec![0u8; CACHE_BYTES + 1], None);
    assert_eq!(c.get("huge"), None);
    c.remove("b2");
    assert_eq!(c.bytes, 0);
}
