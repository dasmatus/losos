use super::*;
use alloc::format;

mod code;

/// A code written by hand, so a bug in the generator cannot make the
/// validator's tests pass.
struct Good;

impl Good {
    fn code() -> &'static str {
        "8f3a1c2e-5b7d-4a19-9e06-2c4f8b1d3a57"
    }
}

#[test]
fn a_fresh_appliance_mints_one_code_and_says_so() {
    let mut store = MemoryStore::empty();
    let got = Recovery::ensure(&mut store).expect("minting on an empty store");

    assert!(
        got.minted,
        "the first call is the one that creates the code"
    );
    assert!(
        Code::is_well_formed(&got.code),
        "minted a code the validator rejects: {}",
        got.code
    );
    assert_eq!(store.writes(), 1, "one mint is one write");
}

#[test]
fn the_code_is_stable_across_reads_and_is_never_re_minted() {
    // This is the entire contract. A code that changed between two calls would
    // invalidate whatever the owner wrote down, which is the failure the module
    // exists to prevent — so it is asserted over repeated calls, not once.
    let mut store = MemoryStore::empty();
    let first = Recovery::ensure(&mut store).expect("first call").code;

    for call in 2..=10 {
        let again = Recovery::ensure(&mut store).expect("later call");
        assert_eq!(again.code, first, "the code changed on call {call}");
        assert!(
            !again.minted,
            "call {call} claimed to have minted a code it only read"
        );
    }
    assert_eq!(
        store.writes(),
        1,
        "the file was rewritten after the first mint"
    );
}

#[test]
fn an_existing_code_is_returned_untouched() {
    // Trailing newline included: that is how the file is written, and how any
    // editor would leave it. Mistaking it for corruption would re-mint.
    let mut store = MemoryStore::with_file(&format!("{}\n", Good::code()));
    let got = Recovery::ensure(&mut store).expect("reading an existing code");

    assert_eq!(got.code, Good::code());
    assert!(!got.minted);
    assert_eq!(store.writes(), 0, "reading must not write");
}

#[test]
fn two_appliances_do_not_get_the_same_code() {
    let a = Recovery::ensure(&mut MemoryStore::empty())
        .expect("box a")
        .code;
    let mut second = MemoryStore::empty();
    // Drain one draw so the two stores are not at the same counter — the point
    // is that nothing in the mint path is a constant.
    let _ = second.fresh_bytes().expect("drawing bytes");
    let b = Recovery::ensure(&mut second).expect("box b").code;

    assert_ne!(a, b);
}

#[test]
fn a_read_error_is_propagated_rather_than_minted_over() {
    // The dangerous silent failure: an unreadable file treated as a missing one
    // overwrites a code the owner still holds. `read_code` returning `None`
    // must mean "no file", never "could not tell".
    struct Unreadable;
    impl CodeStore for Unreadable {
        fn read_code(&mut self) -> anyhow::Result<Option<String>> {
            Err(anyhow::anyhow!("EIO reading the code file"))
        }
        fn write_code(&mut self, _code: &str) -> anyhow::Result<()> {
            panic!("wrote a new code over a file it could not read");
        }
        fn fresh_bytes(&mut self) -> anyhow::Result<[u8; 16]> {
            panic!("generated a code for a file it could not read");
        }
    }

    let err = Recovery::ensure(&mut Unreadable).expect_err("an unreadable file must fail");
    assert!(err.to_string().contains("EIO"), "lost the cause: {err}");
}

#[test]
fn a_plan_keeps_anything_well_formed_and_mints_over_nothing_else() {
    assert_eq!(
        Ensure::plan(Some(Good::code())),
        Ensure::Keep(Good::code().to_string())
    );
    assert_eq!(
        Ensure::plan(Some(&format!("  {}\n", Good::code()))),
        Ensure::Keep(Good::code().to_string()),
        "surrounding whitespace is not corruption"
    );

    assert_eq!(Ensure::plan(None), Ensure::Mint(MintReason::Absent));
    assert_eq!(
        Ensure::plan(Some("   \n")),
        Ensure::Mint(MintReason::Absent),
        "an empty file is a write that never landed, not a tampered one"
    );
    assert_eq!(
        Ensure::plan(Some("hunter2")),
        Ensure::Mint(MintReason::Malformed)
    );
}
