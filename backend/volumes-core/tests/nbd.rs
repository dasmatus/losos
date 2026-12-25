//! The bytes of the disk protocol, as the kernel and `nbd-client` have them.

use losos_volumes_core::nbd_hello::{Export, Next};
use losos_volumes_core::nbd_request::{Asked, Errno, Work};

/// A request's head, as the kernel writes it.
struct Head;

impl Head {
    fn of(flags: u16, work: u16, offset: u64, len: u32) -> [u8; 28] {
        let mut out = 0x2560_9513_u32.to_be_bytes().to_vec();
        out.extend(flags.to_be_bytes());
        out.extend(work.to_be_bytes());
        out.extend(77_u64.to_be_bytes());
        out.extend(offset.to_be_bytes());
        out.extend(len.to_be_bytes());
        out.try_into().expect("28 bytes")
    }

    fn read(flags: u16, work: u16, offset: u64, len: u32) -> Asked {
        let read = Asked::read(&Self::of(flags, work, offset, len));
        read.expect("a request").expect("no goodbye")
    }
}

#[test]
fn a_request_is_read_with_room_for_its_data() {
    let write = Head::read(1, 1, 4096, 8192);
    assert_eq!(
        (write.work(), write.forced(), write.cookie()),
        (Work::Write, true, 77)
    );
    assert_eq!(write.data().len(), 8192);
    assert_eq!(write.places(16 * 4096), Ok(vec![1, 2]));
    let trim = Head::read(0, 4, 0, 4096);
    assert_eq!(trim.blocks(4096), Ok(vec![(0, Vec::new())]));
    let bye = Asked::read(&Head::of(0, 2, 0, 0)).expect("goodbye");
    assert!(bye.is_none());
}

#[test]
fn what_is_no_request_ends_the_disk() {
    let mut other = Head::of(0, 0, 0, 0);
    other[0] = 0;
    assert!(Asked::read(&other).is_err(), "another protocol");
    assert!(Asked::read(&Head::of(0, 9, 0, 0)).is_err(), "no such work");
    let long = 32 * 1024 * 1024 + 1;
    assert!(Asked::read(&Head::of(0, 1, 0, long)).is_err(), "too long");
}

#[test]
fn only_whole_blocks_within_the_disk_are_served() {
    for (offset, len) in [(512, 4096), (0, 100), (4096, 4096), (u64::MAX, 4096)] {
        let asked = Head::read(0, 0, offset, len);
        assert_eq!(asked.places(4096), Err(Errno::Invalid), "{offset}+{len}");
    }
}

#[test]
fn a_reply_carries_data_or_an_error() {
    let mut told = vec![0x67, 0x44, 0x66, 0x98, 0, 0, 0, 5];
    told.extend(77_u64.to_be_bytes());
    assert_eq!(Asked::reply(77, Err(Errno::Io)), told);
    told[7] = 0;
    told.extend([1; 3]);
    assert_eq!(Asked::reply(77, Ok(vec![1; 3])), told);
    let joined = Asked::joined(vec![Vec::new(), vec![7; 4096]]);
    assert_eq!((joined.len(), joined[0], joined[4096]), (8192, 0, 7));
}

#[test]
fn a_client_is_told_the_disk_or_let_go() {
    assert_eq!(Export::greeting(), b"NBDMAGICIHAVEOPT\x00\x03");
    let disk = Export::new(65536);
    let (name, next) = disk.answer(3, 1).expect("export name");
    assert_eq!((name.len(), next), (10, Next::Requests));
    assert_eq!(disk.answer(1, 1).expect("with zeros").0.len(), 134);
    let (go, next) = disk.answer(3, 7).expect("go");
    assert_eq!((go.len(), next), (3 * 20 + 12 + 14, Next::Requests));
    assert_eq!(disk.answer(3, 6).expect("info").1, Next::Option);
    assert_eq!(disk.answer(3, 5).expect("unknown").1, Next::Option);
    assert_eq!(disk.answer(3, 2).expect("abort").1, Next::Nothing);
}

#[test]
fn an_option_is_read_or_refused() {
    let head = |len: u32| -> [u8; 16] {
        let mut out = b"IHAVEOPT".to_vec();
        out.extend(7_u32.to_be_bytes());
        out.extend(len.to_be_bytes());
        out.try_into().expect("16 bytes")
    };
    assert_eq!(Export::option(&head(6)).expect("go"), (7, 6));
    assert!(Export::option(&head(4097)).is_err());
    assert!(Export::option(&[0; 16]).is_err());
}
