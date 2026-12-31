//! Boxes whose disk was swapped for an empty one: a copy that is not there
//! never counts as an empty volume.

use std::time::Duration;

use losos_volumes::message::{Reply, Request};

use crate::common::{Host, Mesh};

impl Mesh {
    /// Swap the disk of the box at `at` for an empty one.
    pub(crate) fn wipe(&mut self, at: usize) {
        let root = self.folder().join(self.hosts()[at].name());
        std::fs::remove_dir_all(root).expect("its folder");
        self.hosts_mut()[at] = Host::at(self.folder(), at, Duration::from_millis(300));
    }
}

/// Three boxes with one flushed block that no writer holds any more.
async fn written() -> Mesh {
    let mesh = Mesh::new(3);
    let writer = mesh.open("box0").await.expect("open");
    let block = vec![(1, Mesh::block(7))];
    writer.write(block).await.expect("write");
    writer.flush().await.expect("flush");
    writer.release().await;
    mesh
}

#[tokio::test(start_paused = true)]
async fn two_empty_disks_do_not_outvote_the_copy_that_is_left() {
    let mut mesh = written().await;
    mesh.wipe(1);
    mesh.wipe(2);
    let refused = mesh.open("box0").await.err().expect("no majority");
    assert!(refused.to_string().contains("1 of 3"), "{refused:#}");
    for host in &mesh.hosts()[1..] {
        let name = mesh.record().name().clone();
        let there = host.shelf().answer("box0", Request::Find { name }.into());
        let empty = matches!(*there.head(), Reply::Found { state: None } | Reply::Missing);
        assert!(empty, "{}: {there:?}", host.name());
    }
}

#[tokio::test(start_paused = true)]
async fn one_empty_disk_is_filled_from_the_others() {
    let mut mesh = written().await;
    mesh.wipe(2);
    let writer = mesh.open("box0").await.expect("two are a majority");
    writer.tend().await;
    assert_eq!(writer.in_step(), ["box0", "box1", "box2"]);
    writer.release().await;
    assert_eq!(mesh.stamps("box2"), mesh.stamps("box0"));

    mesh.cut("box0", true);
    let next = mesh.open("box2").await.expect("open");
    mesh.cut("box1", true);
    assert_eq!(next.read(&[1]).await.expect("read"), [Mesh::block(7)]);
}
