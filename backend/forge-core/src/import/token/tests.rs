use super::Token;
use crate::import::{Address, Site, Source};

fn on(site: Site, host: &str) -> Source {
    Source::new(site, &Address::new(host, "eva/notes").unwrap())
}

#[test]
fn a_token_ends_no_line_and_no_quote() {
    let github = on(Site::Github, "github.com");
    assert!(Token::fits(&github, "ghp_0123456789abcdefghij"));
    assert!(!Token::fits(&github, "short"));
    let gitlab = on(Site::Gitlab, "gitlab.com");
    assert!(Token::fits(&gitlab, "glpat-abc_DEF.01.0z1"));
    for odd in ["", "a b", "a\"", "a\\", "a\nurl = \"x\"", "é"] {
        assert!(!Token::fits(&gitlab, odd), "{odd:?}");
    }
}

#[test]
fn each_site_is_shown_it_its_own_way() {
    let github = on(Site::Github, "github.com");
    assert_eq!(Token::setting(&github, "t"), "oauth2-bearer = \"t\"\n");
    assert_eq!(Token::pair(&github, "t"), "x-access-token:t");
    let gitlab = on(Site::Gitlab, "gitlab.com");
    assert_eq!(Token::pair(&gitlab, "t"), "oauth2:t");
    let bitbucket = on(Site::Bitbucket, "bitbucket.org");
    assert_eq!(
        Token::setting(&bitbucket, "e@x.org:t"),
        "user = \"e@x.org:t\"\n"
    );
    assert_eq!(
        Token::pair(&bitbucket, "e@x.org:t"),
        "x-bitbucket-api-token-auth:t"
    );
    let git = on(Site::Git, "git.example.org");
    assert_eq!(Token::setting(&git, "eva:t"), "user = \"eva:t\"\n");
    assert_eq!(Token::setting(&git, "t"), "user = \"oauth2:t\"\n");
}
