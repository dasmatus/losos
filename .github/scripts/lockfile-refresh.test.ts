import { expect, test } from "bun:test";
import { DevenvPins } from "./devenv-pins.ts";
import { FoundryLibrary, FoundryRelease } from "./foundry-lock.ts";
import { MetainfoReleases } from "./metainfo-releases.ts";
import { RefreshTurn } from "./refresh-turn.ts";

const [old, next, other] = ["1", "2", "3"].map((digit) => digit.repeat(40));

test("every input devenv.yaml pins by commit follows flake.lock", () => {
  const yaml = (nixpkgs: string, rust: string) =>
    `inputs:\n  nixpkgs:\n    url: github:NixOS/nixpkgs/${nixpkgs}\n  rust-overlay:\n    url: github:oxalica/rust-overlay/${rust}\n    inputs:\n      nixpkgs:\n        follows: nixpkgs\n  git-hooks:\n    url: github:cachix/git-hooks.nix\n`;
  const pins = new DevenvPins({ nodes: { nixpkgs: { locked: { rev: next } }, "rust-overlay": { locked: { rev: other } } } });
  expect(pins.follow(yaml(old, old))).toBe(yaml(next, other));
  expect(() => new DevenvPins({ nodes: {} }).follow(yaml(old, old))).toThrow("nixpkgs");
});

test("a Foundry library moves to its newest release, at the commit of its tag", () => {
  const refs = [`${old}\trefs/tags/v1.9.7`, `${other}\trefs/tags/v1.18.0`, `${next}\trefs/tags/v1.18.0^{}`, `${old}\trefs/tags/v1.19.0-rc1`];
  expect(FoundryRelease.newest(refs.join("\n")).pin()).toEqual({ tag: { name: "v1.18.0", rev: next } });
  expect(() => FoundryRelease.newest("")).toThrow("no release tag");
});

test("every library in foundry.lock has a repository", async () => {
  const lock = await Bun.file(`${import.meta.dir}/../../edge/contracts/foundry.lock`).json();
  for (const folder of Object.keys(lock)) expect(FoundryLibrary.repository(folder)).toContain("/");
});

test("the app's metainfo lists the next release once, first", async () => {
  const text = await Bun.file(`${import.meta.dir}/../../${MetainfoReleases.path()}`).text();
  const once = new MetainfoReleases(text).with("9.1.0", "2027-01-02");
  expect(once.match(/<release version="[^"]+" date="[^"]+">/)?.[0]).toBe('<release version="9.1.0" date="2027-01-02">');
  const twice = new MetainfoReleases(once).with("9.1.0", "2027-01-03");
  expect(twice).toBe(once.replace("2027-01-02", "2027-01-03"));
});

test("a refresh is left alone while CI runs on it or a person works on it", () => {
  const bot = "github-actions[bot]";
  const waits = (authors: string[], ciRuns: string[]) => new RefreshTurn({ number: 7, authors, ciRuns }).waitsFor();
  expect(new RefreshTurn(undefined).waitsFor()).toBe("");
  expect(waits([bot], ["completed"])).toBe("");
  expect(waits([bot], ["completed", "queued"])).toBe("CI is still running on #7");
  expect(waits([bot, "Matus"], ["completed"])).toBe("#7 has a commit by Matus");
});
