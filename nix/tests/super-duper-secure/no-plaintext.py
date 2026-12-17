with subtest("the relay and the box's disk hold no message text"):
    relay.systemctl("stop smp-server.service")
    relay.fail(f"grep -rqa '{SECRET}' /var/opt/simplex /etc/opt/simplex")
    relay.fail("grep -rqa 'NDA draft' /var/opt/simplex")
    box.fail(f"grep -rqa '{SECRET}' /var/lib/losos-super-duper-secure-messaging /var/lib/losos")
    box.fail(f"journalctl -b --no-pager | grep -q '{SECRET}'")
