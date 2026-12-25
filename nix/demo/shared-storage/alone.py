# The boxes start, and one of them is asked before it knows the others.
tell("begin", boxes=["alpha", "beta", "gamma"])
# Emulated machines booting side by side pass the driver's five minutes for a
# first answer, so without KVM each one waits for the last.
if os.access("/dev/kvm", os.W_OK):
    start_all()
for node in [alpha, beta, gamma, laptop]:
    boot(node)
    node.wait_for_unit("multi-user.target")
    tell("booted", box=node.name)
for node in [alpha, beta, gamma]:
    node.wait_for_unit("losos-docker-mesh.service")
    node.wait_until_succeeds("test -S /run/losos-volumes/mesh.sock")

with subtest("a box alone has only its own disk"):
    refused = alpha.fail(
        "DOCKER_HOST=unix:///run/losos-docker/mesh/docker.sock"
        " docker volume create -d losos -o size=1G -o copies=3 alone 2>&1"
    )
    assert "box" in refused, refused
    proved("Before joining, alpha cannot keep a volume in three copies", refused)
    one_disk = storage(alpha)
    assert one_disk["on"] and len(one_disk["boxes"]) == 1, one_disk
    proved("Alpha has only its own disk to count", told_by(one_disk))
