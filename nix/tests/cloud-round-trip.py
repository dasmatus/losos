# What a sync app does with files over WebDAV, for nix/tests/cloud.nix, whose
# script has `laptop`, `curl`, `DAV` and `CA` before it takes this in.


def dav(user, password, method, path, extra=""):
    return curl(
        f"-u '{user}:{password}' -X {method} -w '\\n%{{http_code}}' {extra}"
        f" '{DAV}{path}'"
    ).rsplit("\n", 1)


def files_round_trip(user, password, tag):
    body, status = dav(user, password, "PROPFIND", "", "-H 'Depth: 1'")
    assert status == "207", (status, body[:400])
    laptop.succeed(f"head -c 3000000 /dev/urandom > /tmp/{tag}.bin")
    _, status = dav(user, password, "PUT", f"{tag}.bin", f"-T /tmp/{tag}.bin")
    assert status in ("201", "204"), status
    laptop.succeed(
        f"curl -sf --cacert {CA} -u '{user}:{password}' -o /tmp/{tag}.back '{DAV}{tag}.bin'"
        f" && cmp /tmp/{tag}.bin /tmp/{tag}.back"
    )
    _, status = dav(user, password, "MKCOL", f"{tag}-dir")
    assert status == "201", status
    _, status = dav(
        user, password, "MOVE", f"{tag}.bin", f"-H 'Destination: {DAV}{tag}-dir/moved.bin'"
    )
    assert status == "201", status
    _, status = dav(
        user, password, "COPY", f"{tag}-dir/moved.bin",
        f"-H 'Destination: {DAV}{tag}-copy.bin'",
    )
    assert status == "201", status
    body, status = dav(user, password, "PROPFIND", f"{tag}-dir/", "-H 'Depth: 1'")
    assert status == "207" and "moved.bin" in body, (status, body[:400])
    _, status = dav(user, password, "DELETE", f"{tag}-copy.bin")
    assert status == "204", status
    _, status = dav(user, password, "GET", f"{tag}-copy.bin", "-o /dev/null")
    assert status == "404", status
