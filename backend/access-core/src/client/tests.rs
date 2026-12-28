use super::*;

#[test]
fn only_an_armoured_secret_key_is_read() {
    let secret = "-----BEGIN PGP PRIVATE KEY BLOCK-----\nx";
    assert_eq!(ArmouredKey("\n -").secret(), Err(UserKeyError::NotArmoured));
    assert_eq!(
        ArmouredKey(&alloc::format!("\n{secret}")).secret(),
        Ok(secret)
    );
    assert_eq!(
        ArmouredKey("-----BEGIN PGP PUBLIC KEY BLOCK-----").secret(),
        Err(UserKeyError::NotSecret)
    );
}
