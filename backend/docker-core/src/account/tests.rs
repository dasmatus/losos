use super::Account;

#[test]
fn accounts_have_their_own_user_and_socket() {
    assert_eq!(Account::named("shared"), Some(Account::Shared));
    assert_eq!(Account::named("docker-shared"), None);
    assert_eq!(Account::Kindashared.daemon_user(), "docker-kindashared");
    assert_eq!(
        Account::Notshared.socket(),
        "/run/losos-docker/notshared/docker.sock"
    );
}
