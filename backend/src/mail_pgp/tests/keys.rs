use super::*;

#[test]
fn a_locked_key_for_ones_own_address_is_taken() {
    let k = key("Eva <eva@mattbox.home.arpa>", Some("long passphrase"));
    let locked = k.to_armored_string(ArmorOptions::default()).unwrap();
    let own = check_own(&armored_public(&k), &locked, "eva@mattbox.home.arpa").unwrap();
    assert_eq!(
        own.public.facts.emails(),
        vec!["eva@mattbox.home.arpa".to_string()]
    );
    // The binary is the public key alone.
    let again = read_public(&own.public.binary());
    assert_eq!(again.len(), 1);
    assert_eq!(
        *again[0].facts.fingerprint(),
        *own.public.facts.fingerprint()
    );
    assert!(SignedSecretKey::from_bytes(&own.public.binary()[..]).is_err());
}

#[test]
fn an_unlocked_or_foreign_or_mismatched_key_is_refused() {
    let open = key("Eva <eva@mattbox.home.arpa>", None);
    let r = check_own(
        &armored_public(&open),
        &open.to_armored_string(ArmorOptions::default()).unwrap(),
        "eva@mattbox.home.arpa",
    );
    assert!(r.unwrap_err().message().contains("passphrase"));

    let other = key("Adam <adam@mattbox.home.arpa>", Some("pw pw pw pw"));
    let r = check_own(
        &armored_public(&other),
        &other.to_armored_string(ArmorOptions::default()).unwrap(),
        "eva@mattbox.home.arpa",
    );
    assert!(r.unwrap_err().message().contains("not for eva@"));

    let eva = key("Eva <eva@mattbox.home.arpa>", Some("pw pw pw pw"));
    let r = check_own(
        &armored_public(&eva),
        &other.to_armored_string(ArmorOptions::default()).unwrap(),
        "eva@mattbox.home.arpa",
    );
    assert!(r.unwrap_err().message().contains("not the same key"));

    // A private key handed in as the public half is not a public key.
    let r = check_own(
        &eva.to_armored_string(ArmorOptions::default()).unwrap(),
        &eva.to_armored_string(ArmorOptions::default()).unwrap(),
        "eva@mattbox.home.arpa",
    );
    assert!(r.is_err());
}

#[test]
fn autocrypt_headers_go_out_folded_and_come_back_whole() {
    let k = key("Eva <eva@mattbox.home.arpa>", None);
    let bin = k.to_public_key().to_bytes().unwrap();
    let header = Autocrypt::header("eva@mattbox.home.arpa", &bin);
    assert!(header.lines().all(|l| l.len() <= 78), "{header}");
    let (addr, back) = Autocrypt::parse(&header).unwrap().into_parts();
    assert_eq!(addr, "eva@mattbox.home.arpa");
    assert_eq!(back, bin);
    // An attribute Level 1 does not know makes the header unusable,
    // unless it starts with an underscore.
    assert!(Autocrypt::parse("addr=a@b.org; keydata=AAAA; future=1").is_none());
    assert!(Autocrypt::parse("addr=a@b.org; _x=1; keydata=AAAA").is_some());
    assert!(Autocrypt::parse("keydata=AAAA").is_none());
}

#[test]
fn a_vcard_hands_over_its_key_only_for_its_own_address() {
    let k = key("Friend <friend@example.org>", None);
    let b64 =
        base64::engine::general_purpose::STANDARD.encode(k.to_public_key().to_bytes().unwrap());
    let v4 = format!(
        "BEGIN:VCARD\r\nVERSION:4.0\r\nFN:Friend\r\nEMAIL;TYPE=work:friend@example.org\r\nKEY:data:application/pgp-keys;base64,{}\r\n {}\r\nEND:VCARD\r\n",
        &b64[..40],
        &b64[40..]
    );
    let keys = Vcard::read(&v4).keys("Friend@Example.org");
    assert_eq!(keys.len(), 1);
    assert_eq!(read_public(&keys[0]).len(), 1);
    assert_eq!(Vcard::read(&v4).keys("someone@example.org").len(), 0);
    let v3 = format!(
        "BEGIN:VCARD\nVERSION:3.0\nitem1.EMAIL:friend@example.org\nKEY;TYPE=PGP;ENCODING=b:{b64}\nEND:VCARD\n"
    );
    assert_eq!(Vcard::read(&v3).keys("friend@example.org").len(), 1);
    let url = "BEGIN:VCARD\nEMAIL:friend@example.org\nKEY;MEDIATYPE=application/pgp-keys:https://example.org/k.asc\nEND:VCARD\n";
    assert_eq!(Vcard::read(url).keys("friend@example.org").len(), 0);
}
