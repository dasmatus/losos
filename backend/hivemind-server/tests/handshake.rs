//! The link's opening: who signs what, and what a signature cannot
//! be moved to.

use losos_hivemind::hybrid::{KemSecret, Signer};
use losos_hivemind::Error;
use losos_hivemind_server::handshake::Transcript;
use losos_hivemind_server::hello::Hello;

struct Fixture;

impl Fixture {
    fn transcript() -> Transcript {
        let kem = KemSecret::generate().expect("kem");
        let hello = Hello::build()
            .from("a.local".into())
            .to("b.local".into())
            .nonce([1; 32])
            .kem(kem.public().expect("public"))
            .done();
        assert_eq!(Hello::decode(&hello.encode()), Ok(hello.clone()));
        let (ciphertext, _) = hello.kem().encapsulate().expect("encapsulate");
        Transcript::build()
            .hello(hello)
            .answer_nonce([2; 32])
            .ciphertext(ciphertext)
            .done()
    }
}

#[test]
fn both_sides_prove_their_keys() {
    let (a, b) = (
        Signer::generate().expect("a"),
        Signer::generate().expect("b"),
    );
    let t = Fixture::transcript();
    let welcome = t.welcome(&b).expect("sign");
    assert_eq!(t.check_welcome(&b.public(), &welcome), Ok(()));
    let auth = t.auth(&a).expect("sign");
    assert_eq!(t.check_auth(&a.public(), &auth), Ok(()));
}

#[test]
fn a_welcome_cannot_stand_in_for_an_auth() {
    let b = Signer::generate().expect("b");
    let t = Fixture::transcript();
    let welcome = t.welcome(&b).expect("sign");
    assert_eq!(t.check_auth(&b.public(), &welcome), Err(Error::WrongId));
}

#[test]
fn a_signature_does_not_carry_to_another_link() {
    let b = Signer::generate().expect("b");
    let t = Fixture::transcript();
    let welcome = t.welcome(&b).expect("sign");
    let other = t.clone().with_answer_nonce([3; 32]);
    assert_eq!(
        other.check_welcome(&b.public(), &welcome),
        Err(Error::WrongId)
    );
    let again = t.hello().kem().encapsulate().expect("again").0;
    let swapped = t.with_ciphertext(again);
    assert_eq!(
        swapped.check_welcome(&b.public(), &welcome),
        Err(Error::WrongId)
    );
}

#[test]
fn an_unpaired_key_is_refused() {
    let (b, stranger) = (
        Signer::generate().expect("b"),
        Signer::generate().expect("s"),
    );
    let t = Fixture::transcript();
    let welcome = t.welcome(&stranger).expect("sign");
    assert_eq!(t.check_welcome(&b.public(), &welcome), Err(Error::WrongId));
}
