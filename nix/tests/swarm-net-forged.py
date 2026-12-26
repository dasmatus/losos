# The last part of nix/tests/swarm-net.nix, after swarm-net.py: VXLAN that did
# not come through the data path never reaches an encrypted overlay.
with subtest("a forged packet for an encrypted overlay is dropped, the data path's are not"):
    inside = f"nsenter -t $(cat {named}) -n"
    dropped = f"{inside} nft list chain ip6 docker-overlay enc-in | grep -oP 'counter packets \\K[0-9]+(?=.*drop)'"
    options = json.loads(c.succeed(f"{docker} network inspect sealed"))[0]["Options"]
    number = int(options["com.docker.network.driver.overlay.vxlanid_list"])
    header = "".join(f"\\x{byte:02x}" for byte in [8, 0, 0, 0, *number.to_bytes(3, "big"), 0])
    address = c.succeed("cat /run/losos-swarm-net/address").strip()
    assert c.succeed(dropped).strip() == "0", "the data path's own packets were dropped"
    c.succeed(f"{inside} bash -c \"printf '{header}' > /dev/udp/{address}/4789\"")
    assert c.succeed(dropped).strip() == "1", c.succeed(f"{inside} nft list table ip6 docker-overlay")
