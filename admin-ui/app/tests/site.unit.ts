import assert from "./assert.ts";
import { hrefParts, routeIn } from "../src/lib/site.tsx";

assert.deepEqual(hrefParts("/apps?view=mcp"), { path: "/apps", search: "?view=mcp", hash: "" });
assert.deepEqual(hrefParts("/repos/issues/LOS-1#comment"), { path: "/repos/issues/LOS-1", search: "", hash: "#comment" });
assert.deepEqual(hrefParts("/apps?view=mcp#top"), { path: "/apps", search: "?view=mcp", hash: "#top" });

assert.equal(routeIn("", "/apps?view=mcp"), "/apps");
assert.equal(routeIn("", "/cloud/files"), "/cloud/files");
for (const elsewhere of ["/cloud/api/files/content", "/cloud/feed/a.ics", "/cloud/connect/abc", "/wiki", "/kb/garden/"]) {
  assert.equal(routeIn("", elsewhere), null);
  assert.equal(routeIn("/cloud", elsewhere), null);
}
assert.equal(routeIn("", "/repos/issues"), "/repos/issues");
assert.equal(routeIn("/cloud", "/cloud/files"), "/cloud/files");
assert.equal(routeIn("/cloud", "/cloudy"), null);
assert.equal(routeIn("/cloud", "/apps?view=mcp"), null);

console.log("ok");
