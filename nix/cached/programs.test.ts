import { expect, test } from "bun:test";
import { Programs } from "./programs.ts";

enum Hash {
  One = "0123456789abcdfghijklmnpqrsvwxyz",
}

test("reads only the derivations that would be built", () => {
  const output = [
    "warning: Git tree is dirty",
    "these 2 derivations will be built:",
    `  /nix/store/${Hash.One}-losos-volumes-1.0.0.drv`,
    `  /nix/store/${Hash.One}-nginx.conf.drv`,
    "these 2 paths will be fetched (1.0 MiB download, 2.0 MiB unpacked):",
    `  /nix/store/${Hash.One}-lego-5.10.2`,
  ].join("\n");
  expect(Programs.planned(output)).toEqual([
    `/nix/store/${Hash.One}-losos-volumes-1.0.0.drv`,
    `/nix/store/${Hash.One}-nginx.conf.drv`,
  ]);
});

test("reads a plan of one derivation, and one with nothing to build", () => {
  const one = `this derivation will be built:\n  /nix/store/${Hash.One}-etc.drv\n`;
  expect(Programs.planned(one)).toEqual([`/nix/store/${Hash.One}-etc.drv`]);
  expect(Programs.planned("these 3 paths will be fetched:\n  /nix/store/x")).toEqual([]);
});

test("names what is compiled or downloaded, and not what a box writes", () => {
  const found = Programs.names({
    [`/nix/store/${Hash.One}-losos-volumes-1.0.0.drv`]: { env: { src: "/nix/store/source" }, outputs: { out: {} } },
    [`${Hash.One}-crate-serde-1.0.0.tar.gz.drv`]: { env: {}, outputs: { out: { hash: "sha256-x" } } },
    [`${Hash.One}-pm-0.1.0.drv`]: { structuredAttrs: { src: "/nix/store/source" } },
    [`${Hash.One}-nginx.conf.drv`]: { env: { buildCommand: "cp" }, outputs: { out: {} } },
    [`${Hash.One}-stage-2-init.sh.drv`]: { env: { src: "/nix/store/init.sh", preferLocalBuild: "1" } },
  });
  expect(found).toEqual(["crate-serde-1.0.0.tar.gz", "losos-volumes-1.0.0", "pm-0.1.0"]);
});
