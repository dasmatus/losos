use super::*;

fn claims() -> Claims<'static> {
    Claims {
        version: 1,
        host: "AB12",
        sent: 1000,
        nonce: "0123456789ABCDEF0123456789abcdef",
    }
}

#[test]
fn another_server_another_version_and_a_bad_nonce_are_refused() {
    let check = |claims: Claims<'_>| claims.check("ab12", 1000);
    let good = claims();
    assert_eq!(check(good), Ok(()));
    let host = "CD34";
    assert_eq!(check(Claims { host, ..good }), Err(Refusal::WrongHost));
    let version = 2;
    assert_eq!(
        check(Claims { version, ..good }),
        Err(Refusal::Malformed("version 2".into()))
    );
    for nonce in ["0123", "g123456789abcdef0123456789abcdef"] {
        assert_eq!(
            check(Claims { nonce, ..good }),
            Err(Refusal::Malformed(
                "the nonce is not 32 hex characters".into()
            ))
        );
    }
}

#[test]
fn a_request_is_stale_past_the_skew_either_way() {
    let at = |now| claims().check("AB12", now);
    assert_eq!(at(1300), Ok(()));
    assert_eq!(at(700), Ok(()));
    assert_eq!(at(1301), Err(Refusal::Stale));
    assert_eq!(at(699), Err(Refusal::Stale));
}
