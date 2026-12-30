use ghcr_cache_core::{NarInfo, Route};

struct Sample;

impl Sample {
    fn hash() -> &'static str {
        "02z9zb3m53l02vp51khji7pbhw8jl08r"
    }

    fn nar_name() -> &'static str {
        "0mh9945v25wyc74xwa52x70z89svv6fnrdw93bgxrksc2i9rqpmy.nar.zst"
    }
}

#[test]
fn routes_the_three_shapes() {
    let (hash, nar_name) = (Sample::hash(), Sample::nar_name());
    assert_eq!(Route::parse("/"), Route::Index);
    assert_eq!(Route::parse(""), Route::Index);
    assert_eq!(Route::parse("/nix-cache-info"), Route::CacheInfo);
    assert_eq!(Route::parse("/stats"), Route::Page("index.html"));
    assert_eq!(
        Route::parse("/stats/assets/a.js"),
        Route::Page("assets/a.js")
    );
    assert_eq!(Route::parse("/stats.json"), Route::StatsJson);
    assert_eq!(
        Route::parse(&format!("/{hash}.narinfo")),
        Route::NarInfo(hash)
    );
    assert_eq!(
        Route::parse(&format!("/nar/{hash}/{nar_name}")),
        Route::Nar { hash, nar_name }
    );
}

#[test]
fn refuses_traversal_and_lookalikes() {
    let (hash, nar_name) = (Sample::hash(), Sample::nar_name());
    for target in [
        format!("/{hash}.narinfo/extra"),
        format!("/nar/{hash}/../{nar_name}"),
        format!("/nar/{hash}"),
        "/narinfo".to_string(),
        "/0123.narinfo".to_string(),
        "/eeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee.narinfo".to_string(),
        format!("/nar/{hash}/{nar_name}/more"),
        format!("/nar/notahash/{nar_name}"),
    ] {
        assert_eq!(Route::parse(&target), Route::NotFound, "{target}");
    }
}

#[test]
fn narinfo_rewrite_changes_only_the_url_line() {
    let (hash, nar_name) = (Sample::hash(), Sample::nar_name());
    let text = format!(
        "StorePath: /nix/store/{hash}-libpsl-0.21.5\nURL: nar/{nar_name}\nCompression: zstd\nSig: cache.nixos.org-1:AAAA\n"
    );
    let narinfo = NarInfo::parse(&text).expect("one URL line");
    let rewritten = narinfo.served_as(hash);
    assert!(rewritten.contains(&format!("URL: nar/{hash}/{nar_name}\n")));
    assert!(rewritten.contains("Sig: cache.nixos.org-1:AAAA\n"));
    assert_eq!(narinfo.nar_name(), nar_name);
}

#[test]
fn narinfo_without_exactly_one_url_is_refused() {
    let nar_name = Sample::nar_name();
    assert!(NarInfo::parse("StorePath: /nix/store/x\n").is_none());
    let doubled = format!("URL: nar/{nar_name}\nURL: nar/{nar_name}\n");
    assert!(NarInfo::parse(&doubled).is_none());
    assert!(NarInfo::parse("URL: nar/evil.sh\n").is_none());
}
