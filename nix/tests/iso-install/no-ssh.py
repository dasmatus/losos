with subtest("the medium runs no SSH server"):
    listening = installer.succeed("ss --no-header --tcp --listening --numeric")
    assert ":22 " not in listening, listening
    installer.fail("systemctl cat sshd.service")
