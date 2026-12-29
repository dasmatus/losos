use ghcr_cache_core::{NarInfo, Route};

const HASH: &str = "02z9zb3m53l02vp51khji7pbhw8jl08r";
const NAR_NAME: &str = "0mh9945v25wyc74xwa52x70z89svv6fnrdw93bgxrksc2i9rqpmy.nar.zst";

#[test]
fn routes_the_three_shapes() {
    assert_eq!(Route::parse("/"), Route::Index);
    assert_eq!(Route::parse(""), Route::Index);
    assert_eq!(Route::parse("/nix-cache-info"), Route::CacheInfo);
    assert_eq!(Route::parse("/nix-cache-info?x=1"), Route::CacheInfo);
    assert_eq!(Route::parse("/stats"), Route::Stats);
    assert_eq!(Route::parse("/stats?refresh=1"), Route::Stats);
    assert_eq!(Route::parse("/stats.json"), Route::StatsJson);
    assert_eq!(
        Route::parse(&format!("/{HASH}.narinfo")),
        Route::NarInfo(HASH.to_string())
    );
    assert_eq!(
        Route::parse(&format!("/nar/{HASH}/{NAR_NAME}")),
        Route::Nar {
            hash: HASH.to_string(),
            nar_name: NAR_NAME.to_string(),
        }
    );
}

#[test]
fn refuses_traversal_and_lookalikes() {
    for target in [
        format!("/{HASH}.narinfo/extra"),
        format!("/nar/{HASH}/../{NAR_NAME}"),
        format!("/nar/{HASH}"),
        "/narinfo".to_string(),
        "/0123.narinfo".to_string(),
        "/eeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee.narinfo".to_string(),
        format!("/nar/{HASH}/{NAR_NAME}/more"),
        format!("/nar/notahash/{NAR_NAME}"),
    ] {
        assert_eq!(Route::parse(&target), Route::NotFound, "{target}");
    }
}

#[test]
fn narinfo_rewrite_changes_only_the_url_line() {
    let text = format!(
        "StorePath: /nix/store/{HASH}-libpsl-0.21.5\nURL: nar/{NAR_NAME}\nCompression: zstd\nSig: cache.nixos.org-1:AAAA\n"
    );
    let rewritten = NarInfo::rewrite(&text, HASH).expect("one URL line");
    assert!(rewritten.contains(&format!("URL: nar/{HASH}/{NAR_NAME}\n")));
    assert!(rewritten.contains("Sig: cache.nixos.org-1:AAAA\n"));
    assert_eq!(NarInfo::nar_name(&text).as_deref(), Some(NAR_NAME));
    assert!(NarInfo::is_narinfo(text.as_bytes()));
    assert!(!NarInfo::is_narinfo(b"URL: nar/x\n"));
}

#[test]
fn narinfo_without_exactly_one_url_is_refused() {
    assert!(NarInfo::rewrite("StorePath: /nix/store/x\n", HASH).is_none());
    let doubled = format!("URL: nar/{NAR_NAME}\nURL: nar/{NAR_NAME}\n");
    assert!(NarInfo::rewrite(&doubled, HASH).is_none());
    assert!(NarInfo::rewrite("URL: nar/evil.sh\n", HASH).is_none());
}

#[test]
fn layer_filename_prefers_title_basename_then_digest() {
    assert_eq!(
        NarInfo::layer_filename(Some("some/dir/file.nar.zst"), "sha256:aa"),
        Some("file.nar.zst".to_string())
    );
    assert_eq!(
        NarInfo::layer_filename(Some("../../evil"), "sha256:aa"),
        Some("evil".to_string())
    );
    let digest = format!("sha256:{}", "ab".repeat(32));
    assert_eq!(
        NarInfo::layer_filename(None, &digest),
        Some("ab".repeat(32))
    );
    assert_eq!(NarInfo::layer_filename(Some(".."), "not-a-digest"), None);
}
