import { expect, test } from "bun:test";
import { buildEdgeArgs as boxArgs, officialEdge as boxEdge } from "../box-edge-box/bootstrap.ts";
import { buildEdgeArgs as edgelessArgs, officialEdge as edgelessEdge } from "../edgeless/bootstrap.ts";

for (const [name, officialEdge, buildEdgeArgs] of [
  ["box-edge-box", boxEdge, boxArgs],
  ["edgeless", edgelessEdge, edgelessArgs],
] as const) {
  test(`${name}: the boxes know the demo's edge unless told otherwise`, () => {
    expect(officialEdge()).toBe("https://losos-edge.onrender.com");
    expect(officialEdge(" ")).toBe("https://losos-edge.onrender.com");
    expect(officialEdge("http://10.0.0.1:8443")).toBe("http://10.0.0.1:8443");
    expect(officialEdge("none")).toBe("");
  });

  test(`${name}: an address that could change QEMU's arguments is refused`, () => {
    for (const bad of ["edge.test", "https://a,b", "https://a b", "https://a%b", "file:///etc"]) {
      expect(() => officialEdge(bad)).toThrow("http(s) address or none");
    }
  });

  test(`${name}: the edge is one systemd credential, or no argument`, () => {
    expect(buildEdgeArgs("https://edge.test")).toEqual([
      "-smbios",
      "type=11,value=io.systemd.credential:losos.edge-url=https://edge.test",
    ]);
    expect(buildEdgeArgs("")).toEqual([]);
  });
}
