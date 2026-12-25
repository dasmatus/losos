//! The disk as the kernel's side of NBD sees it: greeting, requests and
//! what they leave in the copies.

use std::sync::Arc;

use losos_volumes::nbd::Disk;
use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};
use tokio::net::UnixStream;

use crate::common::Mesh;

/// The client's end, as `nbd-client` and then the kernel use it.
struct Client {
    wire: UnixStream,
    cookie: u64,
    /// Whether a write has to be on disk before it is answered.
    forced: bool,
}

impl Client {
    /// Take the greeting and ask for the disk; its size in bytes.
    async fn greet(&mut self) -> u64 {
        let mut hello = [0; 18];
        self.wire.read_exact(&mut hello).await.expect("hello");
        assert_eq!(&hello[..16], b"NBDMAGICIHAVEOPT");
        self.wire.write_u32(3).await.expect("flags");
        self.wire.write_all(b"IHAVEOPT").await.expect("option");
        // Go, with an empty export name and no info asked for.
        for word in [7, 6, 0] {
            self.wire.write_u32(word).await.expect("go");
        }
        self.wire.write_u16(0).await.expect("no info");
        let mut size = 0;
        loop {
            assert_eq!(
                self.wire.read_u64().await.expect("reply"),
                0x0003_e889_0455_65a9
            );
            assert_eq!(self.wire.read_u32().await.expect("option"), 7);
            let kind = self.wire.read_u32().await.expect("kind");
            let len = self.wire.read_u32().await.expect("len");
            let mut data = vec![0; usize::try_from(len).expect("small")];
            self.wire.read_exact(&mut data).await.expect("data");
            if kind == 1 {
                return size;
            }
            if data[..2] == [0, 0] {
                size = u64::from_be_bytes(data[2..10].try_into().expect("eight"));
            }
        }
    }

    /// One request; its error number and what came back.
    async fn ask(&mut self, work: u16, offset: u64, len: u32, data: &[u8]) -> (u32, Vec<u8>) {
        self.cookie += 1;
        self.wire.write_u32(0x2560_9513).await.expect("magic");
        self.wire
            .write_u16(u16::from(self.forced))
            .await
            .expect("flags");
        self.wire.write_u16(work).await.expect("work");
        self.wire.write_u64(self.cookie).await.expect("cookie");
        self.wire.write_u64(offset).await.expect("offset");
        self.wire.write_u32(len).await.expect("len");
        self.wire.write_all(data).await.expect("data");
        assert_eq!(self.wire.read_u32().await.expect("magic"), 0x6744_6698);
        let errno = self.wire.read_u32().await.expect("errno");
        assert_eq!(self.wire.read_u64().await.expect("cookie"), self.cookie);
        let back = if work == 0 && errno == 0 { len } else { 0 };
        let mut data = vec![0; usize::try_from(back).expect("small")];
        self.wire.read_exact(&mut data).await.expect("data");
        (errno, data)
    }
}

#[tokio::test]
async fn the_kernel_reads_back_what_it_wrote() {
    let mesh = Mesh::new(3);
    let writer = Arc::new(mesh.open("box0").await.expect("open"));
    let (ours, wire) = UnixStream::pair().expect("pair");
    let disk = Disk::new(writer.clone(), 16 * 4096);
    let serving = tokio::spawn(disk.serve(ours));
    let mut client = Client {
        wire,
        cookie: 0,
        forced: false,
    };
    assert_eq!(client.greet().await, 16 * 4096);

    let mut data = Mesh::block(3);
    data.extend(Mesh::block(4));
    assert_eq!(client.ask(1, 4096, 8192, &data).await.0, 0, "write");
    assert_eq!(client.ask(0, 4096, 8192, &[]).await, (0, data), "read");
    let empty = (0, vec![0; 4096]);
    assert_eq!(client.ask(0, 0, 4096, &[]).await, empty, "never written");
    assert_eq!(client.ask(4, 8192, 4096, &[]).await.0, 0, "trim");
    assert_eq!(client.ask(0, 8192, 4096, &[]).await, empty, "trimmed");
    assert_eq!(client.ask(3, 0, 0, &[]).await.0, 0, "flush");
    assert_eq!(client.ask(0, 16 * 4096, 4096, &[]).await.0, 22, "past it");
    assert_eq!(client.ask(0, 512, 4096, &[]).await.0, 22, "half a block");

    // Flushed, so on a majority: the volume elsewhere has it.
    writer.release().await;
    let next = mesh.open("box1").await.expect("open elsewhere");
    assert_eq!(next.read(&[1]).await.expect("read"), [Mesh::block(3)]);
    drop(client);
    assert!(serving.await.expect("no panic").is_err(), "it hung up");
}

#[tokio::test]
async fn a_forced_write_is_on_a_majority_once_it_is_answered() {
    let mesh = Mesh::new(3);
    let writer = Arc::new(mesh.open("box0").await.expect("open"));
    let (ours, wire) = UnixStream::pair().expect("pair");
    let serving = tokio::spawn(Disk::new(writer, 16 * 4096).serve(ours));
    let mut client = Client {
        wire,
        cookie: 0,
        forced: true,
    };
    client.greet().await;
    let data = Mesh::block(6);
    assert_eq!(client.ask(1, 4096, 4096, &data).await.0, 0, "write");

    // Nobody flushed, and the writer's box loses power.
    mesh.cut("box0", true);
    serving.abort();
    Mesh::lease_ends();
    let next = mesh.open("box1").await.expect("open elsewhere");
    assert_eq!(next.read(&[1]).await.expect("read"), [data]);
}
