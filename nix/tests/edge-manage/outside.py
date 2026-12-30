# 9. The page, under its own policy; a deep link is the page too.
headers = edge.succeed("curl -fsS -D - -o /tmp/page http://127.0.0.1:8443/manage/")
assert "frame-ancestors 'none'" in headers, headers
assert "LosOS edge" in edge.succeed("cat /tmp/page")
assert "LosOS edge" in edge.succeed("curl -fsS http://127.0.0.1:8443/manage/boxes/office-box")
# From the LAN too: the edge's operators open it from their own machines.
assert "LosOS edge" in box.succeed(f"curl -fsS {edge_url}/manage/")

# 10. An edge outside the box's network. Something on the LAN advertises
#    far (a reflector would do the same), and edge goes quiet, so the
#    box's next scan finds far "on the LAN" and picks it.
far.start()
far.wait_for_unit("losos-registrar.service")
far.wait_until_succeeds("curl -fsS http://localhost:8443/health")
far_key = far.succeed("cat /var/lib/losos-registrar/manage-key").strip()
box.succeed(f"curl -fsS {far_url}/health")
box.succeed("ip route get 192.168.2.3 | grep -q 'via 192.168.1.2'")
edge.succeed(
  "printf '%s\n' '[Service]' 'Name=losos edge far away' 'Type=_losos-edge._tcp' 'Port=8443'"
  f" 'TxtText=url={far_url} tunnel=far:2333 enrol=closed txtvers=1'"
  " > /etc/systemd/dnssd/far.dnssd"
)
edge.succeed("systemctl stop losos-registrar.service")
edge.succeed("systemctl restart systemd-resolved.service")
box.wait_until_succeeds(
  f"curl -fsS -H 'Authorization: Bearer {admin}' 127.0.0.1:8082/api/edge"
  f" | jq -e '[.edges[] | select(.url == \"{far_url}\") | .onNetwork] == [false]'",
  timeout=600,
)
code, body = edge_is(far_url)
assert code == "200", (code, body)
box.wait_until_succeeds(
  f"curl -fsS -H 'Authorization: Bearer {admin}' 127.0.0.1:8082/api/edge"
  f" | jq -e '.path.url == \"{far_url}\" and .path.source == \"lan\" and .manage.active == false"
  " and .manage.candidate == null and .manage.refused == \"outsideNetwork\"'",
  timeout=600,
)
box.fail("test -e /run/losos/edge-managed")
# The box tunnels through far all the same: far proxies its traffic.
far.wait_until_succeeds("jq -e '.services[\"office-box\"]' /etc/losos-tunnel/server.json", timeout=300)
far_port = far.succeed(
  "jq -r '.services[\"office-box\"].bind' /etc/losos-tunnel/server.json | sed 's/.*://'"
).strip()
assert far_port, "no tunnel port for the box on far"
far.wait_until_succeeds(
  f"curl -s -o /dev/null -w '%{{http_code}}' -H 'Host: losos-manage.invalid' 127.0.0.1:{far_port}/ | grep -q 404",
  timeout=300,
)
far.wait_until_succeeds(
  f"curl -fsS -H 'Authorization: Bearer {far_key}' 127.0.0.1:8443/manage/api/boxes"
  " | jq -e '[.boxes[] | select(.id == \"office-box\") | .managed] == [false]'",
  timeout=120,
)
# And may not manage it: its relay is refused, and so is a call it
# forges straight through the tunnel with the box's own token.
code, _ = call(far, "http://127.0.0.1:8443/manage/api/boxes/office-box/api/site", headers=[f"Authorization: Bearer {far_key}"])
assert code == "403", code
code, body = call(far, f"http://127.0.0.1:{far_port}/api/site", headers=["Host: losos-manage.invalid", f"X-Losos-Edge: {TOKEN}"])
assert code == "401", (code, body)
